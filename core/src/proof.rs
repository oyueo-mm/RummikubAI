//! Proofs for the end of the game: bag empty, both players opened, all cards known. Nothing here is an estimate.
//!
//! Only the tiles not on the table matter. A hand R *blocks* when the full set without R cannot be split into melds: then
//! the opponent cannot go out. Whoever has fewer points can sit and pass, so (the overtaking theorem, `.context/DECISIONS.md`)
//! if a goal can be forced at all, it can be forced by going out, by passing while the points already meet the goal, or by
//! one placement that blocks and brings the points to the goal: a slower plan must also survive an opponent who only
//! passes, and against that opponent its placements can be merged into one. Points only fall along such a line.
use crate::cover::{Mix, DENSE};
use crate::endgame::surely_goes_out;
use crate::game::{penalty, total, value_of};
use crate::solver::{Counts, Solver, JOKER, NT};
use std::collections::{HashMap, HashSet};
use std::hash::BuildHasherDefault;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Goal { Win, Draw }
impl Goal {
    fn met(self, mine: u32, theirs: u32) -> bool { match self { Goal::Win => mine < theirs, Goal::Draw => mine <= theirs } }
    /// What the opponent needs to spoil it.
    fn against(self) -> Goal { match self { Goal::Win => Goal::Draw, Goal::Draw => Goal::Win } }
}

/// How to reach a goal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way { Out, Pass, /// the hand to keep
    Keep(Counts) }

/// Every hand of up to 9 tiles that blocks, by points. Two bits a tile type: one for the first copy, one for the second.
pub struct Blockers(Vec<(u32, u128)>, HashSet<u128>);
fn bits(x: &Counts) -> u128 { (0..NT).fold(0, |a, t| a | ((1u128 << x[t]) - 1) << (2 * t)) }
fn unbits(b: u128) -> Counts { std::array::from_fn(|t| (b >> (2 * t) & 3).count_ones() as u8) }
impl Blockers {
    /// From one hand for each class of hands that differ by colours or by turning the numbers round.
    pub fn new(classes: &[Counts]) -> Self {
        let mut v = vec![];
        for x in classes {
            for i in 0..256usize {
                let p = [i / 64, i / 16 % 4, i / 4 % 4, i % 4];
                if (0..4).any(|c| !p.contains(&c)) { continue; }
                for flip in [false, true] {
                    let y: Counts = std::array::from_fn(|t| if t == JOKER { x[t] } else { x[p[t / 13] * 13 + if flip { 12 - t % 13 } else { t % 13 }] });
                    v.push((penalty(&y), bits(&y)));
                }
            }
        }
        v.sort_unstable();
        v.dedup();
        let all = v.iter().map(|x| x.1).collect();
        Blockers(v, all)
    }
    pub fn len(&self) -> usize { self.0.len() }
    /// Whether some hand of the list is part of `hand`.
    pub fn within(&self, hand: &Counts) -> bool { let have = bits(hand); self.0.iter().any(|x| x.1 & !have == 0) }
}

#[derive(Default)]
pub struct Prover {
    /// Finds the small hands at once and makes "no such hand" cheap to prove.
    pub list: Option<Arc<Blockers>>,
    solver: Solver,
    /// Work left, about 0.1 microseconds each; at 0 every open question is answered with `None`.
    pub budget: usize,
    known: HashMap<(u128, u128, bool), Option<Counts>, BuildHasherDefault<Mix>>,
    blocks: HashMap<u128, bool, BuildHasherDefault<Mix>>,
}

/// The parts of a hand worth more than `from` and up to `to` points, with `least` tiles or more, that `surely_goes_out` leaves
/// open, as `bits` below their points. `tiles`: type and copies, cheapest first. False when there are more than `room` to look at.
struct Parts<'a> { tiles: &'a [(usize, u8)], from: u32, to: u32, least: usize, room: usize, out: Vec<u128> }
impl Parts<'_> {
    /// `same`: tiles taken of the number of the last one; `over`: tiles beyond two of a number, and jokers, as `surely_goes_out` counts them.
    fn walk(&mut self, i: usize, x: u128, n: usize, points: u32, same: usize, over: usize) -> bool {
        if self.room == 0 { return false; }
        self.room -= 1;
        // The tiles still to come are worth at least as much as this one.
        let Some(&(t, have)) = self.tiles.get(i).filter(|t| points + value_of(t.0) <= self.to) else {
            if points > self.from && n >= self.least && over > 2 { self.out.push((points as u128) << 2 * NT | x); }
            return true;
        };
        if n + ((self.to - points) / value_of(t)) as usize + 1 <= self.least { return true; }
        let same = if i > 0 && value_of(self.tiles[i - 1].0) == value_of(t) { same } else { 0 };
        for k in 0..=have as usize {
            let p = points + k as u32 * value_of(t);
            if p > self.to { break; }
            let more = if t == JOKER { k } else { (same + k).saturating_sub(2) - same.saturating_sub(2) };
            if !self.walk(i + 1, x | ((1u128 << k) - 1) << (2 * t), n + k, p, same + k, over + more) { return false; }
        }
        true
    }
}

