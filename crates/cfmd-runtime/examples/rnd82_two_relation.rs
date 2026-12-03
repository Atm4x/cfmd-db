use std::{env,fs,time::Instant};
use cfmd_runtime::{Database,EquivalenceId,PrimitiveEquivalence,Query,RelationId,RelationSchema,Schema,TransactionId,Type,Value};

fn millis(x: Instant) -> f64 { x.elapsed().as_secs_f64()*1000.0 }
fn main() -> Result<(),Box<dyn std::error::Error>> {
    let args:Vec<String>=env::args().collect();
    let n:usize=args.get(1).and_then(|x|x.parse().ok()).unwrap_or(1000);
    let path=args.get(2).map(String::as_str).unwrap_or("/mnt/data/cfmd-bench/test.cfmd");
    let _=fs::remove_file(path);
    let users=RelationId::new(50101);
    let orders=RelationId::new(50102);
    let eq=EquivalenceId::new(50103);
    let schema=Schema::builder()
        .equivalence(eq,PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(users,[Type::i64(),Type::i64()],[eq,eq]))
        .relation(RelationSchema::bag(orders,[Type::i64(),Type::i64()],[eq,eq]))
        .build()?;
    let started=Instant::now();
    let db=Database::create(path,schema)?;
    println!("CREATE n={n} ms={:.3}",millis(started));
    let started=Instant::now();
    let mut commit_id=1;
    for begin in (0..n).step_by(5000) {
        let mut p=db.plan()?;
        for j in begin..(begin+5000).min(n) {
            let id=i64::try_from(j+1)?;
            p.insert(users,vec![Value::I64(id),Value::I64(id%100)]);
            p.insert(orders,vec![Value::I64(id),Value::I64(id%13)]);
        }
        db.commit_plan(&p,TransactionId::new(commit_id))?;
        commit_id+=1;
    }
    println!("INSERT n={n} rows={} ms={:.3}",n*2,millis(started));
    let started=Instant::now();
    let snap=db.snapshot()?;
    let result=snap.execute(&Query::scan(users).filter_eq(0,Value::I64(i64::try_from(n/2+1)?),eq))?;
    println!("POINT_SINGLE ms={:.3} matches={}",millis(started),result.rows().len());
    let started=Instant::now();
    let lookups=if n>=100000 {10} else {25};
    let mut found=0;
    for k in 0..lookups {
        let target=1+((k*7919)%n) as i64;
        let result=snap.execute(&Query::scan(users).filter_eq(0,Value::I64(target),eq))?;
        found+=result.rows().len();
    }
    println!("POINT_MULTI n={lookups} ms={:.3} found={found}",millis(started));
    let started=Instant::now();
    let result=snap.execute(&Query::scan(users).join_eq(Query::scan(orders),0,0,eq))?;
    println!("JOIN n={n} ms={:.3} result={}",millis(started),result.rows().len());
    if result.rows().len()!=n {return Err("JOIN wrong result".into());}
    drop(result);
    let started=Instant::now();
    let result=snap.execute(&Query::scan(users).join_eq(Query::scan(orders),0,0,eq).group_count([1],[eq],eq))?;
    println!("JOIN_GROUP n={n} ms={:.3} groups={}",millis(started),result.rows().len());
    if result.rows().len()!=n.min(100) {return Err("GROUP wrong result".into());}
    drop(result); drop(snap);
    let started=Instant::now();
    drop(db);
    let reopened=Database::open(path)?;
    println!("REOPEN n={n} ms={:.3} revision={}",millis(started),reopened.current_revision()?.raw());
    let started=Instant::now();
    let result=reopened.snapshot()?.execute(&Query::scan(users).filter_eq(0,Value::I64(1),eq))?;
    println!("REOPEN_CHECK ms={:.3} found={}",millis(started),result.rows().len());
    drop(reopened);
    println!("FILE_BYTES {}",fs::metadata(path)?.len());
    Ok(())
}
