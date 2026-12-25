use std::sync::atomic::{AtomicU64, Ordering};

use cfmd::__private::TransactionId;
use cfmd::{
    CfmdEntity, CfmdSchema, Database, EntitySet, ErrorKind, Id, Object, Permission, PermissionSet,
    PrincipalId, Session, Storage,
};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont940.native.object", authoritative)]
struct Record940 {
    #[cfmd(id)]
    id: Id<Record940>,
    score: i64,
    label: String,
}

#[derive(CfmdSchema)]
struct Model940 {
    records: EntitySet<Record940>,
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont940-native-object-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

#[test]
fn carrier_native_object_top_bottom_projection_distinct_and_cold_open() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db: Database = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<Model940>()
            .unwrap();
        let born = db
            .context::<Model940>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(940_100))
            .unwrap();
        for (id, score, label) in [(1, 7, "a"), (2, 9, "b"), (3, 9, "b"), (4, 2, "c")] {
            born.add(Record940 {
                id: Id::new(id),
                score,
                label: label.to_owned(),
            })
            .unwrap();
        }
        born.commit().unwrap();
        drop(born);
        let native_plan: cfmd::Plan = db.plan().unwrap();
        assert_eq!(
            native_plan.source_revision(),
            db.snapshot().unwrap().revision()
        );
        drop(native_plan);
        let pinned = db.snapshot().unwrap();
        let query: cfmd::ObjectQuery<Record940> =
            pinned.objects::<Record940>().unwrap().query().unwrap();
        let top = query.clone().top(1, |r| r.score()).all().unwrap();
        assert_eq!(top.len(), 2, "Top must include tied scores");
        assert!(top.iter().all(|r| r.score == 9));
        let bottom = query.clone().bottom(1, |r| r.score()).one().unwrap();
        assert_eq!(bottom.score, 2);
        let labels = query.clone().select(|r| r.label());
        assert_eq!(labels.count().unwrap(), 4);
        assert_eq!(labels.clone().distinct().count().unwrap(), 3);
        let mut unique = labels.distinct().all().unwrap();
        unique.sort();
        assert_eq!(unique, vec!["a".to_owned(), "b".to_owned(), "c".to_owned()]);
        assert_eq!(
            query
                .clone()
                .where_(|r| r.score().eq(7))
                .select(|r| (r.id(), r.score()))
                .one()
                .unwrap()
                .1,
            7
        );
        assert_eq!(
            query
                .clone()
                .select(|r| r.score())
                .one_or_none()
                .unwrap_err()
                .kind(),
            ErrorKind::Cardinality
        );
        let later = db
            .context::<Model940>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(940_101))
            .unwrap();
        later
            .add(Record940 {
                id: Id::new(5),
                score: 50,
                label: "d".into(),
            })
            .unwrap();
        later.commit().unwrap();
        assert_eq!(
            query.top(1, |r| r.score()).all().unwrap().len(),
            2,
            "Pinned Physical/B1 view must remain immutable after commit"
        );
        drop(later);
        drop(pinned);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        assert_eq!(
            reopened
                .objects::<Record940>()
                .unwrap()
                .query()
                .unwrap()
                .top(1, |r| r.score())
                .one()
                .unwrap()
                .score,
            50
        );
        let allowed = Session::new(
            PrincipalId::new(940),
            PermissionSet::new()
                .with(Permission::ModelRead)
                .with(Permission::ReadRelation(Record940::relation_id())),
        );
        let limited = reopened.session(allowed.clone()).snapshot().unwrap();
        let query = limited
            .objects::<Record940>()
            .unwrap()
            .query()
            .unwrap()
            .select(|r| r.score());
        assert_eq!(query.all().unwrap().len(), 5);
        allowed.revoke().unwrap();
        assert!(
            query.all().is_err(),
            "Authorization must be checked when executing detached query"
        );
        drop(query);
        drop(limited);
        drop(reopened);
        match storage {
            Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
            Storage::SingleFile => {
                std::fs::remove_file(&path).unwrap();
                let wal = path.with_extension("cfmw");
                if wal.exists() {
                    std::fs::remove_file(wal).unwrap();
                }
            }
            Storage::Auto => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, CfmdEntity)]
#[cfmd(key = "cont940.native.metric", authoritative)]
struct Metric940 {
    #[cfmd(id)]
    id: Id<Metric940>,
    category: String,
    amount: f64,
}

#[derive(CfmdSchema)]
struct MetricModel940 {
    metrics: EntitySet<Metric940>,
}

#[test]
fn carrier_native_object_group_count_and_exact_sum_are_source_pinned() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = Database::builder(&path)
            .storage(storage)
            .create_authoritative::<MetricModel940>()
            .unwrap();
        let write = db
            .context::<MetricModel940>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(940_500))
            .unwrap();
        for (id, category, amount) in [(1, "a", 2.0), (2, "a", 3.0), (3, "b", 10.0)] {
            write
                .add(Metric940 {
                    id: Id::new(id),
                    category: category.into(),
                    amount,
                })
                .unwrap();
        }
        write.commit().unwrap();
        drop(write);
        let pinned = db.snapshot().unwrap();
        let query = pinned.objects::<Metric940>().unwrap().query().unwrap();
        let mut grouped_counts = query
            .clone()
            .group_by(|m| m.category())
            .count()
            .all()
            .unwrap();
        grouped_counts.sort();
        assert_eq!(grouped_counts, vec![("a".into(), 2), ("b".into(), 1)]);
        let mut grouped_sums = query
            .clone()
            .group_by(|m| m.category())
            .sum(|m| m.amount())
            .all()
            .unwrap();
        grouped_sums.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(grouped_sums, vec![("a".into(), 5.0), ("b".into(), 10.0)]);
        assert_eq!(
            query
                .clone()
                .group_by(|m| m.category())
                .count()
                .top(1)
                .all()
                .unwrap(),
            vec![("a".into(), 2)]
        );
        let another = db
            .context::<MetricModel940>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(940_501))
            .unwrap();
        another
            .add(Metric940 {
                id: Id::new(4),
                category: "b".into(),
                amount: 1.0,
            })
            .unwrap();
        another.commit().unwrap();
        assert_eq!(
            query
                .group_by(|m| m.category())
                .count()
                .top(1)
                .all()
                .unwrap(),
            vec![("a".into(), 2)]
        );
        drop(another);
        drop(pinned);
        drop(db);
        let reopened = Database::builder(&path).storage(storage).open().unwrap();
        let mut counts = reopened
            .objects::<Metric940>()
            .unwrap()
            .query()
            .unwrap()
            .group_by(|m| m.category())
            .count()
            .all()
            .unwrap();
        counts.sort();
        assert_eq!(counts, vec![("a".into(), 2), ("b".into(), 2)]);
        drop(reopened);
        match storage {
            Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
            Storage::SingleFile => {
                std::fs::remove_file(&path).unwrap();
                let wal = path.with_extension("cfmw");
                if wal.exists() {
                    std::fs::remove_file(wal).unwrap();
                }
            }
            Storage::Auto => unreachable!(),
        }
    }
}
