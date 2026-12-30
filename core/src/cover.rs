//! Only whether a set of tiles can be split into melds, much faster than `Solver`, which also says how and what is best.
//! After the program `Rummikub13.cpp` that GPT wrote for 호호 (2026-12-28), checked here against `Solver`.
//!
//! One number after the other. For every colour a state holds the runs that reach the number before (q), those of them that
//! are still shorter than three (r) and that have only one tile (s). With p tiles in runs at the next number, p >= r; going on
//! with as many runs as possible is never worse, so max(0, p - q) runs are new and the state becomes (p, s + new, new).
//! A state with no fewer runs, no more short ones and no more jokers used makes another one unnecessary.
use crate::solver::{Counts, JOKER};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::OnceLock;

/// Up to this many tiles off the table every spare joker finds a place, so using at most the jokers there are is enough.
pub const DENSE: usize = 51;
// Four bits a colour, from below: s, r, 7 - q; then the jokers used. Less is better everywhere.
const M: u64 = 0x7777;
const H: u64 = 0x8888;
const HIGH: u64 = 0x8888_8888_8888_8888;
pub const START: u64 = M << 32;

/// For the tiles of one number (counts of the colours in base 3) and 0 to 2 jokers among them: how many of each colour can go
/// to runs so that the others form groups.
fn runs() -> &'static Vec<[Vec<u64>; 3]> {
    static T: OnceLock<Vec<[Vec<u64>; 3]>> = OnceLock::new();
    T.get_or_init(|| (0..81usize).map(|x| {
        let have = [x / 27, x / 9 % 3, x / 3 % 3, x % 3];
        std::array::from_fn(|jokers| {
            let mut v = vec![];
            for (a, b) in (0..16).map(|i| (i / 4, i % 4)) {
                let mut n = have;
                if jokers > 0 { n[a] += 1; }
                if jokers > 1 { n[b] += 1; }
                for i in 0..625usize {
                    let p = [i / 125, i / 25 % 5, i / 5 % 5, i % 5];
                    if (0..4).any(|c| p[c] > n[c]) { continue; }
                    let g: Vec<usize> = (0..4).map(|c| n[c] - p[c]).collect();
                    // Dealt out in turn to as many groups as the most frequent colour needs, each gets three or four.
                    if g.iter().sum::<usize>() >= 3 * g.iter().max().unwrap() { v.push((0..4).fold(0, |s, c| s | (p[c] as u64) << (4 * c))); }
                }
            }
            v.sort_unstable();
            v.dedup();
            v.reverse();
            v
        })
    }).collect())
}

/// The same without what fewer jokers can do too: where not all jokers have to be used, a state with more used is then no better.
fn fresh() -> &'static Vec<[Vec<u64>; 3]> {
    static T: OnceLock<Vec<[Vec<u64>; 3]>> = OnceLock::new();
    T.get_or_init(|| runs().iter().map(|r| std::array::from_fn(|j| r[j].iter().filter(|p| !r[..j].iter().any(|v| v.contains(p))).copied().collect())).collect())
}

/// Numbers 1 to 6 and, from the other end, 13 to 7 are done apart and joined.
const CUT: usize = 6;
/// Sets of states kept in one table before all are forgotten, about 60 MB.
const ROOM: usize = 1 << 17;
/// What a set of states becomes with the tiles of the next number is kept: the same few thousand sets come back all the time.
/// One of these for each number of jokers that may be used, and one for each that must be.
#[derive(Default)]
pub struct Steps { jokers: u64, exact: bool, trim: bool, pub sets: Vec<Vec<u64>>, ids: HashMap<Vec<u64>, u32>, after: Vec<[u32; 81]>, one: HashMap<u64, (u32, u32), BuildHasherDefault<Mix>>, pool: Vec<u64> }
#[derive(Default)]
pub struct Cover { kinds: [Steps; 6], /// Work in units of about 0.1 microseconds.
    pub work: usize }
