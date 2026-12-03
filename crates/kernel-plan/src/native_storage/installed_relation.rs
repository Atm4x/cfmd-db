fn pass652_diag_installed_relation_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("CFMD_PASS652_DIAG").is_some())
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PhysicalRowSlot {
    generation: u64,
    position: Option<usize>,
    previous: Option<PhysicalRowId>,
    next: Option<PhysicalRowId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct InstalledRelation {
    data: NativeRelation,
    row_ids: PersistentPhysicalVec<PhysicalRowId>,
    slots: PersistentPhysicalVec<PhysicalRowSlot>,
    free_slots: PersistentPhysicalVec<usize>,
    logical_head: Option<PhysicalRowId>,
    logical_tail: Option<PhysicalRowId>,
    scan_order_is_physical: bool,
}

fn installed_relation_estimated_retained_bytes(relation: &InstalledRelation) -> usize {
    std::mem::size_of::<InstalledRelation>()
        .saturating_add(native_relation_estimated_heap_bytes(&relation.data))
        .saturating_add(relation.row_ids.estimated_heap_bytes())
        .saturating_add(relation.slots.estimated_heap_bytes())
        .saturating_add(relation.free_slots.estimated_heap_bytes())
}

impl InstalledRelation {
    fn new(data: NativeRelation) -> Self {
        let row_count = native_relation::native_row_count(&data);
        let mut row_ids = Vec::with_capacity(row_count);
        let mut slots = Vec::with_capacity(row_count);
        for index in 0..row_count {
            let id = PhysicalRowId {
                slot: index,
                generation: 0,
            };
            row_ids.push(id);
            slots.push(PhysicalRowSlot {
                generation: 0,
                position: Some(index),
                previous: index.checked_sub(1).map(|slot| PhysicalRowId {
                    slot,
                    generation: 0,
                }),
                next: (index + 1 < row_count).then_some(PhysicalRowId {
                    slot: index + 1,
                    generation: 0,
                }),
            });
        }
        Self {
            data,
            row_ids: PersistentPhysicalVec::from_vec(row_ids),
            slots: PersistentPhysicalVec::from_vec(slots),
            free_slots: PersistentPhysicalVec::default(),
            logical_head: (row_count > 0).then_some(PhysicalRowId {
                slot: 0,
                generation: 0,
            }),
            logical_tail: row_count.checked_sub(1).map(|slot| PhysicalRowId {
                slot,
                generation: 0,
            }),
            scan_order_is_physical: true,
        }
    }

    fn row_id_at(&self, index: usize) -> Result<PhysicalRowId, PhysicalExecutionError> {
        self.row_ids
            .get(index)
            .copied()
            .ok_or(PhysicalExecutionError::ColumnShapeMismatch)
    }

    fn position(&self, id: PhysicalRowId) -> Option<usize> {
        let slot = self.slots.get(id.slot)?;
        (slot.generation == id.generation)
            .then_some(slot.position)
            .flatten()
    }

    // CONT25 BLOCK-B / isolated native baseline (no semantic compiler/WAL):
    // full Arc-COW InstalledRelation single delete+insert median at 20k
    // ~5.99 us (5 repeats, 2000 operations each). This method alone was not
    // timed separately; the benchmark also includes push_row + logical links.
    // Candidate Segmented byte-directory omits native columns and logical-order
    // projection, so the two timings are NOT an end-to-end equivalent A/B.
    fn remove_row(&mut self, index: usize) -> Result<PhysicalRowId, PhysicalExecutionError> {
        let diag = pass652_diag_installed_relation_enabled();
        let total_start = std::time::Instant::now();
        let id = self.row_id_at(index)?;
        let next_generation = self
            .slots
            .get(id.slot)
            .filter(|slot| slot.generation == id.generation && slot.position.is_some())
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?
            .generation
            .checked_add(1)
            .ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
        let stage = std::time::Instant::now();
        native_relation::remove_native_row(&mut self.data, index)?;
        if diag {
            eprintln!(
                "CFMD_DIAG_INNER|stage=installed.remove.native_relation|us={:.3}",
                stage.elapsed().as_secs_f64() * 1e6
            );
        }
        let stage = std::time::Instant::now();
        let preserves_order = index >= self.row_ids.len().saturating_sub(2);
        self.row_ids.swap_remove(index);
        if diag {
            eprintln!(
                "CFMD_DIAG_INNER|stage=installed.remove.row_ids_swap|us={:.3}",
                stage.elapsed().as_secs_f64() * 1e6
            );
        }
        self.scan_order_is_physical &= preserves_order;
        if let Some(moved_id) = self.row_ids.get(index).copied() {
            self.slots[moved_id.slot].position = Some(index);
        }

        let removed_slot = self
            .slots
            .get(id.slot)
            .cloned()
            .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
        if removed_slot.generation != id.generation || removed_slot.position.is_none() {
            return Err(RelQueryError::InconsistentIncrementalDelta.into());
        }
        if let Some(previous) = removed_slot.previous {
            self.slots[previous.slot].next = removed_slot.next;
        } else {
            self.logical_head = removed_slot.next;
        }
        if let Some(next) = removed_slot.next {
            self.slots[next.slot].previous = removed_slot.previous;
        } else {
            self.logical_tail = removed_slot.previous;
        }
        let slot = &mut self.slots[id.slot];
        slot.position = None;
        slot.previous = None;
        slot.next = None;
        slot.generation = next_generation;
        let stage = std::time::Instant::now();
        self.free_slots.push(id.slot);
        if diag {
            eprintln!(
                "CFMD_DIAG_INNER|stage=installed.remove.free_slot_push|us={:.3}",
                stage.elapsed().as_secs_f64() * 1e6
            );
            eprintln!(
                "CFMD_DIAG_INNER|stage=installed.remove.total|us={:.3}|rows_after={}|slots={}|free={}",
                total_start.elapsed().as_secs_f64() * 1e6,
                self.row_ids.len(),
                self.slots.len(),
                self.free_slots.len()
            );
        }
        Ok(id)
    }

    fn removal_rebuilds_data(&self) -> bool {
        let NativeRelation::TypedColumnar { columns, .. } = &self.data else {
            return false;
        };
        columns.iter().any(|column| {
            matches!(
                column,
                NativeColumn::Algebraic(column) if column.swap_remove_requires_rebuild()
            )
        })
    }

    fn remove_rows(&mut self, removed: &[PhysicalRowId]) -> Result<(), PhysicalExecutionError> {
        if removed.len() > 1 && self.removal_rebuilds_data() {
            return self.remove_rows_rebuild_once(removed);
        }
        if matches!(self.data, NativeRelation::TypedColumnar { .. })
            && self.row_ids.len() >= 8192
            && removed.len() >= 1024
            && removed.len().saturating_mul(8) >= self.row_ids.len()
            && self.row_ids.has_shared_root()
        {
            return self.remove_rows_rebuild_once(removed);
        }
        for &row_id in removed {
            let position = self
                .position(row_id)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if self.remove_row(position)? != row_id {
                return Err(RelQueryError::InconsistentIncrementalDelta.into());
            }
        }
        Ok(())
    }

    fn select_survivors(
        &self,
        positions: &[usize],
    ) -> Result<NativeRelation, PhysicalExecutionError> {
        match &self.data {
            NativeRelation::RowStore { rows, column_count } => Ok(NativeRelation::RowStore {
                rows: select_persistent_positions(rows, positions)?,
                column_count: *column_count,
            }),
            NativeRelation::Columnar { columns, .. } => Ok(NativeRelation::Columnar {
                columns: columns
                    .iter()
                    .map(|column| select_persistent_positions(column, positions))
                    .collect::<Result<Vec<_>, _>>()?,
                row_count: positions.len(),
            }),
            NativeRelation::I64Columnar { columns, .. } => Ok(NativeRelation::I64Columnar {
                columns: columns
                    .iter()
                    .map(|column| select_persistent_positions(column, positions))
                    .collect::<Result<Vec<_>, _>>()?,
                row_count: positions.len(),
            }),
            NativeRelation::TypedColumnar { columns, .. } => Ok(NativeRelation::TypedColumnar {
                columns: columns
                    .iter()
                    .map(|column| column.select_positions(positions))
                    .collect::<Result<Vec<_>, _>>()?,
                row_count: positions.len(),
            }),
        }
    }

    // HOSTILE[P193][ACTIVE][CLEAN]: rebuild-based algebraic carriers batch physical removals
    // into one survivor projection instead of replaying a full column rebuild per removed row.
    fn remove_rows_rebuild_once(
        &mut self,
        removed: &[PhysicalRowId],
    ) -> Result<(), PhysicalExecutionError> {
        if removed.is_empty() {
            return Ok(());
        }

        let mut physical_ids = (0..self.row_ids.len())
            .map(|position| self.row_id_at(position))
            .collect::<Result<Vec<_>, _>>()?;
        let mut source_positions = (0..physical_ids.len()).collect::<Vec<_>>();
        let mut positions_by_slot = vec![usize::MAX; self.slots.len()];
        for (position, id) in physical_ids.iter().copied().enumerate() {
            positions_by_slot[id.slot] = position;
        }

        for &id in removed {
            let Some(slot) = self.slots.get(id.slot) else {
                return Err(RelQueryError::InconsistentIncrementalDelta.into());
            };
            let current_position = positions_by_slot[id.slot];
            if slot.generation != id.generation
                || slot.position.is_none()
                || physical_ids.get(current_position).copied() != Some(id)
            {
                return Err(RelQueryError::InconsistentIncrementalDelta.into());
            }
            if slot.generation == u64::MAX {
                return Err(PhysicalExecutionError::HandleGenerationExhausted);
            }
            physical_ids.swap_remove(current_position);
            source_positions.swap_remove(current_position);
            positions_by_slot[id.slot] = usize::MAX;
            if let Some(&moved) = physical_ids.get(current_position) {
                positions_by_slot[moved.slot] = current_position;
            }
        }
        drop(positions_by_slot);

        let selected_data = self.select_survivors(&source_positions)?;
        let mut slots = self.slots.clone();
        let mut free_slots = self.free_slots.clone();
        let mut logical_head = self.logical_head;
        let mut logical_tail = self.logical_tail;

        for &id in removed {
            let removed_slot = slots
                .get(id.slot)
                .cloned()
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
            if removed_slot.generation != id.generation || removed_slot.position.is_none() {
                return Err(RelQueryError::InconsistentIncrementalDelta.into());
            }
            if let Some(previous) = removed_slot.previous {
                slots[previous.slot].next = removed_slot.next;
            } else {
                logical_head = removed_slot.next;
            }
            if let Some(next) = removed_slot.next {
                slots[next.slot].previous = removed_slot.previous;
            } else {
                logical_tail = removed_slot.previous;
            }
            let slot = &mut slots[id.slot];
            slot.position = None;
            slot.previous = None;
            slot.next = None;
            slot.generation = slot
                .generation
                .checked_add(1)
                .ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
            free_slots.push(id.slot);
        }

        for (position, id) in physical_ids.iter().copied().enumerate() {
            slots[id.slot].position = Some(position);
        }

        let prepared = Self {
            data: selected_data,
            row_ids: PersistentPhysicalVec::from_vec(physical_ids),
            slots,
            free_slots,
            logical_head,
            logical_tail,
            scan_order_is_physical: false,
        };
        let previous = std::mem::replace(self, prepared);
        drop(previous);
        Ok(())
    }

    fn next_logical_id(&self, id: PhysicalRowId) -> Option<PhysicalRowId> {
        let slot = self.slots.get(id.slot)?;
        (slot.generation == id.generation)
            .then_some(slot.next)
            .flatten()
    }

    // CONT28 block contract: ordered physical identity is the consumer's actual
    // input, not a mandatory dense physical ordinal. The dense-backed layout
    // remains authoritative here; a direct-ID layout implements the SAME
    // cursor without a second dense-position index.
    fn ordered_physical_ids(
        &self,
    ) -> Box<dyn Iterator<Item = Result<PhysicalRowId, PhysicalExecutionError>> + '_> {
        // CONT28 block redesign: the required result is ID order, not a dense
        // ordinal. On a physically ordered snapshot the ID vector IS that
        // answer. On a reordered snapshot the intrusive physical-ID chain IS
        // that answer. Do not calculate id -> position -> id per occurrence.
        if self.scan_order_is_physical {
            Box::new(self.row_ids.iter().copied().map(Ok))
        } else {
            Box::new(
                std::iter::successors(self.logical_head, |id| self.next_logical_id(*id)).map(
                    |id| {
                        // Broken live/generation evidence fails closed rather
                        // than being silently filtered out of durable ordinals.
                        self.position(id)
                            .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                        Ok(id)
                    },
                ),
            )
        }
    }

    fn ordered_rows_with_positions(
        &self,
    ) -> Box<dyn Iterator<Item = Result<(PhysicalRowId, usize), PhysicalExecutionError>> + '_> {
        if self.scan_order_is_physical {
            Box::new(
                self.row_ids
                    .iter()
                    .copied()
                    .enumerate()
                    .map(|(position, id)| Ok((id, position))),
            )
        } else {
            let mut next = self.logical_head;
            let mut emitted = 0;
            let count = self.row_ids.len();
            let mut failed = false;
            Box::new(std::iter::from_fn(move || {
                if failed {
                    return None;
                }
                if emitted == count {
                    return if next.is_none() {
                        None
                    } else {
                        failed = true;
                        Some(Err(PhysicalExecutionError::ColumnShapeMismatch))
                    };
                }
                let Some(id) = next else {
                    failed = true;
                    return Some(Err(PhysicalExecutionError::ColumnShapeMismatch));
                };
                emitted += 1;
                let Some(position) = self.position(id) else {
                    failed = true;
                    return Some(Err(PhysicalExecutionError::ColumnShapeMismatch));
                };
                if self.row_ids.get(position).copied() != Some(id) {
                    failed = true;
                    return Some(Err(PhysicalExecutionError::ColumnShapeMismatch));
                }
                next = self.next_logical_id(id);
                Some(Ok((id, position)))
            }))
        }
    }

    fn scan_positions(&self) -> Box<dyn Iterator<Item = usize> + '_> {
        if self.scan_order_is_physical {
            Box::new(0..self.row_ids.len())
        } else {
            Box::new(
                std::iter::successors(self.logical_head, |id| self.next_logical_id(*id))
                    .filter_map(|id| self.position(id)),
            )
        }
    }

    fn planned_insert_ids(
        &self,
        removed: &[PhysicalRowId],
        count: usize,
    ) -> Result<Vec<PhysicalRowId>, PhysicalExecutionError> {
        let mut fresh_slot = self.slots.len();
        (0..count)
            .map(|offset| {
                if offset < removed.len() {
                    let removed_id = removed[removed.len() - 1 - offset];
                    let generation = self.slots[removed_id.slot]
                        .generation
                        .checked_add(1)
                        .ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
                    Ok(PhysicalRowId {
                        slot: removed_id.slot,
                        generation,
                    })
                } else {
                    let free_offset = offset - removed.len();
                    if free_offset < self.free_slots.len() {
                        let slot = self.free_slots[self.free_slots.len() - 1 - free_offset];
                        Ok(PhysicalRowId {
                            slot,
                            generation: self.slots[slot].generation,
                        })
                    } else {
                        let id = PhysicalRowId {
                            slot: fresh_slot,
                            generation: 0,
                        };
                        fresh_slot += 1;
                        Ok(id)
                    }
                }
            })
            .collect()
    }

    fn push_row(
        &mut self,
        row: &kernel_query::Row,
    ) -> Result<PhysicalRowId, PhysicalExecutionError> {
        native_relation::push_native_row(&mut self.data, row)?;
        let position = self.row_ids.len();
        let id = if let Some(slot_index) = self.free_slots.pop() {
            let slot = &mut self.slots[slot_index];
            let id = PhysicalRowId {
                slot: slot_index,
                generation: slot.generation,
            };
            slot.position = Some(position);
            slot.previous = self.logical_tail;
            slot.next = None;
            id
        } else {
            let id = PhysicalRowId {
                slot: self.slots.len(),
                generation: 0,
            };
            self.slots.push(PhysicalRowSlot {
                generation: 0,
                position: Some(position),
                previous: self.logical_tail,
                next: None,
            });
            id
        };
        if let Some(previous) = self.logical_tail {
            self.slots[previous.slot].next = Some(id);
        } else {
            self.logical_head = Some(id);
        }
        self.logical_tail = Some(id);
        self.row_ids.push(id);
        Ok(id)
    }
}

