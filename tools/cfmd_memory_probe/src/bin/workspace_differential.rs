use cfmd_fixpoint_baseline_for_differential as base;
use cfmd_fixpoint_stage3_for_differential as scratch;
use kernel_fixpoint as csr;
use kernel_fixpoint::GroundedAtomId;

#[derive(Clone)]
struct Rule { body: Vec<usize>, head: usize, coefficient: u64 }
#[derive(Clone)]
struct Input { n: usize, seeds: Vec<u64>, rules: Vec<Rule> }
#[derive(Clone,Copy)]
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x=self.0;
        x^=x<<13; x^=x>>7; x^=x<<17; self.0=x; x
    }
}
fn compare(inp: &Input, workspace: &mut csr::PositiveBagWorkspace) {
    let original = base::PositiveBagProgram::new(inp.n, inp.seeds.clone(), inp.rules.iter().map(|r|
        base::PositiveBagRule::new(r.body.iter().copied().map(GroundedAtomId::new), GroundedAtomId::new(r.head),r.coefficient)).collect()).unwrap();
    let previous = scratch::PositiveBagProgram::new(inp.n, inp.seeds.clone(), inp.rules.iter().map(|r|
        scratch::PositiveBagRule::new(r.body.iter().copied().map(GroundedAtomId::new), GroundedAtomId::new(r.head),r.coefficient)).collect()).unwrap();
    let current = csr::PositiveBagProgram::new(inp.n, inp.seeds.clone(), inp.rules.iter().map(|r|
        csr::PositiveBagRule::new(r.body.iter().copied().map(GroundedAtomId::new), GroundedAtomId::new(r.head),r.coefficient)).collect()).unwrap();
    let a=base::solve_positive_bag(&original);
    let b=scratch::solve_positive_bag(&previous);
    let c=csr::solve_positive_bag_with_workspace(&current, workspace);
    match (a,b,c) {
        (Ok(a),Ok(b),Ok(c))=>{
            assert_eq!(a.support(),b.support());
            assert_eq!(a.support(),c.support());
            assert_eq!(format!("{:?}",a.multiplicities()),format!("{:?}",b.multiplicities()));
            assert_eq!(format!("{:?}",a.multiplicities()),format!("{:?}",c.multiplicities()));
            base::check_positive_bag(&original,&a).unwrap();
            scratch::check_positive_bag(&previous,&b).unwrap();
            csr::check_positive_bag_with_workspace(&current,&c,workspace).unwrap();
            assert_eq!(c,csr::solve_positive_bag_with_workspace(&current,workspace).unwrap());
            let mut prepared = csr::PreparedPositiveBag::new(&current).unwrap();
            let prepared_result = prepared.solve().unwrap();
            assert_eq!(c, prepared_result);
            prepared.check(&c).unwrap();
            prepared.check(&prepared_result).unwrap();
        },
        (Err(a),Err(b),Err(c))=>{
            assert_eq!(format!("{a:?}"),format!("{b:?}"));
            assert_eq!(format!("{a:?}"),format!("{c:?}"));
        },
        (a,b,c) => panic!("divergence n={} rules={}: {a:?} {b:?} {c:?}",inp.n,inp.rules.len()),
    }
}
fn edge(body: &[usize], head: usize, coefficient: u64)->Rule {
    Rule {body:body.to_vec(),head,coefficient}
}
fn adversarial(n: usize, kind: usize) -> Input {
    let mut seeds=vec![0;n];
    if n>0 {seeds[0]=1;}
    let mut rules=Vec::new();
    match kind {
        0 => for i in 1..n {rules.push(edge(&[i-1],i,1));},
        1 => {for i in 1..n {rules.push(edge(&[i-1],i,1));} if n>0 {rules.push(edge(&[n-1],0,1));}},
        2 => for i in 1..n {for _ in 0..4 { rules.push(edge(&[0,0,0],i,1));}},
        3 => {seeds.fill(0); for i in 0..n {rules.push(edge(&[i],i,1));}},
        4 => for i in 1..n {rules.push(edge(&[0,n-1],i,1));},
        5 => for i in 1..n {for j in i.saturating_sub(12)..i {rules.push(edge(&[j],i,1));}},
        6 => {for i in 0..n {for j in 0..n {rules.push(edge(&[i],j,1));}}},
        7 => {if n>0 {seeds[0]=u64::MAX;} for i in 1..n {rules.push(edge(&[i-1,i-1],i,u64::MAX));}},
        _=>unreachable!(),
    }
    Input {n,seeds,rules}
}
fn main() {
    let mut cases=0_usize;
    let mut workspace = csr::PositiveBagWorkspace::new();
    let mut rng=Rng(0xa65f_944e_0311_22f7);
    for n in 0..=64 {
        for _ in 0..72 {
            let seeds=(0..n).map(|_|rng.next()%3).collect();
            let n_rules=if n==0 {0} else {(rng.next()%((n*4+1) as u64)) as usize};
            let mut rules=Vec::with_capacity(n_rules);
            for _ in 0..n_rules {
                let arity=(rng.next()%5) as usize;
                let mut body=Vec::new();
                for _ in 0..arity { body.push(rng.next() as usize%n); }
                rules.push(Rule {body,head:rng.next() as usize%n,coefficient:rng.next()%4});
            }
            compare(&Input {n,seeds,rules}, &mut workspace);
            cases+=1;
        }
    }
    for n in [0,1,2,3,8,32,128,512] {
        for kind in 0..8 {
            if n==512 && (kind==6 || kind==7) {continue;}
            if n>8 && kind==7 {continue;}
            compare(&adversarial(n,kind), &mut workspace);
            cases+=1;
        }
    }
    println!("workspace_differential_pass={cases} original=CONT880 stage3=scratch stage5=reused-CSR seed=0xa65f944e031122f7");
}
