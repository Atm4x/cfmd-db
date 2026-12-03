use cfmd::{CfmdEntity,CfmdSchema,Database,EntitySet,Id,Storage};
#[derive(Debug,Clone,CfmdEntity)]
#[cfmd(key="cont1051.bench.item", authoritative)]
struct Item { #[cfmd(id)] id: Id<Item>, value: i64 }
#[derive(CfmdSchema)]
struct Model { items: EntitySet<Item> }
fn main()->Result<(),Box<dyn std::error::Error>>{
    let mut args=std::env::args().skip(1);
    let path=args.next().ok_or("missing database path")?;
    let expected=args.next().ok_or("missing expected row count")?.parse::<usize>()?;
    assert!(args.next().is_none()&&(1..=1_000_000).contains(&expected));
    let db=Database::builder(path).storage(Storage::SingleFile).open()?;
    let context=db.context::<Model>()?;
    let mut items=context.items.all()?;
    assert_eq!(items.len(),expected);
    items.sort_unstable_by_key(|item|item.id.raw());
    for (index,row) in items.iter().enumerate(){
        let id=(index+1) as u128;
        assert_eq!(row.id.raw(),id,"wrong, missing, or repeated ID");
        assert_eq!(row.value,(id%64) as i64,"wrong raw value for ID {id}");
    }
    println!("EXHAUSTIVE_EXACT_PUBLIC_SCALAR,{}",items.len());
    Ok(())
}
