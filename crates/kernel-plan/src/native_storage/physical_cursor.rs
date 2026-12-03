// CONT28: a physical observation consumes an ordered ID stream, *not* a
// persistent dense-position authority. The iterator is tied to its immutable
// source snapshot. Err values prevent silently truncating damaged layouts.
// Physical IDs, native type tags and row order are independent of encoding A.
trait OrderedPhysicalIdSource {
    fn ordered_physical_ids(
        &self,
    ) -> Box<dyn Iterator<Item = Result<PhysicalRowId, PhysicalExecutionError>> + '_>;
}

impl OrderedPhysicalIdSource for InstalledRelation {
    fn ordered_physical_ids(
        &self,
    ) -> Box<dyn Iterator<Item = Result<PhysicalRowId, PhysicalExecutionError>> + '_> {
        InstalledRelation::ordered_physical_ids(self)
    }
}

/// Borrowed, immutable physical read capability. The cursor does not own or
/// reconstruct native payload, slot generations or encoding state; its lifetime
/// is bound to precisely one installed physical snapshot.
struct PhysicalNativeRead<'source> {
    source: &'source InstalledRelation,
}

impl<'source> PhysicalNativeRead<'source> {
    fn from_installed(source: &'source InstalledRelation) -> Self {
        Self { source }
    }

    fn ordered_rows_with_positions(
        &self,
    ) -> Box<dyn Iterator<Item = Result<(PhysicalRowId, usize), PhysicalExecutionError>> + '_> {
        self.source.ordered_rows_with_positions()
    }

    fn value_at(&self, column: usize, position: usize) -> Result<Value, PhysicalExecutionError> {
        crate::native_relation::native_value_at(&self.source.data, column, position)
    }

    /// Production dense, typed-I64 span over the existing physical root.
    /// None means a sparse or incompatible layout; its original ordered read
    /// is still required to preserve FIFO and physical generation semantics.
    fn visit_i64_dense_spans(
        &self,
        column: usize,
        mut consume: impl FnMut(&[PhysicalRowId], &[i64]) -> Result<(), PhysicalExecutionError>,
    ) -> Result<bool, PhysicalExecutionError> {
        if !self.source.scan_order_is_physical {
            return Ok(false);
        }
        let values = match &self.source.data {
            NativeRelation::I64Columnar { columns, .. } => columns.get(column),
            NativeRelation::TypedColumnar { columns, .. } => match columns.get(column) {
                Some(NativeColumn::I64(values)) => Some(values),
                _ => None,
            },
            _ => None,
        };
        let Some(values) = values else {
            return Ok(false);
        };
        if values.len() != self.source.row_ids.len() {
            return Err(PhysicalExecutionError::ColumnShapeMismatch);
        }
        let mut visited = 0;
        for (ids, values) in self.source.row_ids.chunks().zip(values.chunks()) {
            if ids.len() != values.len() {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            consume(ids, values)?;
            visited += values.len();
        }
        if visited != self.source.row_ids.len() {
            return Err(PhysicalExecutionError::ColumnShapeMismatch);
        }
        Ok(true)
    }

    #[allow(dead_code)]
    fn native_payload(&self) -> &'source NativeRelation {
        &self.source.data
    }

    #[allow(dead_code)]
    fn position(&self, id: PhysicalRowId) -> Option<usize> {
        self.source.position(id)
    }
}

#[cfg(test)]
mod cont61_native_read_capability_tests {
    use super::*;

