use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::Instant;

fn search(slots: &[(usize, Box<[u64; 4]>)], key: usize) -> u64 {
    let i = slots.binary_search_by_key(&key, |(k, _)| *k).unwrap();
    slots[i].1[0]
}

fn bench_get_tree(tree: &BTreeMap<usize, Box<[u64; 4]>>, keys: &[usize]) -> u128 {
    let mut acc = 0u64;
    let start = Instant::now();
    for &key in keys {
        acc ^= tree.get(&black_box(key)).unwrap()[0];
    }
    black_box(acc);
    start.elapsed().as_nanos()
}

fn bench_get_sorted(slots: &[(usize, Box<[u64; 4]>)], keys: &[usize]) -> u128 {
    let mut acc = 0u64;
    let start = Instant::now();
    for &key in keys {
        acc ^= search(slots, black_box(key));
    }
    black_box(acc);
    start.elapsed().as_nanos()
}

fn bench_insert_tree(order: &[usize]) -> u128 {
    let start = Instant::now();
    for _ in 0..48 {
        let mut pages = BTreeMap::new();
        for &key in order {
            pages.insert(black_box(key), Box::new([key as u64; 4]));
        }
        black_box(pages);
    }
    start.elapsed().as_nanos()
}

fn bench_insert_sorted(order: &[usize]) -> u128 {
    let start = Instant::now();
    for _ in 0..48 {
        let mut pages: Vec<(usize, Box<[u64; 4]>)> = Vec::new();
        for &key in order {
            let slot = pages.binary_search_by_key(&key, |(k, _)| *k).unwrap_err();
            pages.insert(slot, (black_box(key), Box::new([key as u64; 4])));
        }
        black_box(pages);
    }
    start.elapsed().as_nanos()
}

fn median(values: &mut [u128]) -> u128 {
    values.sort_unstable();
    values[values.len() / 2]
}

fn main() {
    println!("pages,tree_lookup_ns,sorted_lookup_ns,tree_insert_ns,sorted_insert_ns");
    for n in [1usize, 4, 16, 32, 64, 90, 256] {
        let keys: Vec<usize> = (0..n).map(|i| (i * 8191 + 13) % (n * 8191 + 113)).collect();
        let tree: BTreeMap<_, _> = keys.iter().map(|&i| (i, Box::new([i as u64; 4]))).collect();
        let mut sorted: Vec<_> = tree.iter().map(|(&k, v)| (k, v.clone())).collect();
        sorted.sort_unstable_by_key(|(id, _)| *id);
        let mut rng = 0x9e37_79b9_7f4a_7c15_u64;
        let mut accesses = Vec::with_capacity(250_000);
        for _ in 0..250_000 {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            accesses.push(keys[(rng as usize) % n]);
        }
        let mut tl = Vec::new();
        let mut sl = Vec::new();
        let mut ti = Vec::new();
        let mut si = Vec::new();
        for i in 0..9 {
            if i % 2 == 0 {
                tl.push(bench_get_tree(&tree, &accesses));
                sl.push(bench_get_sorted(&sorted, &accesses));
                ti.push(bench_insert_tree(&keys));
                si.push(bench_insert_sorted(&keys));
            } else {
                sl.push(bench_get_sorted(&sorted, &accesses));
                tl.push(bench_get_tree(&tree, &accesses));
                si.push(bench_insert_sorted(&keys));
                ti.push(bench_insert_tree(&keys));
            }
        }
        println!("{n},{},{},{},{}", median(&mut tl) / accesses.len() as u128, median(&mut sl) / accesses.len() as u128, median(&mut ti) / (keys.len() * 48) as u128, median(&mut si) / (keys.len() * 48) as u128);
    }
}
