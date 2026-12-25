use cfmd::__private::TransactionId;
use cfmd::{CfmdEntity, CfmdSchema, CommitOutcome, EntitySet, Id, Many, OwnedMany, Ref, Storage};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont941.leaf", authoritative)]
struct Leaf941 {
    #[cfmd(id)]
    id: Id<Leaf941>,
    value: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont941.branch", authoritative)]
struct Branch941 {
    #[cfmd(id)]
    id: Id<Branch941>,
    #[cfmd(orphan = "delete")]
    leaves: OwnedMany<Leaf941>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont941.root", authoritative)]
struct Root941 {
    #[cfmd(id)]
    id: Id<Root941>,
    #[cfmd(orphan = "delete")]
    branches: OwnedMany<Branch941>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont941.nonowning", authoritative)]
struct Nonowning941 {
    #[cfmd(id)]
    id: Id<Nonowning941>,
    children: Many<Leaf941>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont941.reference-parent", authoritative)]
struct ReferenceParent941 {
    #[cfmd(id)]
    id: Id<ReferenceParent941>,
    primary: Ref<Leaf941>,
    children: Many<Leaf941>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont941.forward-owner", authoritative)]
struct ForwardOwner941 {
    #[cfmd(id)]
    id: Id<ForwardOwner941>,
    favorite: Ref<Leaf941>,
    #[cfmd(orphan = "delete")]
    children: OwnedMany<Leaf941>,
}

#[derive(CfmdSchema)]
struct Model941 {
    roots: EntitySet<Root941>,
    branches: EntitySet<Branch941>,
    leaves: EntitySet<Leaf941>,
    nonowning: EntitySet<Nonowning941>,
    referencing: EntitySet<ReferenceParent941>,
    forward_owners: EntitySet<ForwardOwner941>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont942.node", authoritative)]
struct Node942 {
    #[cfmd(id)]
    id: Id<Node942>,
    peer: Ref<Node942>,
    children: Many<Node942>,
}

#[derive(CfmdSchema)]
struct Model942 {
    nodes: EntitySet<Node942>,
}

#[test]
fn mutually_referencing_newborns_commit_as_one_graph() {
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
            .with_idempotency_key(TransactionId::new(942_004))
            .unwrap();
        context
            .add(Node942 {
                id: Id::new(1),
                peer: Ref::new(Id::new(2)),
                children: Many::new([Node942 {
                    id: Id::new(2),
                    peer: Ref::new(Id::new(1)),
                    children: Many::empty(),
                }]),
            })
            .unwrap();
        assert!(matches!(
            context.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        assert_eq!(
            db.snapshot()
                .unwrap()
                .native_history528()
                .unwrap()
                .entries()
                .len(),
            1
        );
        let parent = db
            .context::<Model942>()
            .unwrap()
            .nodes
            .require(Id::new(1))
            .unwrap();
        assert_eq!(parent.peer.load().unwrap().id.raw(), 2);
        assert_eq!(
            parent.children.load().unwrap()[0]
                .peer
                .load()
                .unwrap()
                .id
                .raw(),
            1
        );
        drop(parent);
        drop(context);
        drop(db);
        let opened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let node = opened
            .context::<Model942>()
            .unwrap()
            .nodes
            .require(Id::new(2))
            .unwrap();
        assert_eq!(node.peer.load().unwrap().id.raw(), 1);
        drop(node);
        drop(opened);
        cleanup(&path, storage);
    }
}

fn path() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    std::env::temp_dir().join(format!(
        "cfmd-cont941-{}-{}",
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
fn derived_nested_owned_graph_is_one_native_commit_and_survives_cold_open() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = cfmd::native::builder(&path)
            .storage(storage)
            .schema(Model941::definition().unwrap())
            .create()
            .unwrap();
        let context = db
            .context::<Model941>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(941_001))
            .unwrap();
        let root = Root941 {
            id: Id::new(10),
            branches: OwnedMany::new([Branch941 {
                id: Id::new(20),
                leaves: OwnedMany::new([
                    Leaf941 {
                        id: Id::new(30),
                        value: 100,
                    },
                    Leaf941 {
                        id: Id::new(31),
                        value: 200,
                    },
                ]),
            }]),
        };
        context.add(root).unwrap();
        assert!(matches!(
            context.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        assert_eq!(
            db.snapshot()
                .unwrap()
                .native_history528()
                .unwrap()
                .entries()
                .len(),
            1
        );
        let pinned = db.snapshot().unwrap().detach_source_native468().unwrap();
        let parent = pinned
            .source_objects469::<Root941>()
            .unwrap()
            .get(Id::new(10))
            .unwrap()
            .unwrap()
            .into_value();
        let branch = parent.branches.query().unwrap().one().unwrap();
        assert_eq!(branch.id.raw(), 20);
        assert_eq!(branch.leaves.query().unwrap().count().unwrap(), 2);
        drop(pinned);
        drop(context);
        drop(db);
        let opened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let parent = opened
            .context::<Model941>()
            .unwrap()
            .roots
            .require(Id::new(10))
            .unwrap();
        let leaf_values = parent.branches.load().unwrap()[0]
            .leaves
            .load()
            .unwrap()
            .into_iter()
            .map(|leaf| leaf.value)
            .collect::<Vec<_>>();
        assert_eq!(leaf_values, [100, 200]);
        assert_eq!(
            opened
                .snapshot()
                .unwrap()
                .native_history528()
                .unwrap()
                .entries()
                .len(),
            1
        );
        drop(opened);
        cleanup(&path, storage);
    }
}

#[test]
fn generated_nonowning_newborn_graph_stages_in_one_wal() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = cfmd::native::builder(&path)
            .storage(storage)
            .schema(Model941::definition().unwrap())
            .create()
            .unwrap();
        let context = db
            .context::<Model941>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(941_002))
            .unwrap();
        context
            .add(Nonowning941 {
                id: Id::new(40),
                children: Many::new([Leaf941 {
                    id: Id::new(41),
                    value: 12,
                }]),
            })
            .unwrap();
        assert!(matches!(
            context.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        assert_eq!(
            db.snapshot()
                .unwrap()
                .native_history528()
                .unwrap()
                .entries()
                .len(),
            1
        );
        let pinned = db.snapshot().unwrap().detach_source_native468().unwrap();
        let owner = pinned
            .source_objects469::<Nonowning941>()
            .unwrap()
            .get(Id::new(40))
            .unwrap()
            .unwrap()
            .into_value();
        assert_eq!(owner.children.query().unwrap().one().unwrap().value, 12);
        drop(pinned);
        drop(context);
        drop(db);
        let opened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let owner = opened
            .context::<Model941>()
            .unwrap()
            .nonowning
            .require(Id::new(40))
            .unwrap();
        assert_eq!(owner.children.load().unwrap()[0].value, 12);
        drop(opened);
        cleanup(&path, storage);
    }
}

#[test]
fn rejected_conflicting_nested_graph_does_not_modify_staged_native_owner() {
    let path = path();
    let db = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(Model941::definition().unwrap())
        .create()
        .unwrap();
    let context = db
        .context::<Model941>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(941_003))
        .unwrap();
    context
        .add(Root941 {
            id: Id::new(100),
            branches: OwnedMany::new([Branch941 {
                id: Id::new(101),
                leaves: OwnedMany::new([Leaf941 {
                    id: Id::new(102),
                    value: 1,
                }]),
            }]),
        })
        .unwrap();
    assert!(
        context
            .add(Root941 {
                id: Id::new(200),
                branches: OwnedMany::new([Branch941 {
                    id: Id::new(201),
                    leaves: OwnedMany::new([Leaf941 {
                        id: Id::new(102),
                        value: 999
                    },])
                },])
            })
            .is_err()
    );
    assert!(matches!(
        context.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    drop(context);
    let pinned = db.snapshot().unwrap().detach_source_native468().unwrap();
    assert_eq!(
        pinned
            .source_objects469::<Root941>()
            .unwrap()
            .query()
            .unwrap()
            .count()
            .unwrap(),
        1
    );
    assert_eq!(
        pinned
            .source_objects469::<Leaf941>()
            .unwrap()
            .query()
            .unwrap()
            .one()
            .unwrap()
            .value,
        1
    );
    assert!(
        pinned
            .source_objects469::<Root941>()
            .unwrap()
            .get(Id::new(200))
            .unwrap()
            .is_none()
    );
    drop(pinned);
    drop(db);
    cleanup(&path, Storage::Directory);
}

#[test]
fn generated_native_graph_and_reference_to_existing_target_share_one_commit() {
    let path = path();
    let db = cfmd::native::builder(&path)
        .storage(Storage::SingleFile)
        .schema(Model941::definition().unwrap())
        .create()
        .unwrap();
    let first = db
        .context::<Model941>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(941_004))
        .unwrap();
    first
        .add(Leaf941 {
            id: Id::new(400),
            value: 5,
        })
        .unwrap();
    first.commit().unwrap();
    drop(first);
    let next = db
        .context::<Model941>()
        .unwrap()
        .with_idempotency_key(TransactionId::new(941_005))
        .unwrap();
    next.add(ReferenceParent941 {
        id: Id::new(401),
        primary: Ref::new(Id::new(400)),
        children: Many::new([Leaf941 {
            id: Id::new(402),
            value: 15,
        }]),
    })
    .unwrap();
    assert!(matches!(
        next.commit().unwrap(),
        CommitOutcome::Committed { .. }
    ));
    let pinned = db.snapshot().unwrap().detach_source_native468().unwrap();
    let owner = pinned
        .source_objects469::<ReferenceParent941>()
        .unwrap()
        .get(Id::new(401))
        .unwrap()
        .unwrap()
        .into_value();
    assert_eq!(owner.primary.query().unwrap().one().unwrap().value, 5);
    assert_eq!(owner.children.query().unwrap().one().unwrap().value, 15);
    assert_eq!(
        db.snapshot()
            .unwrap()
            .native_history528()
            .unwrap()
            .entries()
            .len(),
        2
    );
    drop(pinned);
    drop(next);
    drop(db);
    let opened = cfmd::native::builder(&path)
        .storage(Storage::SingleFile)
        .open()
        .unwrap();
    let owner = opened
        .context::<Model941>()
        .unwrap()
        .referencing
        .require(Id::new(401))
        .unwrap();
    assert_eq!(owner.primary.load().unwrap().value, 5);
    assert_eq!(owner.children.load().unwrap()[0].value, 15);
    drop(opened);
    cleanup(&path, Storage::SingleFile);
}

#[test]
fn forward_ref_to_later_child_has_exact_two_phase_certificate() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = cfmd::native::builder(&path)
            .storage(storage)
            .schema(Model941::definition().unwrap())
            .create()
            .unwrap();
        let context = db
            .context::<Model941>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(942_001))
            .unwrap();
        context
            .add(ForwardOwner941 {
                id: Id::new(600),
                favorite: Ref::new(Id::new(601)),
                children: OwnedMany::new([Leaf941 {
                    id: Id::new(601),
                    value: 9,
                }]),
            })
            .unwrap();
        assert!(matches!(
            context.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        assert_eq!(
            db.snapshot()
                .unwrap()
                .native_history528()
                .unwrap()
                .entries()
                .len(),
            1
        );
        let pinned = db.snapshot().unwrap().detach_source_native468().unwrap();
        let parent = pinned
            .source_objects469::<ForwardOwner941>()
            .unwrap()
            .get(Id::new(600))
            .unwrap()
            .unwrap()
            .into_value();
        assert_eq!(parent.favorite.query().unwrap().one().unwrap().value, 9);
        assert_eq!(parent.children.query().unwrap().one().unwrap().value, 9);
        assert_eq!(
            parent
                .children
                .where_(|child| child.value().eq(9))
                .unwrap()
                .count()
                .unwrap(),
            1
        );
        drop(pinned);
        drop(context);
        drop(db);
        let reopened = cfmd::native::builder(&path)
            .storage(storage)
            .open()
            .unwrap();
        let parent = reopened
            .context::<Model941>()
            .unwrap()
            .forward_owners
            .require(Id::new(600))
            .unwrap();
        assert_eq!(parent.favorite.load().unwrap().value, 9);
        assert_eq!(parent.children.load().unwrap()[0].value, 9);
        drop(reopened);
        cleanup(&path, storage);
    }
}

#[test]
fn unresolved_forward_reference_fails_without_partial_birth() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = cfmd::native::builder(&path)
            .storage(storage)
            .schema(Model941::definition().unwrap())
            .create()
            .unwrap();
        let context = db
            .context::<Model941>()
            .unwrap()
            .with_idempotency_key(TransactionId::new(942_002))
            .unwrap();
        assert!(
            context
                .add(ForwardOwner941 {
                    id: Id::new(620),
                    favorite: Ref::new(Id::new(999)),
                    children: OwnedMany::new([Leaf941 {
                        id: Id::new(621),
                        value: 7
                    }]),
                })
                .is_err()
        );
        context
            .add(Leaf941 {
                id: Id::new(622),
                value: 8,
            })
            .unwrap();
        assert!(matches!(
            context.commit().unwrap(),
            CommitOutcome::Committed { .. }
        ));
        let pinned = db.snapshot().unwrap().detach_source_native468().unwrap();
        assert!(
            pinned
                .source_objects469::<ForwardOwner941>()
                .unwrap()
                .get(Id::new(620))
                .unwrap()
                .is_none()
        );
        assert!(
            pinned
                .source_objects469::<Leaf941>()
                .unwrap()
                .get(Id::new(621))
                .unwrap()
                .is_none()
        );
        assert_eq!(
            pinned
                .source_objects469::<Leaf941>()
                .unwrap()
                .get(Id::new(622))
                .unwrap()
                .unwrap()
                .into_value()
                .value,
            8
        );
        drop(pinned);
        drop(context);
        drop(db);
        cleanup(&path, storage);
    }
}

#[test]
fn duplicate_forward_birth_registration_is_atomic_for_direct_plan() {
    let path = path();
    let db = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(Model941::definition().unwrap())
        .create()
        .unwrap();
    let mut plan = db.plan().unwrap();
    assert!(
        plan.create_graph941(ForwardOwner941 {
            id: Id::new(640),
            favorite: Ref::new(Id::new(641)),
            children: OwnedMany::new([
                Leaf941 {
                    id: Id::new(641),
                    value: 1
                },
                Leaf941 {
                    id: Id::new(641),
                    value: 2
                },
            ]),
        })
        .is_err()
    );
    assert!(plan.is_empty484());
    plan.create_graph941(ForwardOwner941 {
        id: Id::new(650),
        favorite: Ref::new(Id::new(651)),
        children: OwnedMany::new([Leaf941 {
            id: Id::new(651),
            value: 4,
        }]),
    })
    .unwrap();
    assert!(matches!(
        db.commit_plan(&plan, TransactionId::new(942_003)).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    let pinned = db.snapshot().unwrap().detach_source_native468().unwrap();
    assert!(
        pinned
            .source_objects469::<ForwardOwner941>()
            .unwrap()
            .get(Id::new(640))
            .unwrap()
            .is_none()
    );
    assert_eq!(
        pinned
            .source_objects469::<ForwardOwner941>()
            .unwrap()
            .get(Id::new(650))
            .unwrap()
            .unwrap()
            .into_value()
            .favorite
            .query()
            .unwrap()
            .one()
            .unwrap()
            .value,
        4
    );
    drop(pinned);
    drop(db);
    cleanup(&path, Storage::Directory);
}

#[test]
fn direct_native_graph_plan_is_atomic_when_a_nested_birth_fails() {
    let path = path();
    let db = cfmd::native::builder(&path)
        .storage(Storage::Directory)
        .schema(Model941::definition().unwrap())
        .create()
        .unwrap();
    let mut plan = db.plan().unwrap();
    assert!(
        plan.create_graph941(Root941 {
            id: Id::new(700),
            branches: OwnedMany::new([Branch941 {
                id: Id::new(701),
                leaves: OwnedMany::new([
                    Leaf941 {
                        id: Id::new(702),
                        value: 10
                    },
                    Leaf941 {
                        id: Id::new(702),
                        value: 20
                    },
                ])
            },]),
        })
        .is_err()
    );
    assert!(plan.is_empty484());
    plan.create_graph941(Leaf941 {
        id: Id::new(703),
        value: 30,
    })
    .unwrap();
    assert!(matches!(
        db.commit_plan(&plan, TransactionId::new(941_007)).unwrap(),
        CommitOutcome::Committed { .. }
    ));
    let pinned = db.snapshot().unwrap().detach_source_native468().unwrap();
    assert!(
        pinned
            .source_objects469::<Root941>()
            .unwrap()
            .get(Id::new(700))
            .unwrap()
            .is_none()
    );
    assert!(
        pinned
            .source_objects469::<Leaf941>()
            .unwrap()
            .get(Id::new(702))
            .unwrap()
            .is_none()
    );
    assert_eq!(
        pinned
            .source_objects469::<Leaf941>()
            .unwrap()
            .get(Id::new(703))
            .unwrap()
            .unwrap()
            .into_value()
            .value,
        30
    );
    drop(pinned);
    drop(db);
    cleanup(&path, Storage::Directory);
}

#[test]
fn provisional_forward_birth_cannot_escape_direct_plan_candidate_or_commit() {
    for storage in [Storage::Directory, Storage::SingleFile] {
        let path = path();
        let db = cfmd::native::builder(&path)
            .storage(storage)
            .schema(Model941::definition().unwrap())
            .create()
            .unwrap();
        let mut plan = db.plan().unwrap();
        plan.reserve_graph_birth942::<Leaf941>(Id::new(990))
            .unwrap();
        plan.create_flat481(ForwardOwner941 {
            id: Id::new(991),
            favorite: Ref::new(Id::new(990)),
            children: OwnedMany::empty(),
        })
        .unwrap();
        assert!(plan.candidate().is_err());
        assert!(db.commit_plan(&plan, TransactionId::new(942_005)).is_err());
        let pinned = db.snapshot().unwrap().detach_source_native468().unwrap();
        assert!(
            pinned
                .source_objects469::<ForwardOwner941>()
                .unwrap()
                .get(Id::new(991))
                .unwrap()
                .is_none()
        );
        assert!(
            pinned
                .source_objects469::<Leaf941>()
                .unwrap()
                .get(Id::new(990))
                .unwrap()
                .is_none()
        );
        drop(pinned);
        drop(plan);
        drop(db);
        cleanup(&path, storage);
    }
}
