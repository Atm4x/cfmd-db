use kernel_exact::ExactNatural;
use kernel_model::{FiniteModel, Value};
use kernel_query::{AggregateSpec, RelExpr, RelObservationForest, RelationDelta};
use kernel_schema::{
    RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
    TypeExpr,
};
use kernel_semantics::{CanonicalEqKey, EquivalenceModule, SemanticRegistry};
use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};
use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

struct Fixture {
    context: SemanticContext,
    registry: SemanticRegistry,
    equality: SemanticId,
    relations: Vec<SemanticId>,
    model: FiniteModel,
    raw: Vec<Vec<Vec<Value>>>,
}

fn med(mut v: Vec<Duration>) -> Duration {
    v.sort_unstable();
    v[v.len() / 2]
}

fn fixture(keys: i64, fanout: i64) -> Fixture {
    fixture_with_fanouts(&(0..keys).map(|_| fanout).collect::<Vec<_>>())
}

fn fixture_with_fanouts(fanouts: &[i64]) -> Fixture {
    let eq = SemanticId::new(1_090_000);
    let mut reg = SemanticRegistry::default();
    let digest = reg.install_equivalence(EquivalenceModule::I64Exact);
    let mut env = SemanticEnvironment::new(SemanticEnvId::new(1_090_000));
    env.pin_module(eq, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(1_090_000));
    let rels = (0..3)
        .map(|i| SemanticId::new(1_091_000 + i))
        .collect::<Vec<_>>();
    for &r in &rels {
        schema
            .define_relation(RelationDef {
                id: r,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq, eq],
                },
            })
            .unwrap();
    }
    let ctx = SemanticContext {
        schema,
        environment: env,
    };
    let mut model = FiniteModel::default();
    let mut raw = Vec::new();
    for (ri, &r) in rels.iter().enumerate() {
        let mut rows = Vec::new();
        for (key_index, &fanout) in fanouts.iter().enumerate() {
            let k = i64::try_from(key_index).unwrap();
            for p in 0..fanout {
                rows.push(vec![
                    Value::I64(k),
                    Value::I64(i64::try_from(ri).unwrap() * 1_000_000 + k * fanout + p),
                ]);
            }
        }
        model.relations.insert(r, rows.clone());
        raw.push(rows);
    }
    Fixture {
        context: ctx,
        registry: reg,
        equality: eq,
        relations: rels,
        model,
        raw,
    }
}

fn query(rels: &[SemanticId], eq: SemanticId) -> RelExpr {
    let rs = RelExpr::JoinEq {
        left: Box::new(RelExpr::Scan(rels[0])),
        right: Box::new(RelExpr::Scan(rels[1])),
        left_column: 0,
        right_column: 0,
        equivalence: eq,
    };
    let rst = RelExpr::JoinEq {
        left: Box::new(rs),
        right: Box::new(RelExpr::Scan(rels[2])),
        left_column: 0,
        right_column: 0,
        equivalence: eq,
    };
    RelExpr::Group {
        input: Box::new(rst),
        group_columns: vec![],
        group_equivalences: vec![],
        aggregate: AggregateSpec::Count {
            result_equivalence: eq,
        },
    }
}

#[derive(Clone)]
struct FactorizedCount {
    equality: SemanticId,
    r: BTreeMap<CanonicalEqKey, ExactNatural>,
    s: BTreeMap<CanonicalEqKey, ExactNatural>,
    t: BTreeMap<CanonicalEqKey, ExactNatural>,
    total: ExactNatural,
}

