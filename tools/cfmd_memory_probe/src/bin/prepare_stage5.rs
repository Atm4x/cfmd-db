use kernel_fixpoint as csr;
use kernel_fixpoint::GroundedAtomId;
use std::hint::black_box;
use std::time::Instant;
#[derive(Clone)]
struct Rule { body: Vec<usize>, head: usize, coefficient: u64 }
struct Fixture { n: usize, seed: Vec<u64>, rules: Vec<Rule> }
fn fixture(shape: &str, n: usize) -> Fixture {
    let mut seed = vec![0; n];
    seed[0] = 1;
    let mut rules = Vec::new();
    match shape {
        "chain" | "cycle" => {
            for i in 1..n { rules.push(Rule {body: vec![i-1], head: i, coefficient: 1}); }
            if shape == "cycle" { rules.push(Rule {body: vec![n-1], head: 0, coefficient: 1}); }
        }
        "fanout" => for i in 1..n {rules.push(Rule {body: vec![0], head: i, coefficient: 1}); },
        "duplicate" => for i in 1..n {
            rules.push(Rule {body: vec![0,0], head: i, coefficient: 2});
            rules.push(Rule {body: vec![0], head: i, coefficient: 1});
        },
        "sparse_dead" => for i in 2..n { rules.push(Rule {body: vec![i-1], head: i, coefficient: 1}); },
        "dag8" => for i in 1..n {
            for j in i.saturating_sub(8)..i { rules.push(Rule {body: vec![j], head: i, coefficient: 1}); }
        },
        _ => panic!("unknown fixture"),
    }
    Fixture {n,seed,rules}
}
fn build_csr(f: &Fixture) -> csr::PositiveBagProgram {
    csr::PositiveBagProgram::new(f.n, f.seed.clone(), f.rules.iter().map(|r|csr::PositiveBagRule::new(r.body.iter().copied().map(GroundedAtomId::new),GroundedAtomId::new(r.head),r.coefficient)).collect()).unwrap()
}

fn main() {
    println!("shape,n,prepared_new_ns,ordinary_solve_ns,ordinary_check_ns,prepared_solve_ns,prepared_check_ns,solve_break_even_calls,check_break_even_calls");
    for shape in ["chain", "cycle", "fanout", "duplicate", "sparse_dead", "dag8"] {
        for n in [32,128,512] {
            let f = fixture(shape,n);
            let program = build_csr(&f);
            let cert = csr::solve_positive_bag(&program).unwrap();
            let mut prep = csr::PreparedPositiveBag::new(&program).unwrap();
            let bench = |func: &mut dyn FnMut()| -> u128 {
                let mut times = Vec::new();
                for _ in 0..11 {
                    let t=Instant::now();
                    for _ in 0..20 {func()}
                    times.push(t.elapsed().as_nanos()/20);
                }
                times.sort_unstable(); times[times.len()/2]
            };
            let prepare=bench(&mut || { black_box(csr::PreparedPositiveBag::new(black_box(&program)).unwrap()); });
            let solve=bench(&mut || { black_box(csr::solve_positive_bag(black_box(&program)).unwrap()); });
            let check=bench(&mut || { csr::check_positive_bag(black_box(&program),black_box(&cert)).unwrap(); });
            let prepared_solve=bench(&mut || {black_box(prep.solve().unwrap());});
            let prepared_check=bench(&mut || {prep.check(black_box(&cert)).unwrap();});
            let be_s=if solve>prepared_solve {((prepare+solve-prepared_solve-1)/(solve-prepared_solve)).to_string()}else{"never".to_string()};
            let be_c=if check>prepared_check {((prepare+check-prepared_check-1)/(check-prepared_check)).to_string()}else{"never".to_string()};
            println!("{shape},{n},{prepare},{solve},{check},{prepared_solve},{prepared_check},{be_s},{be_c}");
        }
    }
}
