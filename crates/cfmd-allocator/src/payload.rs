//! Shared domain-owned payloads. Header and elements occupy one allocation.
use crate::ValueAllocation;
use std::{
    alloc::{Allocator, Layout, handle_alloc_error},
    cmp::Ordering,
    fmt,
    hash::{Hash, Hasher},
    marker::PhantomData,
    ops::{Deref, DerefMut},
    ptr::{self, NonNull},
    slice,
    sync::{
        Arc,
        atomic::{
            AtomicUsize,
            Ordering::{Acquire, Relaxed, Release},
        },
    },
};

struct Header {
    strong: AtomicUsize,
    len: usize,
    cap: usize,
}
// Strong counts cannot enter the top bit. Observed blocks use that bit to
// identify their own trailer, without changing ordinary layout or key size.
const OBSERVED1301: usize = 1usize << (usize::BITS - 1);
const STRONG_MASK1301: usize = OBSERVED1301 - 1;
pub trait PayloadLifetimeObserver1301: Send + Sync {
    fn allocated_payload1301(&self, bytes: usize);
    fn released_payload1301(&self, bytes: usize);
}
type PayloadObserver1301 = Arc<dyn PayloadLifetimeObserver1301>;
#[derive(Debug)]
pub enum ObservedPayloadBuildError1301<E> {
    Element(E),
    InvalidLength,
    LayoutOrAllocation,
}
fn observed_layout1301<T>(cap: usize) -> Option<(Layout, usize)> {
    let (base, _) = checked_layout::<T>(cap)?;
    let (layout, observer_offset) = base.extend(Layout::new::<PayloadObserver1301>()).ok()?;
    Some((layout.pad_to_align(), observer_offset))
}

/// One strong ownership pointer. The initialized prefix is immutable while
/// shared; there are no weak pointers or externally observable uninitialized slots.
pub struct PayloadVec<T> {
    ptr: Option<NonNull<Header>>,
    marker: PhantomData<T>,
}
// SAFETY: shared access is immutable, mutations require unique strong ownership,
// and reference counting is atomic. Last-owner destruction can run on any thread.
unsafe impl<T: Send + Sync> Send for PayloadVec<T> {}
unsafe impl<T: Send + Sync> Sync for PayloadVec<T> {}

fn checked_layout<T>(cap: usize) -> Option<(Layout, usize)> {
    let (layout, offset) = Layout::new::<Header>()
        .extend(Layout::array::<T>(cap).ok()?)
        .ok()?;
    Some((layout.pad_to_align(), offset))
}
fn layout<T>(cap: usize) -> (Layout, usize) {
    checked_layout::<T>(cap).expect("payload layout overflow")
}
struct FreeBlock {
    ptr: NonNull<u8>,
    layout: Layout,
    observer: Option<PayloadObserver1301>,
}
impl Drop for FreeBlock {
    fn drop(&mut self) {
        // SAFETY: this guard uniquely owns exactly the allocation described by layout.
        unsafe { ValueAllocation.deallocate(self.ptr, self.layout) }
        if let Some(observer) = &self.observer {
            observer.released_payload1301(self.layout.size());
        }
    }
}
impl<T> Default for PayloadVec<T> {
    fn default() -> Self {
        Self {
            ptr: None,
            marker: PhantomData,
        }
    }
}
impl<T> Clone for PayloadVec<T> {
    fn clone(&self) -> Self {
        if let Some(p) = self.ptr {
            // SAFETY: self owns a strong reference throughout this operation.
            if (unsafe { p.as_ref().strong.fetch_add(1, Relaxed) } & STRONG_MASK1301)
                >= isize::MAX as usize
            {
                std::process::abort();
            }
        }
        Self {
            ptr: self.ptr,
            marker: PhantomData,
        }
    }
}
impl<T> Drop for PayloadVec<T> {
    fn drop(&mut self) {
        let Some(p) = self.ptr else { return };
        // SAFETY: self owns one reference. Release/Acquire synchronizes all
        // earlier owners before destruction; the allocation guard also runs on unwind.
        unsafe {
            let previous = p.as_ref().strong.fetch_sub(1, Release);
            if previous & STRONG_MASK1301 != 1 {
                return;
            }
            std::sync::atomic::fence(Acquire);
            let capacity = p.as_ref().cap;
            let (block_layout, observer) = if previous & OBSERVED1301 != 0 {
                let (layout, offset) = observed_layout1301::<T>(capacity)
                    .expect("observed payload layout was validated");
                // Last owning thread reads the trailer once; it is outside T storage.
                let observer = p
                    .as_ptr()
                    .cast::<u8>()
                    .add(offset)
                    .cast::<PayloadObserver1301>()
                    .read();
                (layout, Some(observer))
            } else {
                (layout::<T>(capacity).0, None)
            };
            let _guard = FreeBlock {
                ptr: p.cast(),
                layout: block_layout,
                observer,
            };
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(Self::data(p), p.as_ref().len));
        }
    }
}
impl<T> PayloadVec<T> {
    /// Allocation-free empty payload, including static authority defaults.
    pub const fn new() -> Self {
        Self {
            ptr: None,
            marker: PhantomData,
        }
    }
    /// Drop this owner without cloning a previously shared payload.
    pub fn clear(&mut self) {
        *self = Self::new();
    }

