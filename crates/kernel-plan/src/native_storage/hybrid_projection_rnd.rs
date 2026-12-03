// CONT32: strictly derived algebraic analytical projection. No persistent second owner.
// Mathematical contract: PackedView(P,c) = Select_c(ScanOrdered(P)), bound to ONE
// immutable physical root P. Any successor P' must construct its own view.
// Its O(N) construction is a read-side cost, NEVER a hidden update cost.
// RND-PROFILE release 11 rounds: build medians N=1k/5k/10k are
// 163.75/1072.99/2517.75 us. Not an invariant of the function.
#[derive(Clone)]
struct PackedView32 {
    source: Arc<ScalarRoot30>,
    column: algebraic_native::AlgebraicNativeColumn,
}
impl PackedView32 {
    fn build(
        source: Arc<ScalarRoot30>,
        column_index: usize,
    ) -> Result<Self, PhysicalExecutionError> {
        let Some(NativeTag30::Algebraic(ty)) = source.tags.get(column_index) else {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        };
        let mut values = Vec::with_capacity(source.live);
        let mut problem = false;
        source.visit(|_, row| match row.get(column_index) {
            Some(NativeAtom30::Algebraic(value)) => values.push(value.as_ref().clone()),
            _ => problem = true,
        });
        if problem {
            return Err(PhysicalExecutionError::ColumnShapeMismatch);
        }
        let column = algebraic_native::AlgebraicNativeColumn::from_values(&values, ty.as_ref())?;
        Ok(Self { source, column })
    }
    fn belongs_to(&self, source: &Arc<ScalarRoot30>) -> bool {
        Arc::ptr_eq(&self.source, source)
    }
    fn first_i64_fold(&self) -> Result<i64, PhysicalExecutionError> {
        self.column.rnd_seq_i64_first_fold32()
    }
}
// RND-PROFILE linked logical scan medians: 11.32/80.55/214.21 us at
// N=1k/5k/10k. This is for ordering-required clients, not commutative fold.
fn row_first_i64_fold32(root: &ScalarRoot30) -> i64 {
    let mut total = 0i64;
    root.visit(|_, row| {
        let NativeAtom30::Algebraic(value) = &row[1] else {
            panic!("invalid typed row");
        };
        let Value::Seq(items) = value.as_ref() else {
            panic!("not Seq");
        };
        if let Some(Value::I64(v)) = items.first() {
            total = total.wrapping_add(*v);
        }
    });
    total
}
// CONT32: associative + commutative analytical fold can traverse physical slot
// order: + over i64 is a monoid, so permutation from logical scan is irrelevant.
// This is a zero-projection read from the *same authoritative physical pages*.
// Ordered row materializations MUST NOT use this primitive.
// RND-PROFILE release slot fold N=1k/5k/10k: 3.26/25.00/151.76 us.
// Compare packed fold 1.88/11.49/19.77 us, excluding packed build.
fn slot_page_first_i64_fold32(root: &ScalarRoot30) -> i64 {
    let mut total = 0i64;
    let mut seen = 0usize;
    for group in root.slots.groups.iter() {
        for page in group.pages.iter().flatten() {
            for slot in page.iter() {
                if let Some(row) = &slot.payload {
                    let NativeAtom30::Algebraic(value) = &row[1] else {
                        panic!("typed")
                    };
                    let Value::Seq(items) = value.as_ref() else {
                        panic!("not Seq")
                    };
                    if let Some(Value::I64(v)) = items.first() {
                        total = total.wrapping_add(*v);
                    }
                    seen += 1;
                }
            }
        }
    }
    assert_eq!(seen, root.live);
    total
}
#[test]
fn rnd_cont32_derived_projection_snapshot_schema_and_differential() {
    for n in [0, 1, 31, 32, 33, 127, 1000] {
        let base = Arc::new(ScalarRoot30::from_native(&native31(n)).unwrap());
        let original = PackedView32::build(base.clone(), 1).unwrap();
        assert!(original.belongs_to(&base));
        assert_eq!(
            original.first_i64_fold().unwrap(),
            row_first_i64_fold32(&base)
        );
        assert_eq!(
            slot_page_first_i64_fold32(&base),
            row_first_i64_fold32(&base)
        );
        assert!(PackedView32::build(base.clone(), 0).is_err());
        let mut root = base.clone();
        let mut dense = InstalledRelation::new(native31(n));
        for step in 0..1024 {
            let pos = if root.live == 0 {
                0
            } else {
                (step * 211 + 7) % root.live
            };
            if root.live > 0 && step % 7 != 0 {
                let id = dense.row_id_at(pos).unwrap();
                dense.remove_row(pos).unwrap();
                Arc::make_mut(&mut root).remove(id).unwrap();
            }
            let row = owned31((10000 + n + step) as i64);
            assert_eq!(
                dense.push_row(&row).unwrap(),
                Arc::make_mut(&mut root).insert(&row).unwrap()
            );
            if step % 127 == 0 {
                let current = PackedView32::build(root.clone(), 1).unwrap();
                assert!(!current.belongs_to(&base));
                assert_eq!(
                    current.first_i64_fold().unwrap(),
                    row_first_i64_fold32(&root)
                );
                assert_eq!(
                    slot_page_first_i64_fold32(&root),
                    row_first_i64_fold32(&root)
                );
                assert_eq!(current.column.len(), root.live);
                let NativeRelation::TypedColumnar { columns, .. } = &dense.data else {
                    panic!("native")
                };
                let NativeColumn::Algebraic(col) = &columns[1] else {
                    panic!("algebraic")
                };
                for (i, physical_position) in dense.scan_positions().enumerate() {
                    assert_eq!(
                        current.column.value_at(i).unwrap(),
                        col.value_at(physical_position).unwrap()
                    );
                }
            }
        }
        assert_eq!(
            original.first_i64_fold().unwrap(),
            row_first_i64_fold32(&base)
        );
        assert!(!original.belongs_to(&root));
    }
}
#[test]
#[ignore = "CONT32 hybrid projection build, row/packed scan, and write isolated workload; no WAL/runtime"]
fn rnd_cont32_hybrid_projection_cost_ab() {
    let rounds = std::env::var("CONT32_ROUNDS")
        .ok()
        .and_then(|x| x.parse::<usize>().ok())
        .unwrap_or(11);
    let writes = std::env::var("CONT32_WRITES")
        .ok()
        .and_then(|x| x.parse::<usize>().ok())
        .unwrap_or(32);
    for n in [1000usize, 5000, 10000] {
        let source = native31(n);
        let mut dense = Arc::new(InstalledRelation::new(source.clone()));
        let mut page = Arc::new(ScalarRoot30::from_native(&source).unwrap());
        for round in 0..rounds {
            let mut ns = [0u128; 6];
            for step in 0..writes {
                let pos = (round * 431 + step * 97 + 31) % dense.row_ids.len();
                let id = dense.row_id_at(pos).unwrap();
                let row = owned31((n + 80000 + round * writes + step) as i64);
                for branch in if (round + step) % 2 == 0 {
                    [0, 1]
                } else {
                    [1, 0]
                } {
                    let t = Instant::now();
                    if branch == 0 {
                        let mut next = dense.clone();
                        Arc::make_mut(&mut next).remove_row(pos).unwrap();
                        Arc::make_mut(&mut next).push_row(&row).unwrap();
                        dense = next;
                    } else {
                        let mut next = page.clone();
                        Arc::make_mut(&mut next).remove(id).unwrap();
                        Arc::make_mut(&mut next).insert(&row).unwrap();
                        page = next;
                    }
                    ns[branch] += t.elapsed().as_nanos();
                }
            }
            let t = Instant::now();
            let view = PackedView32::build(page.clone(), 1).unwrap();
            ns[2] = t.elapsed().as_nanos();
            let NativeRelation::TypedColumnar { columns, .. } = &dense.data else {
                panic!("native")
            };
            let NativeColumn::Algebraic(original) = &columns[1] else {
                panic!("native col")
            };
            let expect = original.rnd_seq_i64_first_fold32().unwrap();
            let actual = view.first_i64_fold().unwrap();
            assert_eq!(expect, actual);
            assert_eq!(actual, row_first_i64_fold32(&page));
            for branch in if round % 2 == 0 { [0, 1] } else { [1, 0] } {
                let t = Instant::now();
                let mut checksum = 0i64;
                for _ in 0..16 {
                    checksum = checksum.wrapping_add(if branch == 0 {
                        black_box(original.rnd_seq_i64_first_fold32().unwrap())
                    } else {
                        black_box(row_first_i64_fold32(&page))
                    });
                }
                black_box(checksum);
                ns[3 + branch] = t.elapsed().as_nanos() / 16;
            }
            let t = Instant::now();
            let mut checksum = 0i64;
            for _ in 0..16 {
                checksum = checksum.wrapping_add(black_box(slot_page_first_i64_fold32(&page)));
            }
            black_box(checksum);
            ns[5] = t.elapsed().as_nanos() / 16;
            eprintln!(
                "CONT32_HYBRID|n={n}|round={round}|writes={writes}|old_write_us={:.3}|page_write_us={:.3}|projection_build_us={:.3}|packed_scan_us={:.3}|row_scan_us={:.3}|slot_scan_us={:.3}",
                ns[0] as f64 / writes as f64 / 1000.0,
                ns[1] as f64 / writes as f64 / 1000.0,
                ns[2] as f64 / 1000.0,
                ns[3] as f64 / 1000.0,
                ns[4] as f64 / 1000.0,
                ns[5] as f64 / 1000.0
            );
        }
    }
}
