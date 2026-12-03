//! CONT1093 isolated state-model R&D. Not linked into runtime.
//! Atomic transitions only: no claim about synchronization implementation,
//! real charge calculation, I/O failure or crash recovery.
use std::collections::{HashMap, VecDeque};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Lease { Open, Closing, Fenced, Published, Cancelled }
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Owner { Idle, Validating, Charged, Unmetered, Migration }
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct State {
    lease: Lease,
    owner: Owner,
    serving: u8,
    issued: u8,
    parked: bool,
    remaining: [u8; 2],
    charged: [u8; 2],
    committed: [u8; 2],
    finished: u8,
}
const MAX_TICKETS: u8 = 4;
const BUDGET: [u8; 2] = [3, 4];
const CHARGES: [[u8; 2]; 4] = [[1, 1], [1, 3], [2, 1], [4, 1]];
impl State {
    fn initial() -> Self {
        Self { lease: Lease::Open, owner: Owner::Idle, serving: 0, issued: 0,
            parked: false, remaining: BUDGET, charged: [0; 2], committed: [0; 2], finished: 0 }
    }
    fn released(self) -> bool { matches!(self.lease, Lease::Published | Lease::Cancelled) }
    fn assert_invariants(self) {
        assert!(self.serving <= self.issued && self.issued <= MAX_TICKETS);
        assert_eq!(self.finished, (1u8 << self.serving) - 1);
        for i in 0..2 {
            assert!(self.committed[i] <= BUDGET[i] - self.remaining[i]);
            assert!(self.remaining[i] <= BUDGET[i]);
        }
        assert_eq!(self.lease == Lease::Fenced, self.owner == Owner::Migration);
        if self.parked {
            assert!(self.serving < self.issued);
            assert!(matches!(self.owner, Owner::Idle | Owner::Migration));
            assert_ne!(self.lease, Lease::Open);
        }
        if matches!(self.owner, Owner::Validating | Owner::Charged | Owner::Unmetered) {
            assert!(self.serving < self.issued);
        }
        assert_eq!(self.owner == Owner::Charged, self.charged != [0; 2]);
    }
    fn finish_ticket(mut self) -> Self {
        assert!(self.serving < self.issued);
        assert_eq!(self.finished & (1 << self.serving), 0);
        self.finished |= 1 << self.serving;
        self.serving += 1;
        self.owner = Owner::Idle;
        self.parked = false;
        self
    }
    fn successors(self) -> Vec<(&'static str, Self)> {
        let mut out = Vec::new();
        let mut add = |label, next| out.push((label, next));
        if self.issued < MAX_TICKETS {
            add("enqueue", Self { issued: self.issued + 1, ..self });
        }
        if self.lease == Lease::Open {
            add("ready", Self { lease: Lease::Closing, ..self });
        }
        if !self.released() {
            add("cancel", Self { lease: Lease::Cancelled,
                owner: if self.owner == Owner::Migration { Owner::Idle } else { self.owner }, ..self });
        }
        match self.owner {
            Owner::Idle => {
                if self.lease == Lease::Closing {
                    add("fence", Self { lease: Lease::Fenced, owner: Owner::Migration, ..self });
                } else if self.serving < self.issued && (self.lease == Lease::Open || self.released()) {
                    add("validate-head", Self { owner: Owner::Validating, parked: false, ..self });
                }
            }
            Owner::Validating => {
                add("stale-or-no-effect", self.finish_ticket());
                if self.released() {
                    add("charge-after-release", Self { owner: Owner::Unmetered, ..self });
                } else if self.lease == Lease::Closing {
                    add("park-for-ready", Self { owner: Owner::Idle, parked: true, ..self });
                } else {
                    assert_eq!(self.lease, Lease::Open);
                    for c in CHARGES {
                        if c[0] <= self.remaining[0] && c[1] <= self.remaining[1] {
                            add("charge", Self { remaining: [self.remaining[0]-c[0],self.remaining[1]-c[1]],
                                charged: c, owner: Owner::Charged, ..self });
                        } else {
                            add("park-oversize", Self { lease: Lease::Closing, owner: Owner::Idle, parked: true, ..self });
                        }
                    }
                }
            }
            Owner::Charged => {
                let committed = [self.committed[0]+self.charged[0], self.committed[1]+self.charged[1]];
                add("commit-charged", Self { committed, charged: [0; 2], ..self.finish_ticket() });
                // Conservative: post-admission abort never refunds credits.
                add("abort-charged", Self { charged: [0; 2], ..self.finish_ticket() });
            }
            Owner::Unmetered => add("commit-after-release", self.finish_ticket()),
            Owner::Migration => add("publish", Self { lease: Lease::Published, owner: Owner::Idle, ..self }),
        }
        out
    }
}
fn main() {
    let init = State::initial();
    let mut ids = HashMap::from([(init,0usize)]);
    let mut states = vec![init];
    let mut reverse: Vec<Vec<usize>> = vec![vec![]];
    let mut counts = HashMap::<&str,usize>::new();
    let mut i = 0;
    let mut terminals = vec![];
    let mut parked_publication = 0;
    let mut positive_publication = 0;
    while i < states.len() {
        let s = states[i]; s.assert_invariants();
        let nexts = s.successors();
        if nexts.is_empty() {
            assert!(s.released() && s.owner == Owner::Idle && s.serving == MAX_TICKETS);
            terminals.push(i);
        }
        for (label,n) in nexts {
            n.assert_invariants();
            *counts.entry(label).or_default() += 1;
            if label == "publish" {
                assert_eq!(s.owner, Owner::Migration);
                assert_eq!(s.serving, n.serving);
                assert_eq!(s.finished, n.finished);
                if s.parked { parked_publication += 1; }
                if s.committed[0] > 0 { positive_publication += 1; }
            }
            if s.lease == Lease::Closing || s.lease == Lease::Fenced {
                assert_ne!(label, "charge");
            }
            let j = if let Some(&j) = ids.get(&n) { j } else {
                let j=states.len(); states.push(n); reverse.push(vec![]); ids.insert(n,j); j
            };
            reverse[j].push(i);
        }
        i+=1;
    }
    let mut seen=vec![false;states.len()];
    let mut q=VecDeque::from(terminals.clone());
    for &j in &terminals { seen[j]=true; }
    while let Some(j)=q.pop_front() {
        for &p in &reverse[j] { if !seen[p] { seen[p]=true; q.push_back(p); } }
    }
    assert!(seen.iter().all(|&x|x));
    // Verify termination of all possible schedules after ready/oversize, not
    // only existence of a terminal path. No transition cycles in this finite
    // monotone model (Kahn topological sort on the full graph).
    let mut indegree: Vec<_> = reverse.iter().map(Vec::len).collect();
    let mut topo = VecDeque::from_iter((0..states.len()).filter(|&j|indegree[j]==0));
    let mut visited=0;
    while let Some(j)=topo.pop_front() {
        visited+=1;
        for (_,n) in states[j].successors() {
            let k=ids[&n]; indegree[k]-=1; if indegree[k]==0 { topo.push_back(k); }
        }
    }
    assert_eq!(visited,states.len());
    assert!(parked_publication>0 && positive_publication>0);
    let mut counts=counts.into_iter().collect::<Vec<_>>(); counts.sort_unstable();
    println!("states={} transitions={} terminal={} parked_publication={} positive_publication={} DAG=true all_reach_terminal=true",states.len(),counts.iter().map(|x|x.1).sum::<usize>(),terminals.len(),parked_publication,positive_publication);
    for (k,v) in counts { println!("{k}={v}"); }
    println!("PASS finite abstract one-lease model only");
}
