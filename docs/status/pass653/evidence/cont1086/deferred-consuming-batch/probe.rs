#![allow(dead_code)]
mod diagnostics;mod ordered;
use ordered::PersistentOrdMap as Map;
use std::{collections::BTreeMap,time::Instant};
use cfmd_allocator::{HeapProbe,PersistentAllocation};
#[global_allocator] static HEAP:HeapProbe=HeapProbe;
type Val=Map<u64,u64>;
fn main(){let args:Vec<_>=std::env::args().collect();let n=args[1].parse::<u64>().unwrap();let variant=&args[2];let mode=&args[3];let rounds=8u64;
 let initial:Vec<_>=(0..n).map(|k|(k*2,Val::default().into_insert1085(0,k).0)).collect();let mut map=Map::from_sorted_unique_owned(initial).unwrap();let mut expected:BTreeMap<u64,BTreeMap<u64,u64>>=(0..n).map(|k|(k*2,BTreeMap::from([(0,k)]))).collect();let mut snapshots=Vec::new();
 let batches:Vec<Vec<(u64,(u64,u64))>>=(1..=rounds).map(|r|{let keys:Vec<_>=match mode.as_str(){"dense"|"pinned"=>(0..n).map(|k|k*2).collect(),"sparse"=>(0..n).step_by(64).map(|k|k*2).collect(),"mixed"=>(0..n/2).map(|k|k*2).chain((0..n/16).map(|k| n*2+r*n+k)).collect(),"insert"=>(0..n/8).map(|k|n*2+r*n+k).collect(),_=>panic!()};keys.into_iter().map(|k|(k,(r,k^r))).collect()}).collect();
 let mut oracle_snapshots=Vec::new();for batch in &batches {if mode=="pinned"{oracle_snapshots.push(expected.clone());}for (k,(r,v)) in batch{expected.entry(*k).or_default().insert(*r,*v);}}
 let before=HeapProbe::snapshot();let pb=PersistentAllocation::snapshot();let t=Instant::now();
 for batch in &batches {if mode=="pinned"{snapshots.push(map.clone());}if variant=="old" {assert!(map.upsert_sorted_by1064(batch,|_,old,(r,v)|old.cloned().unwrap_or_default().into_insert1085(*r,*v).0));}else{map=map.into_upsert_sorted_mut1085(batch,|_,(r,v)|Val::default().into_insert1085(*r,*v).0,|_,old,(r,v)|*old=std::mem::take(old).into_insert1085(*r,*v).0).unwrap();}}
 let ns=t.elapsed().as_nanos();let after=HeapProbe::snapshot();let pa=PersistentAllocation::snapshot();assert_eq!(map.len(),expected.len());assert!(map.iter().zip(expected.iter()).all(|((k,v),(ek,ev))|k==ek&&v.iter().eq(ev.iter())));for (m,e) in snapshots.iter().zip(&oracle_snapshots){assert_eq!(m.len(),e.len());assert!(m.iter().zip(e.iter()).all(|((k,v),(ek,ev))|k==ek&&v.iter().eq(ev.iter())));}
 println!("RESULT,{n},{variant},{mode},{ns},{},{},{},{},{},{},{},{},ORACLE_PASS",after.allocations-before.allocations,after.grows-before.grows,after.requested_bytes-before.requested_bytes,after.live_bytes as i64-before.live_bytes as i64,after.peak_live_bytes,pa.allocations-pb.allocations,pa.grows-pb.grows,pa.requested_bytes-pb.requested_bytes);
}