#[cfg(test)]
mod cont37_ordered_native_rows_tests {
    use super::*;
    use crate::native_relation::materialize_native_row;

    #[test]
    fn ordered_cursor_preserves_ids_rows_and_snapshot_generations() {
        let data = NativeRelation::typed_columnar(vec![
            NativeColumn::I64(vec![10, 20, 30, 40].into()),
            NativeColumn::Bool(vec![true, false, true, false].into()),
            NativeColumn::Text(vec!["a".into(), "b".into(), "c".into(), "d".into()].into()),
        ])
        .unwrap();
        let mut current = InstalledRelation::new(data);
        let snapshot = current.clone();
        let removed = current.row_id_at(1).unwrap();
        assert_eq!(current.remove_row(1).unwrap(), removed);
        assert!(current.position(removed).is_none());
        let replacement = current
            .push_row(&vec![
                Value::I64(50),
                Value::Bool(true),
                Value::Text("e".into()),
            ])
            .unwrap();
        assert_eq!(replacement.slot, removed.slot);
        assert_eq!(replacement.generation, removed.generation + 1);
        let rows = current
            .ordered_rows_with_positions()
            .map(|item| {
                let (id, position) = item.unwrap();
                (id, materialize_native_row(&current.data, position).unwrap())
            })
            .collect::<Vec<_>>();
        assert_eq!(
            rows.iter()
                .map(|(_, row)| row[0].clone())
                .collect::<Vec<_>>(),
            vec![
                Value::I64(10),
                Value::I64(30),
                Value::I64(40),
                Value::I64(50)
            ]
        );
        assert_eq!(
            rows.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![
                PhysicalRowId {
                    slot: 0,
                    generation: 0
                },
                PhysicalRowId {
                    slot: 2,
                    generation: 0
                },
                PhysicalRowId {
                    slot: 3,
                    generation: 0
                },
                replacement
            ]
        );
        assert_eq!(
            snapshot
                .ordered_rows_with_positions()
                .map(|row| row.unwrap().0)
                .collect::<Vec<_>>(),
            (0..4)
                .map(|slot| PhysicalRowId {
                    slot,
                    generation: 0
                })
                .collect::<Vec<_>>()
        );
        let mut corrupt = current.clone();
        corrupt.slots[0].generation += 1;
        assert!(matches!(
            corrupt.ordered_rows_with_positions().next(),
            Some(Err(PhysicalExecutionError::ColumnShapeMismatch))
        ));
        let mut truncated = current.clone();
        truncated.slots[0].next = None;
        assert_eq!(
            truncated
                .ordered_rows_with_positions()
                .filter(Result::is_err)
                .count(),
            1
        );
        let mut cyclic = current.clone();
        cyclic.slots[0].next = cyclic.logical_head;
        assert_eq!(
            cyclic
                .ordered_rows_with_positions()
                .filter(Result::is_err)
                .count(),
            1
        );
    }
}