    /// Requested allocation layout, including the shared header and padding.
    pub fn requested_layout_bytes(capacity: usize) -> Option<usize> {
        if capacity == 0 {
            Some(0)
        } else {
            Some(checked_layout::<T>(capacity)?.0.size())
        }
    }
    pub fn observed_requested_layout1301(capacity: usize) -> Option<usize> {
        if capacity == 0 {
            Some(0)
        } else {
            Some(observed_layout1301::<T>(capacity)?.0.size())
        }
    }
    /// Exact-length immutable construction into the eventual shared block:
    /// header, elements, and a lifetime charge all have one allocation.
    /// The caller must admit the complete requested layout before entering.
    pub fn try_from_iter_observed1301<E>(
        cap: usize,
        observer: PayloadObserver1301,
        iter: impl IntoIterator<Item = Result<T, E>>,
    ) -> Result<Self, ObservedPayloadBuildError1301<E>> {
        let mut out = if cap == 0 {
            Self::default()
        } else {
            let (layout, offset) = observed_layout1301::<T>(cap)
                .ok_or(ObservedPayloadBuildError1301::LayoutOrAllocation)?;
            // Charge first. Obtain an allocation at most once in this method.
            observer.allocated_payload1301(layout.size());
            let p = match ValueAllocation.allocate(layout) {
                Ok(p) => p.cast::<Header>(),
                Err(_) => {
                    observer.released_payload1301(layout.size());
                    return Err(ObservedPayloadBuildError1301::LayoutOrAllocation);
                }
            };
            // Both the element and trailer offsets are computed from the same
            // validated layout. The trailer is immutable until the last drop.
            unsafe {
                p.as_ptr().write(Header {
                    strong: AtomicUsize::new(OBSERVED1301 | 1),
                    len: 0,
                    cap,
                });
                p.as_ptr()
                    .cast::<u8>()
                    .add(offset)
                    .cast::<PayloadObserver1301>()
                    .write(observer);
            }
            Self {
                ptr: Some(p),
                marker: PhantomData,
            }
        };
        for item in iter {
            if out.len() == cap {
                return Err(ObservedPayloadBuildError1301::InvalidLength);
            }
            out.push_unique(item.map_err(ObservedPayloadBuildError1301::Element)?);
        }
        if out.len() != cap {
            return Err(ObservedPayloadBuildError1301::InvalidLength);
        }
        Ok(out)
    }
    pub fn with_capacity(cap: usize) -> Self {
        Self::try_with_capacity(cap).unwrap_or_else(|_| handle_alloc_error(layout::<T>(cap).0))
    }
    fn try_with_capacity(cap: usize) -> Result<Self, std::alloc::AllocError> {
        if cap == 0 {
            return Ok(Self::default());
        }
        let (block_layout, _) = layout::<T>(cap);
        let p = ValueAllocation.allocate(block_layout)?.cast::<Header>();
        // SAFETY: layout reserves aligned storage for Header and cap elements.
        unsafe {
            p.as_ptr().write(Header {
                strong: AtomicUsize::new(1),
                len: 0,
                cap,
            });
        }
        Ok(Self {
            ptr: Some(p),
            marker: PhantomData,
        })
    }
    unsafe fn data(p: NonNull<Header>) -> *mut T {
        let (_, offset) = layout::<T>(0);
        // SAFETY: the offset is independent of capacity and is inside the block
        // (or one-past for ZST); the caller retains a live allocation.
        unsafe { p.as_ptr().cast::<u8>().add(offset).cast::<T>() }
    }
    pub fn capacity(&self) -> usize {
        self.ptr.map_or(0, |p| unsafe { p.as_ref().cap })
    }
    pub fn as_slice(&self) -> &[T] {
        match self.ptr {
            None => &[],
            Some(p) => unsafe { slice::from_raw_parts(Self::data(p), p.as_ref().len) },
        }
    }
    pub fn ptr_eq(&self, other: &Self) -> bool {
        self.ptr == other.ptr
    }
    fn unique(&self) -> bool {
        self.ptr
            .is_none_or(|p| unsafe { p.as_ref().strong.load(Acquire) & STRONG_MASK1301 == 1 })
    }
    fn observed1301(&self) -> bool {
        self.ptr
            .is_some_and(|p| unsafe { p.as_ref().strong.load(Relaxed) & OBSERVED1301 != 0 })
    }
    fn reserve_unique(&mut self, needed: usize) {
        debug_assert!(self.unique());
        if needed <= self.capacity() {
            return;
        }
        assert!(
            !self.observed1301(),
            "published fixed payload cannot grow in place"
        );
        let cap = needed.max(self.capacity().saturating_mul(2)).max(1);
        let Some(p) = self.ptr else {
            *self = Self::with_capacity(cap);
            return;
        };
        let (old_layout, _) = layout::<T>(self.capacity());
        let (new_layout, _) = layout::<T>(cap);
        // SAFETY: exclusive owner, same alignment and element offset; successful
        // grow preserves header and initialized prefix and invalidates only old pointer.
        let new = unsafe { ValueAllocation.grow(p.cast(), old_layout, new_layout) }
            .unwrap_or_else(|_| handle_alloc_error(new_layout))
            .cast::<Header>();
        unsafe {
            (*new.as_ptr()).cap = cap;
        }
        self.ptr = Some(new);
    }
    fn push_unique(&mut self, value: T) {
        debug_assert!(self.unique());
        let len = self.len();
        self.reserve_unique(len.checked_add(1).expect("payload length overflow"));
        let p = self.ptr.unwrap();
        // SAFETY: unique owner, len < cap; publish initialized element before length.
        unsafe {
            Self::data(p).add(len).write(value);
            (*p.as_ptr()).len = len + 1;
        }
    }
    /// Constructs directly into the final block, including on an early decoder error.
    pub fn try_from_iter<E>(iter: impl IntoIterator<Item = Result<T, E>>) -> Result<Self, E> {
        let iter = iter.into_iter();
        let mut out = Self::with_capacity(iter.size_hint().0);
        for item in iter {
            out.push_unique(item?);
        }
        Ok(out)
    }
}
impl<T: Copy> PayloadVec<T> {
    fn copy_from_slice(values: &[T]) -> Self {
        let out = Self::with_capacity(values.len());
        if let Some(p) = out.ptr {
            // SAFETY: new disjoint block, exact initialized length.
            unsafe {
                ptr::copy_nonoverlapping(values.as_ptr(), Self::data(p), values.len());
                (*p.as_ptr()).len = values.len();
            }
        }
        out
    }
}
impl<T: Clone> PayloadVec<T> {
    fn ensure_unique(&mut self) {
        if !self.unique() || self.observed1301() {
            // The generic mutation API has no proof for new allocations.
            // Never mutate or grow a fixed charge from a published fund.
            let next: Self = self.iter().cloned().collect();
            *self = next;
        }
    }
    pub fn make_mut(&mut self) -> &mut [T] {
        self.ensure_unique();
        match self.ptr {
            None => &mut [],
            Some(p) => unsafe { slice::from_raw_parts_mut(Self::data(p), p.as_ref().len) },
        }
    }
    pub fn push(&mut self, value: T) {
        self.ensure_unique();
        self.push_unique(value);
    }
    pub fn insert(&mut self, index: usize, value: T) {
        let len = self.len();
        assert!(index <= len);
        self.ensure_unique();
        self.reserve_unique(len.checked_add(1).expect("payload length overflow"));
        let p = self.ptr.unwrap();
        // SAFETY: initialized range fits capacity after grow; overlapping copy shifts
        // ownership to the right, and the vacated slot is overwritten without dropping.
        unsafe {
            let data = Self::data(p);
            ptr::copy(data.add(index), data.add(index + 1), len - index);
            data.add(index).write(value);
            (*p.as_ptr()).len = len + 1;
        }
    }
    pub fn truncate(&mut self, len: usize) {
        let old = self.len();
        if len >= old {
            return;
        }
        self.ensure_unique();
        let p = self.ptr.unwrap();
        // SAFETY: disjoint tail is removed from the initialized prefix before drop,
        // so unwinding cannot cause a second drop of its elements.
        unsafe {
            (*p.as_ptr()).len = len;
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                Self::data(p).add(len),
                old - len,
            ));
        }
    }
    pub fn remove(&mut self, index: usize) -> T {
        let len = self.len();
        assert!(index < len);
        self.ensure_unique();
        let p = self.ptr.unwrap();
        // SAFETY: take one initialized element, shift remaining owners left, shorten prefix.
        unsafe {
            let data = Self::data(p);
            let value = data.add(index).read();
            ptr::copy(data.add(index + 1), data.add(index), len - index - 1);
            (*p.as_ptr()).len = len - 1;
            value
        }
    }
}
impl<T> From<Vec<T>> for PayloadVec<T> {
    fn from(v: Vec<T>) -> Self {
        v.into_iter().collect()
    }
}
impl<T, const N: usize> From<[T; N]> for PayloadVec<T> {
    fn from(v: [T; N]) -> Self {
        v.into_iter().collect()
    }
}
impl<T> FromIterator<T> for PayloadVec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let iter = iter.into_iter();
        let mut out = Self::with_capacity(iter.size_hint().0);
        for value in iter {
            out.push_unique(value);
        }
        out
    }
}
/// Shared single-element owner using the same domain and allocation layout as
/// variable-length payloads. The inner payload is never exposed as a collection.
pub struct PayloadBox<T>(PayloadVec<T>);
impl<T> PayloadBox<T> {
    pub fn new(value: T) -> Self {
        Self([value].into())
    }
    pub fn try_new_observed1304(
        value: T,
        observer: PayloadObserver1301,
    ) -> Result<Self, ObservedPayloadBuildError1301<std::convert::Infallible>> {
        PayloadVec::try_from_iter_observed1301(1, observer, [Ok(value)]).map(Self)
    }
    pub fn ptr_eq(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }
}
impl<T: Clone> PayloadBox<T> {
    pub fn into_inner(self) -> T {
        self.0.into_iter().next().expect("one payload")
    }
    /// Copy-on-write access to the single domain-owned value.
    pub fn make_mut(&mut self) -> &mut T {
        &mut self.0.make_mut()[0]
    }
}
impl<T> Clone for PayloadBox<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<T> From<T> for PayloadBox<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}
impl<T> Deref for PayloadBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0[0]
    }
}
impl<T> AsRef<T> for PayloadBox<T> {
    fn as_ref(&self) -> &T {
        self
    }
}
impl<T: fmt::Debug> fmt::Debug for PayloadBox<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_ref().fmt(f)
    }
}
impl<T: PartialEq> PartialEq for PayloadBox<T> {
    fn eq(&self, other: &Self) -> bool {
        self.as_ref() == other.as_ref()
    }
}
impl<T: Eq> Eq for PayloadBox<T> {}
impl<T: PartialOrd> PartialOrd for PayloadBox<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.as_ref().partial_cmp(other.as_ref())
    }
}
impl<T: Ord> Ord for PayloadBox<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_ref().cmp(other.as_ref())
    }
}
impl<T: Hash> Hash for PayloadBox<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_ref().hash(state)
    }
}