impl FactorizedCount {
    fn counts(
        rows: &[Vec<Value>],
        equality: SemanticId,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> BTreeMap<CanonicalEqKey, ExactNatural> {
        let mut counts = BTreeMap::<CanonicalEqKey, ExactNatural>::new();
        for row in rows {
            let key = registry
                .canonical_equivalence_key(context, equality, &row[0])
                .unwrap();
            counts.entry(key).or_default().add_u128(1);
        }
        counts
    }

    fn build(
        raw: &[Vec<Vec<Value>>],
        equality: SemanticId,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Self {
        let r = Self::counts(&raw[0], equality, context, registry);
        let s = Self::counts(&raw[1], equality, context, registry);
        let t = Self::counts(&raw[2], equality, context, registry);
        let mut total = ExactNatural::zero();
        for (key, rv) in &r {
            let Some(sv) = s.get(key) else { continue };
            let Some(tv) = t.get(key) else { continue };
            let mut contribution = rv.clone();
            contribution.multiply_assign(sv);
            contribution.multiply_assign(tv);
            total.add_assign(&contribution);
        }
        Self {
            equality,
            r,
            s,
            t,
            total,
        }
    }

    fn contribution_for_three(&self, key: &CanonicalEqKey) -> ExactNatural {
        let Some(rv) = self.r.get(key) else {
            return ExactNatural::zero();
        };
        let Some(sv) = self.s.get(key) else {
            return ExactNatural::zero();
        };
        let Some(tv) = self.t.get(key) else {
            return ExactNatural::zero();
        };
        let mut value = rv.clone();
        value.multiply_assign(sv);
        value.multiply_assign(tv);
        value
    }

    fn insert_r(&mut self, key: &Value, context: &SemanticContext, registry: &SemanticRegistry) {
        let key = registry
            .canonical_equivalence_key(context, self.equality, key)
            .unwrap();
        let Some(sv) = self.s.get(&key) else {
            self.r.entry(key).or_default().add_u128(1);
            return;
        };
        let Some(tv) = self.t.get(&key) else {
            self.r.entry(key).or_default().add_u128(1);
            return;
        };
        let mut contribution = sv.clone();
        contribution.multiply_assign(tv);
        self.total.add_assign(&contribution);
        self.r.entry(key).or_default().add_u128(1);
    }

    fn remove_r(&mut self, key: &Value, context: &SemanticContext, registry: &SemanticRegistry) {
        let key = registry
            .canonical_equivalence_key(context, self.equality, key)
            .unwrap();
        let Some(current) = self.r.get(&key).cloned() else {
            panic!("missing factorized count key")
        };
        let Some(sv) = self.s.get(&key) else {
            if current.to_u64() == Some(1) {
                self.r.remove(&key);
            } else {
                let mut next = current;
                assert!(next.checked_sub_assign(&ExactNatural::one()));
                self.r.insert(key, next);
            }
            return;
        };
        let Some(tv) = self.t.get(&key) else {
            if current.to_u64() == Some(1) {
                self.r.remove(&key);
            } else {
                let mut next = current;
                assert!(next.checked_sub_assign(&ExactNatural::one()));
                self.r.insert(key, next);
            }
            return;
        };
        let mut contribution = sv.clone();
        contribution.multiply_assign(tv);
        assert!(self.total.checked_sub_assign(&contribution));
        if current.to_u64() == Some(1) {
            self.r.remove(&key);
        } else {
            let mut next = current;
            assert!(next.checked_sub_assign(&ExactNatural::one()));
            self.r.insert(key, next);
        }
    }
}

fn memory_probe(mode: &str, fanout: i64) {
    let fixture = fixture(32, fanout);
    if mode == "forest" {
        let q = query(&fixture.relations, fixture.equality);
        let (forest, stats) = RelObservationForest::build_with_stats(
            std::slice::from_ref(&q),
            &fixture.model,
            &fixture.context,
            &fixture.registry,
        )
        .unwrap();
        println!(
            "memory_mode=forest fanout={fanout} cells={}",
            stats.unique_cells
        );
        std::hint::black_box(forest);
    } else {
        let factor = FactorizedCount::build(
            &fixture.raw,
            fixture.equality,
            &fixture.context,
            &fixture.registry,
        );
        println!(
            "memory_mode=factor fanout={fanout} total={:?}",
            factor.total
        );
        std::hint::black_box(factor);
    }
    std::hint::black_box(fixture);
}

fn run_frontier(keys: i64, fanout: i64) {
    let fixture = fixture(keys, fanout);
    let q = query(&fixture.relations, fixture.equality);
    let mut forest_build = Vec::new();
    let mut forest_delta = Vec::new();
    let mut factor_build = Vec::new();
    let mut factor_delta = Vec::new();
    let mut cells = 0usize;
    let mut visited = 0usize;
    for _ in 0..7 {
        let t = Instant::now();
        let (mut forest, stats) = RelObservationForest::build_with_stats(
            std::slice::from_ref(&q),
            &fixture.model,
            &fixture.context,
            &fixture.registry,
        )
        .unwrap();
        forest_build.push(t.elapsed());
        cells = stats.unique_cells;
        forest.bind_revision(RevisionId::new(0)).unwrap();
        let t = Instant::now();
        let mut f = FactorizedCount::build(
            &fixture.raw,
            fixture.equality,
            &fixture.context,
            &fixture.registry,
        );
        factor_build.push(t.elapsed());
        let insert = vec![Value::I64(0), Value::I64(9_999_999)];
        let delta = RelationDelta {
            inserted: vec![insert],
            removed: vec![],
            result_type: RelExpr::Scan(fixture.relations[0])
                .typecheck(&fixture.context, &fixture.registry)
                .unwrap(),
        };
        let ds = BTreeMap::from([(fixture.relations[0], delta)]);
        let t = Instant::now();
        let (_next, effects, v) = forest
            .candidate_from_relation_deltas_for_revision_with_stats(
                RevisionId::new(1),
                &ds,
                &fixture.context,
                &fixture.registry,
            )
            .unwrap();
        forest_delta.push(t.elapsed());
        visited = v;
        assert_eq!(effects.len(), 1);
        let before = f.total.clone();
        let t = Instant::now();
        f.insert_r(&Value::I64(0), &fixture.context, &fixture.registry);
        factor_delta.push(t.elapsed());
        let mut expected_delta = ExactNatural::zero();
        expected_delta.add_u128(u128::try_from(fanout * fanout).unwrap());
        let mut observed_delta = f.total.clone();
        assert!(observed_delta.checked_sub_assign(&before));
        assert_eq!(observed_delta, expected_delta);
    }
    println!(
        "fanout={fanout} rows_each={} logical_join_rows={} cells={cells} visited={visited} forest_build_ns={} factor_build_ns={} build_ratio={:.3} forest_delta_ns={} factor_delta_ns={} delta_ratio={:.3}",
        keys * fanout,
        keys * fanout * fanout * fanout,
        med(forest_build.clone()).as_nanos(),
        med(factor_build.clone()).as_nanos(),
        med(forest_build).as_secs_f64() / med(factor_build).as_secs_f64(),
        med(forest_delta.clone()).as_nanos(),
        med(factor_delta.clone()).as_nanos(),
        med(forest_delta).as_secs_f64() / med(factor_delta).as_secs_f64()
    );

    if keys == 32 && fanout == 16 {
        run_batch_frontier(&fixture, &q, fanout);
    }
}

fn run_batch_frontier(fixture: &Fixture, q: &RelExpr, fanout: i64) {
    const BATCH: u64 = 256;
    let (mut forest, _) = RelObservationForest::build_with_stats(
        std::slice::from_ref(q),
        &fixture.model,
        &fixture.context,
        &fixture.registry,
    )
    .unwrap();
    forest.bind_revision(RevisionId::new(0)).unwrap();
    let mut factor = FactorizedCount::build(
        &fixture.raw,
        fixture.equality,
        &fixture.context,
        &fixture.registry,
    );
    let result_type = RelExpr::Scan(fixture.relations[0])
        .typecheck(&fixture.context, &fixture.registry)
        .unwrap();

    let t = Instant::now();
    for step in 1..=BATCH {
        let delta = RelationDelta {
            inserted: vec![vec![
                Value::I64(0),
                Value::I64(20_000_000 + i64::try_from(step).unwrap()),
            ]],
            removed: vec![],
            result_type: result_type.clone(),
        };
        let ds = BTreeMap::from([(fixture.relations[0], delta)]);
        let (next, effects, _) = forest
            .candidate_from_relation_deltas_for_revision_with_stats(
                RevisionId::new(step),
                &ds,
                &fixture.context,
                &fixture.registry,
            )
            .unwrap();
        assert_eq!(effects.len(), 1);
        forest = next;
    }
    let forest_batch = t.elapsed();

    let t = Instant::now();
    for _ in 0..BATCH {
        factor.insert_r(&Value::I64(0), &fixture.context, &fixture.registry);
    }
    let factor_batch = t.elapsed();
    let mut expected = FactorizedCount::build(
        &fixture.raw,
        fixture.equality,
        &fixture.context,
        &fixture.registry,
    )
    .total;
    let mut increment = ExactNatural::zero();
    increment.add_u128(u128::from(BATCH) * u128::try_from(fanout * fanout).unwrap());
    expected.add_assign(&increment);
    assert_eq!(factor.total, expected);
    println!(
        "batch_updates={BATCH} fanout={fanout} forest_total_ns={} factor_total_ns={} batch_delta_ratio={:.3}",
        forest_batch.as_nanos(),
        factor_batch.as_nanos(),
        forest_batch.as_secs_f64() / factor_batch.as_secs_f64()
    );
}

fn run_skew_frontier(keys: i64, hot_fanout: i64) {
    assert!(keys >= 2);
    let mut fanouts = vec![1_i64; usize::try_from(keys).unwrap()];
    fanouts[0] = hot_fanout;
    let fixture = fixture_with_fanouts(&fanouts);
    let q = query(&fixture.relations, fixture.equality);
    let mut forest_build = Vec::new();
    let mut factor_build = Vec::new();
    let mut hot_forest_delta = Vec::new();
    let mut hot_factor_delta = Vec::new();
    let mut cold_forest_delta = Vec::new();
    let mut cold_factor_delta = Vec::new();
    for _ in 0..7 {
        let t = Instant::now();
        let (forest, _) = RelObservationForest::build_with_stats(
            std::slice::from_ref(&q),
            &fixture.model,
            &fixture.context,
            &fixture.registry,
        )
        .unwrap();
        forest_build.push(t.elapsed());
        let t = Instant::now();
        let factor = FactorizedCount::build(
            &fixture.raw,
            fixture.equality,
            &fixture.context,
            &fixture.registry,
        );
        factor_build.push(t.elapsed());

        for (key, forest_times, factor_times) in [
            (0_i64, &mut hot_forest_delta, &mut hot_factor_delta),
            (keys - 1, &mut cold_forest_delta, &mut cold_factor_delta),
        ] {
            let mut local_forest = forest.clone();
            local_forest.bind_revision(RevisionId::new(0)).unwrap();
            let delta = RelationDelta {
                inserted: vec![vec![Value::I64(key), Value::I64(99_999_999)]],
                removed: vec![],
                result_type: RelExpr::Scan(fixture.relations[0])
                    .typecheck(&fixture.context, &fixture.registry)
                    .unwrap(),
            };
            let ds = BTreeMap::from([(fixture.relations[0], delta)]);
            let t = Instant::now();
            let (_, effects, _) = local_forest
                .candidate_from_relation_deltas_for_revision_with_stats(
                    RevisionId::new(1),
                    &ds,
                    &fixture.context,
                    &fixture.registry,
                )
                .unwrap();
            forest_times.push(t.elapsed());
            assert_eq!(effects.len(), 1);

            let mut local_factor = factor.clone();
            let t = Instant::now();
            local_factor.insert_r(&Value::I64(key), &fixture.context, &fixture.registry);
            factor_times.push(t.elapsed());
        }
    }
    println!(
        "skew keys={keys} hot_fanout={hot_fanout} rows_each={} forest_build_ns={} factor_build_ns={} build_ratio={:.3} hot_forest_delta_ns={} hot_factor_delta_ns={} hot_delta_ratio={:.3} cold_forest_delta_ns={} cold_factor_delta_ns={} cold_delta_ratio={:.3}",
        hot_fanout + keys - 1,
        med(forest_build.clone()).as_nanos(),
        med(factor_build.clone()).as_nanos(),
        med(forest_build).as_secs_f64() / med(factor_build).as_secs_f64(),
        med(hot_forest_delta.clone()).as_nanos(),
        med(hot_factor_delta.clone()).as_nanos(),
        med(hot_forest_delta).as_secs_f64() / med(hot_factor_delta).as_secs_f64(),
        med(cold_forest_delta.clone()).as_nanos(),
        med(cold_factor_delta.clone()).as_nanos(),
        med(cold_forest_delta).as_secs_f64() / med(cold_factor_delta).as_secs_f64(),
    );
}

fn self_join_query(relation: SemanticId, eq: SemanticId) -> RelExpr {
    let first = RelExpr::JoinEq {
        left: Box::new(RelExpr::Scan(relation)),
        right: Box::new(RelExpr::Scan(relation)),
        left_column: 0,
        right_column: 0,
        equivalence: eq,
    };
    RelExpr::Group {
        input: Box::new(RelExpr::JoinEq {
            left: Box::new(first),
            right: Box::new(RelExpr::Scan(relation)),
            left_column: 0,
            right_column: 0,
            equivalence: eq,
        }),
        group_columns: vec![],
        group_equivalences: vec![],
        aggregate: AggregateSpec::Count {
            result_equivalence: eq,
        },
    }
}

fn run_self_join_frontier(keys: i64, fanout: i64) {
    let fixture = fixture(keys, fanout);
    let relation = fixture.relations[0];
    let q = self_join_query(relation, fixture.equality);
    let mut forest_build = Vec::new();
    let mut factor_build = Vec::new();
    let mut forest_delta = Vec::new();
    let mut factor_delta = Vec::new();
    for _ in 0..7 {
        let t = Instant::now();
        let (mut forest, _) = RelObservationForest::build_with_stats(
            std::slice::from_ref(&q),
            &fixture.model,
            &fixture.context,
            &fixture.registry,
        )
        .unwrap();
        forest_build.push(t.elapsed());
        forest.bind_revision(RevisionId::new(0)).unwrap();

        let t = Instant::now();
        let mut factor = FactorizedCount::build(
            &[
                fixture.raw[0].clone(),
                fixture.raw[0].clone(),
                fixture.raw[0].clone(),
            ],
            fixture.equality,
            &fixture.context,
            &fixture.registry,
        );
        factor_build.push(t.elapsed());

        let row = vec![Value::I64(0), Value::I64(77_777_777)];
        let delta = RelationDelta {
            inserted: vec![row],
            removed: vec![],
            result_type: RelExpr::Scan(relation)
                .typecheck(&fixture.context, &fixture.registry)
                .unwrap(),
        };
        let ds = BTreeMap::from([(relation, delta)]);
        let t = Instant::now();
        let (_, effects, _) = forest
            .candidate_from_relation_deltas_for_revision_with_stats(
                RevisionId::new(1),
                &ds,
                &fixture.context,
                &fixture.registry,
            )
            .unwrap();
        forest_delta.push(t.elapsed());
        assert_eq!(effects.len(), 1);

        let key = fixture
            .registry
            .canonical_equivalence_key(&fixture.context, fixture.equality, &Value::I64(0))
            .unwrap();
        let old = FactorizedCount::contribution_for_three(&factor, &key);
        let t = Instant::now();
        factor.r.entry(key.clone()).or_default().add_u128(1);
        factor.s.entry(key.clone()).or_default().add_u128(1);
        factor.t.entry(key.clone()).or_default().add_u128(1);
        let new = FactorizedCount::contribution_for_three(&factor, &key);
        assert!(factor.total.checked_sub_assign(&old));
        factor.total.add_assign(&new);
        factor_delta.push(t.elapsed());
    }
    println!(
        "self_join keys={keys} fanout={fanout} forest_build_ns={} factor_build_ns={} build_ratio={:.3} forest_delta_ns={} factor_delta_ns={} delta_ratio={:.3}",
        med(forest_build.clone()).as_nanos(),
        med(factor_build.clone()).as_nanos(),
        med(forest_build).as_secs_f64() / med(factor_build).as_secs_f64(),
        med(forest_delta.clone()).as_nanos(),
        med(factor_delta.clone()).as_nanos(),
        med(forest_delta).as_secs_f64() / med(factor_delta).as_secs_f64(),
    );
}

fn run_churn_frontier(keys: i64, fanout: i64) {
    const CYCLES: u64 = 256;
    let fixture = fixture(keys, fanout);
    let q = query(&fixture.relations, fixture.equality);
    let (mut forest, _) = RelObservationForest::build_with_stats(
        std::slice::from_ref(&q),
        &fixture.model,
        &fixture.context,
        &fixture.registry,
    )
    .unwrap();
    forest.bind_revision(RevisionId::new(0)).unwrap();
    let mut factor = FactorizedCount::build(
        &fixture.raw,
        fixture.equality,
        &fixture.context,
        &fixture.registry,
    );
    let result_type = RelExpr::Scan(fixture.relations[0])
        .typecheck(&fixture.context, &fixture.registry)
        .unwrap();
    let row = vec![Value::I64(0), Value::I64(88_888_888)];

    let t = Instant::now();
    let mut revision = 0_u64;
    for _ in 0..CYCLES {
        revision += 1;
        let insert = RelationDelta {
            inserted: vec![row.clone()],
            removed: vec![],
            result_type: result_type.clone(),
        };
        let ds = BTreeMap::from([(fixture.relations[0], insert)]);
        let (next, _, _) = forest
            .candidate_from_relation_deltas_for_revision_with_stats(
                RevisionId::new(revision),
                &ds,
                &fixture.context,
                &fixture.registry,
            )
            .unwrap();
        forest = next;
        revision += 1;
        let remove = RelationDelta {
            inserted: vec![],
            removed: vec![row.clone()],
            result_type: result_type.clone(),
        };
        let ds = BTreeMap::from([(fixture.relations[0], remove)]);
        let (next, _, _) = forest
            .candidate_from_relation_deltas_for_revision_with_stats(
                RevisionId::new(revision),
                &ds,
                &fixture.context,
                &fixture.registry,
            )
            .unwrap();
        forest = next;
    }
    let forest_elapsed = t.elapsed();

    let t = Instant::now();
    for _ in 0..CYCLES {
        factor.insert_r(&Value::I64(0), &fixture.context, &fixture.registry);
        factor.remove_r(&Value::I64(0), &fixture.context, &fixture.registry);
    }
    let factor_elapsed = t.elapsed();
    println!(
        "churn cycles={CYCLES} keys={keys} fanout={fanout} forest_ns={} factor_ns={} ratio={:.3}",
        forest_elapsed.as_nanos(),
        factor_elapsed.as_nanos(),
        forest_elapsed.as_secs_f64() / factor_elapsed.as_secs_f64(),
    );
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if let Some(mode) = args.first()
        && matches!(mode.as_str(), "forest" | "factor")
    {
        let fanout = args
            .get(1)
            .and_then(|value| value.parse::<i64>().ok())
            .unwrap_or(16);
        memory_probe(mode, fanout);
        return;
    }
    if args.first().is_some_and(|value| value == "skew") {
        let keys = args
            .get(1)
            .and_then(|value| value.parse().ok())
            .unwrap_or(1024);
        let hot = args
            .get(2)
            .and_then(|value| value.parse().ok())
            .unwrap_or(512);
        run_skew_frontier(keys, hot);
        return;
    }
    if args.first().is_some_and(|value| value == "self") {
        let keys = args
            .get(1)
            .and_then(|value| value.parse().ok())
            .unwrap_or(32);
        let fanout = args
            .get(2)
            .and_then(|value| value.parse().ok())
            .unwrap_or(16);
        run_self_join_frontier(keys, fanout);
        return;
    }
    if args.first().is_some_and(|value| value == "churn") {
        let keys = args
            .get(1)
            .and_then(|value| value.parse().ok())
            .unwrap_or(32);
        let fanout = args
            .get(2)
            .and_then(|value| value.parse().ok())
            .unwrap_or(16);
        run_churn_frontier(keys, fanout);
        return;
    }
    if let Some(keys) = args.first().and_then(|value| value.parse::<i64>().ok()) {
        let fanout = args
            .get(1)
            .and_then(|value| value.parse::<i64>().ok())
            .unwrap_or(1);
        run_frontier(keys, fanout);
        return;
    }
    for &fanout in &[2_i64, 4, 8, 16, 24, 32] {
        run_frontier(32, fanout);
    }
}
