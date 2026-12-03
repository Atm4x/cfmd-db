use std::alloc::{AllocError, Allocator, Layout, System};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug)]
pub struct Quota {
    limit: usize,
    live: AtomicUsize,
}

impl Quota {
    pub const fn new(limit: usize) -> Self {
        Self { limit, live: AtomicUsize::new(0) }
    }

    pub fn live(&self) -> usize {
        self.live.load(Ordering::Relaxed)
    }
}

unsafe impl Allocator for Quota {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        self.live.try_update(Ordering::AcqRel, Ordering::Acquire, |old| {
            let next = old.checked_add(layout.size())?;
            (next <= self.limit).then_some(next)
        }).map_err(|_| AllocError)?;
        match System.allocate(layout) {
            Ok(ptr) => Ok(ptr),
            Err(error) => {
                self.live.fetch_sub(layout.size(), Ordering::AcqRel);
                Err(error)
            }
        }
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        unsafe { System.deallocate(ptr, layout) };
        self.live.fetch_sub(layout.size(), Ordering::AcqRel);
    }
}

pub struct AtomicVector<'a> {
    allocator: &'a Quota,
    values: Vec<u64, &'a Quota>,
}

impl<'a> AtomicVector<'a> {
    pub fn new(allocator: &'a Quota) -> Self {
        Self { allocator, values: Vec::new_in(allocator) }
    }

    pub fn values(&self) -> &[u64] {
        &self.values
    }

    pub fn replace(&mut self, next: &[u64]) -> Result<(), &'static str> {
        let mut candidate = Vec::new_in(self.allocator);
        candidate.try_reserve_exact(next.len()).map_err(|_| "memory admission denied")?;
        candidate.extend_from_slice(next);
        std::mem::swap(&mut self.values, &mut candidate);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_fit_replaces_and_deallocates_previous_generation() {
        let quota = Quota::new(128 + 256);
        {
            let mut s = AtomicVector::new(&quota);
            s.replace(&[7; 16]).unwrap();
            assert_eq!(quota.live(), 128);
            s.replace(&[9; 32]).unwrap();
            assert_eq!(quota.live(), 256);
            assert_eq!(s.values(), &[9; 32]);
        }
        assert_eq!(quota.live(), 0);
    }

    #[test]
    fn too_little_peak_memory_preserves_old_generation() {
        let quota = Quota::new(383);
        let mut s = AtomicVector::new(&quota);
        s.replace(&[7; 16]).unwrap();
        let before = s.values().to_vec();
        assert!(s.replace(&[9; 32]).is_err());
        assert_eq!(s.values(), before);
        assert_eq!(quota.live(), 128);
    }

    #[test]
    fn smaller_replacements_commit_without_corrupting_values() {
        let quota = Quota::new(usize::MAX);
        let mut s = AtomicVector::new(&quota);
        s.replace(&[1, 2, 3]).unwrap();
        let before = s.values().to_vec();
        assert!(s.replace(&[5; 1]).is_ok());
        assert_eq!(s.values(), &[5]);
        assert!(s.replace(&[4, 6, 7]).is_ok());
        assert_ne!(s.values(), before);
    }

    #[test]
    fn capacity_overflow_is_rejected_before_any_allocation() {
        let quota = Quota::new(usize::MAX);
        let mut buffer = Vec::<u64, &Quota>::new_in(&quota);
        assert!(buffer.try_reserve_exact(usize::MAX).is_err());
        assert!(buffer.is_empty());
        assert_eq!(quota.live(), 0);
    }

    #[test]
    fn zero_quota_rejects_nonempty_allocation() {
        let quota = Quota::new(0);
        let mut s = AtomicVector::new(&quota);
        assert!(s.replace(&[1]).is_err());
        assert!(s.values().is_empty());
        assert_eq!(quota.live(), 0);
    }
}
