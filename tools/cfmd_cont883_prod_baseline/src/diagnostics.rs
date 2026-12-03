use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PersistentDiagnostics {
    pub map_nodes_allocated: u64,
    pub map_insert_calls: u64,
    pub map_remove_calls: u64,
    pub map_retain_calls: u64,
    pub map_get_mut_node_cows: u64,
    pub map_value_cows: u64,
    pub vec_branch_nodes_allocated: u64,
    pub vec_leaf_nodes_allocated: u64,
    pub vec_root_cows: u64,
    pub vec_child_cows: u64,
    pub vec_contiguous_materializations: u64,
    pub vec_contiguous_elements: u64,
}

static DIAGNOSTICS_ENABLED: AtomicBool = AtomicBool::new(false);

static MAP_NODES_ALLOCATED: AtomicU64 = AtomicU64::new(0);
static MAP_INSERT_CALLS: AtomicU64 = AtomicU64::new(0);
static MAP_REMOVE_CALLS: AtomicU64 = AtomicU64::new(0);
static MAP_RETAIN_CALLS: AtomicU64 = AtomicU64::new(0);
static MAP_GET_MUT_NODE_COWS: AtomicU64 = AtomicU64::new(0);
static MAP_VALUE_COWS: AtomicU64 = AtomicU64::new(0);
static VEC_BRANCH_NODES_ALLOCATED: AtomicU64 = AtomicU64::new(0);
static VEC_LEAF_NODES_ALLOCATED: AtomicU64 = AtomicU64::new(0);
static VEC_ROOT_COWS: AtomicU64 = AtomicU64::new(0);
static VEC_CHILD_COWS: AtomicU64 = AtomicU64::new(0);
static VEC_CONTIGUOUS_MATERIALIZATIONS: AtomicU64 = AtomicU64::new(0);
static VEC_CONTIGUOUS_ELEMENTS: AtomicU64 = AtomicU64::new(0);

pub(crate) fn map_node_allocated() {
    if DIAGNOSTICS_ENABLED.load(Ordering::Relaxed) {
        MAP_NODES_ALLOCATED.fetch_add(1, Ordering::Relaxed);
    }
}
pub(crate) fn map_insert_call() {
    if DIAGNOSTICS_ENABLED.load(Ordering::Relaxed) {
        MAP_INSERT_CALLS.fetch_add(1, Ordering::Relaxed);
    }
}
pub(crate) fn map_remove_call() {
    if DIAGNOSTICS_ENABLED.load(Ordering::Relaxed) {
        MAP_REMOVE_CALLS.fetch_add(1, Ordering::Relaxed);
    }
}
pub(crate) fn map_retain_call() {
    if DIAGNOSTICS_ENABLED.load(Ordering::Relaxed) {
        MAP_RETAIN_CALLS.fetch_add(1, Ordering::Relaxed);
    }
}
pub(crate) fn map_get_mut_node_cow() {
    if DIAGNOSTICS_ENABLED.load(Ordering::Relaxed) {
        MAP_GET_MUT_NODE_COWS.fetch_add(1, Ordering::Relaxed);
    }
}
pub(crate) fn map_value_cow() {
    if DIAGNOSTICS_ENABLED.load(Ordering::Relaxed) {
        MAP_VALUE_COWS.fetch_add(1, Ordering::Relaxed);
    }
}
pub(crate) fn vec_branch_node_allocated() {
    if DIAGNOSTICS_ENABLED.load(Ordering::Relaxed) {
        VEC_BRANCH_NODES_ALLOCATED.fetch_add(1, Ordering::Relaxed);
    }
}
pub(crate) fn vec_leaf_node_allocated() {
    if DIAGNOSTICS_ENABLED.load(Ordering::Relaxed) {
        VEC_LEAF_NODES_ALLOCATED.fetch_add(1, Ordering::Relaxed);
    }
}
pub(crate) fn vec_root_cow() {
    if DIAGNOSTICS_ENABLED.load(Ordering::Relaxed) {
        VEC_ROOT_COWS.fetch_add(1, Ordering::Relaxed);
    }
}
pub(crate) fn vec_child_cow() {
    if DIAGNOSTICS_ENABLED.load(Ordering::Relaxed) {
        VEC_CHILD_COWS.fetch_add(1, Ordering::Relaxed);
    }
}
pub(crate) fn vec_contiguous_materialization(elements: usize) {
    if DIAGNOSTICS_ENABLED.load(Ordering::Relaxed) {
        VEC_CONTIGUOUS_MATERIALIZATIONS.fetch_add(1, Ordering::Relaxed);
        VEC_CONTIGUOUS_ELEMENTS.fetch_add(elements as u64, Ordering::Relaxed);
    }
}

#[must_use]
pub fn persistent_diagnostics_snapshot() -> PersistentDiagnostics {
    PersistentDiagnostics {
        map_nodes_allocated: MAP_NODES_ALLOCATED.load(Ordering::Relaxed),
        map_insert_calls: MAP_INSERT_CALLS.load(Ordering::Relaxed),
        map_remove_calls: MAP_REMOVE_CALLS.load(Ordering::Relaxed),
        map_retain_calls: MAP_RETAIN_CALLS.load(Ordering::Relaxed),
        map_get_mut_node_cows: MAP_GET_MUT_NODE_COWS.load(Ordering::Relaxed),
        map_value_cows: MAP_VALUE_COWS.load(Ordering::Relaxed),
        vec_branch_nodes_allocated: VEC_BRANCH_NODES_ALLOCATED.load(Ordering::Relaxed),
        vec_leaf_nodes_allocated: VEC_LEAF_NODES_ALLOCATED.load(Ordering::Relaxed),
        vec_root_cows: VEC_ROOT_COWS.load(Ordering::Relaxed),
        vec_child_cows: VEC_CHILD_COWS.load(Ordering::Relaxed),
        vec_contiguous_materializations: VEC_CONTIGUOUS_MATERIALIZATIONS.load(Ordering::Relaxed),
        vec_contiguous_elements: VEC_CONTIGUOUS_ELEMENTS.load(Ordering::Relaxed),
    }
}

pub fn reset_persistent_diagnostics() {
    DIAGNOSTICS_ENABLED.store(true, Ordering::Relaxed);
    MAP_NODES_ALLOCATED.store(0, Ordering::Relaxed);
    MAP_INSERT_CALLS.store(0, Ordering::Relaxed);
    MAP_REMOVE_CALLS.store(0, Ordering::Relaxed);
    MAP_RETAIN_CALLS.store(0, Ordering::Relaxed);
    MAP_GET_MUT_NODE_COWS.store(0, Ordering::Relaxed);
    MAP_VALUE_COWS.store(0, Ordering::Relaxed);
    VEC_BRANCH_NODES_ALLOCATED.store(0, Ordering::Relaxed);
    VEC_LEAF_NODES_ALLOCATED.store(0, Ordering::Relaxed);
    VEC_ROOT_COWS.store(0, Ordering::Relaxed);
    VEC_CHILD_COWS.store(0, Ordering::Relaxed);
    VEC_CONTIGUOUS_MATERIALIZATIONS.store(0, Ordering::Relaxed);
    VEC_CONTIGUOUS_ELEMENTS.store(0, Ordering::Relaxed);
}

#[must_use]
pub fn take_persistent_diagnostics() -> PersistentDiagnostics {
    let snapshot = persistent_diagnostics_snapshot();
    DIAGNOSTICS_ENABLED.store(false, Ordering::Relaxed);
    snapshot
}
