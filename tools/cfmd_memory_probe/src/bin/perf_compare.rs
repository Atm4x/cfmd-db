use std::hint::black_box;
use std::time::Instant;
use cfmd_fixpoint_baseline_for_differential as baseline;
use kernel_fixpoint as optimized;
use kernel_fixpoint::GroundedAtomId;

fn build_baseline(n: usize, cyclic: bool) -> baseline::PositiveBagProgram {
    let mut seeds = vec![0; n]; seeds[0] = 1;
    let mut rules: Vec<_> = (1..n).map(|i| baseline::PositiveBagRule::new(
        [GroundedAtomId::new(i-1)], GroundedAtomId::new(i), 1
    )).collect();
    if cyclic { rules.push(baseline::PositiveBagRule::new([GroundedAtomId::new(n-1)],GroundedAtomId::new(0),1)); }
    baseline::PositiveBagProgram::new(n, seeds, rules).unwrap()
}
fn build_optimized(n: usize, cyclic: bool) -> optimized::PositiveBagProgram {
    let mut seeds = vec![0; n]; seeds[0] = 1;
    let mut rules: Vec<_> = (1..n).map(|i| optimized::PositiveBagRule::new(
        [GroundedAtomId::new(i-1)], GroundedAtomId::new(i), 1
    )).collect();
    if cyclic { rules.push(optimized::PositiveBagRule::new([GroundedAtomId::new(n-1)],GroundedAtomId::new(0),1)); }
    optimized::PositiveBagProgram::new(n, seeds, rules).unwrap()
}
fn time_per_call(mut f: impl FnMut(), loops: usize) -> u128 {
    let start = Instant::now();
    for _ in 0..loops { f(); }
    start.elapsed().as_nanos() / loops as u128
}
fn median(values: &mut [u128]) -> u128 {
    values.sort_unstable(); values[values.len()/2]
}
fn main() {
    for n in [32,128,512] {
        for cycle in [false,true] {
            let a = build_baseline(n, cycle);
            let b = build_optimized(n, cycle);
            let ca = baseline::solve_positive_bag(&a).unwrap();
            let cb = optimized::solve_positive_bag(&b).unwrap();
            assert_eq!(format!("{:?}",ca.multiplicities()),format!("{:?}",cb.multiplicities()));
            for task in ["solve","check"] {
                let mut at = Vec::new();
                let mut bt = Vec::new();
                let loops = if n < 100 { 500 } else if n < 500 { 250 } else { 100 };
                for i in 0..11 {
                    let f_a = || match task {
                        "solve"=>{black_box(baseline::solve_positive_bag(black_box(&a)).unwrap());},
                        _=>{baseline::check_positive_bag(black_box(&a),black_box(&ca)).unwrap();},
                    };
                    let f_b = || match task {
                        "solve"=>{black_box(optimized::solve_positive_bag(black_box(&b)).unwrap());},
                        _=>{optimized::check_positive_bag(black_box(&b),black_box(&cb)).unwrap();},
                    };
                    if i % 2 == 0 {
                        at.push(time_per_call(f_a, loops));
                        bt.push(time_per_call(f_b, loops));
                    } else {
                        bt.push(time_per_call(f_b, loops));
                        at.push(time_per_call(f_a, loops));
                    }
                }
                let x = median(&mut at);
                let y = median(&mut bt);
                println!("{{\"nodes\":{n},\"cyclic\":{cycle},\"task\":\"{task}\",\"baseline_ns\":{x},\"scratch_ns\":{y},\"ratio\":{:.4}}}", x as f64 / y as f64);
            }
        }
    }
}
