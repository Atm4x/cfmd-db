use cfmd_fixpoint_baseline_for_differential as baseline;
use kernel_fixpoint as optimized;
use kernel_fixpoint::GroundedAtomId;

#[derive(Clone, Copy)]
struct Generator(u64);
impl Generator {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

fn main() {
    let mut rng = Generator(0x1342945abcde1234);
    let mut checked = 0;
    for count in 1..=48 {
        for trial in 0..40 {
            let seeds: Vec<u64> = (0..count).map(|_| rng.next() % 3).collect();
            let n_rules = (rng.next() % (count as u64 * 3 + 1)) as usize;
            let inputs = (0..n_rules).map(|_| {
                let len = (rng.next() % 3) as usize;
                let body: Vec<_> = (0..len)
                    .map(|_| GroundedAtomId::new(rng.next() as usize % count))
                    .collect();
                let head = GroundedAtomId::new(rng.next() as usize % count);
                let coeff = rng.next() % 3;
                (body, head, coeff)
            }).collect::<Vec<_>>();
            let lhs = baseline::PositiveBagProgram::new(
                count, seeds.clone(),
                inputs.iter().map(|(body, head, coefficient)| {
                    baseline::PositiveBagRule::new(body.iter().copied(), *head, *coefficient)
                }).collect(),
            ).unwrap();
            let rhs = optimized::PositiveBagProgram::new(
                count, seeds,
                inputs.iter().map(|(body, head, coefficient)| {
                    optimized::PositiveBagRule::new(body.iter().copied(), *head, *coefficient)
                }).collect(),
            ).unwrap();
            let a = baseline::solve_positive_bag(&lhs);
            let b = optimized::solve_positive_bag(&rhs);
            match (a,b) {
                (Ok(a), Ok(b)) => {
                    baseline::check_positive_bag(&lhs, &a).unwrap();
                    optimized::check_positive_bag(&rhs, &b).unwrap();
                    assert_eq!(format!("{:?}", a.multiplicities()), format!("{:?}", b.multiplicities()), "count={count} trial={trial}");
                }
                (Err(a), Err(b)) => {
                    assert_eq!(format!("{a:?}"), format!("{b:?}"), "count={count} trial={trial}");
                }
                (a,b) => panic!("different outcomes count={count} trial={trial}: {a:?} != {b:?}"),
            }
            checked += 1;
        }
    }
    println!("Differential cases PASS: {checked}; baseline CONT880 vs scratch reuse; random seed 0x1342945abcde1234");
}
