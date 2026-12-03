use cfmd::{CfmdEntity, CommitOutcome, full::Database as Database, Id, Object, OwnedMany, Schema, Storage};
use cfmd::__private::{RowCodec, TransactionId};

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont518.owned.item", authoritative)]
struct Item518 {
    #[cfmd(id)] id: Id<Item518>,
    name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "cont518.owned.owner", authoritative)]
struct Owner518 {
    #[cfmd(id)] id: Id<Owner518>,
    #[cfmd(orphan = "delete")]
    children: OwnedMany<Item518>,
}

#[test]
fn rowless_handoff_of_old_ownership_cascade_uses_exact_sparse_effect() {
    let path = std::env::temp_dir().join(format!(
        "cfmd-cont518-owned-{}", std::process::id(),
    ));
    let _ = std::fs::remove_dir_all(&path);
    let schema = Schema::builder().object::<Item518>().object::<Owner518>()
        .build().unwrap();
    let full = Database::builder(&path).storage(Storage::Directory)
        .schema(schema).create().unwrap();
    let item = Item518 { id: Id::new(1), name: String::from("owned") };
    let owner = Owner518 { id: Id::new(10), children: OwnedMany::empty() };
    let mut seed = full.plan().unwrap();
    seed.create_object(Item518::relation_id(), item.clone().into_row()).unwrap();
    seed.create_object(Owner518::relation_id(), owner.clone().into_row()).unwrap();
    full.commit_plan(&seed, TransactionId::new(518_101)).unwrap();
    drop(seed);
    let edge = Owner518::many_fields()[0].relation();
    let mut attach = full.plan().unwrap();
    let edge_row = attach.relationship_row(edge, 10, 1).unwrap();
    attach.attach_relationship(edge, edge_row).unwrap();
    full.commit_plan(&attach, TransactionId::new(518_102)).unwrap();
    drop(attach);
    let mut deletion = full.plan().unwrap();
    deletion.delete_object(Owner518::relation_id(), owner.into_row()).unwrap();
    full.checkpoint_for_source_handoff470().unwrap();
    let rowless = full.into_source_native_authority470().unwrap();
    assert!(matches!(rowless.commit_plan(&deletion, TransactionId::new(518_103))
        .unwrap(), CommitOutcome::Committed { .. }));
    assert!(rowless.objects::<Owner518>().unwrap().get(Id::new(10)).unwrap().is_none());
    assert!(rowless.objects::<Item518>().unwrap().get(Id::new(1)).unwrap().is_none());
    assert!(matches!(rowless.commit_plan(&deletion, TransactionId::new(518_103))
        .unwrap(), CommitOutcome::AlreadyCommitted { .. }));
    rowless.checkpoint_source_native466().unwrap();
    drop(rowless);
    let reopened = cfmd::native::builder(&path).storage(cfmd::Storage::Directory).open().unwrap();
    assert!(reopened.objects::<Item518>().unwrap().get(Id::new(1)).unwrap().is_none());
    drop(reopened);
    std::fs::remove_dir_all(path).unwrap();
}
