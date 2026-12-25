use std::hint::black_box;
use std::time::Instant;

use kernel_schema::ModuleDigest;
use kernel_semantics::{
    CanonicalEqKey, OrderedCoordinateDomain, SemanticCoordinateScope, encode_ordered_eq_key,
    encode_source_bound_coordinate,
};
use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId, SemanticRevision};

fn measure(label: &str, keys: &[CanonicalEqKey], domain: &OrderedCoordinateDomain) {
    let mut runs = Vec::new();
    let mut payload_bytes = 0;
    let mut repeated_scope_bytes = 0;
    for _ in 0..5 {
        let started = Instant::now();
        let mut n = 0_usize;
        for key in keys {
            n += black_box(encode_ordered_eq_key(black_box(key)).unwrap()).len();
        }
        runs.push(started.elapsed().as_secs_f64() * 1000.0);
        payload_bytes = n;
    }
    for key in keys {
        repeated_scope_bytes += encode_source_bound_coordinate(domain.scope(), key)
            .unwrap()
            .len();
    }
    runs.sort_by(f64::total_cmp);
    println!(
        "{label},keys={},encode_median_ms={:.3},payload_bytes={payload_bytes},per_key_scope_bytes={repeated_scope_bytes},root_scope_bytes={}",
        keys.len(),
        runs[2],
        domain.authority_header().len()
    );
}

fn main() {
    let domain = OrderedCoordinateDomain::new(SemanticCoordinateScope {
        semantic_revision: SemanticRevision::new(SchemaRevisionId::new(4), SemanticEnvId::new(8)),
        relation: SemanticId::new(3),
        equivalence: SemanticId::new(7),
        contract_digest: ModuleDigest([0xab; 32]),
    });
    let n = 100_000_u64;
    let ints = (0..n)
        .map(|i| CanonicalEqKey::I64(i as i64 - (n / 2) as i64))
        .collect::<Vec<_>>();
    let texts = (0..n)
        .map(|i| CanonicalEqKey::TextAsciiCaseInsensitive(format!("user{i:08}").into()))
        .collect::<Vec<_>>();
    let products = (0..n)
        .map(|i| {
            CanonicalEqKey::Product(
                vec![
                    (
                        SemanticId::new(1),
                        CanonicalEqKey::TextAsciiCaseInsensitive(format!("user{i:08}").into()),
                    ),
                    (SemanticId::new(2), CanonicalEqKey::I64(i as i64)),
                ]
                .into(),
            )
        })
        .collect::<Vec<_>>();
    measure("i64", &ints, &domain);
    measure("text", &texts, &domain);
    measure("product", &products, &domain);
}
