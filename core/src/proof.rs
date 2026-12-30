//! Proofs for the end of the game: bag empty, both players opened, all cards known. Nothing here is an estimate.
//!
//! Only the tiles not on the table matter. A hand R *blocks* when the full set without R cannot be split into melds: then
//! the opponent cannot go out. Whoever has fewer points can sit and pass, so (the overtaking theorem, `.context/DECISIONS.md`)
//! if a goal can be forced at all, it can be forced by going out, by passing while the points already meet the goal, or by
//! one placement that blocks and brings the points to the goal: a slower plan must also survive an opponent who only
//! passes, and against that opponent its placements can be merged into one. Points only fall along such a line.
use crate::block::{byte, digit, worth, Bar, Bits, NEVER};
use crate::cover::{Cover, Mix, Steps};
use crate::endgame::surely_goes_out;
use crate::game::{penalty, total};
use crate::solver::{Counts, JOKER, NT};
use std::collections::{HashMap, HashSet};
use std::hash::BuildHasherDefault;
use std::{rc::Rc, sync::Arc};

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
fn bits(x: &Counts) -> Bits { (0..NT).fold(0, |a, t| a | ((1u128 << x[t]) - 1) << if t == JOKER { 104 } else { 8 * (t % 13) + 2 * (t / 13) }) }
fn unbits(b: Bits) -> Counts { std::array::from_fn(|t| (b >> if t == JOKER { 104 } else { 8 * (t % 13) + 2 * (t / 13) } & 3).count_ones() as u8) }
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

/// Most tiles in a hand to make a diagram of: with more it seldom fits any budget.
const MOST: u32 = 41;
/// Work between two numberings of the sets of states.
const MANY: usize = 1 << 18;
/// What a question about parts of a hand from number `i` on has already failed with, or its fewest points. `id`: of the diagram.
#[derive(Clone, Copy, Default)]
struct Bad { hand: Bits, foe: Bits, node: u32, set: u32, id: u32, room: i32 }
#[derive(Clone, Copy, Default)]
struct Low { hand: Bits, node: u32, id: u32, least: i32, room: i32 }
/// The search for one hand to keep.
struct Walk { side: usize, id: u32, hand: Bits, foe: Bits, goal: Goal, /// points: those up to `from` have been tried
    from: i32, cap: i32, jokers: u32, legal: usize, found: Option<Bits> }

#[derive(Default)]
pub struct Prover {
    /// Finds the small hands at once and makes "no such hand" cheap to prove.
    pub list: Option<Arc<Blockers>>,
    /// Work left, about 0.1 microseconds each; at 0 every open question is answered with `None`.
    pub budget: usize,
    /// Work taken from `budget` to stop a question at once, given back when it ends.
    spare: usize,
    known: HashMap<(Bits, Bits, bool), Option<Bits>, BuildHasherDefault<Mix>>,
    /// For an opponent's hand and goal: hands to keep that reach it, whoever has them, and hands from which nothing does. A part of
    /// such a hand does no better: it can keep nothing else, and what follows depends on the hand kept alone.
    sure: HashMap<(Bits, bool), (Vec<Bits>, Vec<Bits>), BuildHasherDefault<Mix>>,
    blocks: HashMap<u128, bool, BuildHasherDefault<Mix>>,
    cover: Cover,
    /// One for each player, for the hand in the first question; it serves for every part of that hand. With each: its number, the
    /// work that was not enough to make it, and answers that worked elsewhere, to be tried first.
    bars: [(Rc<Bar>, u32, usize, Vec<Bits>); 2],
    made: u32,
    /// The tiles on the table so far as sets of states. `loose`: spare jokers always find a place.
    legal: Steps,
    loose: bool,
    bad: Vec<Bad>,
    low: Vec<Low>,
}