impl<T> Deref for PayloadVec<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}
impl<T: Clone> DerefMut for PayloadVec<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        self.make_mut()
    }
}
impl<T> std::borrow::Borrow<[T]> for PayloadVec<T> {
    fn borrow(&self) -> &[T] {
        self.as_slice()
    }
}
impl<T> AsRef<[T]> for PayloadVec<T> {
    fn as_ref(&self) -> &[T] {
        self
    }
}
impl<T: fmt::Debug> fmt::Debug for PayloadVec<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_slice().fmt(f)
    }
}
impl<T: PartialEq> PartialEq for PayloadVec<T> {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}
impl<T: Eq> Eq for PayloadVec<T> {}
impl<T: PartialOrd> PartialOrd for PayloadVec<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.as_slice().partial_cmp(other.as_slice())
    }
}
impl<T: Ord> Ord for PayloadVec<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_slice().cmp(other.as_slice())
    }
}
impl<T: Hash> Hash for PayloadVec<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_slice().hash(state)
    }
}
impl<'a, T> IntoIterator for &'a PayloadVec<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl<'a, T: Clone> IntoIterator for &'a mut PayloadVec<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}
/// Unique iteration moves values in place. Shared iteration clones only consumed
/// values. The original owner remains alive until the iterator is dropped.
pub struct PayloadIntoIter<T> {
    owner: PayloadVec<T>,
    start: usize,
    end: usize,
    unique: bool,
}
impl<T: Clone> Iterator for PayloadIntoIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        if self.start == self.end {
            return None;
        }
        let i = self.start;
        if self.unique {
            self.start += 1;
            Some(unsafe { PayloadVec::<T>::data(self.owner.ptr.unwrap()).add(i).read() })
        } else {
            let item = self.owner[i].clone();
            self.start += 1;
            Some(item)
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.end - self.start;
        (n, Some(n))
    }
}
impl<T: Clone> DoubleEndedIterator for PayloadIntoIter<T> {
    fn next_back(&mut self) -> Option<T> {
        if self.start == self.end {
            return None;
        }
        let i = self.end - 1;
        if self.unique {
            self.end = i;
            Some(unsafe { PayloadVec::<T>::data(self.owner.ptr.unwrap()).add(i).read() })
        } else {
            let item = self.owner[i].clone();
            self.end = i;
            Some(item)
        }
    }
}
impl<T: Clone> ExactSizeIterator for PayloadIntoIter<T> {}
impl<T: Clone> std::iter::FusedIterator for PayloadIntoIter<T> {}
impl<T> Drop for PayloadIntoIter<T> {
    fn drop(&mut self) {
        if self.unique && self.start != self.end {
            // SAFETY: only the unconsumed range remains initialized; owner length is zero.
            unsafe {
                ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                    PayloadVec::<T>::data(self.owner.ptr.unwrap()).add(self.start),
                    self.end - self.start,
                ));
            }
        }
    }
}
impl<T: Clone> IntoIterator for PayloadVec<T> {
    type Item = T;
    type IntoIter = PayloadIntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        let end = self.len();
        let unique = self.unique();
        if unique {
            if let Some(p) = self.ptr {
                unsafe {
                    (*p.as_ptr()).len = 0;
                }
            }
        }
        PayloadIntoIter {
            owner: self,
            start: 0,
            end,
            unique,
        }
    }
}
const INLINE_TEXT: usize = 22;
#[derive(Clone)]
enum TextRepr {
    Inline { len: u8, bytes: [u8; INLINE_TEXT] },
    Shared(PayloadVec<u8>),
}
/// UTF-8 bytes are immutable after construction. Short strings do not allocate.
#[derive(Clone)]
pub struct PayloadText(TextRepr);
impl PayloadText {
    fn inline(s: &str) -> Self {
        let mut bytes = [0; INLINE_TEXT];
        bytes[..s.len()].copy_from_slice(s.as_bytes());
        Self(TextRepr::Inline {
            len: s.len() as u8,
            bytes,
        })
    }
    pub fn as_str(&self) -> &str {
        let bytes = match &self.0 {
            TextRepr::Inline { len, bytes } => &bytes[..*len as usize],
            TextRepr::Shared(v) => v.as_slice(),
        };
        // SAFETY: private representation is built exclusively from valid str/String;
        // the initialized byte range is preserved exactly and never mutated.
        unsafe { std::str::from_utf8_unchecked(bytes) }
    }
    /// Only a changed heap-backed string allocates a new payload when folded.
    pub fn ascii_lowercase_requested_bytes(&self) -> Option<usize> {
        match &self.0 {
            TextRepr::Shared(v) if v.iter().any(u8::is_ascii_uppercase) => {
                PayloadVec::<u8>::requested_layout_bytes(v.len())
            }
            _ => Some(0),
        }
    }
    pub fn ascii_lowercase(&self) -> Self {
        if !self.as_bytes().iter().any(u8::is_ascii_uppercase) {
            return self.clone();
        }
        match &self.0 {
            TextRepr::Inline { len, bytes } => {
                let mut bytes = *bytes;
                bytes[..*len as usize].make_ascii_lowercase();
                Self(TextRepr::Inline { len: *len, bytes })
            }
            TextRepr::Shared(v) => {
                let mut bytes = PayloadVec::copy_from_slice(v);
                bytes.make_mut().make_ascii_lowercase();
                Self(TextRepr::Shared(bytes))
            }
        }
    }
    /// Admit each requested source byte pass and the exact fresh backing before
    /// either the pass or allocation. Unchanged bytes keep the source owner.
    pub fn ascii_lowercase_admitted1302<E>(
        &self,
        observer: Option<PayloadObserver1301>,
        mut admit: impl FnMut(usize, usize) -> Result<(), E>,
    ) -> Result<Self, ObservedPayloadBuildError1301<E>> {
        let text = self.as_bytes();
        admit(text.len(), 0).map_err(ObservedPayloadBuildError1301::Element)?;
        if !text.iter().any(u8::is_ascii_uppercase) {
            return Ok(self.clone());
        }
        match &self.0 {
            TextRepr::Inline { len, bytes } => {
                admit(text.len(), 0).map_err(ObservedPayloadBuildError1301::Element)?;
                let mut bytes = *bytes;
                bytes[..*len as usize].make_ascii_lowercase();
                Ok(Self(TextRepr::Inline { len: *len, bytes }))
            }
            TextRepr::Shared(_) => {
                let layout = if observer.is_some() {
                    PayloadVec::<u8>::observed_requested_layout1301(text.len())
                } else {
                    PayloadVec::<u8>::requested_layout_bytes(text.len())
                }
                .ok_or(ObservedPayloadBuildError1301::LayoutOrAllocation)?;
                admit(text.len(), layout).map_err(ObservedPayloadBuildError1301::Element)?;
                let folded = text.iter().map(|b| b.to_ascii_lowercase());
                let bytes = if let Some(observer) = observer {
                    PayloadVec::try_from_iter_observed1301(text.len(), observer, folded.map(Ok))?
                } else {
                    folded.collect()
                };
                Ok(Self(TextRepr::Shared(bytes)))
            }
        }
    }
    pub fn utf8_requested_layout1385(len: usize) -> Option<usize> {
        if len <= INLINE_TEXT {
            Some(0)
        } else {
            PayloadVec::<u8>::requested_layout_bytes(len)
        }
    }
    pub fn try_read_utf8(
        len: usize,
        read: impl FnOnce(&mut [u8]) -> Result<(), &'static str>,
    ) -> Result<Self, &'static str> {
        if len <= INLINE_TEXT {
            let mut bytes = [0; INLINE_TEXT];
            read(&mut bytes[..len])?;
            return std::str::from_utf8(&bytes[..len])
                .map(Self::inline)
                .map_err(|_| "invalid utf-8 text");
        }
        let mut bytes =
            PayloadVec::<u8>::try_with_capacity(len).map_err(|_| "codec allocation failed")?;
        // SAFETY: the unique block holds len bytes; initialize before exposing slice.
        unsafe {
            let p = bytes.ptr.unwrap();
            ptr::write_bytes(PayloadVec::<u8>::data(p), 0, len);
            (*p.as_ptr()).len = len;
        }
        read(bytes.make_mut())?;
        std::str::from_utf8(&bytes).map_err(|_| "invalid utf-8 text")?;
        Ok(Self(TextRepr::Shared(bytes)))
    }
    pub fn heap_capacity(&self) -> usize {
        match &self.0 {
            TextRepr::Inline { .. } => 0,
            TextRepr::Shared(v) => v.capacity(),
        }
    }
    pub fn is_inline(&self) -> bool {
        matches!(self.0, TextRepr::Inline { .. })
    }
}
impl From<String> for PayloadText {
    fn from(s: String) -> Self {
        Self::from(s.as_str())
    }
}
impl From<&str> for PayloadText {
    fn from(s: &str) -> Self {
        if s.len() <= INLINE_TEXT {
            Self::inline(s)
        } else {
            Self(TextRepr::Shared(PayloadVec::copy_from_slice(s.as_bytes())))
        }
    }
}
impl From<PayloadText> for String {
    fn from(s: PayloadText) -> Self {
        s.as_str().to_owned()
    }
}
impl Deref for PayloadText {
    type Target = str;
    fn deref(&self) -> &str {
        self.as_str()
    }
}
impl AsRef<str> for PayloadText {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
impl std::borrow::Borrow<str> for PayloadText {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}
impl fmt::Debug for PayloadText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}
impl fmt::Display for PayloadText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), f)
    }
}
impl PartialEq for PayloadText {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}
impl Eq for PayloadText {}
impl PartialOrd for PayloadText {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for PayloadText {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_str().cmp(other.as_str())
    }
}
impl Hash for PayloadText {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state)
    }
}
impl PartialEq<str> for PayloadText {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}
impl PartialEq<&str> for PayloadText {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}
impl PartialEq<String> for PayloadText {
    fn eq(&self, other: &String) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<PayloadText> for str {
    fn eq(&self, other: &PayloadText) -> bool {
        self == other.as_str()
    }
}
impl PartialEq<PayloadText> for String {
    fn eq(&self, other: &PayloadText) -> bool {
        self.as_str() == other.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        collections::hash_map::DefaultHasher,
        hash::{Hash, Hasher},
    };
    pub(super) static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    #[test]
    fn immutable_payload_domain_and_partial_iterator_reclaim() {
        let _lock = TEST_LOCK.lock().unwrap();
        let before = ValueAllocation::snapshot();
        let mut v: PayloadVec<_> = (0u64..128).collect();
        let frozen = v.clone();
        assert!(v.ptr_eq(&frozen));
        let after_clone = ValueAllocation::snapshot();
        assert_eq!(after_clone.allocations - before.allocations, 1);
        assert_eq!(
            after_clone.live_bytes - before.live_bytes,
            layout::<u64>(128).0.size()
        );
        v[0] = 999;
        assert!(!v.ptr_eq(&frozen));
        assert_eq!(frozen[0], 0);
        assert_eq!(v[0], 999);
        let mut iter = v.into_iter();
        assert_eq!(iter.next(), Some(999));
        assert_eq!(iter.next_back(), Some(127));
        assert_eq!(iter.len(), 126);
        drop(iter);
        assert_eq!(
            ValueAllocation::snapshot().live_bytes - before.live_bytes,
            layout::<u64>(128).0.size()
        );
        drop(frozen);
        assert_eq!(ValueAllocation::snapshot().live_bytes, before.live_bytes);
        let short = PayloadText::from("кот🚀");
        assert!(short.is_inline());
        assert_eq!(short.as_str(), "кот🚀");
        let original = "Aкот🚀".repeat(16);
        let text = PayloadText::from(original.as_str());
        assert_eq!(text.as_str(), original);
        assert!(!text.is_inline());
        let copy = text.clone();
        assert_eq!(text.as_ptr(), copy.as_ptr());
        let lowered = text.ascii_lowercase();
        assert_eq!(lowered.as_str(), "aкот🚀".repeat(16));
        assert_eq!(lowered.as_ptr(), lowered.ascii_lowercase().as_ptr());
        let mut a = DefaultHasher::new();
        let mut b = DefaultHasher::new();
        lowered.hash(&mut a);
        lowered.as_str().hash(&mut b);
        assert_eq!(a.finish(), b.finish());
        drop((text, copy, lowered));
        assert_eq!(ValueAllocation::snapshot().live_bytes, before.live_bytes);
    }
    #[test]
    fn payload_alignment_resize_and_threaded_cow() {
        let _lock = TEST_LOCK.lock().unwrap();
        let before = ValueAllocation::snapshot();
        #[repr(align(128))]
        #[derive(Clone, Debug, PartialEq, Eq)]
        struct Aligned(u64);
        let mut v = PayloadVec::with_capacity(1);
        for i in 0..129 {
            v.push(Aligned(i));
            assert_eq!(v.as_ptr() as usize % 128, 0);
        }
        let old = v.clone();
        let copies: Vec<_> = (0..8)
            .map(|_| {
                let a = old.clone();
                std::thread::spawn(move || {
                    for i in 0..1000 {
                        let b = a.clone();
                        assert_eq!(b[i % 129].0, (i % 129) as u64);
                    }
                })
            })
            .collect();
        v.insert(3, Aligned(999));
        assert_eq!(v.remove(3), Aligned(999));
        v.truncate(12);
        for j in copies {
            j.join().unwrap();
        }
        assert_eq!(old.len(), 129);
        assert_eq!(old[12].0, 12);
        assert_eq!(v.len(), 12);
        drop((old, v));
        assert_eq!(ValueAllocation::snapshot().live_bytes, before.live_bytes);
    }
    #[test]
    fn payload_partial_initialization_clone_and_drop_unwind() {
        let _lock = TEST_LOCK.lock().unwrap();
        use std::{
            panic::{AssertUnwindSafe, catch_unwind},
            sync::{
                Arc,
                atomic::{AtomicUsize, Ordering::SeqCst},
            },
        };
        struct Tracked {
            drops: Arc<AtomicUsize>,
            clones: Arc<AtomicUsize>,
            panic_clone: bool,
            panic_drop: bool,
        }
        impl Clone for Tracked {
            fn clone(&self) -> Self {
                if self.panic_clone {
                    panic!("clone");
                }
                self.clones.fetch_add(1, SeqCst);
                Self {
                    drops: self.drops.clone(),
                    clones: self.clones.clone(),
                    panic_clone: false,
                    panic_drop: false,
                }
            }
        }
        impl Drop for Tracked {
            fn drop(&mut self) {
                self.drops.fetch_add(1, SeqCst);
                if self.panic_drop {
                    panic!("drop");
                }
            }
        }
        let drops = Arc::new(AtomicUsize::new(0));
        let clones = Arc::new(AtomicUsize::new(0));
        let item = |panic_clone, panic_drop| Tracked {
            drops: drops.clone(),
            clones: clones.clone(),
            panic_clone,
            panic_drop,
        };
        let before = ValueAllocation::snapshot();
        let r = PayloadVec::try_from_iter([
            Ok(item(false, false)),
            Ok(item(false, false)),
            Err("decode"),
        ]);
        assert!(r.is_err());
        assert_eq!(drops.load(SeqCst), 2);
        assert_eq!(ValueAllocation::snapshot().live_bytes, before.live_bytes);
        let mut v: PayloadVec<_> =
            [item(false, false), item(true, false), item(false, false)].into();
        let old = v.clone();
        assert!(
            catch_unwind(AssertUnwindSafe(|| {
                v.make_mut();
            }))
            .is_err()
        );
        assert!(v.ptr_eq(&old));
        assert_eq!(clones.load(SeqCst), 1);
        assert_eq!(drops.load(SeqCst), 3);
        let mut iter = v.into_iter();
        drop(iter.next().unwrap());
        assert_eq!(clones.load(SeqCst), 2);
        drop(iter);
        drop(old);
        assert_eq!(drops.load(SeqCst), 7);
        let mut iter =
            PayloadVec::from([item(false, false), item(false, true), item(false, false)])
                .into_iter();
        drop(iter.next().unwrap());
        assert!(catch_unwind(AssertUnwindSafe(|| drop(iter))).is_err());
        assert_eq!(drops.load(SeqCst), 10);
        assert_eq!(ValueAllocation::snapshot().live_bytes, before.live_bytes);
        assert!(
            catch_unwind(AssertUnwindSafe(|| drop(PayloadVec::from([
                item(false, true),
                item(false, false)
            ]))))
            .is_err()
        );
        assert_eq!(drops.load(SeqCst), 12);
        assert_eq!(ValueAllocation::snapshot().live_bytes, before.live_bytes);
    }
    #[test]
    fn zero_sized_elements_and_utf8_reader_errors() {
        let _lock = TEST_LOCK.lock().unwrap();
        static DROPS: AtomicUsize = AtomicUsize::new(0);
        #[derive(Clone)]
        struct Z;
        impl Drop for Z {
            fn drop(&mut self) {
                DROPS.fetch_add(1, Relaxed);
            }
        }
        let before = ValueAllocation::snapshot();
        let mut v: PayloadVec<Z> = (0..20).map(|_| Z).collect();
        v.push(Z);
        drop(v.remove(0));
        let mut iter = v.into_iter();
        drop(iter.next_back());
        drop(iter);
        assert_eq!(DROPS.load(Relaxed), 21);
        assert!(
            PayloadText::try_read_utf8(64, |b| {
                b.fill(0xff);
                Ok(())
            })
            .is_err()
        );
        assert!(PayloadText::try_read_utf8(64, |_| Err("short read")).is_err());
        let mut x = PayloadText::try_read_utf8(64, |b| {
            b.fill(b'A');
            Ok(())
        })
        .unwrap();
        assert_eq!(x.len(), 64);
        x = x.ascii_lowercase();
        assert_eq!(x.as_str(), "a".repeat(64));
        drop(x);
        assert_eq!(ValueAllocation::snapshot().live_bytes, before.live_bytes);
    }
}

#[test]
fn cont1301_observed_payload_last_owner_and_failed_iter() {
    let _census = tests::TEST_LOCK.lock().unwrap();
    #[derive(Default)]
    struct Observer(AtomicUsize);
    impl PayloadLifetimeObserver1301 for Observer {
        fn allocated_payload1301(&self, n: usize) {
            self.0.fetch_add(n, Relaxed);
        }
        fn released_payload1301(&self, n: usize) {
            self.0.fetch_sub(n, Relaxed);
        }
    }
    let observer = Arc::new(Observer::default());
    let value = PayloadVec::try_from_iter_observed1301(
        3,
        observer.clone(),
        [Ok::<_, ()>(7u64), Ok(8), Ok(9)],
    )
    .unwrap();
    let want = PayloadVec::<u64>::observed_requested_layout1301(3).unwrap();
    assert!(want > PayloadVec::<u64>::requested_layout_bytes(3).unwrap());
    assert_eq!(observer.0.load(Relaxed), want);
    let shared = value.clone();
    let mut edit = value;
    edit.push(10);
    assert_eq!(edit.as_slice(), &[7, 8, 9, 10]);
    assert_eq!(observer.0.load(Relaxed), want);
    std::thread::spawn(move || {
        let mut consume = shared.into_iter();
        assert_eq!(consume.next(), Some(7));
        drop(consume);
    })
    .join()
    .unwrap();
    assert_eq!(observer.0.load(Relaxed), 0);
    let fail =
        PayloadVec::try_from_iter_observed1301(2, observer.clone(), [Ok(7u64), Err("intentional")]);
    assert!(matches!(
        fail,
        Err(ObservedPayloadBuildError1301::Element("intentional"))
    ));
    assert_eq!(observer.0.load(Relaxed), 0);
    let excess =
        PayloadVec::try_from_iter_observed1301(1, observer.clone(), [Ok::<_, ()>(1u64), Ok(2)]);
    assert!(matches!(
        excess,
        Err(ObservedPayloadBuildError1301::InvalidLength)
    ));
    assert_eq!(observer.0.load(Relaxed), 0);
    println!(
        "CONT1301_PAYLOAD_BLOCK header_trailer_bytes={want} cross_thread_release=true error_release=true immutable_edit_detaches=true PASS"
    );
}
