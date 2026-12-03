use cfmd::{CommitOutcome,Database,ExactRelationMutation,Schema,Storage,TransactionId};
use cfmd::dynamic::{EquivalenceId,PrimitiveEquivalence,Query,RelationId,RelationSchema,Type,Value};
use std::time::Instant;

const L:RelationId=RelationId::new(1061101);
const R:RelationId=RelationId::new(1061102);
const TEXT_EQ:EquivalenceId=EquivalenceId::new(1061103);
const INT_EQ:EquivalenceId=EquivalenceId::new(1061104);
fn row(g:u64, upper:bool, value:u64)->Vec<Value>{vec![Value::Text(format!("{}{g}",if upper{'K'}else{'k'})),Value::I64(value as i64)]}
use std::io::Write;
fn event(k:&str,p:&str){println!("EVENT,{k},{p}");std::io::stdout().flush().unwrap();}
fn check(db:&Database,q:Query,name:&str,v:u64)->Result<(),Box<dyn std::error::Error>>{
    event("begin",name);
    let r=db.snapshot()?.execute(&q.count(INT_EQ))?;
    assert_eq!(r.rows(),&[vec![Value::I64(v as i64)]]);
    println!("MASS,{name},{v}");
    event("end",name);Ok(())
}
fn commit(db:&Database,tx:u128,mutations:&[ExactRelationMutation])->Result<(),Box<dyn std::error::Error>>{
 let outcome=db.commit_exact_source_native466(TransactionId::new(tx),&db.source_epoch466()?,mutations)?;
 assert!(matches!(outcome,CommitOutcome::Committed{..}),"{outcome:?}");Ok(())
}
fn main()->Result<(),Box<dyn std::error::Error>>{
    let args:Vec<_>=std::env::args().collect();let mode=&args[1];let path=&args[2];let n=args[3].parse::<u64>()?;
    assert!((4..=1_000_000).contains(&n) && n%4==0);
    let started=Instant::now();
    let db;
    if mode=="seed"{
        event("begin","create");
        let s=Schema::builder().equivalence(TEXT_EQ,PrimitiveEquivalence::TextAsciiCaseInsensitive)
            .equivalence(INT_EQ,PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::bag(L,[Type::text(),Type::i64()],[TEXT_EQ,INT_EQ]))
            .relation(RelationSchema::bag(R,[Type::text(),Type::i64()],[TEXT_EQ,INT_EQ])).build()?;
        db=Database::builder(path).storage(Storage::SingleFile).schema(s).create()?;
        event("end","create");event("begin","seed");
        let mut tx=1u128;
        for first in (0..n/4).step_by(32){
            let mut l=Vec::new();let mut r=Vec::new();
            for g in first..(first+32).min(n/4){
                l.extend([row(g,true,2*g),row(g,false,2*g),row(g,true,2*g+1),row(g,false,2*g+1)]);
                if g%4!=3 {r.extend([row(g,true,g),row(g,false,g)]);}
            }
            commit(&db,tx,&[ExactRelationMutation{relation:L,inserted:l,removed:vec![]},
                ExactRelationMutation{relation:R,inserted:r,removed:vec![]}])?;tx+=1;
            if tx%512==0 {println!("PROGRESS,{tx},{first}");}
        }
        event("end","seed");println!("RECEIPTS,{}",tx-1);
    }else{
        assert_eq!(mode,"reopen");event("begin","reopen");
        db=Database::builder(path).storage(Storage::SingleFile).open()?;
        event("end","reopen");
    }
    event("begin","steady");std::thread::sleep(std::time::Duration::from_millis(100));event("end","steady");
    let g=n/4;let miss=g/4;let hit=g-miss;
    let l=Query::scan(L);let r=Query::scan(R);
    check(&db,l.clone(),"left",n)?;check(&db,r.clone(),"right",hit*2)?;
    check(&db,l.clone().join_eq(r.clone(),0,0,TEXT_EQ),"join",hit*8)?;
    check(&db,l.anti_join(r,0,0,TEXT_EQ),"anti",miss*4)?;
    println!("COUNT,{n}");
    drop(db);println!("COMPLETE,{n},{}",started.elapsed().as_nanos());Ok(())
}