impl Prover {
    pub fn new(budget: usize) -> Self { Prover { budget, ..Default::default() } }
    /// Whether an opponent who has opened cannot go out when exactly `hand` is off the table and not theirs.
    pub fn blocks(&mut self, hand: &Counts) -> bool {
        if surely_goes_out(hand, 0) { return false; }
        if let Some(l) = self.list.as_ref().filter(|_| total(hand) <= 9) { return l.1.contains(&bits(hand)); }
        let key = bits(hand);
        if let Some(&b) = self.blocks.get(&key) { return b; }
        let b = !self.covers(hand);
        self.blocks.insert(key, b);
        b
    }
    /// Whether the player to move, with `hand` against `foe`, can force the goal. `passed`: the opponent has just passed.
    /// `None` when the budget ran out.
    pub fn force(&mut self, hand: &Counts, foe: &Counts, passed: bool, goal: Goal) -> Option<Option<Way>> {
        if !self.blocks(foe) { return Some(Some(Way::Out)); }
        let side = self.seat(hand, foe);
        let (a, f) = (bits(hand), bits(foe));
        let mut open = false;
        if goal.met(penalty(hand), penalty(foe)) {
            if passed { return Some(Some(Way::Pass)); }
            if self.blocks(hand) {
                match self.ask(1 - side, f, a, goal.against()) { Some(None) => return Some(Some(Way::Pass)), None => open = true, _ => {} }
            }
        }
        match self.ask(side, a, f, goal) { Some(Some(r)) => Some(Some(Way::Keep(unbits(r)))), Some(None) if !open => Some(None), _ => None }
    }
    /// `overtake`; what is left of the work when a diagram is not even tried is not lost.
    fn ask(&mut self, side: usize, hand: Bits, foe: Bits, goal: Goal) -> Option<Option<Bits>> {
        let r = self.overtake(side, hand, foe, goal, false);
        self.budget += std::mem::take(&mut self.spare);
        r
    }
    /// Which diagram is that of `hand`; the other one is that of `foe`. New ones where they are not parts of the hands before.
    fn seat(&mut self, hand: &Counts, foe: &Counts) -> usize {
        let (a, f) = (bits(hand), bits(foe));
        // Where the diagram of a hand did not fit, that of a smaller one may.
        let most = worth(a).min(worth(f));
        let part = |p: &Self, x: Bits, i: usize| { let b = &p.bars[i]; b.1 > 0 && most <= b.0.most && x & !b.0.hand == 0 && (x == b.0.hand || !b.0.least.is_empty() || (b.2 == 0 && b.0.hand.count_ones() <= MOST)) };
        // Spare jokers find a place when both copies of some tile and four more are on the table, now and with more tiles.
        let loose = hand.iter().zip(foe).take(JOKER).any(|(a, b)| a + b == 0) && total(hand) + total(foe) + 6 <= 104;
        if self.bad.is_empty() || (self.loose && !loose) || self.legal.sets.len() > MANY {
            self.legal = Steps::trimmed(!loose);
            self.loose = loose;
            self.bad = vec![Bad::default(); 1 << 17];
            self.low = vec![Low::default(); 1 << 18];
        }
        for i in 0..2 { if part(self, a, i) && part(self, f, 1 - i) { return i; } }
        let side = if part(self, a, 1) || part(self, f, 0) { 1 } else { 0 };
        for (x, i) in [(a, side), (f, 1 - side)] { if !part(self, x, i) { self.made += 1; self.bars[i] = (Rc::new(Bar { hand: x, most, ..Default::default() }), self.made, 0, vec![]); } }
        side
    }
    /// Makes the diagram when it is needed; without it there is no work left for anything else. Its fewest points with which anything blocks.
    fn floor(&mut self, side: usize) -> Option<i32> {
        let b = &mut self.bars[side];
        if b.0.least.is_empty() {
            if self.budget <= b.2 || b.0.hand.count_ones() > MOST { self.spare += std::mem::take(&mut self.budget); }
            if self.budget == 0 { return None; }
            let given = self.budget;
            match Bar::new(b.0.hand, b.0.most, &mut self.budget) { Some(x) => b.0 = Rc::new(x), None => { b.2 = given; return None; } }
        }
        Some(b.0.floor())
    }
    /// The hand to keep after one placement that blocks, meets the goal on points and cannot be answered. `foe` must block.
    /// `None` only when no work is left.
    fn overtake(&mut self, side: usize, hand: Bits, foe: Bits, goal: Goal, deep: bool) -> Option<Option<Bits>> {
        let win = goal == Goal::Win;
        let top = (worth(hand) - 1).min(worth(foe) - win as i32);
        if top < 0 { return Some(None); }
        // What worked last, when the other side has nothing cheap enough to answer it with.
        if deep && !self.bars[1 - side].0.least.is_empty() {
            if let Some(&r) = self.bars[side].3.first() {
                if r & !hand == 0 && worth(r) <= top && self.bars[1 - side].0.floor() > worth(r) - !win as i32 && self.lies(r, foe) { return Some(Some(r)); }
            }
        }
        let key = (hand, foe, win);
        if let Some(r) = self.known.get(&key) { return Some(*r); }
        let floor = self.floor(side)?;
        self.budget = self.budget.saturating_sub(1);
        if floor > top { return Some(None); }
        self.budget = self.budget.saturating_sub(4);
        if let Some((yes, no)) = self.sure.get(&(foe, win)) {
            if let Some(&r) = yes.iter().find(|&&r| r != hand && r & !hand == 0) { return Some(Some(r)); }
            if no.iter().any(|&x| hand & !x == 0) { return Some(None); }
        }
        if deep {
            for k in 0..self.bars[side].3.len() {
                let Some(&r) = self.bars[side].3.get(k) else { break };
                if r & !hand != 0 || worth(r) > top || !self.lies(r, foe) { continue; }
                match self.overtake(1 - side, foe, r, goal.against(), true) { Some(None) => { self.works(side, key, r); return Some(Some(r)); } None => return None, _ => {} }
            }
        }
        let bar = self.bars[side].0.clone();
        let id = self.bars[side].1;
        let mut w = Walk { side, id, hand, foe, goal, from: -1, cap: floor, jokers: 2 - byte(foe, 13).count_ones(), legal: 0, found: None };
        if self.budget == 0 { return None; }
        while w.cap <= top {
            let next = self.walk(&bar, &mut w, 0, bar.root, byte(foe, 13).count_ones(), 0, 0);
            if self.budget == 0 { return None; }
            if let Some(r) = w.found { self.works(side, key, r); return Some(Some(r)); }
            if w.cap == top { break; }
            w.from = w.cap;
            if next > top { break; }
            w.cap = top.min(next.max(w.cap + 6 + w.cap / 8));
        }
        let no = &mut self.sure.entry((foe, win)).or_default().1;
        if no.len() < 64 { no.push(hand); }
        self.known.insert(key, None);
        Some(None)
    }
    fn works(&mut self, side: usize, key: (Bits, Bits, bool), r: Bits) {
        self.known.insert(key, Some(r));
        let yes = &mut self.sure.entry((key.1, key.2)).or_default().0;
        if yes.len() < 64 { yes.push(r); }
        let last = &mut self.bars[side].3;
        last.retain(|&x| x != r);
        last.truncate(47);
        last.insert(0, r);
    }
    /// The fewest points with which a part of `hand`, the tiles from number `i` on, blocks after what led to node `x` of diagram `id`;
    /// when that is more than `room`, only some number above `room` that it is not below.
    fn least(&mut self, b: &Bar, id: u32, hand: Bits, i: usize, x: u32, room: i32) -> i32 {
        let all = b.least[i][x as usize];
        if all > room || hand == b.hand >> (8 * i) { return all; }
        let at = (Mix::of(&[hand as u64, (hand >> 64) as u64, (x as u64) << 32 | (id as u64) << 4 | i as u64]) >> 46) as usize;
        let l = &self.low[at];
        if l.hand == hand && l.node == x && l.id == id << 4 | i as u32 && (l.least > room || l.least <= l.room) { return l.least; }
        self.budget = self.budget.saturating_sub(1);
        if self.budget == 0 { return NEVER; } // means nothing: whoever asks looks at the budget too
        let (have, mut best) = (hand as usize & 255, NEVER);
        for a in b.arcs(i, x) {
            if a.least >= best { break; }
            if a.least > room { best = a.least; break; }
            if a.keep as usize & !have != 0 { continue; }
            best = best.min(if i == 13 { a.points } else { a.points + self.least(b, id, hand >> 8, i + 1, a.to, room.min(best - 1) - a.points) });
            if best == all { break; }
        }
        if self.budget == 0 { return NEVER; }
        self.low[at] = Low { hand, node: x, id: id << 4 | i as u32, least: best, room };
        best
    }
    /// Goes through the parts that block, node by node, and leaves those that cannot be legal or have too many points.
    /// `z`: what the tiles on the table so far come to. The answer: no legal part from here on that was left out has fewer points.
    fn walk(&mut self, b: &Bar, w: &mut Walk, i: usize, x: u32, z: u32, points: i32, kept: Bits) -> i32 {
        self.budget = self.budget.saturating_sub(1);
        if self.budget == 0 { return 0; }
        let (hand, foe, room, id) = (w.hand >> (8 * i), w.foe >> (8 * i), w.cap - points, w.id << 4 | i as u32);
        let at = (Mix::of(&[hand as u64, foe as u64, (z as u64) << 32 | x as u64, id as u64]) >> 47) as usize;
        let known = &self.bad[at];
        if known.id == id && known.node == x && known.set == z && known.room >= room && known.foe == foe && hand & !known.hand == 0 { return points + known.room + 1; }
        if i < 12 { let least = self.least(b, w.id, hand, i, x, room); if least > room { return points + least; } }
        let (legal, mut next) = (w.legal, points + NEVER);
        for a in b.arcs(i, x) {
            if a.least > room { next = next.min(points + a.least); break; }
            if a.keep as usize & !(hand as usize & 255) != 0 { continue; }
            let (points, kept) = (points + a.points, kept | (a.keep as Bits) << (8 * i));
            if i < 13 {
                let mut work = 0;
                let z = self.legal.next(z, 80 - digit(a.keep as usize) - digit(foe as usize & 255), &mut work);
                self.budget = self.budget.saturating_sub(work);
                if !self.legal.sets[z as usize].is_empty() { next = next.min(self.walk(b, w, i + 1, a.to, z, points, kept)); }
            } else {
                let j = a.keep.count_ones();
                if j > w.jokers || !self.ends(z, j) { continue; }
                w.legal += 1;
                if points <= w.from { continue; }
                if let Some(None) = self.overtake(1 - w.side, w.foe, kept, w.goal.against(), true) { w.found = Some(kept); }
            }
            if w.found.is_some() || self.budget == 0 { return 0; }
        }
        if w.legal == legal { self.bad[at] = Bad { hand, foe, node: x, set: z, id, room: next - points - 1 }; }
        next
    }
    /// Whether nothing is left undone when `kept` more jokers stay off the table.
    fn ends(&self, z: u32, kept: u32) -> bool {
        self.legal.sets[z as usize].iter().any(|&s| s & 0xffff_ffff == 0 && if self.loose { s >> 48 <= 2 - kept as u64 } else { s >> 48 == 2 - kept as u64 })
    }
    /// Whether everything but `r` and `foe` can be laid out.
    fn lies(&mut self, r: Bits, foe: Bits) -> bool {
        let off = byte(foe, 13).count_ones();
        let (mut z, mut work) = (off, 2);
        for i in 0..13 { z = self.legal.next(z, 80 - digit(byte(r, i)) - digit(byte(foe, i)), &mut work); }
        self.budget = self.budget.saturating_sub(work);
        self.ends(z, byte(r, 13).count_ones())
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
        let r = self.cover.without(off);
        self.budget = self.budget.saturating_sub(std::mem::take(&mut self.cover.work));
        r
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
    /// A hand too large for a diagram leaves its parts and the work alone.
    #[test]
    fn a_large_hand_does_not_spoil_the_next_question() {
        let (mut r, mut n) = (Rng::new(11), 0);
        for _ in 0..150 {
            let mut deck: Vec<usize> = (0..NT).flat_map(|t| [t; 2]).collect();
            for i in 0..deck.len() { let k = i + r.below(deck.len() - i); deck.swap(i, k); }
            let of = |v: &[usize]| v.iter().fold([0u8; NT], |mut c, &t| { c[t] += 1; c });
            let (large, small, foe) = (of(&deck[..45]), of(&deck[..14]), of(&deck[45..69]));
            let mut p = Prover::new(40_000_000);
            if !p.blocks(&foe) { continue; }
            p.force(&large, &foe, false, Goal::Win);
            assert!(p.budget > 30_000_000);
            let mut q = Prover::new(40_000_000);
            let (a, b) = (p.force(&small, &foe, false, Goal::Win), q.force(&small, &foe, false, Goal::Win));
            assert_eq!(a.unwrap().is_some(), b.unwrap().is_some());
            n += 1;
        }
        assert!(n > 5, "{n}");
    }
}
