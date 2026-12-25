use crate::{AllocationSnapshot, HeapProbe, KernelAllocationCensus};
use std::sync::OnceLock;

pub struct AllocationPhase {
    name: &'static str,
    before: Option<(
        AllocationSnapshot,
        KernelAllocationCensus,
        std::time::Instant,
    )>,
}
impl AllocationPhase {
    pub fn start(name: &'static str) -> Self {
        static ENABLED: OnceLock<bool> = OnceLock::new();
        let enabled = *ENABLED
            .get_or_init(|| std::env::var_os("CFMD_ALLOC_PHASES").is_some_and(|v| v == "1"));
        Self {
            name,
            before: enabled.then(|| {
                (
                    HeapProbe::snapshot(),
                    KernelAllocationCensus::snapshot(),
                    std::time::Instant::now(),
                )
            }),
        }
    }
}
impl Drop for AllocationPhase {
    fn drop(&mut self) {
        let Some((a, domains_before, started)) = self.before else {
            return;
        };
        let elapsed = started.elapsed().as_nanos();
        let b = HeapProbe::snapshot();
        let domains_after = KernelAllocationCensus::snapshot();
        println!(
            "CONT1037_PHASE phase={} alloc={} grow={} shrink={} free={} bytes={} live_before={} live_after={} failures={} elapsed_ns={} peak={}",
            self.name,
            b.allocations - a.allocations,
            b.grows - a.grows,
            b.shrinks - a.shrinks,
            b.frees - a.frees,
            b.requested_bytes - a.requested_bytes,
            a.live_bytes,
            b.live_bytes,
            b.failures - a.failures,
            elapsed,
            b.peak_live_bytes
        );
        macro_rules! emit { ($($field:ident),*) => { $(
            let a = domains_before.$field; let b = domains_after.$field;
            println!("CONT1055_ALLOC_DOMAIN phase={} domain={} elapsed_ns={} alloc={} grow={} shrink={} free={} requested={} adopted={} live_before={} live_after={} peak_absolute={} failures={}",
                self.name, stringify!($field), elapsed, b.allocations-a.allocations, b.grows-a.grows, b.shrinks-a.shrinks, b.frees-a.frees, b.requested_bytes-a.requested_bytes, b.adopted_bytes-a.adopted_bytes, a.live_bytes, b.live_bytes, b.peak_live_bytes, b.failures-a.failures);
        )* }; }
        emit!(
            persistent,
            native,
            physical,
            metadata,
            history,
            history_scratch,
            journal,
            codec,
            value
        );
    }
}