/// Quick hash of one number, for a set of tiles.
#[derive(Default)]
pub struct Mix(u64);
impl Mix { pub fn of(v: &[u64]) -> u64 { let mut h = Mix(0); for &x in v { h.write_u64(x); } h.0.wrapping_mul(0x9e37_79b9_7f4a_7c15) } }
impl Hasher for Mix {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, x: &[u8]) { for x in x.chunks(8) { self.write_u64(x.iter().fold(0, |a, &x| a << 8 | x as u64)); } }
    fn write_u8(&mut self, x: u8) { self.write_u64(x as u64); }
    fn write_u128(&mut self, x: u128) { self.write_u64(x as u64); self.write_u64((x >> 64) as u64); }
    fn write_u64(&mut self, x: u64) { let y = (self.0.rotate_left(23) ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15); self.0 = y ^ y >> 29; }
}
impl Steps {
    /// The first set, number 0, holds the state before the first number.
    pub fn new(jokers: usize, exact: bool) -> Self { let mut k = Steps { jokers: jokers as u64, exact, ..Default::default() }; k.id(vec![START]); k }
    /// For following one side to the end: states are trimmed, and sets 0 to 2 are the first ones with so many jokers off the table.
    pub fn trimmed(exact: bool) -> Self { let mut k = Steps { jokers: 2, exact, trim: true, ..Default::default() }; for j in 0..3 { k.id(vec![START + (j << 48)]); } k }
    fn id(&mut self, v: Vec<u64>) -> u32 {
        if let Some(&i) = self.ids.get(&v) { return i; }
        let i = self.sets.len() as u32;
        self.sets.push(v.clone());
        self.after.push([u32::MAX; 81]);
        self.ids.insert(v, i);
        i
    }
    /// The set after `s` with the tiles `x` of one number.
    #[inline(always)]
    pub fn next(&mut self, s: u32, x: usize, work: &mut usize) -> u32 {
        let t = self.after[s as usize][x];
        if t != u32::MAX { return t; }
        let (mut w, mut tried) = (vec![], 0);
        for i in 0..self.sets[s as usize].len() {
            let u = self.sets[s as usize][i];
            let key = u << 7 ^ x as u64;
            let (l, h) = match self.one.get(&key) {
                Some(&r) => r,
                None => {
                    let mut r = advance(u, x, self.jokers, self.exact, false);
                    if self.trim { r = r.into_iter().filter_map(trim).collect(); }
                    let at = self.pool.len() as u32;
                    self.pool.extend(&r);
                    let r = (at, self.pool.len() as u32);
                    self.one.insert(key, r);
                    r
                }
            };
            for i in l..h { add(&mut w, self.pool[i as usize], self.exact); tried += w.len(); }
        }
        *work += 10 + tried / 32;
        w.sort_unstable();
        let t = self.id(w);
        self.after[s as usize][x] = t;
        t
    }
}
/// Two tiles of each colour a number and the jokers left: more runs than there can be tiles for are cut down to that, and a state
/// that needs more than the jokers left is gone.
#[inline(always)]
pub fn trim(t: u64) -> Option<u64> {
    let left = 2 - (t >> 48);
    let over = |a: u64, b: u64| { let d = a + H - b; d & (((d & H) >> 3) * 7) };
    if (over(t >> 16 & M, 0x2222) + over(t & M, 0x2222)).wrapping_mul(0x1111) >> 12 & 15 > left { return None; }
    Some(t + (over(M - (t >> 32 & M), 0x2222 + left * 0x1111) << 32))
}
fn add(v: &mut Vec<u64>, n: u64, exact: bool) {
    let same = |a: u64| !exact || a >> 48 == n >> 48;
    if v.iter().any(|&a| no_worse(a, n) && same(a)) { return; }
    v.retain(|&a| !(no_worse(n, a) && same(a)));
    v.push(n);
}
/// Where one state can go with the tiles `x` of the next number. `later`: numbers up to 10, where no new run has to begin with a
/// joker: a run of four does without it, and in one of three it can go to the other end.
pub fn advance(st: u64, x: usize, jokers: u64, exact: bool, later: bool) -> Vec<u64> {
    let mut next = vec![];
    for j in 0..=jokers - (st >> 48) { step(st, x, j, exact, later, |n| add(&mut next, n, exact)); }
    next
}
/// The same with `j` more jokers used, whatever is no worse than what.
#[inline(always)]
pub fn step(st: u64, x: usize, j: u64, exact: bool, later: bool, mut to: impl FnMut(u64)) {
    let (s, r, q, used) = (st & M, st >> 16 & M, M - (st >> 32 & M), st >> 48);
    let have = [x / 27, x / 9 % 3, x / 3 % 3, x % 3].iter().enumerate().fold(0, |a, (c, &n)| a | (n as u64) << (4 * c));
    // Short runs need a tile each at the next number: two, or three with the last joker.
    let cap = 0x2222 + if used + j == 1 { 0x1111 } else { 0 };
    for &p in &(if exact { runs() } else { fresh() })[x][j as usize] {
        if (p + H - r) & H != H { continue; }
        // More runs in a colour than there were and than it has tiles.
        if later && j > 0 && !(q + H - p) & !(have + H - p) & H != 0 { continue; }
        let d = p + H - q;
        let new = d & (((d & H) >> 3) * 7);
        if (cap + H - (new + s)) & H != H { continue; }
        let e = p + H - cap;
        let kept = p - (e & (((e & H) >> 3) * 7));
        to(new + ((new + s) << 16) + ((M - kept) << 32) + ((used + j) << 48));
    }
}
impl Cover {
    /// The table for up to `jokers`, or for exactly so many.
    fn steps(&mut self, jokers: usize, exact: bool) -> &mut Steps {
        let k = &mut self.kinds[jokers + 3 * exact as usize];
        if k.sets.is_empty() || k.sets.len() > ROOM {
            *k = Steps::new(jokers, exact);
        }
        k
    }
    /// Whether the full set without `off` can be split into melds.
    pub fn without(&mut self, off: &Counts) -> bool {
        let most = 2 - off[JOKER] as usize;
        // Most sets need no joker, and the fewer are allowed the fewer states there are. With few tiles on the table every joker has to find its place.
        let exact = off.iter().map(|&x| x as usize).sum::<usize>() > DENSE;
        let row = |n: usize| (0..4).fold(0, |a, c| a * 3 + 2 - off[c * 13 + n] as usize);
        (if exact { most } else { 0 }..=most).any(|jokers| {
            let mut work = 2;
            let k = self.steps(jokers, exact);
            let a = (0..CUT).fold(0, |s, n| k.next(s, row(n), &mut work));
            let b = (CUT..13).rev().fold(0, |s, n| k.next(s, row(n), &mut work));
            let (a, b, jokers) = (&k.sets[a as usize], &k.sets[b as usize], jokers as u64);
            let r = a.iter().any(|&a| b.iter().any(|&b| joins(a, b, jokers) && (!exact || (a >> 48) + (b >> 48) == jokers)));
            self.work += work;
            r
        })
    }
}
/// Whether the runs that reach the cut from both sides make whole ones. A short run goes on with one of the other side, but
/// two that have one tile each are still too short together; a run of three needs no other.
#[inline(always)]
fn joins(a: u64, b: u64, jokers: u64) -> bool {
    let (qa, qb, s) = (M - (a >> 32 & M), M - (b >> 32 & M), (a & M) + (b & M));
    (a >> 48) + (b >> 48) <= jokers && (qb + H - (a >> 16 & M)) & (qa + H - (b >> 16 & M)) & (qa + H - s) & (qb + H - s) & H == H
}
#[inline(always)]
pub fn no_worse(a: u64, b: u64) -> bool { ((b | HIGH) - a) & HIGH == HIGH }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{rng::Rng, solver::{Solver, NT}};
    #[test]
    fn agrees_with_the_solver() {
        let (mut r, mut s, mut c, mut n) = (Rng::new(77), Solver::new(), Cover::default(), [0; 2]);
        for i in 0..12_000 {
            let mut x: Counts = [0; NT];
            x[JOKER] = (i / 2 % 3) as u8;
            let (tiles, wide) = (if i % 2 == 0 { 7 + r.below(10) } else { 7 + r.below(76) }, [2, 4, 7, 13][r.below(4)]);
            let from = r.below(14 - wide);
            for _ in 0..tiles { let t = r.below(4) * 13 + from + r.below(wide); if x[t] < 2 { x[t] += 1; } }
            let rest: Counts = std::array::from_fn(|t| 2 - x[t]);
            let can = s.solve(&rest, &[0; NT], &[1; NT], false).is_some();
            assert_eq!(c.without(&x), can, "{x:?}");
            n[can as usize] += 1;
        }
        assert!(n[0] > 1000 && n[1] > 1000, "{n:?}");
    }
}
