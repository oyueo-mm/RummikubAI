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
const START: u64 = M << 32;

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

/// Numbers 1 to 6 and, from the other end, 13 to 7 are done apart and joined. Questions about parts of the same hand share
/// most of their halves, so these are kept.
const CUT: usize = 6;
/// States kept before the halves are forgotten, 8 MB.
const ROOM: usize = 1 << 20;
#[derive(Default)]
pub struct Cover { now: Vec<u64>, next: Vec<u64>, halves: [HashMap<u64, (u32, u32), BuildHasherDefault<Mix>>; 2], states: Vec<u64> }
/// Quick hash of one number, for a set of tiles.
#[derive(Default)]
pub struct Mix(u64);
impl Hasher for Mix {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, _: &[u8]) { unreachable!() }
    fn write_u8(&mut self, x: u8) { self.write_u64(x as u64); }
    fn write_u128(&mut self, x: u128) { self.write_u64(x as u64); self.write_u64((x >> 64) as u64); }
    fn write_u64(&mut self, x: u64) { let y = (self.0.rotate_left(23) ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15); self.0 = y ^ y >> 29; }
}
impl Cover {
    /// Whether the full set without `off` can be split into melds. `off` holds at most `DENSE` tiles.
    pub fn without(&mut self, off: &Counts) -> bool {
        debug_assert!(off.iter().map(|&x| x as usize).sum::<usize>() <= DENSE);
        if self.states.len() > ROOM { self.states.clear(); for h in &mut self.halves { h.clear(); } }
        // Most sets need no joker, and the fewer are allowed the fewer states there are.
        (0..=2 - off[JOKER] as u64).any(|jokers| {
            let (a, b) = (self.half(off, 0, jokers), self.half(off, 1, jokers));
            let v = &self.states;
            v[a.0 as usize..a.1 as usize].iter().any(|&a| v[b.0 as usize..b.1 as usize].iter().any(|&b| joins(a, b, jokers)))
        })
    }
    /// Whether every part of `hand` but the whole lets the rest be split, and the whole does not: how many parts do not. For
    /// hands without a joker with more parts than can be asked one by one: parts with the same states at the cut are asked once.
    pub fn failing_parts(&mut self, hand: &Counts) -> (u64, u64, u64) {
        let mut sides: [HashMap<Vec<u64>, u64>; 2] = Default::default();
        for side in 0..2 {
            let kinds: Vec<usize> = (0..JOKER).filter(|&t| hand[t] > 0 && (t % 13 < CUT) == (side == 0)).collect();
            let mut x = [0; crate::solver::NT];
            loop {
                let (from, to) = self.half(&x, side, 2);
                let mut v = self.states[from as usize..to as usize].to_vec();
                v.sort_unstable();
                *sides[side].entry(v).or_default() += 1;
                self.states.clear();
                self.halves[side].clear();
                let Some(&t) = kinds.iter().find(|&&t| { if x[t] < hand[t] { true } else { x[t] = 0; false } }) else { break };
                x[t] += 1;
            }
        }
        let (mut all, mut fail) = (0, 0);
        for (a, n) in &sides[0] { for (b, m) in &sides[1] {
            all += n * m;
            if !a.iter().any(|&a| b.iter().any(|&b| joins(a, b, 2))) { fail += n * m; }
        } }
        (all, fail, (sides[0].len() * sides[1].len()) as u64)
    }
    /// The states at the cut, reached from 1 (0) or from 13 (1) with up to `jokers`.
    fn half(&mut self, off: &Counts, side: usize, jokers: u64) -> (u32, u32) {
        let number = |v: usize| (0..4).fold(0, |a, c| a << 2 | off[c * 13 + v] as u64);
        let key = if side == 0 { (0..CUT).fold(jokers, |a, v| a << 8 | number(v)) } else { (CUT..13).fold(jokers, |a, v| a << 8 | number(v)) };
        if let Some(&x) = self.halves[side].get(&key) { return x; }
        self.now.clear();
        self.now.push(START);
        for i in 0..if side == 0 { CUT } else { 13 - CUT } { self.step(off, if side == 0 { i } else { 12 - i }, jokers); }
        let from = self.states.len() as u32;
        self.states.extend(&self.now);
        let x = (from, self.states.len() as u32);
        self.halves[side].insert(key, x);
        x
    }
    /// Goes on by the number `v`.
    fn step(&mut self, off: &Counts, v: usize, jokers: u64) {
        let x = (0..4).fold(0, |a, c| a * 3 + 2 - off[c * 13 + v] as usize);
        self.next.clear();
        for &st in &self.now {
            let (s, r, q, used) = (st & M, st >> 16 & M, M - (st >> 32 & M), st >> 48);
            for j in 0..=jokers - used {
                // Short runs need a tile each at the next number: two, or three with the last joker.
                let cap = 0x2222 + if used + j == 1 { 0x1111 } else { 0 };
                for &p in &runs()[x][j as usize] {
                    if (p + H - r) & H != H { continue; }
                    let d = p + H - q;
                    let new = d & (((d & H) >> 3) * 7);
                    if (cap + H - (new + s)) & H != H { continue; }
                    let e = p + H - cap;
                    let kept = p - (e & (((e & H) >> 3) * 7));
                    let n = new + ((new + s) << 16) + ((M - kept) << 32) + ((used + j) << 48);
                    if self.next.iter().any(|&a| no_worse(a, n)) { continue; }
                    self.next.retain(|&a| !no_worse(n, a));
                    self.next.push(n);
                }
            }
        }
        std::mem::swap(&mut self.now, &mut self.next);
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
fn no_worse(a: u64, b: u64) -> bool { ((b | HIGH) - a) & HIGH == HIGH }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{rng::Rng, solver::{Solver, NT}};
    #[test]
    fn agrees_with_the_solver() {
        let (mut r, mut s, mut c, mut n) = (Rng::new(77), Solver::new(), Cover::default(), [0; 2]);
        for i in 0..12_000 {
            let mut x: Counts = [0; NT];
            x[JOKER] = (i % 3) as u8;
            let (tiles, wide) = (if i % 2 == 0 { 7 + r.below(10) } else { 7 + r.below(DENSE - 6) }, [2, 4, 7, 13][r.below(4)]);
            let from = r.below(14 - wide);
            for _ in i % 3..tiles { let t = r.below(4) * 13 + from + r.below(wide); if x[t] < 2 { x[t] += 1; } }
            let rest: Counts = std::array::from_fn(|t| 2 - x[t]);
            let can = s.solve(&rest, &[0; NT], &[1; NT], false).is_some();
            assert_eq!(c.without(&x), can, "{x:?}");
            n[can as usize] += 1;
        }
        assert!(n[0] > 1000 && n[1] > 1000, "{n:?}");
    }
}
