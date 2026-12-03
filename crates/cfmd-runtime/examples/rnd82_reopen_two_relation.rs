use cfmd_runtime::{Database,EquivalenceId,PrimitiveEquivalence,Query,RelationId,Value};
use std::{env,time::Instant,fs};
fn main() -> Result<(),Box<dyn std::error::Error>> {
 let a:Vec<String>=env::args().collect();
 let path=a.get(1).ok_or("missing db path")?;
 let expected=a.get(2).ok_or("missing expected row id")?.parse::<i64>()?;
 let t=Instant::now(); let db=Database::open(path)?;
 println!("REOPEN ms={:.3} revision={}",t.elapsed().as_secs_f64()*1000.0,db.current_revision()?.raw());
 let t=Instant::now();let r=db.snapshot()?.execute(&Query::scan(RelationId::new(50101)).filter_eq(0,Value::I64(expected),EquivalenceId::new(50103)))?;
 println!("POINT ms={:.3} rows={}",t.elapsed().as_secs_f64()*1000.0,r.rows().len());
 if r.rows().len()!=1 {return Err("row missing".into());}
 println!("FILE_BYTES {}",fs::metadata(path)?.len());
 Ok(())
}
