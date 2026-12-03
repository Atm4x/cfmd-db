use cfmd_runtime::{Database,EquivalenceId,PrimitiveEquivalence,RelationId,RelationSchema,Schema,TransactionId,Type,Value};
use std::{env,fs,time::Instant};
fn main()->Result<(),Box<dyn std::error::Error>>{
    let a=env::args().collect::<Vec<_>>();
    let path=&a[1];let n:usize=a[2].parse()?;let commits:usize=a[3].parse()?;
    if commits==0 || commits>n {return Err("invalid commits".into());}
    let _=fs::remove_file(path);
    let (users,orders,eq)=(RelationId::new(50101),RelationId::new(50102),EquivalenceId::new(50103));
    let schema=Schema::builder().equivalence(eq,PrimitiveEquivalence::I64Exact)
        .relation(RelationSchema::bag(users,[Type::i64(),Type::i64()],[eq,eq]))
        .relation(RelationSchema::bag(orders,[Type::i64(),Type::i64()],[eq,eq])).build()?;
    let t=Instant::now();let db=Database::create(path,schema)?;
    println!("CREATE_MS={:.4}",t.elapsed().as_secs_f64()*1000.);
    let t=Instant::now();
    for i in 0..commits {
        let lo=i*n/commits;let hi=(i+1)*n/commits;
        let mut p=db.plan()?;
        for j in lo..hi {
            let x=(j+1) as i64;
            p.insert(users,vec![Value::I64(x),Value::I64(x%100)]);
            p.insert(orders,vec![Value::I64(x),Value::I64(x%13)]);
        }
        let st=Instant::now();db.commit_plan(&p,TransactionId::new(i as u128+1))?;
        println!("COMMIT,{i},{:.6}",st.elapsed().as_secs_f64()*1000.);
    }
    println!("INSERT_TOTAL_MS={:.3}",t.elapsed().as_secs_f64()*1000.);
    println!("FILE_BYTES={}",fs::metadata(path)?.len());
    Ok(())
}