impl Prover {
    pub fn new(budget: usize) -> Self { Prover { budget, ..Default::default() } }
    /// Whether an opponent who has opened cannot go out when exactly `hand` is off the table and not theirs.
    pub fn blocks(&mut self, hand: &Counts) -> bool {
        if surely_goes_out(hand, 0) { return false; }
        if let Some(l) = self.list.as_ref().filter(|_| total(hand) <= 9) { return l.1.contains(&bits(hand)); }
        self.open(hand, bits(hand))
    }
    /// `blocks` for a hand that `surely_goes_out` and the list leave open. `key`: its `bits`.
    fn open(&mut self, hand: &Counts, key: u128) -> bool {
        if let Some(&b) = self.blocks.get(&key) { return b; }
        let b = !self.covers(hand);
        self.blocks.insert(key, b);
        b
    }
    /// Whether the player to move, with `hand` against `foe`, can force the goal. `passed`: the opponent has just passed.
    /// `None` when the budget ran out.
    pub fn force(&mut self, hand: &Counts, foe: &Counts, passed: bool, goal: Goal) -> Option<Option<Way>> {
        if !self.blocks(foe) { return Some(Some(Way::Out)); }
        let mut open = false;
        if goal.met(penalty(hand), penalty(foe)) {
            if passed { return Some(Some(Way::Pass)); }
            if self.blocks(hand) {
                match self.overtake(foe, hand, goal.against()) { Some(None) => return Some(Some(Way::Pass)), None => open = true, _ => {} }
            }
        }
        match self.overtake(hand, foe, goal) { Some(Some(r)) => Some(Some(Way::Keep(r))), Some(None) if !open => Some(None), _ => None }
    }
    /// The hand to keep after one placement that blocks, meets the goal on points and cannot be answered. `foe` must block.
    fn overtake(&mut self, hand: &Counts, foe: &Counts, goal: Goal) -> Option<Option<Counts>> {
        let key = (bits(hand), bits(foe), goal == Goal::Win);
        if let Some(r) = self.known.get(&key) { return Some(*r); }
        let theirs = penalty(foe);
        let most = match goal { Goal::Win if theirs == 0 => return Some(None), Goal::Win => theirs - 1, Goal::Draw => theirs };
        let mut open = false;
        // Few points first: that leaves the opponent the fewest answers.
        let tiles: Vec<(usize, u8)> = (0..JOKER).map(|i| i % 4 * 13 + i / 4).chain([JOKER]).filter(|&t| hand[t] > 0).map(|t| (t, hand[t])).collect();
        let (list, have) = (self.list.clone(), bits(hand));
        let listed = list.is_some();
        let least = if listed { 10 } else { 7 };
        let (mut from, mut to, mut at) = (0, most.min(20), 0);
        loop {
            let mut found = vec![];
            if let Some(l) = &list {
                while at < l.0.len() && l.0[at].0 <= to { let (points, x) = l.0[at]; if x & !have == 0 { found.push((points as u128) << 2 * NT | x); } at += 1; }
            }
            let mut p = Parts { tiles: &tiles, from, to, least, room: self.budget.saturating_mul(4), out: found };
            let (room, all) = (p.room, p.walk(0, 0, 0, 0, 0, 0));
            self.budget = self.budget.saturating_sub((room - p.room) / 4);
            if !all { return None; }
            p.out.sort_unstable();
            for r in p.out {
                let r = r & ((1 << 2 * NT) - 1);
                if r == have { continue; }
                if self.budget == 0 { return None; }
                let (id, r) = (r, unbits(r));
                if !(if listed { self.blocks(&r) } else { self.open(&r, id) }) || !self.fits(&std::array::from_fn(|t| r[t] + foe[t])) { continue; }
                match self.overtake(foe, &r, goal.against()) {
                    Some(None) => { self.known.insert(key, Some(r)); return Some(Some(r)); }
                    None => open = true,
                    _ => {}
                }
            }
            if to == most { break; }
            (from, to) = (to, most.min(to + 5 + to / 5));
        }
        if open { return None; }
        self.known.insert(key, None);
        Some(None)
    }
    /// The hand with the fewest points among all that a placement can leave without letting the opponent go out at once.
    /// Asks about every part of the hand; `None` also when there are more than `most`.
    pub fn defence(&mut self, hand: &Counts, foe: &Counts, most: usize) -> Option<Counts> {
        let all = (0..NT).try_fold(1usize, |n, t| n.checked_mul(hand[t] as usize + 1)).filter(|&n| n <= most)?;
        let mut best: Option<(u32, Counts)> = None;
        for i in 1..all - 1 {
            let mut k = i;
            let r: Counts = std::array::from_fn(|t| { let n = hand[t] as usize + 1; let x = k % n; k /= n; x as u8 });
            let points = penalty(&r);
            if best.map_or(false, |b| points >= b.0) || surely_goes_out(&r, 0) || self.covers(&r) { continue; }
            if self.fits(&std::array::from_fn(|t| r[t] + foe[t])) { best = Some((points, r)); }
        }
        best.map(|b| b.1)
    }
    /// Whether everything but the tiles `off` can be laid out.
    fn fits(&mut self, off: &Counts) -> bool {
        if surely_goes_out(off, 0) { return true; }
        self.covers(off)
    }
    fn covers(&mut self, off: &Counts) -> bool {
        self.budget = self.budget.saturating_sub(if total(off) <= DENSE { 100 } else { 5000 });
        self.solver.fits(&std::array::from_fn(|t| 2 - off[t]))
    }
}

