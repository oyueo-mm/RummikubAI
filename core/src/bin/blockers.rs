//! All sets of up to 9 tiles that block (an opponent who has opened cannot go out when exactly these are off the table and
//! not in their hand), found by asking the solver about every set, up to colours and turning the numbers round.
//!   blockers table FILE   compares with a list: {"7_2":[[tile, ..], ..], ..} with keys tiles_jokers
//!   blockers sample N SEED   N crowded random sets of 7 to 16 tiles, each with 0 when it blocks and 1 when not, to compare with other programs
//!   blockers low POINTS   every set without a joker worth at most POINTS, up to colours
use rummi::{proof::Prover, solver::{Counts, JOKER, NT}};
use std::collections::{BTreeMap, HashSet};
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};
type Key = [u8; 13]; // per number the four counts, base 3

fn perms() -> Vec<[usize; 4]> {
    let mut v = vec![];
    for i in 0..256 { let p = [i / 64, i / 16 % 4, i / 4 % 4, i % 4]; if (0..4).all(|x| p.contains(&x)) { v.push(p); } }
    v
}
struct Sym { to: Vec<[u8; 81]>, sum: [usize; 81] }
impl Sym {
    fn new() -> Self {
        let d = |x: usize| [x / 27, x / 9 % 3, x / 3 % 3, x % 3];
        Sym { to: perms().iter().map(|p| std::array::from_fn(|x| p.iter().fold(0, |a, &i| a * 3 + d(x)[i] as u8))).collect(), sum: std::array::from_fn(|x| d(x).iter().sum()) }
    }
    fn least(&self, k: &Key) -> Key { self.to.iter().map(|p| k.map(|x| p[x as usize])).min().unwrap() }
    fn canon(&self, k: &Key) -> Key { let mut b = *k; b.reverse(); self.least(k).min(self.least(&b)) }
}
fn key(x: &Counts) -> Key { std::array::from_fn(|v| (0..4).fold(0, |a, c| a * 3 + x[c * 13 + v])) }
fn counts(k: &Key, jokers: u8) -> Counts {
    let mut x = [0; NT];
    for v in 0..13 { for c in 0..4 { x[c * 13 + v] = k[v] / 3u8.pow(3 - c as u32) % 3; } }
    x[JOKER] = jokers;
    x
}
/// Sets of `left` more tiles from number `v` on, one per class of colours; `same`: colour changes that keep the start as it is.
/// `over`: tiles beyond the second of a number still needed. `points`: most that the tiles may be worth.
fn walk(s: &Sym, k: &mut Key, v: usize, left: usize, over: usize, same: u32, points: usize, f: &mut dyn FnMut(&Key)) {
    if over > left.saturating_sub(2) && over > 0 { return; }
    if left.saturating_mul(v + 1) > points { return; }
    if left == 0 { k[v..].fill(0); return f(k); }
    if v == 13 { return; }
    for x in 0..81u8 {
        let n = s.sum[x as usize];
        if n > left { continue; }
        let mut keep = 0;
        if (0..24).any(|p| same >> p & 1 == 1 && { let y = s.to[p][x as usize]; if y == x { keep |= 1 << p; } y < x }) { continue; }
        k[v] = x;
        walk(s, k, v + 1, left - n, over.saturating_sub(n.saturating_sub(2)), keep, points - n * (v + 1), f);
    }
}
/// The sets that block, on all cores.
fn ask(sets: &[(Key, u8)]) -> Vec<(Key, u8)> {
    let (next, out) = (AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|t| for _ in 0..std::thread::available_parallelism().unwrap().get() { t.spawn(|| {
        let mut p = Prover::new(0);
        loop {
            let a = next.fetch_add(1000, Relaxed);
            if a >= sets.len() { break; }
            let b: Vec<_> = sets[a..(a + 1000).min(sets.len())].iter().filter(|x| p.blocks(&counts(&x.0, x.1))).copied().collect();
            p = Prover::new(0); // forget the answers
            out.lock().unwrap().extend(b);
        }
    }); });
    out.into_inner().unwrap()
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let s = Sym::new();
    if a[1] == "sample" {
        let seed: u64 = a[3].parse().unwrap();
        let cores = std::thread::available_parallelism().unwrap().get() as u64;
        let each = a[2].parse::<u64>().unwrap() / cores;
        std::thread::scope(|t| for k in 0..cores { t.spawn(move || {
            let (mut r, mut p) = (rummi::rng::Rng::new(seed + k), Prover::new(0));
            for i in 0..each as usize {
                let mut x: Counts = [0; NT];
                x[JOKER] = (i % 3) as u8;
                // Few numbers make sets that block likely.
                let (n, wide) = (7 + r.below(10), [2, 3, 5, 13][r.below(4)]);
                let from = r.below(14 - wide);
                for _ in i % 3..n { loop { let t = r.below(4) * 13 + from + r.below(wide); if x[t] < 2 { x[t] += 1; break; } if wide == 2 { break; } } }
                let names: Vec<String> = (0..NT).flat_map(|t| (0..x[t]).map(move |_| if t == JOKER { "J".into() } else { format!("{}{}", &"ABCD"[t / 13..t / 13 + 1], t % 13 + 1) })).collect();
                println!("{} {}", !p.blocks(&x) as u8, names.join(" "));
            }
        }); });
        return;
    }
    if a[1] == "low" {
        let most: usize = a[2].parse().unwrap();
        let mut sets = vec![];
        for n in 1..=most { walk(&s, &mut [0; 13], 0, n, 0, (1 << 24) - 1, most, &mut |k| sets.push((*k, 0))); }
        let mut by = BTreeMap::<usize, Vec<String>>::new();
        for (k, _) in ask(&sets) {
            let x = counts(&k, 0);
            by.entry((0..JOKER).map(|t| x[t] as usize * (t % 13 + 1)).sum()).or_default().push((0..JOKER).filter(|&t| x[t] > 0).map(|t| format!("{}{}x{}", &"ABCD"[t / 13..t / 13 + 1], t % 13 + 1, x[t])).collect::<Vec<_>>().join(" "));
        }
        println!("{} sets of up to {most} points", sets.len());
        for (p, v) in by { println!("{p}: {}", v.len()); for l in v { println!("   {l}"); } }
        return;
    }
    let text = std::fs::read_to_string(&a[2]).unwrap();
    let mut list = BTreeMap::<(usize, u8), HashSet<Key>>::new();
    for part in text.trim().trim_matches(|c| c == '{' || c == '}').split("]]").flat_map(|p| p.split("[],")) {
        let Some((name, rows)) = part.trim_start_matches(',').split_once(':') else { continue };
        let q = name.trim_matches('"').split_once('_').unwrap();
        let id = (q.0.parse().unwrap(), q.1.parse().unwrap());
        for r in rows.split("],[") {
            let mut x = [0u8; NT];
            for t in r.trim_matches(|c| c == '[' || c == ']').split(',').filter(|t| !t.is_empty()) { x[t.parse::<usize>().unwrap()] += 1; }
            if x.iter().all(|&n| n == 0) { continue; }
            assert!(x.iter().map(|&n| n as usize).sum::<usize>() == id.0 && x[JOKER] == id.1);
            assert!(list.entry(id).or_default().insert(s.canon(&key(&x))), "twice in the list");
        }
    }
    println!("list: {} sets", list.values().map(|x| x.len()).sum::<usize>());
    for n in 1..=9usize { for j in 0..=2u8.min(n as u8) {
        let mut sets = vec![];
        walk(&s, &mut [0; 13], 0, n - j as usize, 3 - j as usize, (1 << 24) - 1, usize::MAX, &mut |k| if s.canon(k) == *k { sets.push((*k, j)); });
        let found: HashSet<Key> = ask(&sets).into_iter().map(|x| x.0).collect();
        // `Prover::blocks` asks `cover`; every set that blocks is asked again of the solver.
        let mut slow = rummi::solver::Solver::new();
        assert!(found.iter().all(|k| { let x = counts(k, j); slow.solve(&std::array::from_fn(|t| 2 - x[t]), &[0; NT], &[1; NT], false).is_none() }));
        let theirs = list.remove(&(n, j)).unwrap_or_default();
        println!("{n} tiles, {j} jokers: asked {}, block {}, in the list {}, same {}", sets.len(), found.len(), theirs.len(), found == theirs);
    } }
}
