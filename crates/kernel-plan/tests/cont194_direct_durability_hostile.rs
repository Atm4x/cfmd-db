use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use kernel_model::{DatabaseState, FiniteModel, Value};
use kernel_plan::{
    DerivedRelationTransitionRequest, DurableRuntime, LayoutBinding, LayoutFamily, LayoutId,
    PhysicalRowId, RevisionRelationMutation, RuntimeRevisionBundle,
};
use kernel_query::{RelExpr, RelationDelta};
use kernel_schema::{
    RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
    TypeExpr,
};
use kernel_semantics::{EquivalenceModule, SemanticRegistry};
use kernel_types::{ClientTransactionId, RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};

const RELATION: SemanticId = SemanticId(1940);

struct Fixture {
    directory: PathBuf,
    expected: Vec<(PhysicalRowId, Vec<Value>)>,
    initial_rows: usize,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.directory);
    }
}

fn directory(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "cfmd-cont194-{label}-{}-{nanos}",
        std::process::id()
    ))
}

fn seed(label: &str, count: usize) -> Fixture {
    seed_at(directory(label), count)
}

fn seed_at(directory: PathBuf, count: usize) -> Fixture {
    assert!(count >= 3);
    let equivalence = SemanticId(1941);
    let mut registry = SemanticRegistry::default();
    let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(194));
    environment.pin_module(equivalence, digest);
    let mut schema = Schema::new(SchemaRevisionId::new(194));
    schema
        .define_relation(RelationDef {
            id: RELATION,
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![equivalence],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let mut rows = vec![
        vec![Value::I64(7)],
        vec![Value::I64(7)],
        vec![Value::I64(9)],
    ];
    rows.extend((3..count).map(|index| vec![Value::I64(index as i64)]));
    let mut model = FiniteModel::default();
    model.relations.insert(RELATION, rows);
    let revision = kernel_revision::Revision::build(
        RevisionId::new(1940),
        &context,
        &registry,
        DatabaseState {
            model,
            ..DatabaseState::default()
        },
    )
    .unwrap();
    let layout = LayoutBinding {
        id: LayoutId(1940),
        family: LayoutFamily::RowStore,
    };
    let root = RuntimeRevisionBundle::build_initial_direct191(
        revision,
        BTreeMap::from([(RELATION, layout)]),
        &registry,
    )
    .unwrap();
    let runtime = DurableRuntime::create(root, &directory, &registry).unwrap();
    let delta = RelationDelta {
        inserted: vec![vec![Value::I64(11_194)]],
        removed: vec![vec![Value::I64(7)]],
        result_type: RelExpr::Scan(RELATION)
            .typecheck(&context, &registry)
            .unwrap(),
    };
    let mutations = [RevisionRelationMutation {
        relation: RELATION,
        delta: &delta,
        object_field_writes: &[],
        authorization: kernel_durability::DurableRelationAuthorization::default(),
    }];
    runtime
        .commit_derived_relation_data(
            ClientTransactionId::new(1941),
            &DerivedRelationTransitionRequest {
                source_revision: RevisionId::new(1940),
                target_revision: RevisionId::new(1941),
                mutations: &mutations,
            },
        )
        .unwrap();
    let expected = runtime
        .snapshot()
        .unwrap()
        .root()
        .physical_direct_root()
        .relation(RELATION)
        .unwrap()
        .ordered()
        .unwrap();
    if std::env::var_os("CFMD_CONT194_ABORT_AFTER_COMMIT").is_some() {
        use std::io::Write;
        let marker = directory.join("cont194-expected-physical.txt");
        let mut file = fs::File::create(marker).unwrap();
        file.write_all(format!("{expected:?}").as_bytes()).unwrap();
        file.sync_all().unwrap();
        std::process::abort();
    }
    drop(runtime);
    Fixture {
        directory,
        expected,
        initial_rows: count,
    }
}

fn current_file(path: &Path, prefix: &str, suffix: &str) -> PathBuf {
    let mut matches = fs::read_dir(path)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|entry| {
            entry.file_name().is_some_and(|name| {
                let name = name.to_string_lossy();
                name.starts_with(prefix) && name.ends_with(suffix)
            })
        })
        .collect::<Vec<_>>();
    matches.sort();
    matches.pop().expect("published durability file must exist")
}

fn corrupt(path: &Path) {
    let mut bytes = fs::read(path).unwrap();
    assert!(!bytes.is_empty());
    let offset = bytes.len() / 2;
    bytes[offset] ^= 0x5a;
    fs::write(path, bytes).unwrap();
}

fn assert_recovered(fixture: &Fixture) {
    let reopened = DurableRuntime::open(&fixture.directory).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), RevisionId::new(1941));
    assert_eq!(
        snapshot
            .root()
            .physical_direct_root()
            .relation(RELATION)
            .unwrap()
            .ordered()
            .unwrap(),
        fixture.expected,
    );
}

#[test]
fn cont194_crash_worker_direct_committed_image() {
    let Some(path) = std::env::var_os("CFMD_CONT194_ABORT_AFTER_COMMIT") else {
        return;
    };
    let _never_returns = seed_at(PathBuf::from(path), 16);
    panic!("crash worker unexpectedly survived its deliberate abort");
}

#[test]
fn cont194_process_death_after_durable_commit_preserves_exact_physical_ids() {
    let path = directory("after-commit-kill");
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "cont194_crash_worker_direct_committed_image",
            "--nocapture",
        ])
        .env("CFMD_CONT194_ABORT_AFTER_COMMIT", &path)
        .status()
        .unwrap();
    assert!(
        !status.success(),
        "worker must terminate without runtime destruction"
    );
    let expected = fs::read_to_string(path.join("cont194-expected-physical.txt")).unwrap();
    let reopened = DurableRuntime::open(&path).unwrap();
    let snapshot = reopened.snapshot().unwrap();
    assert_eq!(snapshot.revision_id(), RevisionId::new(1941));
    let recovered = snapshot
        .root()
        .physical_direct_root()
        .relation(RELATION)
        .unwrap()
        .ordered()
        .unwrap();
    assert_eq!(format!("{recovered:?}"), expected);
    drop(snapshot);
    drop(reopened);
    fs::remove_dir_all(path).unwrap();
}

