//! `proof` as the web AI had it on the evening of 29 December 2026 (main 32bdd24), to measure against.
//! Proofs for the end of the game: bag empty, both players opened, all cards known. Nothing here is an estimate.
//!
//! Only the tiles not on the table matter. A hand R *blocks* when the full set without R cannot be split into melds: then
//! the opponent cannot go out. Whoever has fewer points can sit and pass, so (the overtaking theorem, `.context/DECISIONS.md`)
//! if a goal can be forced at all, it can be forced by going out, by passing while the points already meet the goal, or by
//! one placement that blocks and brings the points to the goal: a slower plan must also survive an opponent who only
//! passes, and against that opponent its placements can be merged into one. Points only fall along such a line.
use crate::cover_old::{Cover, Mix, DENSE};
use crate::endgame::surely_goes_out;
use crate::game::{penalty, total};
use crate::solver::{Counts, JOKER, NT};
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
    /// Work left, about 0.1 microseconds each; at 0 every open question is answered with `None`.
    pub budget: usize,
    known: HashMap<(u128, u128, bool), Option<Counts>, BuildHasherDefault<Mix>>,
    blocks: HashMap<u128, bool, BuildHasherDefault<Mix>>,
    cover: Cover,
    stocks: Vec<Stock>,
}

/// Answers in `Stock::last`.
const LAST: usize = 16;
/// What blocks among the parts of one hand, cheapest first, as far as `to` points. It also serves for every part of that hand.
/// `last`: what stopped the opponent before, to be tried first. `short`: the most work that was not enough to go on.
struct Stock { hand: u128, short: usize, to: u32, parts: Vec<(u32, u128)>, last: Vec<(u32, u128)> }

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
        let have = bits(hand);
        let k = match self.stocks.iter().position(|s| have & !s.hand == 0) {
            Some(k) => k,
            None => { self.stocks.push(Stock { hand: have, short: 0, to: 0, parts: vec![], last: vec![] }); self.stocks.len() - 1 }
        };
        let (mut i, mut first) = (0, self.stocks[k].last.len());
        loop {
            while first > 0 || i < self.stocks[k].parts.len() {
                let (points, r) = if first > 0 { first -= 1; self.stocks[k].last[first] } else { i += 1; self.stocks[k].parts[i - 1] };
                if points > most { if i > 0 { i -= 1; break; } continue; }
                if i % 128 == 0 { self.budget = self.budget.saturating_sub(1); }
                if r & !have != 0 || r == have { continue; }
                if self.budget == 0 { return None; }
                let (id, r) = (r, unbits(r));
                if !self.fits(&std::array::from_fn(|t| r[t] + foe[t])) { continue; }
                match self.overtake(foe, &r, goal.against()) {
                    Some(None) => {
                        self.known.insert(key, Some(r));
                        let last = &mut self.stocks[k].last;
                        last.retain(|x| x.1 != id);
                        if last.len() == LAST { last.remove(0); }
                        last.push((points, id));
                        return Some(Some(r));
                    }
                    None => open = true,
                    _ => {}
                }
            }
            let s = &self.stocks[k];
            if s.to >= most { break; }
            let (all, from) = (unbits(s.hand), s.to);
            let to = (from + from / 2).max(30).min(penalty(&all));
            if total(&all) > DENSE || self.budget <= s.short { return None; }
            let given = self.budget;
            let Some(more) = self.cover.parts(&all, from, to, &mut self.budget) else { self.stocks[k].short = given; return None; };
            let s = &mut self.stocks[k];
            s.parts.extend(more);
            s.to = if to == penalty(&all) { u32::MAX } else { to };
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
        let r = self.cover.without(off);
        self.budget = self.budget.saturating_sub(std::mem::take(&mut self.cover.work));
        r
    }
}