// CONT25 physical-block audit: deliberately ignored release benchmark for the
// EXISTING implementation, not part of the new standalone algorithm.
// Measures slot/position update + native typed column mutation + logical order
// maintenance + Arc-COW, without semantic compiler, materializations or WAL.
// Do not compare as end-to-end production or as equal to the standalone byte
// directory, which does NOT maintain native columns or linked logical order.
#[cfg(test)]
mod rnd_cont25_installed_relation_benchmark {
    use super::*;

    #[test]
    #[ignore = "release-only physical block benchmark"]
    fn rnd_cont25_native_installed_relation_one_delete_insert() {
        for n in [1_000_usize, 10_000, 20_000, 100_000] {
            let mut observations = Vec::new();
            for repeat in 0..5 {
                let native = NativeRelation::typed_columnar(vec![NativeColumn::I64(
                    (0..i64::try_from(n).unwrap()).collect::<Vec<_>>().into(),
                )])
                .unwrap();
                let mut current = std::sync::Arc::new(InstalledRelation::new(native));
                let mut nanos = 0_u128;
                for step in 0..2_000_usize {
                    let i = step.wrapping_mul(7919).wrapping_add(11 + repeat) % n;
                    let old = current.row_id_at(i).unwrap();
                    let mut successor = current.clone();
                    let start = std::time::Instant::now();
                    let writable = std::sync::Arc::make_mut(&mut successor);
                    let old_position = writable.position(old).unwrap();
                    assert_eq!(writable.remove_row(old_position).unwrap(), old);
                    let replacement = writable
                        .push_row(&vec![Value::I64(i64::try_from(step).unwrap())])
                        .unwrap();
                    nanos += start.elapsed().as_nanos();
                    assert!(writable.position(old).is_none());
                    assert!(writable.position(replacement).is_some());
                    current = successor;
                }
                assert_eq!(current.row_ids.len(), n);
                observations.push(nanos as f64 / 2_000.0 / 1_000.0);
            }
            observations.sort_by(f64::total_cmp);
            eprintln!(
                "CONT25_NATIVE_PHYSICAL|n={n}|median_us={:.6}|rounds=5|operations_per_round=2000",
                observations[2]
            );
        }
    }
}


