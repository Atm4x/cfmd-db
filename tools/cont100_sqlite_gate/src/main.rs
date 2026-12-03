use kernel_model::Value;
use kernel_plan::{FusedI64PairCell, FusedI64PairRoot};
use kernel_query::{RelType, RelationDelta, Row};
use kernel_schema::{RelationSemantics, ScalarType, TypeExpr};
use kernel_types::{RevisionId, SemanticId};
use std::{hint::black_box, os::raw::c_int, ptr::NonNull, sync::Arc, time::Instant};
#[repr(C)]
struct SqlPair {
    _opaque: [u8; 0],
}
#[repr(C)]
#[derive(Default, Debug)]
struct SqlResult {
    elapsed_ns: u64,
    gamma: i64,
    anti: i64,
    revision: i64,
    plus_count: i64,
    minus_count: i64,
    plus_sum: i64,
    minus_sum: i64,
    status: i32,
}
unsafe extern "C" {
    fn sql_new(n: c_int) -> *mut SqlPair;
    fn sql_free(p: *mut SqlPair);
    fn sql_run(
        p: *mut SqlPair,
        side: c_int,
        k: c_int,
        clone_in_timing: c_int,
        out: *mut SqlResult,
        plus: *mut i64,
        minus: *mut i64,
    ) -> c_int;
}
struct SqlBase(NonNull<SqlPair>);
impl SqlBase {
    fn new(n: usize) -> Self {
        Self(NonNull::new(unsafe { sql_new(n as i32) }).unwrap())
    }
    fn measure(&self, side: usize, k: usize, retain: bool) -> (SqlResult, Vec<i64>, Vec<i64>) {
        let mut o = SqlResult::default();
        let mut plus = [0i64; 1024];
        let mut minus = [0i64; 1024];
        let code = unsafe {
            sql_run(
                self.0.as_ptr(),
                side as i32,
                k as i32,
                i32::from(retain),
                &raw mut o,
                plus.as_mut_ptr(),
                minus.as_mut_ptr(),
            )
        };
        assert_eq!(code, 0, "{o:?}");
        let p = plus[..o.plus_count as usize].to_vec();
        let m = minus[..o.minus_count as usize].to_vec();
        (o, p, m)
    }
}
impl Drop for SqlBase {
    fn drop(&mut self) {
        unsafe { sql_free(self.0.as_ptr()) }
    }
}
fn typ() -> RelType {
    RelType {
        columns: vec![TypeExpr::Scalar(ScalarType::I64)],
        semantics: RelationSemantics::Bag {
            column_equivalences: vec![],
        },
    }
}
fn rows(start: i64, n: usize) -> Vec<Row> {
    (start..start + n as i64)
        .map(|k| vec![Value::I64(k)])
        .collect()
}
fn cfmd(
    root: &Arc<FusedI64PairRoot>,
    side: usize,
    k: usize,
) -> (u64, i64, i64, i64, i64, i64, i64, i64, Vec<i64>, Vec<i64>) {
    let d = RelationDelta {
        removed: rows(1, k),
        inserted: rows(40000, if k == 0 { 1 } else { k }),
        result_type: typ(),
    };
    let cell = FusedI64PairCell::new(Arc::clone(root));
    let start = Instant::now();
    let candidate = root.prepare(side, RevisionId::new(1), &d).unwrap();
    let (succ, delta) = cell.publish_registered(candidate, typ(), typ()).unwrap();
    let elapsed = start.elapsed().as_nanos() as u64;
    let (anti, gamma) = delta.unwrap();
    assert_eq!(gamma.inserted.len(), 1);
    assert_eq!(gamma.removed.len(), 1);
    let sum = |r: &[Row]| -> i64 {
        r.iter()
            .map(|v| match v.as_slice() {
                [Value::I64(k)] => *k,
                _ => panic!(),
            })
            .sum()
    };
    let keys = |r: &[Row]| -> Vec<i64> {
        let mut x: Vec<_> = r
            .iter()
            .map(|v| match v.as_slice() {
                [Value::I64(k)] => *k,
                _ => panic!(),
            })
            .collect();
        x.sort_unstable();
        x
    };
    (
        elapsed,
        succ.gamma_count() as i64,
        succ.anti_count() as i64,
        anti.inserted.len() as i64,
        anti.removed.len() as i64,
        sum(&anti.inserted),
        sum(&anti.removed),
        1,
        keys(&anti.inserted),
        keys(&anti.removed),
    )
}
fn main() {
    let pairs: usize = std::env::var("CONT100_PAIRS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(44);
    println!(
        "record,source,side,delta,scope,pair,order,cfmd_ns,sqlite_ns,cfmd_gamma,sql_gamma,cfmd_anti,sql_anti"
    );
    for n in [1000usize, 10000, 20000] {
        let root = FusedI64PairRoot::install(
            RevisionId::new(0),
            [SemanticId::new(101), SemanticId::new(102)],
            [rows(0, n), rows(1, n)],
        )
        .unwrap();
        let sqlite = SqlBase::new(n);
        for side in [0, 1] {
            for k in [0, 1, 8, 32, 128, 512] {
                for retain in [false, true] {
                    for p in 0..pairs {
                        let order = if p % 2 == 0 { "AB" } else { "BA" };
                        let (c, s) = if p % 2 == 0 {
                            (cfmd(&root, side, k), sqlite.measure(side, k, retain))
                        } else {
                            let sql = sqlite.measure(side, k, retain);
                            (cfmd(&root, side, k), sql)
                        };
                        assert_eq!(
                            (c.1, c.2, c.3, c.4, c.5, c.6, c.7),
                            (
                                s.0.gamma,
                                s.0.anti,
                                s.0.plus_count,
                                s.0.minus_count,
                                s.0.plus_sum,
                                s.0.minus_sum,
                                s.0.revision
                            ),
                            "n={n},side={side},k={k},retain={retain}"
                        );
                        assert_eq!(c.8, s.1, "AntiJoin inserted bag keys mismatch");
                        assert_eq!(c.9, s.2, "AntiJoin removed bag keys mismatch");
                        black_box((&c, &s));
                        println!(
                            "CONT100,{n},{side},{k},{},{p},{order},{},{},{},{},{},{}",
                            if retain {
                                "retained_copy"
                            } else {
                                "steady_sql"
                            },
                            c.0,
                            s.0.elapsed_ns,
                            c.1,
                            s.0.gamma,
                            c.2,
                            s.0.anti
                        );
                    }
                }
            }
        }
    }
}