    #[test]
    fn borrowed_physical_read_survives_snapshot_and_generational_reuse() {
        for data in [
            NativeRelation::typed_columnar(vec![
                NativeColumn::I64(vec![11_i64, 22, 33].into()),
                NativeColumn::Text(vec!["a".to_string(), "b".to_string(), "c".to_string()].into_iter().map(kernel_model::PayloadText::from).collect::<Vec<_>>().into()),
            ])
            .unwrap(),
            NativeRelation::row_store(vec![
                vec![Value::I64(11), Value::Text("a".into())],
                vec![Value::I64(22), Value::Text("b".into())],
                vec![Value::I64(33), Value::Text("c".into())],
            ]),
        ] {
            let mut current = InstalledRelation::new(data);
            let snapshot = current.clone();
            let old_id = current.row_id_at(1).unwrap();
            assert_eq!(current.remove_row(1).unwrap(), old_id);
            let replacement = current
                .push_row(&vec![Value::I64(44), Value::Text("d".into())])
                .unwrap();
            assert_eq!(replacement.slot, old_id.slot);
            assert_eq!(replacement.generation, old_id.generation + 1);
            let old_read = PhysicalNativeRead::from_installed(&snapshot);
            let new_read = PhysicalNativeRead::from_installed(&current);
            assert!(std::ptr::eq(old_read.native_payload(), &snapshot.data));
            assert!(old_read.position(old_id).is_some());
            assert_eq!(new_read.position(old_id), None);
            assert!(new_read.position(replacement).is_some());
            let prior = old_read
                .ordered_rows_with_positions()
                .map(|x| x.unwrap().0)
                .collect::<Vec<_>>();
            let successor = new_read
                .ordered_rows_with_positions()
                .map(|x| x.unwrap().0)
                .collect::<Vec<_>>();
            assert_eq!(prior.len(), 3);
            assert_eq!(successor.len(), 3);
            assert_eq!(successor.last().copied(), Some(replacement));
            let before_position = old_read.position(old_id).unwrap();
            assert_eq!(
                old_read.value_at(1, before_position).unwrap(),
                Value::Text("b".into())
            );
            let after_position = new_read.position(replacement).unwrap();
            assert_eq!(
                new_read.value_at(0, after_position).unwrap(),
                Value::I64(44)
            );
            assert_eq!(
                new_read.value_at(1, after_position).unwrap(),
                Value::Text("d".into())
            );
        }
    }
}

#[cfg(test)]
mod cont80_production_typed_span_tests {
    use super::*;

    #[test]
    fn dense_i64_borrowed_span_matches_ordered_physical_cursor_at_page_boundaries() {
        for count in [
            0, 1, 31, 32, 33, 63, 64, 65, 255, 256, 257, 511, 512, 513, 1_025,
        ] {
            let input = (0..count)
                .map(|index| (index as i64).wrapping_mul(-17))
                .collect::<Vec<_>>();
            for data in [
                NativeRelation::I64Columnar {
                    columns: vec![input.clone().into()],
                    row_count: count,
                },
                NativeRelation::typed_columnar(vec![NativeColumn::I64(input.clone().into())])
                    .unwrap(),
            ] {
                let installed = InstalledRelation::new(data);
                let read = PhysicalNativeRead::from_installed(&installed);
                let mut borrowed = Vec::new();
                let used = read
                    .visit_i64_dense_spans(0, |ids, values| {
                        borrowed.extend(ids.iter().copied().zip(values.iter().copied()));
                        Ok(())
                    })
                    .unwrap();
                assert!(used);
                let ordered = read
                    .ordered_rows_with_positions()
                    .map(|row| {
                        let (id, pos) = row.unwrap();
                        let Value::I64(value) = read.value_at(0, pos).unwrap() else {
                            panic!("expected I64");
                        };
                        (id, value)
                    })
                    .collect::<Vec<_>>();
                assert_eq!(borrowed, ordered, "count={count}");
                assert_eq!(borrowed.len(), count);
            }
        }
    }

