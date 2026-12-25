use cfmd::__private::TransactionId;
use cfmd::{CfmdEntity, CfmdSchema, CommitOutcome, EntitySet, Id, Many, Ref, Storage};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont942.speculative.target", authoritative)]
struct Target942 {
    #[cfmd(id)]
    id: Id<Target942>,
    score: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont942.speculative.owner", authoritative)]
struct Owner942 {
    #[cfmd(id)]
    id: Id<Owner942>,
    primary: Ref<Target942>,
    targets: Many<Target942>,
}

#[derive(CfmdSchema)]
struct Model942 {
    targets: EntitySet<Target942>,
    owners: EntitySet<Owner942>,
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont942-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

fn cleanup(path: &std::path::Path, storage: Storage) {
    match storage {
        Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
        Storage::SingleFile => {
            std::fs::remove_file(path).unwrap();
            let wal = path.with_extension("cfmw");
            if wal.exists() {
                std::fs::remove_file(wal).unwrap();
            }
        }
        Storage::Auto => unreachable!(),
    }
}

#[test]
fn bsp1597_rejected_stage_preserves_accepted_scope_and_published_database() {
    use cfmd::dynamic::Query;
    use cfmd::{ErrorKind, Object};
    for late_refusal in [false, true] {
        let path = path();
        let db = cfmd::Database::builder(&path)
            .storage(Storage::SingleFile)
            .create_authoritative::<Model942>()
            .unwrap();
        let seed = db
            .context::<Model942>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(1602_1))
            .unwrap();
        for id in 1..=4 {
            seed.targets
                .add(Target942 {
                    id: Id::new(id),
                    score: 7,
                })
                .unwrap();
        }
        seed.commit().unwrap();
        drop(seed);
        let original = db.snapshot().unwrap();
        let revision = original.revision();
        let query = Query::scan(Target942::relation_id());
        let initial = original.execute(&query).unwrap().rows().to_vec();
        let mut scope = db.scope488().unwrap();
        scope
            .stage(|draft, prior| {
                assert_eq!(prior.observe489(&query)?.rows(), initial.as_slice());
                draft.set_scalar(Id::<Target942>::new(1), |r| r.score(), 11)?;
                Ok(())
            })
            .unwrap();
        let accepted = scope.read();
        let expected = accepted.execute(&query).unwrap().rows().to_vec();
        let before_len = std::fs::metadata(&path).unwrap().len();
        // Windows holds an exclusive byte-range lock on the live container.
        // On systems supporting a separate read handle, also compare its bytes.
        #[cfg(not(windows))]
        let before = std::fs::read(&path).unwrap();
        let observations = scope.observation_count489();
        let mut escaped = None;
        let mut callback_returned_ok = false;
        let err = scope
            .stage(|draft, prior| {
                assert_eq!(prior.observe489(&query)?.rows(), expected.as_slice());
                escaped = Some(prior.clone());
                let separate = db.snapshot()?;
                assert_eq!(separate.revision(), revision);
                assert_eq!(separate.execute(&query)?.rows(), initial.as_slice());
                draft.set_scalar(Id::<Target942>::new(2), |r| r.score(), 99)?;
                if !late_refusal {
                    return prior.require_flat490::<Target942>(Id::new(1), |row| {
                        assert_eq!(row.unwrap().score, 11);
                        false
                    });
                }
                draft.reserve_graph_birth942(Id::<Target942>::new(5))?;
                callback_returned_ok = true;
                Ok(())
            })
            .unwrap_err();
        assert_eq!(callback_returned_ok, late_refusal);
        assert_eq!(
            err.kind(),
            if late_refusal {
                ErrorKind::InvalidPlan
            } else {
                ErrorKind::TransactionConflict
            }
        );
        assert_eq!(scope.observation_count489(), observations);
        assert_eq!(std::fs::metadata(&path).unwrap().len(), before_len);
        #[cfg(not(windows))]
        assert_eq!(std::fs::read(&path).unwrap(), before);
        let escaped = escaped.unwrap();
        for read in [&accepted, &escaped, &scope.read()] {
            assert_eq!(read.execute(&query).unwrap().rows(), expected.as_slice());
            assert_eq!(
                read.get_flat490::<Target942>(Id::new(2))
                    .unwrap()
                    .unwrap()
                    .score,
                7
            );
        }
        assert_eq!(
            escaped.observe489(&query).unwrap_err().kind(),
            ErrorKind::InvalidPlan
        );
        scope
            .stage(|draft, prior| {
                assert_eq!(prior.observe489(&query)?.rows(), expected.as_slice());
                draft.set_scalar(Id::<Target942>::new(2), |r| r.score(), 22)?;
                Ok(())
            })
            .unwrap();
        assert!(matches!(
            scope.commit(&db, TransactionId::new(1602_2)).unwrap(),
            CommitOutcome::Committed { .. }
        ));
        assert_eq!(original.execute(&query).unwrap().rows(), initial.as_slice());
        assert_eq!(
            accepted.execute(&query).unwrap().rows(),
            expected.as_slice()
        );
        let pinned = db.snapshot().unwrap();
        let committed = pinned.execute(&query).unwrap().rows().to_vec();
        let mut follow = db.scope488().unwrap();
        follow
            .stage(|draft, prior| {
                assert_eq!(prior.observe489(&query)?.rows(), committed.as_slice());
                draft.set_scalar(Id::<Target942>::new(3), |r| r.score(), 33)?;
                Ok(())
            })
            .unwrap();
        assert!(matches!(
            follow.commit(&db, TransactionId::new(1602_3)).unwrap(),
            CommitOutcome::Committed { .. }
        ));
        assert_eq!(pinned.execute(&query).unwrap().rows(), committed.as_slice());
        let final_rows = db
            .snapshot()
            .unwrap()
            .execute(&query)
            .unwrap()
            .rows()
            .to_vec();
        drop((follow, pinned, scope, escaped, accepted, original, db));
        let reopened = cfmd::Database::builder(&path)
            .storage(Storage::SingleFile)
            .open()
            .unwrap();
        assert_eq!(
            reopened.snapshot().unwrap().execute(&query).unwrap().rows(),
            final_rows.as_slice()
        );
        assert_eq!(
            reopened
                .at(revision)
                .unwrap()
                .execute(&query)
                .unwrap()
                .rows(),
            initial.as_slice()
        );
        let read = reopened.scope488().unwrap();
        for (id, score) in [(1, 11), (2, 22), (3, 33), (4, 7)] {
            assert_eq!(
                read.read()
                    .get_flat490::<Target942>(Id::new(id))
                    .unwrap()
                    .unwrap()
                    .score,
                score
            );
        }
        assert!(
            read.read()
                .get_flat490::<Target942>(Id::new(5))
                .unwrap()
                .is_none()
        );
        drop((read, reopened));
        cleanup(&path, Storage::SingleFile);
    }
}

#[test]
fn speculative_ref_and_many_query_evaluate_overlay_not_pinned_source() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = cfmd::native::builder(&path)
            .storage(storage)
            .schema(Model942::definition().unwrap())
            .create()
            .unwrap();
        let context = db
            .context::<Model942>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(942_100))
            .unwrap();
        context
            .add(Owner942 {
                id: Id::new(10),
                primary: Ref::new(Id::new(20)),
                targets: Many::new([Target942 {
                    id: Id::new(20),
                    score: 7,
                }]),
            })
            .unwrap();
        context.commit().unwrap();
        drop(context);
        let pinned = db.snapshot().unwrap().detach_source_native468().unwrap();
        let old = pinned
            .source_objects469::<Owner942>()
            .unwrap()
            .get(Id::new(10))
            .unwrap()
            .unwrap()
            .into_value();
        assert_eq!(old.primary.query().unwrap().one().unwrap().score, 7);
        let mut scope = db.scope488().unwrap();
        scope
            .stage(|plan, _| {
                plan.set_scalar::<Target942, _, _, _>(Id::new(20), |target| target.score(), 9)?;
                Ok(())
            })
            .unwrap();
        let owner = scope
            .get_object492::<Owner942>(Id::new(10))
            .unwrap()
            .unwrap();
        assert_eq!(owner.primary.query().unwrap().one().unwrap().score, 9);
        assert_eq!(
            owner
                .primary
                .query()
                .unwrap()
                .select(|target| target.score())
                .one()
                .unwrap(),
            9
        );
        assert_eq!(
            owner
                .targets
                .query()
                .unwrap()
                .where_(|target| target.score().eq(9))
                .count()
                .unwrap(),
            1
        );
        assert_eq!(
            owner
                .targets
                .where_(|target| target.score().eq(9))
                .unwrap()
                .count()
                .unwrap(),
            1
        );
        assert!(
            owner
                .targets
                .query()
                .unwrap()
                .where_(|target| target.score().eq(7))
                .all()
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            owner
                .targets
                .query()
                .unwrap()
                .select(|target| target.score())
                .one()
                .unwrap(),
            9
        );
        let grouped = owner
            .targets
            .query()
            .unwrap()
            .group_by(|target| target.score())
            .count()
            .all()
            .unwrap();
        assert_eq!(grouped, vec![(9, 1)]);
        assert_eq!(old.primary.query().unwrap().one().unwrap().score, 7);
        scope
            .stage(|_, read| {
                let owner = read.get_object492::<Owner942>(Id::new(10))?.unwrap();
                assert_eq!(owner.primary.query()?.one()?.score, 9);
                assert_eq!(
                    owner
                        .targets
                        .where_(|target| target.score().eq(9))?
                        .count()?,
                    1
                );
                Ok(())
            })
            .unwrap();
        assert!(scope.observation_count489() >= 3);
        assert!(matches!(
            scope.commit(&db, TransactionId::new(942_101)).unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(owner);
        drop(scope);
        drop(old);
        drop(pinned);
        drop(db);
        let reopened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let owner = reopened
            .scope488()
            .unwrap()
            .get_object492::<Owner942>(Id::new(10))
            .unwrap()
            .unwrap();
        assert_eq!(owner.primary.query().unwrap().one().unwrap().score, 9);
        assert_eq!(owner.targets.query().unwrap().one().unwrap().score, 9);
        drop(owner);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn cont1709_exact_typed_scan_count_preserves_stage_pin_and_full_read_permissions() {
    use cfmd::{ErrorKind, Object, Permission, PermissionSet, PrincipalId, Session};
    for store in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = cfmd::native::builder(&path)
            .storage(store)
            .schema(Model942::definition().unwrap())
            .create()
            .unwrap();
        let relation = Target942::relation_id();
        let field = db
            .snapshot()
            .unwrap()
            .schema()
            .unwrap()
            .relation(relation)
            .unwrap()
            .column_ids()[0];
        let partial = PermissionSet::new()
            .with(Permission::ModelRead)
            .with(Permission::ReadField { relation, field });
        let full = PermissionSet::new()
            .with(Permission::ModelRead)
            .with(Permission::ReadRelation(relation));
        let session = Session::new(PrincipalId::new(1709_1), partial.clone());
        let restricted = db.session(session.clone());
        let empty = restricted.context::<Model942>().unwrap();
        assert_eq!(
            empty.targets.count().unwrap_err().kind(),
            ErrorKind::PermissionDenied
        );
        session.refresh_permissions(full.clone()).unwrap();
        assert_eq!(empty.targets.count().unwrap(), 0);
        let mut seed = db.plan().unwrap();
        for id in 1..=64 {
            seed.create_flat481(Target942 {
                id: Id::new(id),
                score: -7,
            })
            .unwrap();
        }
        db.commit_plan(&seed, TransactionId::new(1709_2)).unwrap();
        let before = db.context::<Model942>().unwrap();
        assert_eq!(
            before.targets.count().unwrap(),
            before.targets.all().unwrap().len()
        );
        assert_eq!(before.targets.count().unwrap(), 64);
        let r = restricted.context::<Model942>().unwrap();
        assert_eq!(r.targets.count().unwrap(), 64);
        session.refresh_permissions(partial).unwrap();
        assert_eq!(
            r.targets.count().unwrap_err().kind(),
            ErrorKind::PermissionDenied
        );
        let mut scope = db.scope488().unwrap();
        let pinned = scope.read();
        scope
            .stage(|plan, _| {
                plan.delete_flat481::<Target942>(Id::new(1))?
                    .create_flat481(Target942 {
                        id: Id::new(65),
                        score: 1,
                    })?
                    .create_flat481(Target942 {
                        id: Id::new(66),
                        score: 1,
                    })?;
                Ok(())
            })
            .unwrap();
        let candidate = scope.read();
        assert_eq!(candidate.count_objects530::<Target942>().unwrap(), 65);
        assert_eq!(
            candidate.count_objects530::<Target942>().unwrap(),
            candidate.all_objects530::<Target942>().unwrap().len()
        );
        assert_eq!(pinned.count_objects530::<Target942>().unwrap(), 64);
        let before_observations = scope.observation_count489();
        scope
            .stage(|_, view| {
                assert_eq!(view.count_objects530::<Target942>()?, 65);
                Ok(())
            })
            .unwrap();
        assert_eq!(
            scope.observation_count489(),
            before_observations,
            "ordinary EntitySet count was not a durable observation"
        );
        assert!(matches!(
            scope.commit(&db, TransactionId::new(1709_3)).unwrap(),
            CommitOutcome::Committed { .. }
        ));
        assert_eq!(before.targets.count().unwrap(), 64);
        assert_eq!(
            db.context::<Model942>().unwrap().targets.count().unwrap(),
            65
        );
        drop((empty, r, restricted, seed, pinned, candidate, scope, before));
        drop(db);
        let reopened = cfmd::native::builder(&path).storage(store).open().unwrap();
        assert_eq!(
            reopened
                .context::<Model942>()
                .unwrap()
                .targets
                .count()
                .unwrap(),
            65
        );
        drop(reopened);
        cleanup(&path, store);
    }
}
