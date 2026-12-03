// CONT30 BLOCK R&D: typed scalar page authority with runtime column shape.
// A physical payload describes native storage tags, never canonical Eq(A).
// CONT31 adds typed algebraic and dense-entity capability, with explicit borrowed-cursor limitations.
#[derive(Clone, Debug)]
enum NativeTag30 {
    Unit,
    Bool,
    I64,
    F64Bits,
    Text,
    Live(SemanticId),
    Historical(SemanticId),
    Dense(SemanticId, Arc<DenseEntityIds>),
    Algebraic(Arc<kernel_schema::TypeExpr>),
}
#[derive(Clone, Debug, Eq, PartialEq)]
enum NativeAtom30 {
    Unit,
    Bool(bool),
    I64(i64),
    F64Bits(u64),
    Text(Arc<str>),
    Live(SemanticId, kernel_types::EntityId),
    Historical(SemanticId, kernel_types::EntityId),
    Algebraic(Arc<Value>),
}
impl NativeAtom30 {
    fn from_value(tag: &NativeTag30, v: &Value) -> Result<Self, PhysicalExecutionError> {
        match (tag, v) {
            (NativeTag30::Unit, Value::Unit) => Ok(Self::Unit),
            (NativeTag30::Bool, Value::Bool(x)) => Ok(Self::Bool(*x)),
            (NativeTag30::I64, Value::I64(x)) => Ok(Self::I64(*x)),
            (NativeTag30::F64Bits, Value::F64Bits(x)) => Ok(Self::F64Bits(*x)),
            (NativeTag30::Text, Value::Text(x)) => Ok(Self::Text(Arc::from(x.as_str()))),
            (NativeTag30::Live(tag), Value::LiveEntityRef { entity_type, id })
                if *tag == *entity_type =>
            {
                Ok(Self::Live(*tag, *id))
            }
            (NativeTag30::Historical(tag), Value::HistoricalEntityId { entity_type, id })
                if *tag == *entity_type =>
            {
                Ok(Self::Historical(*tag, *id))
            }
            (NativeTag30::Dense(tag, ids), Value::LiveEntityRef { entity_type, id })
                if *tag == *entity_type && ids.local(*id).is_some() =>
            {
                // Physical Dense mapping is validated, but the experimental row layout
                // stores external ID. Compression parity remains a separate capability.
                Ok(Self::Live(*tag, *id))
            }
            (NativeTag30::Algebraic(ty), value) => {
                algebraic_native::AlgebraicNativeColumn::from_values(
                    std::slice::from_ref(value),
                    ty.as_ref(),
                )?;
                Ok(Self::Algebraic(Arc::new(value.clone())))
            }
            _ => Err(PhysicalExecutionError::PhysicalTypeMismatch),
        }
    }
    fn owned(&self) -> Value {
        match self {
            Self::Unit => Value::Unit,
            Self::Bool(x) => Value::Bool(*x),
            Self::I64(x) => Value::I64(*x),
            Self::F64Bits(x) => Value::F64Bits(*x),
            Self::Text(x) => Value::Text(x.to_string().into()),
            Self::Live(entity_type, id) => Value::LiveEntityRef {
                entity_type: *entity_type,
                id: *id,
            },
            Self::Historical(entity_type, id) => Value::HistoricalEntityId {
                entity_type: *entity_type,
                id: *id,
            },
            Self::Algebraic(value) => value.as_ref().clone(),
        }
    }
}
fn tag30(c: &NativeColumn) -> Result<NativeTag30, PhysicalExecutionError> {
    match c {
        NativeColumn::Unit(_) => Ok(NativeTag30::Unit),
        NativeColumn::Bool(_) => Ok(NativeTag30::Bool),
        NativeColumn::I64(_) => Ok(NativeTag30::I64),
        NativeColumn::F64Bits(_) => Ok(NativeTag30::F64Bits),
        NativeColumn::Text(_) => Ok(NativeTag30::Text),
        NativeColumn::LiveEntityIds { entity_type, .. } => Ok(NativeTag30::Live(*entity_type)),
        NativeColumn::HistoricalEntityIds { entity_type, .. } => {
            Ok(NativeTag30::Historical(*entity_type))
        }
        NativeColumn::DenseLiveEntityIds {
            entity_type, ids, ..
        } => Ok(NativeTag30::Dense(*entity_type, Arc::clone(ids))),
        NativeColumn::Algebraic(column) => {
            Ok(NativeTag30::Algebraic(Arc::new(column.ty().clone())))
        }
    }
}
fn atom30(c: &NativeColumn, i: usize) -> Result<NativeAtom30, PhysicalExecutionError> {
    Ok(match c {
        NativeColumn::Unit(n) if i < *n => NativeAtom30::Unit,
        NativeColumn::Bool(v) => NativeAtom30::Bool(
            *v.get(i)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
        ),
        NativeColumn::I64(v) => NativeAtom30::I64(
            *v.get(i)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
        ),
        NativeColumn::F64Bits(v) => NativeAtom30::F64Bits(
            *v.get(i)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
        ),
        NativeColumn::Text(v) => NativeAtom30::Text(Arc::from(
            v.get(i)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?
                .as_str(),
        )),
        NativeColumn::LiveEntityIds {
            entity_type,
            values,
        } => NativeAtom30::Live(
            *entity_type,
            *values
                .get(i)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
        ),
        NativeColumn::HistoricalEntityIds {
            entity_type,
            values,
        } => NativeAtom30::Historical(
            *entity_type,
            *values
                .get(i)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
        ),
        NativeColumn::DenseLiveEntityIds {
            entity_type,
            ids,
            values,
        } => NativeAtom30::Live(
            *entity_type,
            ids.external(
                *values
                    .get(i)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
            )
            .ok_or(PhysicalExecutionError::PhysicalTypeMismatch)?,
        ),
        NativeColumn::Algebraic(column) => NativeAtom30::Algebraic(Arc::new(column.value_at(i)?)),
        _ => return Err(PhysicalExecutionError::UnsupportedPhysicalPlan),
    })
}
#[derive(Clone, Debug)]
struct ScalarSlot30 {
    generation: u64,
    payload: Option<Arc<[NativeAtom30]>>,
    prev: Option<PhysicalRowId>,
    next: Option<PhysicalRowId>,
}
#[derive(Clone, Debug)]
struct ScalarRoot30 {
    slots: Pages29<ScalarSlot30>,
    free: Pages29<usize>,
    tags: Arc<[NativeTag30]>,
    head: Option<PhysicalRowId>,
    tail: Option<PhysicalRowId>,
    live: usize,
}
impl ScalarRoot30 {
    fn from_native(relation: &NativeRelation) -> Result<Self, PhysicalExecutionError> {
        let NativeRelation::TypedColumnar { columns, row_count } = relation else {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        };
        let tags: Arc<[NativeTag30]> = columns
            .iter()
            .map(tag30)
            .collect::<Result<Vec<_>, _>>()?
            .into();
        if columns.iter().any(|c| c.len() != *row_count) {
            return Err(PhysicalExecutionError::ColumnShapeMismatch);
        }
        let mut slots = Vec::with_capacity(*row_count);
        for i in 0..*row_count {
            let payload: Arc<[NativeAtom30]> = columns
                .iter()
                .map(|c| atom30(c, i))
                .collect::<Result<Vec<_>, _>>()?
                .into();
            slots.push(ScalarSlot30 {
                generation: 0,
                payload: Some(payload),
                prev: i.checked_sub(1).map(|slot| PhysicalRowId {
                    slot,
                    generation: 0,
                }),
                next: (i + 1 < *row_count).then_some(PhysicalRowId {
                    slot: i + 1,
                    generation: 0,
                }),
            });
        }
        Ok(Self {
            slots: Pages29::from_vec(slots),
            free: Pages29::from_vec(Vec::new()),
            tags,
            head: (*row_count > 0).then_some(PhysicalRowId {
                slot: 0,
                generation: 0,
            }),
            tail: row_count.checked_sub(1).map(|slot| PhysicalRowId {
                slot,
                generation: 0,
            }),
            live: *row_count,
        })
    }
    fn row(&self, id: PhysicalRowId) -> Option<&[NativeAtom30]> {
        let s = self.slots.get(id.slot)?;
        (s.generation == id.generation)
            .then(|| s.payload.as_deref())
            .flatten()
    }
    fn remove(&mut self, id: PhysicalRowId) -> Result<(), PhysicalExecutionError> {
        let s = self
            .slots
            .get(id.slot)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?
            .clone();
        if s.generation != id.generation || s.payload.is_none() {
            return Err(RelQueryError::InconsistentIncrementalDelta.into());
        }
        let next_generation = s
            .generation
            .checked_add(1)
            .ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
        if let Some(p) = s.prev {
            let mut v = self.slots.get(p.slot).unwrap().clone();
            v.next = s.next;
            self.slots.set(p.slot, v)
        } else {
            self.head = s.next
        }
        if let Some(n) = s.next {
            let mut v = self.slots.get(n.slot).unwrap().clone();
            v.prev = s.prev;
            self.slots.set(n.slot, v)
        } else {
            self.tail = s.prev
        }
        self.slots.set(
            id.slot,
            ScalarSlot30 {
                generation: next_generation,
                payload: None,
                prev: None,
                next: None,
            },
        );
        self.free.push(id.slot);
        self.live -= 1;
        Ok(())
    }
    fn insert(&mut self, row: &[Value]) -> Result<PhysicalRowId, PhysicalExecutionError> {
        if row.len() != self.tags.len() {
            return Err(PhysicalExecutionError::ColumnShapeMismatch);
        }
        // Validate the complete row before any structural mutation.
        let payload: Arc<[NativeAtom30]> = row
            .iter()
            .zip(self.tags.iter())
            .map(|(v, t)| NativeAtom30::from_value(t, v))
            .collect::<Result<Vec<_>, _>>()?
            .into();
        let free = self.free.pop();
        let id = if let Some(slot) = free {
            PhysicalRowId {
                slot,
                generation: self.slots.get(slot).unwrap().generation,
            }
        } else {
            PhysicalRowId {
                slot: self.slots.len,
                generation: 0,
            }
        };
        let state = ScalarSlot30 {
            generation: id.generation,
            payload: Some(payload),
            prev: self.tail,
            next: None,
        };
        if id.slot == self.slots.len {
            self.slots.push(state)
        } else {
            self.slots.set(id.slot, state)
        }
        if let Some(p) = self.tail {
            let mut s = self.slots.get(p.slot).unwrap().clone();
            s.next = Some(id);
            self.slots.set(p.slot, s)
        } else {
            self.head = Some(id)
        }
        self.tail = Some(id);
        self.live += 1;
        Ok(id)
    }
    fn visit(&self, mut f: impl FnMut(PhysicalRowId, &[NativeAtom30])) {
        let mut id = self.head;
        let mut visited = 0;
        while let Some(cur) = id {
            let s = self.slots.get(cur.slot).unwrap();
            assert_eq!(s.generation, cur.generation);
            f(cur, s.payload.as_deref().unwrap());
            id = s.next;
            visited += 1;
            assert!(visited <= self.live);
        }
        assert_eq!(visited, self.live)
    }
}
fn native30(n: usize) -> NativeRelation {
    NativeRelation::typed_columnar(vec![
        NativeColumn::Unit(n),
        NativeColumn::Bool((0..n).map(|i| i % 2 == 0).collect::<Vec<_>>().into()),
        NativeColumn::I64((0..n).map(|i| i as i64).collect::<Vec<_>>().into()),
        NativeColumn::F64Bits(
            (0..n)
                .map(|i| (i as f64 * 0.125).to_bits())
                .collect::<Vec<_>>()
                .into(),
        ),
        NativeColumn::Text((0..n).map(|i| format!("v{i}")).collect::<Vec<_>>().into_iter().map(kernel_model::PayloadText::from).collect::<Vec<_>>().into()),
    ])
    .unwrap()
}
fn owned30(n: i64) -> Vec<Value> {
    vec![
        Value::Unit,
        Value::Bool(n % 2 == 0),
        Value::I64(n),
        Value::F64Bits((n as f64 * 0.125).to_bits()),
        Value::Text(format!("v{n}").into()),
    ]
}
fn match30(dense: &InstalledRelation, root: &ScalarRoot30) {
    let expected = dense
        .scan_positions()
        .map(|p| {
            (
                dense.row_id_at(p).unwrap(),
                native_relation::materialize_native_row(&dense.data, p).unwrap(),
            )
        })
        .collect::<Vec<_>>();
    let mut actual = Vec::new();
    root.visit(|id, row| {
        actual.push((id, row.iter().map(NativeAtom30::owned).collect::<Vec<_>>()))
    });
    assert_eq!(expected, actual);
}
#[test]
fn rnd_cont30_all_scalar_native_types_differential() {
    for n in [0usize, 1, 31, 32, 33, 1000, 20_000] {
        let data = native30(n);
        let mut dense = Arc::new(InstalledRelation::new(data.clone()));
        let mut root = Arc::new(ScalarRoot30::from_native(&data).unwrap());
        let old = root.clone();
        for step in 0..4096usize {
            let mut d = dense.clone();
            let mut u = root.clone();
            if !d.row_ids.is_empty() && step % 5 != 0 {
                let p = (step * 7919 + 13) % d.row_ids.len();
                let id = d.row_id_at(p).unwrap();
                Arc::make_mut(&mut d).remove_row(p).unwrap();
                Arc::make_mut(&mut u).remove(id).unwrap();
                assert!(u.row(id).is_none());
                assert!(Arc::make_mut(&mut u).remove(id).is_err());
            }
            let v = (n + 90_000 + step) as i64;
            let row = owned30(v);
            assert_eq!(
                Arc::make_mut(&mut d).push_row(&row).unwrap(),
                Arc::make_mut(&mut u).insert(&row).unwrap()
            );
            if step % 127 == 0 {
                match30(&d, &u)
            }
            dense = d;
            root = u;
        }
        match30(&dense, &root);
        assert_eq!(old.live, n);
    }
    // Hostile negative: no admission of unimplemented native families.
    assert!(
        ScalarRoot30::from_native(&NativeRelation::row_store(vec![vec![Value::I64(1)]])).is_err()
    );
}
#[test]
fn rnd_cont30_scalar_admission_and_stale_snapshot() {
    let data = native30(32);
    let mut root = ScalarRoot30::from_native(&data).unwrap();
    let id = PhysicalRowId {
        slot: 7,
        generation: 0,
    };
    let old = root.clone();
    let wrong = vec![
        Value::Unit,
        Value::I64(4),
        Value::I64(4),
        Value::F64Bits(4),
        Value::Text("x".into()),
    ];
    assert!(root.insert(&wrong).is_err());
    assert_eq!(root.live, 32);
    root.remove(id).unwrap();
    assert!(root.row(id).is_none());
    let fresh = root.insert(&owned30(777)).unwrap();
    assert_eq!(fresh.slot, id.slot);
    assert_ne!(fresh.generation, id.generation);
    assert!(old.row(id).is_some());
    assert!(root.remove(id).is_err());
}
#[test]
#[ignore = "CONT30 scalar native sub-contract physical mutation; no WAL/recovery/columnar SIMD"]
fn rnd_cont30_scalar_physical_ab() {
    let rounds = std::env::var("CONT30_ROUNDS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(9);
    for n in [1000usize, 10_000, 20_000] {
        let data = native30(n);
        let mut dense = Arc::new(InstalledRelation::new(data.clone()));
        let mut page = Arc::new(ScalarRoot30::from_native(&data).unwrap());
        for round in 0..rounds {
            let mut nanos = [0u128; 2];
            for step in 0..200usize {
                let p = (round * 7919 + step * 311 + 17) % dense.row_ids.len();
                let id = dense.row_id_at(p).unwrap();
                let row = owned30((n + 100_000 + round * 200 + step) as i64);
                for branch in if (round + step) % 2 == 0 {
                    [0, 1]
                } else {
                    [1, 0]
                } {
                    if branch == 0 {
                        let mut next = dense.clone();
                        let t = Instant::now();
                        let d = Arc::make_mut(&mut next);
                        d.remove_row(p).unwrap();
                        d.push_row(&row).unwrap();
                        nanos[0] += t.elapsed().as_nanos();
                        dense = next;
                    } else {
                        let mut next = page.clone();
                        let t = Instant::now();
                        let u = Arc::make_mut(&mut next);
                        u.remove(id).unwrap();
                        u.insert(&row).unwrap();
                        nanos[1] += t.elapsed().as_nanos();
                        page = next;
                    }
                }
            }
            match30(&dense, &page);
            eprintln!(
                "CONT30_SCALAR_AB|n={n}|round={round}|installed_us={:.3}|scalar_page_us={:.3}",
                nanos[0] as f64 / 200_000.0,
                nanos[1] as f64 / 200_000.0
            );
        }
    }
}

// Borrowed native cursor: a physical consumer receives true typed cells, not
// allocations of Value, Vec<Value>, canonical Eq(A), or dense persistent ordinals.
// The same callback boundary is supplied by original InstalledRelation and by
// new Unified Scalar Page, so recovery/observable consumers can switch owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NativeCell30<'a> {
    Unit,
    Bool(bool),
    I64(i64),
    F64Bits(u64),
    Text(&'a str),
    Live(SemanticId, kernel_types::EntityId),
    Historical(SemanticId, kernel_types::EntityId),
}
impl<'a> NativeCell30<'a> {
    fn checksum(self) -> u64 {
        match self {
            Self::Unit => 19,
            Self::Bool(x) => x as u64,
            Self::I64(x) => x as u64,
            Self::F64Bits(x) => x,
            Self::Text(x) => x
                .as_bytes()
                .iter()
                .fold(0u64, |s, c| s.wrapping_mul(33).wrapping_add(*c as u64)),
            Self::Live(t, id) | Self::Historical(t, id) => {
                (t.raw() as u64).wrapping_mul(17) ^ (id.raw() as u64)
            }
        }
    }
}
fn borrow_atom30(atom: &NativeAtom30) -> NativeCell30<'_> {
    match atom {
        NativeAtom30::Unit => NativeCell30::Unit,
        NativeAtom30::Bool(x) => NativeCell30::Bool(*x),
        NativeAtom30::I64(x) => NativeCell30::I64(*x),
        NativeAtom30::F64Bits(x) => NativeCell30::F64Bits(*x),
        NativeAtom30::Text(x) => NativeCell30::Text(x),
        NativeAtom30::Live(t, id) => NativeCell30::Live(*t, *id),
        NativeAtom30::Historical(t, id) => NativeCell30::Historical(*t, *id),
        NativeAtom30::Algebraic(_) => unreachable!("algebraic is not a scalar borrowed cell"),
    }
}
fn borrow_column30(c: &NativeColumn, p: usize) -> Result<NativeCell30<'_>, PhysicalExecutionError> {
    Ok(match c {
        NativeColumn::Unit(n) if p < *n => NativeCell30::Unit,
        NativeColumn::Bool(v) => NativeCell30::Bool(
            *v.get(p)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
        ),
        NativeColumn::I64(v) => NativeCell30::I64(
            *v.get(p)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
        ),
        NativeColumn::F64Bits(v) => NativeCell30::F64Bits(
            *v.get(p)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
        ),
        NativeColumn::Text(v) => NativeCell30::Text(
            v.get(p)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?
                .as_str(),
        ),
        NativeColumn::LiveEntityIds {
            entity_type,
            values,
        } => NativeCell30::Live(
            *entity_type,
            *values
                .get(p)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
        ),
        NativeColumn::HistoricalEntityIds {
            entity_type,
            values,
        } => NativeCell30::Historical(
            *entity_type,
            *values
                .get(p)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
        ),
        NativeColumn::DenseLiveEntityIds {
            entity_type,
            ids,
            values,
        } => NativeCell30::Live(
            *entity_type,
            ids.external(
                *values
                    .get(p)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
            )
            .ok_or(PhysicalExecutionError::PhysicalTypeMismatch)?,
        ),
        _ => return Err(PhysicalExecutionError::UnsupportedPhysicalPlan),
    })
}
trait NativePhysicalScalarCursor30 {
    fn visit_native_cells30(
        &self,
        emit: &mut dyn for<'a> FnMut(PhysicalRowId, usize, NativeCell30<'a>),
    ) -> Result<(), PhysicalExecutionError>;
}
impl NativePhysicalScalarCursor30 for InstalledRelation {
    fn visit_native_cells30(
        &self,
        emit: &mut dyn for<'a> FnMut(PhysicalRowId, usize, NativeCell30<'a>),
    ) -> Result<(), PhysicalExecutionError> {
        let NativeRelation::TypedColumnar { columns, row_count } = &self.data else {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        };
        // Fail before consumer effects if a family is unsupported.
        for c in columns {
            if matches!(c, NativeColumn::Algebraic(_)) {
                return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
            }
            tag30(c)?;
            if c.len() != *row_count {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
        }
        for p in self.scan_positions() {
            let id = self.row_id_at(p)?;
            for (j, c) in columns.iter().enumerate() {
                emit(id, j, borrow_column30(c, p)?)
            }
        }
        Ok(())
    }
}
impl NativePhysicalScalarCursor30 for ScalarRoot30 {
    fn visit_native_cells30(
        &self,
        emit: &mut dyn for<'a> FnMut(PhysicalRowId, usize, NativeCell30<'a>),
    ) -> Result<(), PhysicalExecutionError> {
        if self
            .tags
            .iter()
            .any(|tag| matches!(tag, NativeTag30::Algebraic(_)))
        {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        self.visit(|id, row| {
            for (j, a) in row.iter().enumerate() {
                emit(id, j, borrow_atom30(a))
            }
        });
        Ok(())
    }
}
fn digest30(root: &dyn NativePhysicalScalarCursor30) -> u64 {
    let mut digest = 0u64;
    root.visit_native_cells30(&mut |id, col, cell| {
        digest = digest.wrapping_mul(109).wrapping_add(
            (id.slot as u64).rotate_left(19)
                ^ (id.generation).rotate_left(9)
                ^ ((col as u64) << 16)
                ^ cell.checksum(),
        );
    })
    .unwrap();
    digest
}
#[test]
fn rnd_cont30_native_scalar_cursor_and_entity_ids() {
    use kernel_types::{EntityId, SemanticId};
    let ty = SemanticId::new(300);
    let native = NativeRelation::typed_columnar(vec![
        NativeColumn::LiveEntityIds {
            entity_type: ty,
            values: vec![EntityId::new(10), EntityId::new(20), EntityId::new(30)].into(),
        },
        NativeColumn::HistoricalEntityIds {
            entity_type: ty,
            values: vec![EntityId::new(11), EntityId::new(21), EntityId::new(31)].into(),
        },
        NativeColumn::Unit(3),
        NativeColumn::F64Bits(
            vec![
                (-0.0f64).to_bits(),
                f64::NAN.to_bits(),
                f64::INFINITY.to_bits(),
            ]
            .into(),
        ),
    ])
    .unwrap();
    let mut installed = InstalledRelation::new(native.clone());
    let mut new = ScalarRoot30::from_native(&native).unwrap();
    assert_eq!(digest30(&installed), digest30(&new));
    let id = installed.row_id_at(1).unwrap();
    installed.remove_row(1).unwrap();
    new.remove(id).unwrap();
    let next = vec![
        Value::LiveEntityRef {
            entity_type: ty,
            id: EntityId::new(99),
        },
        Value::HistoricalEntityId {
            entity_type: ty,
            id: EntityId::new(88),
        },
        Value::Unit,
        Value::F64Bits(f64::NAN.to_bits()),
    ];
    assert_eq!(
        installed.push_row(&next).unwrap(),
        new.insert(&next).unwrap()
    );
    assert_eq!(digest30(&installed), digest30(&new));
    match30(&installed, &new);
    let wrong = vec![
        Value::LiveEntityRef {
            entity_type: SemanticId::new(301),
            id: EntityId::new(99),
        },
        next[1].clone(),
        Value::Unit,
        next[3].clone(),
    ];
    assert!(new.insert(&wrong).is_err());
    assert_eq!(digest30(&installed), digest30(&new));
}
#[test]
#[ignore = "CONT30 native borrowed cell cursor; same callback semantics; no WAL/recovery"]
fn rnd_cont30_native_scalar_cursor_ab() {
    let rounds = std::env::var("CONT30_ROUNDS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(9);
    for n in [1000usize, 10000, 20000] {
        let native = native30(n);
        let installed = InstalledRelation::new(native.clone());
        let page = ScalarRoot30::from_native(&native).unwrap();
        assert_eq!(digest30(&installed), digest30(&page));
        for round in 0..rounds {
            let mut nanos = [0u128; 2];
            for k in if round % 2 == 0 { [0, 1] } else { [1, 0] } {
                let t = Instant::now();
                for _ in 0..4 {
                    let d = if k == 0 {
                        digest30(&installed)
                    } else {
                        digest30(&page)
                    };
                    black_box(d);
                }
                nanos[k] = t.elapsed().as_nanos() / 4;
            }
            eprintln!(
                "CONT30_CURSOR_AB|n={n}|round={round}|installed_us={:.3}|scalar_page_us={:.3}",
                nanos[0] as f64 / 1000.0,
                nanos[1] as f64 / 1000.0
            );
        }
    }
}

#[test]
fn rnd_cont30_scalar_source_bound_publication_and_logical_replay() {
    let initial = ScalarRoot30::from_native(&native30(64)).unwrap();
    let source_snapshot = initial.clone();
    let mut cell = PhysicalCell29::new(initial);
    let old = PhysicalRowId {
        slot: 7,
        generation: 0,
    };
    let row = owned30(100_001);
    let candidate = cell
        .prepare(|root| {
            root.remove(old)?;
            root.insert(&row)?;
            Ok(())
        })
        .unwrap();
    let rival = cell
        .prepare(|root| {
            root.remove(old)?;
            root.insert(&owned30(100_002))?;
            Ok(())
        })
        .unwrap();
    assert_eq!(cell.sequence, 0);
    assert!(cell.published.row(old).is_some());
    cell.publish(candidate).unwrap();
    assert!(cell.publish(rival).is_err());
    assert_eq!(cell.sequence, 1);
    assert_eq!(source_snapshot.row(old).unwrap()[2].owned(), Value::I64(7));
    // Replay the SAME typed physical command from the original source.
    // This checks logical/state equivalence, NOT byte-exact WAL/recovery.
    let mut replay = source_snapshot.clone();
    replay.remove(old).unwrap();
    let replay_id = replay.insert(&row).unwrap();
    assert_eq!(
        replay_id,
        PhysicalRowId {
            slot: 7,
            generation: 1
        }
    );
    let mut actual = Vec::new();
    let mut expected = Vec::new();
    replay.visit(|id, r| actual.push((id, r.iter().map(NativeAtom30::owned).collect::<Vec<_>>())));
    cell.published
        .visit(|id, r| expected.push((id, r.iter().map(NativeAtom30::owned).collect::<Vec<_>>())));
    assert_eq!(actual, expected);
    assert_ne!(
        digest30(&source_snapshot),
        digest30(cell.published.as_ref())
    );
}

// CONT31: Algebraic native shape and dense entity ID admission are separately
// certified. Algebraic borrowed scalars are intentionally unsupported by the
// legacy scalar cursor; the page-level borrowed row cursor is a different API.
fn native31(n: usize) -> NativeRelation {
    let ty = kernel_schema::TypeExpr::Seq(Box::new(kernel_schema::TypeExpr::Scalar(
        kernel_schema::ScalarType::I64,
    )));
    let values = (0..n)
        .map(|i| Value::Seq(vec![Value::I64(i as i64), Value::I64(-(i as i64))].into()))
        .collect::<Vec<_>>();
    NativeRelation::typed_columnar(vec![
        NativeColumn::I64((0..n as i64).collect::<Vec<_>>().into()),
        NativeColumn::algebraic(&values, &ty).unwrap(),
    ])
    .unwrap()
}
fn owned31(i: i64) -> Vec<Value> {
    vec![
        Value::I64(i),
        Value::Seq(vec![Value::I64(i), Value::I64(-i)].into()),
    ]
}
fn verify31(installed: &InstalledRelation, page: &ScalarRoot30) {
    let actual = installed
        .scan_positions()
        .map(|p| {
            (
                installed.row_id_at(p).unwrap(),
                native_relation::materialize_native_row(&installed.data, p).unwrap(),
            )
        })
        .collect::<Vec<_>>();
    let mut expected = Vec::new();
    page.visit(|id, row| {
        expected.push((id, row.iter().map(NativeAtom30::owned).collect::<Vec<_>>()))
    });
    assert_eq!(actual, expected);
}
#[test]
fn rnd_cont31_algebraic_native_and_dense_entity_exact_differential() {
    for n in [0, 1, 31, 32, 33, 127, 1000] {
        let native = native31(n);
        let mut installed = Arc::new(InstalledRelation::new(native.clone()));
        let mut page = Arc::new(ScalarRoot30::from_native(&native).unwrap());
        let old = Arc::clone(&page);
        let mut visited = 0;
        assert!(
            page.visit_native_cells30(&mut |_, _, _| visited += 1)
                .is_err()
        );
        assert_eq!(
            visited, 0,
            "no partial cursor side-effects on rejected algebraic"
        );
        for step in 0..512usize {
            let mut d = installed.clone();
            let mut p = page.clone();
            if d.row_ids.len() > 0 && step % 5 != 0 {
                let pos = (step * 977 + 29) % d.row_ids.len();
                let id = d.row_id_at(pos).unwrap();
                Arc::make_mut(&mut d).remove_row(pos).unwrap();
                Arc::make_mut(&mut p).remove(id).unwrap();
            }
            let row = owned31((n + 50000 + step) as i64);
            assert_eq!(
                Arc::make_mut(&mut d).push_row(&row).unwrap(),
                Arc::make_mut(&mut p).insert(&row).unwrap()
            );
            if step % 61 == 0 {
                verify31(&d, &p)
            }
            installed = d;
            page = p;
        }
        verify31(&installed, &page);
        assert_eq!(old.live, n);
        // Invalid nested value is rejected, not coerced or published.
        let bad = vec![Value::I64(3), Value::Seq(vec![Value::Bool(true)].into())];
        let size = page.live;
        assert!(Arc::make_mut(&mut page).insert(&bad).is_err());
        assert_eq!(page.live, size);
        verify31(&installed, &page);
    }
    use kernel_types::{EntityId, SemanticId};
    let ty = SemanticId::new(3100);
    let ext = [EntityId::new(3), EntityId::new(11), EntityId::new(700)];
    let mapping = Arc::new(DenseEntityIds::compile(&ext.iter().copied().collect()).unwrap());
    let column = NativeColumn::dense_live_entity_ids(ty, mapping, ext.to_vec()).unwrap();
    let native = NativeRelation::typed_columnar(vec![
        column,
        NativeColumn::Bool(vec![false, true, false].into()),
    ])
    .unwrap();
    let mut root = ScalarRoot30::from_native(&native).unwrap();
    let installed = InstalledRelation::new(native.clone());
    verify31(&installed, &root);
    assert_eq!(digest30(&installed), digest30(&root));
    assert!(
        root.insert(&[
            Value::LiveEntityRef {
                entity_type: ty,
                id: EntityId::new(999)
            },
            Value::Bool(true)
        ])
        .is_err()
    );
    assert_eq!(root.live, 3);
    root.remove(PhysicalRowId {
        slot: 1,
        generation: 0,
    })
    .unwrap();
    let id = root
        .insert(&[
            Value::LiveEntityRef {
                entity_type: ty,
                id: ext[0],
            },
            Value::Bool(true),
        ])
        .unwrap();
    assert_eq!(
        id,
        PhysicalRowId {
            slot: 1,
            generation: 1
        }
    );
    assert_eq!(
        root.row(id).unwrap()[0].owned(),
        Value::LiveEntityRef {
            entity_type: ty,
            id: ext[0]
        }
    );
}
#[test]
#[ignore = "CONT31 isolated exact algebraic native owner A/B; not production, WAL or SQLite"]
fn rnd_cont31_algebraic_native_physical_ab() {
    let rounds = std::env::var("CONT31_ROUNDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);
    let steps = std::env::var("CONT31_STEPS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(64);
    for n in [100usize, 1000, 5000] {
        let source = native31(n);
        let mut old = Arc::new(InstalledRelation::new(source.clone()));
        let mut new = Arc::new(ScalarRoot30::from_native(&source).unwrap());
        verify31(&old, &new);
        for round in 0..rounds {
            let mut elapsed = [0u128; 2];
            let mut removed_nanos = [0u128; 2];
            let mut inserted_nanos = [0u128; 2];
            for step in 0..steps {
                let pos = (step * 7919 + round * 37 + 1) % old.row_ids.len();
                let id = old.row_id_at(pos).unwrap();
                let row = owned31((100_000 + n + step + round * steps) as i64);
                for variant in if (step + round) % 2 == 0 {
                    [0, 1]
                } else {
                    [1, 0]
                } {
                    let t = Instant::now();
                    if variant == 0 {
                        let mut next = old.clone();
                        let state = Arc::make_mut(&mut next);
                        let part = Instant::now();
                        state.remove_row(pos).unwrap();
                        removed_nanos[variant] += part.elapsed().as_nanos();
                        let part = Instant::now();
                        state.push_row(&row).unwrap();
                        inserted_nanos[variant] += part.elapsed().as_nanos();
                        old = next;
                    } else {
                        let mut next = new.clone();
                        let state = Arc::make_mut(&mut next);
                        let part = Instant::now();
                        state.remove(id).unwrap();
                        removed_nanos[variant] += part.elapsed().as_nanos();
                        let part = Instant::now();
                        state.insert(&row).unwrap();
                        inserted_nanos[variant] += part.elapsed().as_nanos();
                        new = next;
                    }
                    elapsed[variant] += t.elapsed().as_nanos();
                }
            }
            verify31(&old, &new);
            eprintln!(
                "CONT31_ALGEBRAIC_AB|n={n}|round={round}|installed_us={:.3}|page_us={:.3}|installed_remove_us={:.3}|installed_insert_us={:.3}|page_remove_us={:.3}|page_insert_us={:.3}",
                elapsed[0] as f64 / steps as f64 / 1000.0,
                elapsed[1] as f64 / steps as f64 / 1000.0,
                removed_nanos[0] as f64 / steps as f64 / 1000.0,
                inserted_nanos[0] as f64 / steps as f64 / 1000.0,
                removed_nanos[1] as f64 / steps as f64 / 1000.0,
                inserted_nanos[1] as f64 / steps as f64 / 1000.0
            );
        }
    }
}
#[test]
fn rnd_cont31_all_algebraic_families_nested_type_and_snapshot() {
    use kernel_schema::{ScalarType, TypeExpr};
    use kernel_types::SemanticId;
    let int = TypeExpr::Scalar(ScalarType::I64);
    let eq = SemanticId::new(3110);
    let a = SemanticId::new(3111);
    let b = SemanticId::new(3112);
    let cases: Vec<(TypeExpr, Vec<Value>)> = vec![
        (
            TypeExpr::Option(Box::new(int.clone())),
            vec![
                Value::Option(Some(kernel_model::PayloadBox::new(Value::I64(1)))),
                Value::Option(None),
                Value::Option(Some(kernel_model::PayloadBox::new(Value::I64(3)))),
            ],
        ),
        (
            TypeExpr::Sum(std::collections::BTreeMap::from([
                (a, int.clone()),
                (b, int.clone()),
            ])),
            vec![
                Value::Variant {
                    tag: a,
                    value: kernel_model::PayloadBox::new(Value::I64(1)),
                },
                Value::Variant {
                    tag: b,
                    value: kernel_model::PayloadBox::new(Value::I64(2)),
                },
                Value::Variant {
                    tag: a,
                    value: kernel_model::PayloadBox::new(Value::I64(3)),
                },
            ],
        ),
        (
            TypeExpr::Seq(Box::new(int.clone())),
            vec![
                Value::Seq(vec![Value::I64(1)].into()),
                Value::Seq(vec![].into()),
                Value::Seq(vec![Value::I64(3)].into()),
            ],
        ),
        (
            TypeExpr::Set {
                element: Box::new(int.clone()),
                equivalence: eq,
            },
            vec![
                Value::Set {
                    equivalence: eq,
                    elements: vec![Value::I64(1)].into(),
                },
                Value::Set {
                    equivalence: eq,
                    elements: vec![].into(),
                },
                Value::Set {
                    equivalence: eq,
                    elements: vec![Value::I64(3)].into(),
                },
            ],
        ),
        (
            TypeExpr::Bag {
                element: Box::new(int.clone()),
                equivalence: eq,
            },
            vec![
                Value::Bag {
                    equivalence: eq,
                    entries: vec![(Value::I64(1), 2)].into(),
                },
                Value::Bag {
                    equivalence: eq,
                    entries: vec![].into(),
                },
                Value::Bag {
                    equivalence: eq,
                    entries: vec![(Value::I64(3), 4)].into(),
                },
            ],
        ),
        (
            TypeExpr::Map {
                key: Box::new(int.clone()),
                value: Box::new(int.clone()),
                key_equivalence: eq,
            },
            vec![
                Value::Map {
                    key_equivalence: eq,
                    entries: vec![(Value::I64(1), Value::I64(7))].into(),
                },
                Value::Map {
                    key_equivalence: eq,
                    entries: vec![].into(),
                },
                Value::Map {
                    key_equivalence: eq,
                    entries: vec![(Value::I64(3), Value::I64(9))].into(),
                },
            ],
        ),
        (
            TypeExpr::Product(std::collections::BTreeMap::from([
                (a, int.clone()),
                (b, int.clone()),
            ])),
            vec![
                Value::Product(std::collections::BTreeMap::from([
                    (a, Value::I64(1)),
                    (b, Value::I64(4)),
                ]).into()),
                Value::Product(std::collections::BTreeMap::from([
                    (a, Value::I64(2)),
                    (b, Value::I64(5)),
                ]).into()),
                Value::Product(std::collections::BTreeMap::from([
                    (a, Value::I64(3)),
                    (b, Value::I64(6)),
                ]).into()),
            ],
        ),
    ];
    for (ty, rows) in cases {
        let native = NativeRelation::typed_columnar(vec![
            NativeColumn::I64(vec![1, 2, 3].into()),
            NativeColumn::algebraic(&rows, &ty).unwrap(),
        ])
        .unwrap();
        let mut dense = InstalledRelation::new(native.clone());
        let mut page = ScalarRoot30::from_native(&native).unwrap();
        let before = page.clone();
        verify31(&dense, &page);
        let id = dense.row_id_at(1).unwrap();
        dense.remove_row(1).unwrap();
        page.remove(id).unwrap();
        let added = vec![Value::I64(4), rows[1].clone()];
        assert_eq!(
            dense.push_row(&added).unwrap(),
            page.insert(&added).unwrap()
        );
        verify31(&dense, &page);
        assert_eq!(before.row(id).unwrap()[1].owned(), rows[1]);
        let invalid = vec![Value::I64(4), Value::Bool(true)];
        assert!(page.insert(&invalid).is_err());
        verify31(&dense, &page);
    }
}

// CONT32: snapshot-derived packed analytical representation, never physical authority.
include!("hybrid_projection_rnd.rs");
