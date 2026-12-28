//! Only whether a set of tiles can be split into melds, much faster than `Solver`, which also says how and what is best.
//! After the program `Rummikub13.cpp` that GPT wrote for 호호 (2026-12-28), checked here against `Solver`.
//!
//! One number after the other. For every colour a state holds the runs that reach the number before (q), those of them that
//! are still shorter than three (r) and that have only one tile (s). With p tiles in runs at the next number, p >= r; going on
//! with as many runs as possible is never worse, so max(0, p - q) runs are new and the state becomes (p, s + new, new).
//! A state with no fewer runs, no more short ones and no more jokers used makes another one unnecessary.
use crate::solver::{Counts, JOKER};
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

#[derive(Default)]
pub struct Cover { now: Vec<u64>, next: Vec<u64> }
impl Cover {
    /// Whether the full set without `off` can be split into melds. `off` holds at most `DENSE` tiles.
    pub fn without(&mut self, off: &Counts) -> bool {
        debug_assert!(off.iter().map(|&x| x as usize).sum::<usize>() <= DENSE);
        (0..=2 - off[JOKER] as u64).any(|jokers| self.with(off, jokers))
    }
    fn with(&mut self, off: &Counts, jokers: u64) -> bool {
        let t = runs();
        self.now.clear();
        self.now.push(START);
        for v in 0..13 {
            let x = (0..4).fold(0, |a, c| a * 3 + 2 - off[c * 13 + v] as usize);
            self.next.clear();
            for &st in &self.now {
                let (s, r, q, used) = (st & M, st >> 16 & M, M - (st >> 32 & M), st >> 48);
                for j in 0..=jokers - used {
                    // Short runs need a tile each at the next number: two, or three with the last joker.
                    let cap = 0x2222 + if used + j == 1 { 0x1111 } else { 0 };
                    for &p in &t[x][j as usize] {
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
            if self.next.is_empty() { return false; }
            std::mem::swap(&mut self.now, &mut self.next);
        }
        self.now.iter().any(|a| a & 0xffff_ffff == 0)
    }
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
