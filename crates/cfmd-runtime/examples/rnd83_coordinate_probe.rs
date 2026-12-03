use cfmd_runtime::{Database, Query, RelationId, Value};
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write, BufReader};
use std::path::Path;
use std::time::Instant;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const MAGIC: [u8; 8] = *b"CFMD83X1";
const HEADER: u64 = 32;
const ENTRY: u64 = 16;

fn value(v: &Value) -> Result<i64> {
    match v { Value::I64(x) => Ok(*x), _ => Err("non-exact i64 source value".into()) }
}

fn put_u64(f: &mut File, x: u64) -> Result<()> { f.write_all(&x.to_le_bytes())?; Ok(()) }
fn get_u64(f: &mut File) -> Result<u64> {
    let mut b=[0u8;8]; f.read_exact(&mut b)?; Ok(u64::from_le_bytes(b))
}

fn build_relation(db: &Database, rel: u64, path: &Path, rev: u64) -> Result<()> {
    let at=Instant::now();
    let rows=db.snapshot()?.execute(&Query::scan(RelationId::new(rel as u128)))?;
    let n=rows.rows().len() as u64;
    let mut first=Vec::<(i64,u64)>::with_capacity(n as usize);
    let mut second=Vec::<(i64,u64)>::with_capacity(n as usize);
    for (ordinal,row) in rows.rows().iter().enumerate() {
        if row.len()!=2 {return Err("unexpected row width".into());}
        first.push((value(&row[0])?, ordinal as u64));
        second.push((value(&row[1])?, ordinal as u64));
    }
    first.sort_unstable(); second.sort_unstable();
    let mut f=File::create(path)?;
    f.write_all(&MAGIC)?; put_u64(&mut f,rev)?; put_u64(&mut f,rel)?; put_u64(&mut f,n)?;
    for data in [&first,&second] {
        for &(k,row_id) in data { f.write_all(&k.to_le_bytes())?; put_u64(&mut f,row_id)?; }
    }
    f.sync_all()?;
    println!("BUILD relation={rel} count={n} bytes={} elapsed_ms={:.3}",f.metadata()?.len(),at.elapsed().as_secs_f64()*1000.0);
    Ok(())
}

struct CoordinateIndex { file: File, rev:u64, relation:u64, n:u64 }
impl CoordinateIndex {
    fn open(path:&Path) -> Result<Self> {
        let mut file=File::open(path)?;
        let mut magic=[0u8;8];file.read_exact(&mut magic)?;
        if magic!=MAGIC {return Err("bad index magic".into());}
        let rev=get_u64(&mut file)?; let relation=get_u64(&mut file)?; let n=get_u64(&mut file)?;
        if file.metadata()?.len()!=HEADER+2*ENTRY*n{return Err("bad index file length".into());}
        Ok(Self{file,rev,relation,n})
    }
    fn read_key(&mut self, column:u64, slot:u64) -> Result<i64> {
        self.file.seek(SeekFrom::Start(HEADER+(column*self.n+slot)*ENTRY))?;
        let mut b=[0;8];self.file.read_exact(&mut b)?;Ok(i64::from_le_bytes(b))
    }
    fn lower(&mut self, col:u64, value:i64)->Result<u64> {
        let(mut lo,mut hi)=(0,self.n);
        while lo<hi {let mid=lo+(hi-lo)/2; if self.read_key(col,mid)?<value {lo=mid+1;}else{hi=mid;}} Ok(lo)
    }
    fn upper(&mut self,col:u64,value:i64)->Result<u64>{
        let(mut lo,mut hi)=(0,self.n);
        while lo<hi{let mid=lo+(hi-lo)/2;if self.read_key(col,mid)?<=value{lo=mid+1;}else{hi=mid;}} Ok(lo)
    }
    fn posting(&mut self,col:u64,value:i64)->Result<Vec<u64>>{
        let start=self.lower(col,value)?;let end=self.upper(col,value)?;
        let mut out=Vec::with_capacity((end-start) as usize);
        self.file.seek(SeekFrom::Start(HEADER+(col*self.n+start)*ENTRY))?;
        for _ in start..end {
            let mut b=[0u8;16]; self.file.read_exact(&mut b)?;
            if i64::from_le_bytes(b[..8].try_into()?)!=value{return Err("corrupt posting".into());}
            out.push(u64::from_le_bytes(b[8..].try_into()?));
        }
        out.sort_unstable(); Ok(out)
    }
    fn conjunctive_exists(&mut self, x:i64,y:i64)->Result<bool>{
        let a=self.posting(0,x)?; let b=self.posting(1,y)?;
        let(mut i,mut j)=(0,0);
        while i<a.len() && j<b.len(){
            match a[i].cmp(&b[j]) {
                std::cmp::Ordering::Equal=>return Ok(true),
                std::cmp::Ordering::Less=>i+=1,
                std::cmp::Ordering::Greater=>j+=1,
            }
        }
        Ok(false)
    }
    fn id_scan(&mut self)->Result<Vec<(i64,u64)>>{
        self.file.seek(SeekFrom::Start(HEADER))?;
        let mut r=BufReader::new(&mut self.file);
        let mut out=Vec::with_capacity(self.n as usize);
        for _ in 0..self.n {
            let mut b=[0u8;16];r.read_exact(&mut b)?;
            out.push((i64::from_le_bytes(b[..8].try_into()?),u64::from_le_bytes(b[8..].try_into()?)));
        }
        Ok(out)
    }
}

