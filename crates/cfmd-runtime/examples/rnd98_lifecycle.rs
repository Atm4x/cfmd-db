use std::{env,fs,time::Instant};
use cfmd_runtime::{Database,EquivalenceId,PrimitiveEquivalence,Query,RelationId,RelationSchema,Schema,TransactionId,Type,Value};
fn ms(t:Instant)->f64 {t.elapsed().as_secs_f64()*1000.0}
fn main()->Result<(),Box<dyn std::error::Error>>{
    let args:Vec<_>=env::args().collect();
    let path=args.get(1).ok_or("path")?;
    let n:usize=args.get(2).ok_or("N")?.parse()?;
    let batch:usize=args.get(3).ok_or("BATCH")?.parse()?;
    if n<4||batch==0 {return Err("invalid n/batch".into())}
    let _=fs::remove_file(path);
    let users=RelationId::new(50101);let orders=RelationId::new(50102);let eq=EquivalenceId::new(50103);
    let schema=Schema::builder().equivalence(eq,PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(users,[Type::i64(),Type::i64()],[eq,eq]))
        .relation(RelationSchema::bag(orders,[Type::i64(),Type::i64()],[eq,eq])).build()?;
    let t=Instant::now();let db=Database::create(path,schema)?;
    println!("CREATE_MS={:.3}",ms(t));
    let t=Instant::now();let mut id=1;
    for start in (0..n).step_by(batch) {
        let mut p=db.plan()?;
        for j in start..(start+batch).min(n){let v=i64::try_from(j+1)?;
            p.insert(users,vec![Value::I64(v),Value::I64(v%100)]);
            p.insert(orders,vec![Value::I64(v),Value::I64(v%13)]);
        }
        db.commit_plan(&p,TransactionId::new(id))?;id+=1;
    }
    println!("INSERT_MS={:.3} COMMITS={} N={n}",ms(t),id-1);
    let target=i64::try_from(n/2)?;
    let mut p=db.plan()?;p.remove(users,vec![Value::I64(target),Value::I64(target%100)]);
    p.insert(users,vec![Value::I64(target),Value::I64(99)]);
    let t=Instant::now();db.commit_plan(&p,TransactionId::new(id))?;id+=1;
    println!("UPDATE_AS_REMOVE_PLUS_INSERT_MS={:.3}",ms(t));
    let mut p=db.plan()?;p.remove(orders,vec![Value::I64(target),Value::I64(target%13)]);
    let t=Instant::now();db.commit_plan(&p,TransactionId::new(id))?;
    println!("DELETE_MS={:.3}",ms(t));
    drop(db);
    let t=Instant::now();let db=Database::open(path)?;
    println!("REOPEN_MS={:.3} REV={}",ms(t),db.current_revision()?.raw());
    let t=Instant::now();let v=db.snapshot()?.execute(&Query::scan(users).filter_eq(0,Value::I64(target),eq))?;
    println!("FIRST_POINT_MS={:.3} ROWS={}",ms(t),v.rows().len());
    if v.rows().len()!=1{return Err("update not visible".into());}
    let t=Instant::now();let v=db.snapshot()?.execute(&Query::scan(orders).filter_eq(0,Value::I64(target),eq))?;
    println!("DELETE_CHECK_MS={:.3} ROWS={}",ms(t),v.rows().len());
    if !v.rows().is_empty(){return Err("delete not visible".into());}
    println!("FILE_BYTES={}",fs::metadata(path)?.len());Ok(())
}