    #[test]
    fn mutation_falls_back_to_fifo_cursor_and_preserves_prior_snapshot() {
        let input = (0..65).map(|v| v as i64).collect::<Vec<_>>();
        let mut installed = InstalledRelation::new(
            NativeRelation::typed_columnar(vec![NativeColumn::I64(input.into())]).unwrap(),
        );
        let snapshot = installed.clone();
        let removed = installed.remove_row(17).unwrap();
        let inserted = installed.push_row(&vec![Value::I64(1_234)]).unwrap();
        assert_eq!(inserted.slot, removed.slot);
        assert_eq!(inserted.generation, removed.generation + 1);
        let mut reached_fast = false;
        assert!(
            !PhysicalNativeRead::from_installed(&installed)
                .visit_i64_dense_spans(0, |_, _| {
                    reached_fast = true;
                    Ok(())
                })
                .unwrap()
        );
        assert!(!reached_fast);
        let old_read = PhysicalNativeRead::from_installed(&snapshot);
        let mut before = Vec::new();
        assert!(
            old_read
                .visit_i64_dense_spans(0, |ids, values| {
                    before.extend(ids.iter().copied().zip(values.iter().copied()));
                    Ok(())
                })
                .unwrap()
        );
        assert_eq!(before.len(), 65);
        assert_eq!(before[17].0, removed);
        let new_read = PhysicalNativeRead::from_installed(&installed);
        let restored = new_read
            .ordered_rows_with_positions()
            .map(|pair| {
                let (id, position) = pair.unwrap();
                (id, new_read.value_at(0, position).unwrap())
            })
            .collect::<Vec<_>>();
        assert_eq!(restored.len(), 65);
        assert_eq!(restored.last(), Some(&(inserted, Value::I64(1_234))));
        assert!(!restored.iter().any(|(id, _)| *id == removed));
        assert_eq!(restored[17].1, Value::I64(18));
    }

    #[test]
    fn tail_and_penultimate_removals_retain_exact_fast_order_and_generations() {
        for count in [3, 32, 33, 65, 257] {
            let mut installed = InstalledRelation::new(
                NativeRelation::typed_columnar(vec![NativeColumn::I64(
                    (0..count as i64).collect::<Vec<_>>().into(),
                )])
                .unwrap(),
            );
            let snapshot = installed.clone();
            for from_tail in [1, 2] {
                let removed = installed
                    .remove_row(installed.row_ids.len() - from_tail)
                    .unwrap();
                assert!(installed.position(removed).is_none());
                let physical = PhysicalNativeRead::from_installed(&installed);
                let mut spans = Vec::new();
                assert!(
                    physical
                        .visit_i64_dense_spans(0, |ids, values| {
                            spans.extend(ids.iter().copied().zip(values.iter().copied()));
                            Ok(())
                        })
                        .unwrap()
                );
                let ordered = physical
                    .ordered_rows_with_positions()
                    .map(|binding| {
                        let (id, position) = binding.unwrap();
                        (
                            id,
                            match physical.value_at(0, position).unwrap() {
                                Value::I64(value) => value,
                                _ => panic!("expected I64"),
                            },
                        )
                    })
                    .collect::<Vec<_>>();
                assert_eq!(spans, ordered);
            }
            let inserted = installed.push_row(&vec![Value::I64(123_456)]).unwrap();
            let physical = PhysicalNativeRead::from_installed(&installed);
            let mut seen = Vec::new();
            assert!(
                physical
                    .visit_i64_dense_spans(0, |ids, values| {
                        seen.extend(ids.iter().copied().zip(values.iter().copied()));
                        Ok(())
                    })
                    .unwrap()
            );
            assert_eq!(seen.last(), Some(&(inserted, 123_456)));
            assert!(seen.iter().all(|(id, _)| installed.position(*id).is_some()));
            let old_read = PhysicalNativeRead::from_installed(&snapshot);
            assert_eq!(old_read.ordered_rows_with_positions().count(), count);
        }
    }

    #[test]
    fn incompatible_column_and_out_of_bounds_never_activate_typed_span() {
        let installed = InstalledRelation::new(
            NativeRelation::typed_columnar(vec![NativeColumn::Text(
                vec!["left".to_owned(), "right".to_owned()].into_iter().map(kernel_model::PayloadText::from).collect::<Vec<_>>().into(),
            )])
            .unwrap(),
        );
        let read = PhysicalNativeRead::from_installed(&installed);
        assert!(!read.visit_i64_dense_spans(0, |_, _| Ok(())).unwrap());
        assert!(!read.visit_i64_dense_spans(1, |_, _| Ok(())).unwrap());
    }
}