/// Plays the end out over every hand that can be kept, to check `Prover` and to count what each rule saves. Small hands only.
pub struct Full {
    pub p: Prover,
    /// 0: every legal move. 1: no placement after which the opponent goes out at once. 2: also the overtaking theorem.
    pub cut: u8,
    pub states: HashMap<(Counts, Counts, bool), i8>,
    pub checks: usize,
    legal: HashMap<Counts, bool>,
    parts: HashMap<Counts, Arc<Vec<Counts>>>,
}
impl Full {
    pub fn new(cut: u8) -> Self { Full { p: Prover::new(0), cut, states: HashMap::new(), checks: 0, legal: HashMap::new(), parts: HashMap::new() } }
    /// Whether everything but the tiles `off` can be laid out.
    pub fn legal(&mut self, off: &Counts) -> bool {
        self.checks += 1;
        if surely_goes_out(off, 0) { return true; }
        if let Some(&x) = self.legal.get(off) { return x; }
        let x = !self.p.blocks(off);
        self.legal.insert(*off, x);
        x
    }
    /// The hands that may be kept of `h`, but for legality.
    fn parts(&mut self, h: &Counts) -> Arc<Vec<Counts>> {
        if let Some(x) = self.parts.get(h) { return x.clone(); }
        let (mut v, mut r) = (vec![], *h);
        while let Some(t) = (0..NT).find(|&t| if r[t] > 0 { true } else { r[t] = h[t]; false }) {
            r[t] -= 1;
            if self.cut == 0 || self.p.blocks(&r) { v.push(r); }
        }
        let v = Arc::new(v);
        self.parts.insert(*h, v.clone());
        v
    }
    /// 1 win, 0 draw, -1 loss for the player to move.
    pub fn value(&mut self, h: &Counts, f: &Counts, passed: bool) -> i8 {
        if let Some(&x) = self.states.get(&(*h, *f, passed)) { return x; }
        let (mine, theirs) = (penalty(h), penalty(f));
        let mut best = -1;
        if !self.p.blocks(f) { best = 1; } else {
            if passed { best = (theirs as i32 - mine as i32).signum() as i8; } else if self.cut < 2 || mine <= theirs { best = -self.value(f, h, true); }
            for r in self.parts(h).iter() {
                if best == 1 { break; }
                if self.cut == 2 && penalty(r) > theirs { continue; }
                let off: Counts = std::array::from_fn(|i| r[i] + f[i]);
                if self.legal(&off) { best = best.max(-self.value(f, r, false)); }
            }
        }
        self.states.insert((*h, *f, passed), best);
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    fn hand(x: &str) -> Counts { x.split_whitespace().fold([0; NT], |mut c, t| { c[if t == "J" { JOKER } else { "ABCD".find(&t[..1]).unwrap() * 13 + t[1..].parse::<usize>().unwrap() - 1 }] += 1; c }) }
    fn check(q: &mut Full, a: &Counts, b: &Counts, passed: bool) -> i8 {
        let full = q.value(a, b, passed);
        let mut p = Prover::new(usize::MAX);
        let (w, d) = (p.force(a, b, passed, Goal::Win).unwrap(), p.force(a, b, passed, Goal::Draw).unwrap());
        assert_eq!(full, if w.is_some() { 1 } else if d.is_some() { 0 } else { -1 }, "{a:?} {b:?} {passed}");
        // The way itself holds, not only the verdict.
        for (way, least) in [(w, 1), (d, 0)] {
            if let Some(Way::Keep(r)) = way { let off = std::array::from_fn(|i| r[i] + b[i]); assert!(q.legal(&off) && -q.value(b, &r, false) >= least); }
        }
        full
    }
    /// Random pairs of blocking hands: a small blocking pattern in random colours, perhaps upside down, and `extra` more tiles.
    fn compare(seed: u64, extra: usize, games: usize) -> ([usize; 3], usize) {
        let shapes = ["A1 A1 B1 B1 C2 C2 J", "A1 A1 B1 B1 C3 C3 J", "A2 A2 B2 B2 C3 C3 J", "A1 A1 B1 B1 A2 A2 C2 C2 B3", "A1 A1 B1 B1 C1 D2 D2 D3 D3", "A1 A1 B1 B1 C2 C2 D2 D2 A3"].map(hand);
        let (mut r, mut n, mut turned, mut done) = (Rng::new(seed), [0; 3], 0, 0);
        while done < games {
            let (mut h, mut u) = ([[0u8; NT]; 2], [0u8; NT]);
            let flip = r.below(3) == 0;
            for x in h.iter_mut() {
                let (s, mut c) = (&shapes[r.below(shapes.len())], [0, 1, 2, 3]);
                for i in 0..3 { c.swap(i, i + r.below(4 - i)); }
                x[JOKER] = s[JOKER];
                for t in 0..JOKER { x[c[t / 13] * 13 + if flip { 12 - t % 13 } else { t % 13 }] = s[t]; }
                for _ in 0..extra { x[r.below(NT)] += 1; }
                for t in 0..NT { u[t] += x[t]; }
            }
            if u.iter().any(|&x| x > 2) { continue; }
            let mut q = Full::new(0);
            if !q.legal(&u) || !q.p.blocks(&h[0]) || !q.p.blocks(&h[1]) { continue; }
            done += 1;
            for (a, b) in [(0, 1), (1, 0)] { for passed in [false, true] {
                let x = check(&mut q, &h[a], &h[b], passed);
                n[(x + 1) as usize] += 1;
                turned += (x as i32 != (penalty(&h[b]) as i32 - penalty(&h[a]) as i32).signum()) as usize; // against the points
            } }
        }
        (n, turned)
    }
    #[test]
    fn proofs_agree_with_playing_out_every_move() {
        let (n, turned) = compare(11, 1, 12);
        assert!(n[0] > 3 && n[2] > 3 && turned > 3, "{n:?} {turned}");
    }
    /// The same with larger hands: `cargo test --release larger -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn proofs_agree_on_larger_hands() {
        std::thread::scope(|s| for k in 0..4 { s.spawn(move || println!("{:?}", compare(100 + k, 1 + k as usize % 3, [60, 25, 8][k as usize % 3]))); });
    }
    /// With 13 or 14 blocking points against more a win is certain, with 15 a draw, with 16 nothing.
    #[test]
    fn fifteen_points_can_be_caught_and_sixteen_beaten() {
        let mut q = Full::new(0);
        let foe = hand("C1 C1 D1 D1 B2 B2 D2 D2 C3 A9");
        assert_eq!(check(&mut q, &foe, &hand("A1 A1 B1 B1 A2 A2 C2 C2 B3"), false), 0);
        assert_eq!(check(&mut q, &foe, &hand("A1 A1 B1 B1 A2 A2 C2 C2 A4"), false), 1);
    }
}