fn run_probe(prefix: &str, ntests:usize)->Result<()> {
    let start=Instant::now();let mut users=CoordinateIndex::open(Path::new(&format!("{prefix}.users.idx")))?;
    let mut orders=CoordinateIndex::open(Path::new(&format!("{prefix}.orders.idx")))?;
    if users.rev!=orders.rev||users.n!=orders.n||users.relation!=50101||orders.relation!=50102{return Err("index mismatch".into());}
    println!("OPEN_COORDINATES revision={} n={} elapsed_ms={:.4}",users.rev,users.n,start.elapsed().as_secs_f64()*1000.0);
    let start=Instant::now();let mut found=0;
    for i in 0..ntests {
        let id=1+((i as u64 * 7919)%users.n) as i64;
        if users.conjunctive_exists(id,id%100)?{found+=1;}
        if users.conjunctive_exists(id,(id+1)%100)?{return Err("false positive for mismatched conjunction".into());}
    }
    if found!=ntests {return Err("false negative".into());}
    println!("CONJUNCTIVE_EXACT loops={} true={} false={} elapsed_ms={:.3} avg_us={:.3}",ntests,found,ntests,start.elapsed().as_secs_f64()*1000.0,start.elapsed().as_secs_f64()*1e6/(2*ntests) as f64);
    let start=Instant::now();
    let l=users.id_scan()?;let r=orders.id_scan()?;
    let(mut i,mut j,mut count)=(0,0,0u64);
    while i<l.len()&&j<r.len(){
        if l[i].0<r[j].0{i+=1;continue;}
        if l[i].0>r[j].0{j+=1;continue;}
        let key=l[i].0;let(mut a,mut b)=(0u64,0u64);
        while i<l.len()&&l[i].0==key{i+=1;a+=1;}
        while j<r.len()&&r[j].0==key{j+=1;b+=1;}
        count+=a*b;
    }
    if count!=users.n {return Err(format!("JOIN expected={} actual={count}",users.n).into());}
    println!("JOIN_COUNT_EXACT count={} elapsed_ms={:.3} (no output row hydration)",count,start.elapsed().as_secs_f64()*1000.0);
    Ok(())
}

