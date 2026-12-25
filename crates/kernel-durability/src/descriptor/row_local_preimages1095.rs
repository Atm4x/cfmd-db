use cfmd_allocator::PersistentAllocation;
use kernel_model::Value;
use kernel_persistent::PersistentOrdMap;
use kernel_types::StableRowHandle;
use std::sync::Arc;

type Entry = (StableRowHandle, Vec<Value>);
type Page = Vec<Entry, PersistentAllocation>;

/// Raw migration complement, indexed by stable identity (not logical rank), with stable
/// slot pages. Deletion does not shift the following pages. Only the migration
/// archive owns raw preimages; this is not an additional serving row index.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowLocalPreimages1095 {
    pages: PersistentOrdMap<usize, Arc<Page>>,
    len: usize,
}

impl RowLocalPreimages1095 {
    pub fn from_ordered(entries: impl IntoIterator<Item = Entry>) -> Result<Self, &'static str> {
        Self::try_from_ordered(entries.into_iter().map(Ok))
    }
    pub fn try_from_ordered(
        entries: impl IntoIterator<Item = Result<Entry, &'static str>>,
    ) -> Result<Self, &'static str> {
        let mut pages = Vec::new_in(PersistentAllocation);
        let mut last = None;
        let mut len = 0usize;
        let mut page = Page::new_in(PersistentAllocation);
        let mut page_id = 0;
        for entry in entries {
            let entry = entry?;
            let slot = entry.0.slot;
            if last.is_some_and(|p| p >= slot) {
                return Err("unordered or repeated RowLocal source slot");
            }
            last = Some(slot);
            let id = slot / 32;
            if !page.is_empty() && page_id != id {
                pages.push((
                    page_id,
                    Arc::new(std::mem::replace(
                        &mut page,
                        Page::new_in(PersistentAllocation),
                    )),
                ));
            }
            page_id = id;
            page.push(entry);
            len = len.checked_add(1).ok_or("RowLocal cardinality overflow")?;
        }
        if !page.is_empty() {
            pages.push((page_id, Arc::new(page)));
        }
        let pages = PersistentOrdMap::from_sorted_unique_in1059(pages)
            .ok_or("invalid RowLocal page order")?;
        Ok(Self { pages, len })
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn pages(&self) -> impl Iterator<Item = &[Entry]> + '_ {
        self.pages.iter().map(|(_, page)| page.as_slice())
    }
    pub fn iter(&self) -> impl Iterator<Item = &Entry> + '_ {
        self.pages().flatten()
    }
    pub(crate) fn max_slot1096(&self) -> Option<usize> {
        let key = self.pages.key_at_rank(self.pages.len().checked_sub(1)?)?;
        Some(self.pages.get(key)?.last()?.0.slot)
    }
    pub(crate) fn visit_exact_page_changes1096<E>(
        &self,
        next: &Self,
        mut visit: impl FnMut(usize, Option<&[Entry]>, Option<&[Entry]>) -> Result<(), E>,
    ) -> Result<(), E> {
        use std::ops::ControlFlow;
        match self
            .pages
            .try_visit_exact_changes(&next.pages, |key, old, new| {
                match visit(*key, old.map(|p| p.as_slice()), new.map(|p| p.as_slice())) {
                    Ok(()) => ControlFlow::Continue(()),
                    Err(error) => ControlFlow::Break(error),
                }
            }) {
            ControlFlow::Continue(()) => Ok(()),
            ControlFlow::Break(error) => Err(error),
        }
    }
    pub fn contains_slot(&self, slot: usize) -> bool {
        self.pages.get(&(slot / 32)).is_some_and(|page| {
            page.binary_search_by_key(&slot, |entry| entry.0.slot)
                .is_ok()
        })
    }
    pub fn get(&self, handle: StableRowHandle) -> Option<&Vec<Value>> {
        let page = self.pages.get(&(handle.slot / 32))?;
        let i = page.binary_search_by_key(&handle, |entry| entry.0).ok()?;
        Some(&page[i].1)
    }
    /// Apply exact source slot successor, without inferring occurrence identity
    /// from raw values. A replacement may carry a new generation only when
    /// issued by the caller's independently admitted source cut.
    pub fn set_slot(&mut self, slot: usize, entry: Option<Entry>) -> Result<(), &'static str> {
        if entry.as_ref().is_some_and(|e| e.0.slot != slot) {
            return Err("RowLocal slot mismatch");
        }
        let id = slot / 32;
        let old = self.pages.get(&id);
        let search = old
            .map(|p| p.binary_search_by_key(&slot, |e| e.0.slot))
            .unwrap_or(Err(0));
        if entry.is_none() && search.is_err() {
            return Ok(());
        }
        let mut page = old
            .map(|p| p.as_ref().clone())
            .unwrap_or_else(|| Page::new_in(PersistentAllocation));
        match (search, entry) {
            (Ok(i), Some(entry)) => page[i] = entry,
            (Ok(i), None) => {
                page.remove(i);
                self.len -= 1;
            }
            (Err(i), Some(entry)) => {
                page.insert(i, entry);
                self.len += 1;
            }
            (Err(_), None) => unreachable!(),
        }
        if page.is_empty() {
            self.pages.remove(&id);
        } else {
            self.pages.insert(id, Arc::new(page));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn h(slot: usize, generation: u64) -> StableRowHandle {
        StableRowHandle { slot, generation }
    }
    #[test]
    fn stable_pages_survive_sparse_deletion_and_generation_change1095() {
        let old = RowLocalPreimages1095::from_ordered(
            (0..4096).map(|i| (h(i, 0), vec![Value::I64(i as i64)])),
        )
        .unwrap();
        let mut next = old.clone();
        next.set_slot(0, None).unwrap();
        next.set_slot(2048, Some((h(2048, 1), vec![Value::I64(-1)])))
            .unwrap();
        next.set_slot(4096, Some((h(4096, 0), vec![Value::I64(4096)])))
            .unwrap();
        assert_eq!(next.len(), 4096);
        assert_eq!(old.len(), 4096);
        assert!(next.get(h(0, 0)).is_none());
        assert!(next.get(h(2048, 0)).is_none());
        assert_eq!(next.get(h(2048, 1)), Some(&vec![Value::I64(-1)]));
        assert_eq!(
            old.pages
                .iter()
                .filter(|(id, p)| next.pages.get(id).is_some_and(|n| Arc::ptr_eq(p, n)))
                .count(),
            126
        );
        assert!(
            RowLocalPreimages1095::from_ordered([(h(1, 0), vec![]), (h(1, 1), vec![])]).is_err()
        );
        assert!(
            RowLocalPreimages1095::from_ordered([(h(2, 0), vec![]), (h(1, 0), vec![])]).is_err()
        );
    }
}
