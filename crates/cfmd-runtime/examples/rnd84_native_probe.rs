use cfmd_runtime::{Database, EquivalenceId, Query, RelationId, Value};
use std::{env, error::Error, hint::black_box, time::Instant};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    let path = args.get(1).ok_or("usage: rnd84_native_probe <database> [point|join|all] [iterations]")?;
    let mode = args.get(2).map(String::as_str).unwrap_or("all");
    let iterations = args.get(3).and_then(|x| x.parse::<usize>().ok()).unwrap_or(40);
    let t = Instant::now();
    let db = Database::open(path)?;
    println!("OPEN ms={:.3} revision={}",t.elapsed().as_secs_f64()*1000.0,db.current_revision()?.raw());
    let snap = db.snapshot()?;
    let users = RelationId::new(50101);
    let orders = RelationId::new(50102);
    let eq = EquivalenceId::new(50103);
    if mode=="all" || mode=="point" {
        let start = Instant::now();
        let first = snap.execute(&Query::scan(users).filter_eq(0,Value::I64(1),eq).filter_eq(1,Value::I64(1),eq))?;
        if first.rows().len()!=1 { return Err("first point incorrect".into()); }
        println!("FIRST_POINT ms={:.3} rows={}",start.elapsed().as_secs_f64()*1000.0,first.rows().len());
        drop(first);
        let mut hits=0usize;
        let mut misses=0usize;
        let t=Instant::now();
        for i in 0..iterations {
            let id=1+((i as u64 * 7919)%100000) as i64;
            let a=snap.execute(&Query::scan(users).filter_eq(0,Value::I64(id),eq).filter_eq(1,Value::I64(id%100),eq))?;
            if a.rows().len()!=1 {return Err(format!("true predicate incorrect for {id}").into());}
            hits+=black_box(a.rows().len());
            let b=snap.execute(&Query::scan(users).filter_eq(0,Value::I64(id),eq).filter_eq(1,Value::I64((id+1)%100),eq))?;
            if !b.rows().is_empty(){return Err(format!("false predicate incorrect for {id}").into());}
            misses+=1;
        }
        println!("CONJUNCTION loops={iterations} true={hits} false={misses} elapsed_ms={:.3} avg_ms_per_request={:.5}", t.elapsed().as_secs_f64()*1000.0, t.elapsed().as_secs_f64()*1000.0/(iterations*2) as f64);
    }
    if mode=="all" || mode=="join" {
        let t=Instant::now();
        let joined=snap.execute(&Query::scan(users).join_eq(Query::scan(orders),0,0,eq))?;
        if joined.rows().len()!=100000{return Err("join row count mismatch".into());}
        println!("JOIN_MATERIALIZED rows={} elapsed_ms={:.3}",joined.rows().len(),t.elapsed().as_secs_f64()*1000.0);
        black_box(joined.rows());
    }
    Ok(())
}