#[test]
fn cont194_torn_uncommitted_wal_tail_never_publishes_physical_identity() {
    let fixture = seed("torn-tail", 16);
    let wal = current_file(&fixture.directory, "causal-", ".cfna");
    use std::io::Write;
    fs::OpenOptions::new()
        .append(true)
        .open(wal)
        .unwrap()
        .write_all(&[0x43, 0x46, 0x4d])
        .unwrap();
    assert!(
        DurableRuntime::open(&fixture.directory).is_err(),
        "a partial native causal record without certified floor must fail closed"
    );
    fs::remove_dir_all(&fixture.directory).unwrap();
}

#[test]
fn cont194_corrupt_committed_physical_wal_is_not_accepted_as_valid_identity() {
    let fixture = seed("corrupt-wal", 16);
    let wal = current_file(&fixture.directory, "causal-", ".cfna");
    corrupt(&wal);
    assert!(DurableRuntime::open(&fixture.directory).is_err());
}

#[test]
fn cont194_corrupt_published_mandatory_checkpoint_metadata_is_rejected() {
    let fixture = seed("corrupt-metadata", 16);
    let metadata = current_file(&fixture.directory, "metadata-", ".cfdm");
    corrupt(&metadata);
    assert!(DurableRuntime::open(&fixture.directory).is_err());
}

#[test]
fn cont194_torn_commit_cannot_publish_uncommitted_physical_successor() {
    let fixture = seed("torn-commit", 16);
    let wal = current_file(&fixture.directory, "causal-", ".cfna");
    let mut bytes = fs::read(&wal).unwrap();
    assert!(bytes.len() > 16);
    bytes.truncate(bytes.len() - 5);
    fs::write(wal, bytes).unwrap();
    if let Ok(reopened) = DurableRuntime::open(&fixture.directory) {
        let snapshot = reopened.snapshot().unwrap();
        assert_eq!(
            snapshot.revision_id(),
            RevisionId::new(1940),
            "torn COMMIT must never publish the PREPARE physical image"
        );
        let recovered = snapshot
            .root()
            .physical_direct_root()
            .relation(RELATION)
            .unwrap()
            .ordered()
            .unwrap();
        assert_eq!(recovered.len(), fixture.initial_rows);
        assert!(
            !recovered
                .iter()
                .any(|(_, row)| row == &vec![Value::I64(11_194)])
        );
    }
}

#[test]
fn cont194_corrupt_published_manifest_cannot_roll_back_physical_authority() {
    let fixture = seed("corrupt-manifest", 16);
    let manifest = current_file(&fixture.directory, "manifest-", ".cfmf");
    corrupt(&manifest);
    assert!(
        DurableRuntime::open(&fixture.directory).is_err(),
        "a damaged published manifest cannot silently restore an older physical authority"
    );
}

#[test]
fn cont194_checkpoint_baseline_corruption_rejected_with_empty_wal() {
    let fixture = seed("checkpoint-corrupt", 16);
    let reopened = DurableRuntime::open(&fixture.directory).unwrap();
    reopened.checkpoint().unwrap();
    drop(reopened);
    let metadata = current_file(&fixture.directory, "metadata-", ".cfdm");
    corrupt(&metadata);
    assert!(DurableRuntime::open(&fixture.directory).is_err());
}

#[test]
#[ignore = "manual matched-process write amplification measurement"]
fn cont194_measure_mandatory_full_physical_wal_amplification() {
    let sizes = std::env::var("CFMD_CONT194_ROWS")
        .ok()
        .map(|value| vec![value.parse::<usize>().unwrap()])
        .unwrap_or_else(|| vec![64, 512, 4096]);
    for count in sizes {
        let started = Instant::now();
        let fixture = seed("wal-size", count);
        let elapsed = started.elapsed();
        let wal = current_file(&fixture.directory, "causal-", ".cfna");
        let bytes = fs::metadata(wal).unwrap().len();
        let rss_kib = fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|status| {
                status
                    .lines()
                    .find(|line| line.starts_with("VmRSS:"))
                    .and_then(|line| line.split_whitespace().nth(1))
                    .and_then(|value| value.parse::<u64>().ok())
            });
        println!(
            "CONT194 N={} WAL_BYTES={} WAL_BYTES_PER_ROW={:.2} DURATION_MS={:.3} PROCESS_RSS_KIB={:?}",
            fixture.initial_rows,
            bytes,
            bytes as f64 / count as f64,
            elapsed.as_secs_f64() * 1000.0,
            rss_kib
        );
    }
}

#[test]
fn cont195_incremental_wal_size_is_independent_of_unchanged_relation_rows() {
    let small = seed("cont195-wal-small", 64);
    let large = seed("cont195-wal-large", 4096);
    let wal_bytes = |fixture: &Fixture| {
        fs::metadata(current_file(&fixture.directory, "causal-", ".cfna"))
            .unwrap()
            .len()
    };
    let small_bytes = wal_bytes(&small);
    let large_bytes = wal_bytes(&large);
    assert!(
        large_bytes <= small_bytes + 512 && large_bytes < 4096,
        "sparse physical WAL must not serialize unchanged rows: small={small_bytes}, large={large_bytes}"
    );
    assert_recovered(&small);
    assert_recovered(&large);
}
