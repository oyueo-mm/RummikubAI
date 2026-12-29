//! All sets of up to 9 tiles that block (an opponent who has opened cannot go out when exactly these are off the table and
//! not in their hand), found by asking the solver about every set, up to colours and turning the numbers round.
//!   blockers table FILE   compares with a list: {"7_2":[[tile, ..], ..], ..} with keys tiles_jokers
//!   blockers sample N SEED   N crowded random sets of 7 to 16 tiles, each with 0 when it blocks and 1 when not, to compare with other programs
//!   blockers low POINTS   every set without a joker worth at most POINTS, up to colours
//!   blockers locks GUARDS TABLE   the minimal sets that block (rows KEEP,MUST,WINDOW as in GPT's guards.csv) against those in the list TABLE of all
//!                          that block; what each needs to hold; the rule for larger hands, on random ones
//!   blockers cases   the example hands of the same study: legal moves, moves that do not lose at once, and what `proof` says
//!   blockers parts FILE   how many parts of each hand (one a line, no jokers) block; one means that the hand is minimal
//!   blockers rate N SEED   how often N random hands of 14 to 20 tiles block
use rummi::{game::{penalty, total}, proof::{Goal, Prover}, rng::Rng, solver::{Counts, Solver, JOKER, NT}};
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
fn hand(x: &str) -> Counts { x.split_whitespace().fold([0; NT], |mut c, t| { c[if t == "J" { JOKER } else { "ABCD".find(&t[..1]).unwrap() * 13 + t[1..].parse::<usize>().unwrap() - 1 }] += 1; c }) }
fn minus(a: &Counts, b: &Counts) -> Counts { std::array::from_fn(|t| a[t] - b[t]) }
fn plus(a: &Counts, b: &Counts) -> Counts { std::array::from_fn(|t| a[t] + b[t]) }
/// Every part of a hand, the empty one and the hand itself too.
fn parts(h: &Counts) -> Vec<Counts> {
    (0..NT).filter(|&t| h[t] > 0).fold(vec![[0; NT]], |v, t| v.iter().flat_map(|x| (0..=h[t]).map(move |n| { let mut y = *x; y[t] = n; y })).collect())
}
fn locks(guards: &str, table: &str) {
    let (s, full, mut slow) = (Sym::new(), [2u8; NT], Solver::new());
    let mut blocks = |x: &Counts| slow.solve(&minus(&full, x), &[0; NT], &[1; NT], false).is_none();
    let id = |x: &Counts| (s.canon(&key(x)), x[JOKER]);
    // The minimal ones among all sets that block (`blockers table` has checked that list).
    let all: Vec<Counts> = std::fs::read_to_string(table).unwrap().split('[').filter_map(|r| {
        let mut x = [0u8; NT];
        for t in r.split(']').next().unwrap().split(',').filter_map(|t| t.parse::<usize>().ok()) { x[t] += 1; }
        (total(&x) > 0).then_some(x)
    }).collect();
    let known: HashSet<(Key, u8)> = all.iter().map(id).collect();
    let least: HashSet<(Key, u8)> = all.iter().filter(|x| parts(x).iter().all(|r| r == *x || total(r) < 7 || !known.contains(&id(r)))).map(id).collect();
    let rows: Vec<(Counts, Counts, usize)> = std::fs::read_to_string(guards).unwrap().lines().skip(1).map(|l| { let f: Vec<&str> = l.split(',').collect(); (hand(f[2]), hand(f[3]), f[6].parse().unwrap()) }).collect();
    let theirs: HashSet<(Key, u8)> = rows.iter().map(|r| id(&r.0)).collect();
    println!("{} classes that block, {} of them minimal; {} rows, {} classes, same {}", known.len(), least.len(), rows.len(), theirs.len(), theirs == least);
    let mut subsets = 0;
    for (k, _, _) in &rows { for r in parts(k) { subsets += 1; assert_eq!(blocks(&r), r == *k); } }
    println!("each of them blocks and none of its parts does: {subsets} parts asked of the solver");
    let mut slow = Solver::new();
    // Can melds hold all of `l` and none of `k`?
    let mut holds = |k: &Counts, l: &Counts| slow.solve(l, &minus(&minus(&full, k), l), &[0; NT], false).is_some();
    let less = |x: &Counts, t: usize| { let mut y = *x; y[t] -= 1; y };
    for (k, l, _) in &rows {
        assert!(!holds(k, l));
        for t in 0..NT { if k[t] > 0 { assert!(holds(&less(k, t), l)); } if l[t] > 0 { assert!(holds(k, &less(l, t))); } }
    }
    println!("without the tiles KEEP no melds hold all of MUST, and every one of these tiles is needed for that");
    let mut slow = Solver::new();
    for (k, l, w) in &rows {
        let inside = |t: usize| t == JOKER || t % 13 < *w;
        assert!((0..NT).all(|t| inside(t) || k[t] + l[t] == 0));
        for r in parts(k) { if r != *k { let x = std::array::from_fn(|t| if inside(t) { 2 - r[t] } else { 0 }); assert!(slow.solve(&x, &[0; NT], &[1; NT], false).is_some()); } }
    }
    println!("numbers up to WINDOW and all jokers can be laid out without any smaller part of KEEP");
    let (mut r, mut p, mut n, mut most) = (Rng::new(5), Prover::new(0), [0usize; 2], 0);
    for _ in 0..200_000 {
        let (k, _, w) = &rows[r.below(rows.len())];
        let mut h = *k;
        for v in *w..13 { for _ in 0..r.below(3) { let t = r.below(4) * 13 + v; h[t] += 1; } }
        most = most.max(total(&h));
        // Keep the core half of the time; otherwise a random part.
        let whole = r.below(2) == 0;
        let x: Counts = std::array::from_fn(|t| if whole && k[t] > 0 { k[t] } else { r.below(h[t] as usize + 1) as u8 });
        let has = (0..NT).all(|t| x[t] >= k[t]);
        assert_eq!(p.blocks(&x), has);
        n[has as usize] += 1;
    }
    println!("hands of KEEP and up to two tiles of every larger number, {most} tiles at most: {} random parts with KEEP all block, {} without it never do", n[1], n[0]);
}
fn cases() {
    for (name, h, u, bag) in [
        ("seven-win", "A1 A1 B1 B1 C2 C2 J A6 B7 C8 D9 A10 B11 C12 D13 B6 C7 D8 A9 B10", "C1 C1 D1 D1 A3 A3 J", 0),
        ("only-pass", "A2 A2 A3 A4 A6 A6 A7 A7 A9 B3 B3 B7 B7 B8 B8 C4 C8 D3 D5 D6", "A5 A8 A8 A10 A10 A11 A12 A12 B2 B4 B6 B9 B10 B12 B13 C3 C13 D4 D9 D13 D13", 0),
        ("nonmonotone", "A2 A3 A3 A4 A6 A6 A7 A9 A9 B3 B3 B7 B7 B8 C4 C8 C8 D3 D3 D6", "A7 A8 A8 A10 A10 A11 A11 A13 B1 B1 B4 B6 B8 B9 B9 B10 B13 C1 C3 C3 C13 D1 D4 D4 D6 D10 D10 D11 D11 D13", 0),
        ("pair", "A1 A1 B1 B1 C2 C2 J B2 D2 B4", "C1 C1 D1 D1 A2 A2 J", 0),
        // From a game of the web AI with itself (seed 7100068), after a pass: the one placement that does not lose at once is not among its candidates.
        ("missed", "A1 A2 B2 B2 B3 B3 B6 C1 C2 C3 C4 C4 C6 D4 D5 D8 D8 J", "A4 A4 A5 A5 A6 B1 B4 C2 C5 D1 D2 D2 D3 D4 D6 D6 J", 0),
        ("draw", "A1 A1 B1 B1 C2 C2 D2 D2 A3 J", "C1 C1 D1 D1 A2 A2 J", 2usize)] {
        let (h, u) = (hand(h), hand(u));
        let bags: Vec<Counts> = parts(&u).into_iter().filter(|b| total(b) == bag).collect();
        let all = parts(&h);
        // Hands kept: legal placements; those that stop the opponent whatever the bag holds; the same without asking whether they are legal.
        let each = std::thread::available_parallelism().unwrap().get();
        let found: Vec<(usize, Vec<Counts>, Vec<Counts>)> = std::thread::scope(|t| {
            let v: Vec<_> = (0..each).map(|k| { let (all, bags, h, u) = (&all, &bags, &h, &u); t.spawn(move || {
                let mut s = Solver::new();
                let mut fits = |off: &Counts| s.fits(&std::array::from_fn(|t| 2 - off[t]));
                let mut n = (0, vec![], vec![]);
                for r in all.iter().skip(k).step_by(each).filter(|r| total(r) > 0) {
                    let legal = r != h && fits(&plus(r, u));
                    n.0 += legal as usize;
                    if bags.iter().all(|b| !fits(&plus(r, b))) { n.2.push(*r); if legal { n.1.push(*r); } }
                }
                n
            }) }).collect();
            v.into_iter().map(|x| x.join().unwrap()).collect()
        });
        let safe: Vec<Counts> = found.iter().flat_map(|x| x.1.clone()).collect();
        let block: Vec<Counts> = found.iter().flat_map(|x| x.2.clone()).collect();
        let small = |v: &[Counts]| v.iter().map(total).min().unwrap_or(0);
        println!("{name}: {} parts, {} legal placements, {} of them do not lose at once (fewest tiles kept {}), {} parts block (fewest {}), the whole hand {}, we go out {}",
            all.len(), found.iter().map(|x| x.0).sum::<usize>(), safe.len(), small(&safe), block.len(), small(&block), block.contains(&h), !Prover::new(0).blocks(&u));
        if bag == 0 {
            let mut p = Prover::new(200_000_000);
            println!("   points {} : {}, proof: win {:?}", penalty(&h), penalty(&u), p.force(&h, &u, name == "missed", Goal::Win).map(|w| w.map(|w| format!("{w:?}").chars().take(4).collect::<String>())));
            if name == "missed" { println!("   placed {:?}; proof: draw {:?}", safe.iter().map(|r| minus(&h, r)).map(|m| (0..NT).filter(|&t| m[t] > 0).collect::<Vec<_>>()).collect::<Vec<_>>(), p.force(&h, &u, true, Goal::Draw).map(|w| w.is_some())); }
        } else {
            println!("   after a draw at most {} tiles are neither ours nor on the table", total(&u) - 1);
        }
    }
}
fn rate(n: u64, seed: u64) {
    let cores = std::thread::available_parallelism().unwrap().get() as u64;
    let v: Vec<[u64; 7]> = std::thread::scope(|t| {
        let v: Vec<_> = (0..cores).map(|k| t.spawn(move || {
            let (mut r, mut s, mut c) = (Rng::new(seed + k), Solver::new(), [0; 7]);
            let mut tiles: Vec<usize> = (0..2 * NT).map(|i| i / 2).collect();
            for _ in 0..n / cores {
                let mut x = [2u8; NT];
                for i in 0..20 { let j = i + r.below(tiles.len() - i); tiles.swap(i, j); x[tiles[i]] -= 1; if i >= 13 { c[i - 13] += !s.fits(&x) as u64; } }
            }
            c
        })).collect();
        v.into_iter().map(|x| x.join().unwrap()).collect()
    });
    for i in 0..7 { let k: u64 = v.iter().map(|x| x[i]).sum(); println!("{} tiles: {k} of {} block, {:.4}%", i + 14, n / cores * cores, 100.0 * k as f64 / (n / cores * cores) as f64); }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "locks" => return locks(&a[2], &a[3]),
        "cases" => return cases(),
        "parts" => { for l in std::fs::read_to_string(&a[2]).unwrap().lines() { let h = hand(l); let r = rummi::cover_old::Cover::default().parts(&h, 0, penalty(&h), &mut 1_000_000_000).map(|v| v.len()); println!("{} tiles: {r:?} parts block; the hand itself blocks {}", total(&h), Prover::new(0).blocks(&h)); } return }
        "rate" => return rate(a[2].parse().unwrap(), a[3].parse().unwrap()),
        _ => {}
    }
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