struct PackedIndex { data: Vec<u8>, n: usize }
impl PackedIndex {
    fn open(path: &Path)->Result<Self>{
        let data=std::fs::read(path)?;
        if data.len()<32||data[..8]!=MAGIC{return Err("bad packed index".into());}
        let n=u64::from_le_bytes(data[24..32].try_into()?) as usize;
        if data.len()!=32+32*n{return Err("bad packed index size".into());}
        Ok(Self{data,n})
    }
    fn entry(&self,col:usize,pos:usize)->(i64,u64){
        let i=32+(col*self.n+pos)*16;
        (i64::from_le_bytes(self.data[i..i+8].try_into().unwrap()),u64::from_le_bytes(self.data[i+8..i+16].try_into().unwrap()))
    }
    fn range(&self,col:usize,v:i64)->(usize,usize){
        let(mut lo,mut hi)=(0,self.n);
        while lo<hi{let mid=(lo+hi)/2;if self.entry(col,mid).0<v{lo=mid+1;}else{hi=mid;}}
        let start=lo;hi=self.n;
        while lo<hi{let mid=(lo+hi)/2;if self.entry(col,mid).0<=v{lo=mid+1;}else{hi=mid;}}
        (start,lo)
    }
    fn contains(&self,col:usize,target:(i64,u64))->bool{
        let(mut lo,mut hi)=(0,self.n);
        while lo<hi{let mid=(lo+hi)/2;if self.entry(col,mid)<target{lo=mid+1;}else{hi=mid;}}
        lo<self.n&&self.entry(col,lo)==target
    }
    fn exists2(&self,id:i64,grp:i64)->bool{
        let(l0,h0)=self.range(0,id);
        if l0==h0{return false;}
        let(l1,h1)=self.range(1,grp);
        if l1==h1{return false;}
        if h0-l0<=h1-l1 { (l0..h0).any(|i|self.contains(1,(grp,self.entry(0,i).1))) }
        else { (l1..h1).any(|i|self.contains(0,(id,self.entry(1,i).1))) }
    }
    fn join_count(&self,other:&Self)->u64{
        let(mut i,mut j,mut count)=(0,0,0u64);
        while i<self.n&&j<other.n{
            let x=self.entry(0,i).0;let y=other.entry(0,j).0;
            if x<y{i+=1;continue;}if x>y{j+=1;continue;}
            let(mut a,mut b)=(0u64,0u64);
            while i<self.n&&self.entry(0,i).0==x{i+=1;a+=1;}
            while j<other.n&&other.entry(0,j).0==x{j+=1;b+=1;}
            count+=a*b;
        }
        count
    }
}
fn run_packed(prefix:&str,n:usize)->Result<()> {
    let t=Instant::now();
    let users=PackedIndex::open(Path::new(&format!("{prefix}.users.idx")))?;
    let orders=PackedIndex::open(Path::new(&format!("{prefix}.orders.idx")))?;
    println!("PACKED_LOAD n={} elapsed_ms={:.3}",users.n,t.elapsed().as_secs_f64()*1000.0);
    let t=Instant::now();let(mut yes,mut no)=(0,0);
    for i in 0..n {
        let id=1+((i as u64 *7919)%users.n as u64) as i64;
        if users.exists2(id,id%100){yes+=1;}
        if !users.exists2(id,(id+1)%100){no+=1;}
    }
    if yes!=n||no!=n{return Err("packed conjunction disagreement".into());}
    let us=t.elapsed().as_secs_f64()*1e6/(2*n) as f64;
    println!("PACKED_CONJUNCTIVE loops={n} true={yes} false={no} avg_us={us:.5} elapsed_ms={:.3}",t.elapsed().as_secs_f64()*1000.0);
    let t=Instant::now();let joins=users.join_count(&orders);
    if joins!=users.n as u64{return Err("packed join count disagreement".into());}
    println!("PACKED_JOIN_COUNT={joins} elapsed_ms={:.3}",t.elapsed().as_secs_f64()*1000.0);
    Ok(())
}

fn main()->Result<()>{
    let a:Vec<String>=env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("build")=>{
            let db=Database::open(a.get(2).ok_or("db file required")?)?;
            let p=a.get(3).ok_or("index prefix required")?;
            let rev=db.current_revision()?.raw();
            build_relation(&db,50101,Path::new(&format!("{p}.users.idx")),rev)?;
            build_relation(&db,50102,Path::new(&format!("{p}.orders.idx")),rev)?;
        }
        Some("packed")=>run_packed(a.get(2).ok_or("prefix required")?,a.get(3).and_then(|v|v.parse().ok()).unwrap_or(1000))?,
        Some("probe")=>run_probe(a.get(2).ok_or("prefix required")?,a.get(3).and_then(|v|v.parse().ok()).unwrap_or(1000))?,
        _=>return Err("usage: rnd83_coordinate_probe build <db> <prefix> | probe <prefix> [iterations]".into()),
    }
    Ok(())
}
