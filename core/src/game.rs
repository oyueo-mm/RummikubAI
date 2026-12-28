//! Two-player game on count vectors. After opening, rearrangement is unrestricted, so only the
//! *counts* on the table matter, never how they are currently partitioned into melds.
use crate::rng::Rng;
use crate::solver::{has_partners, meld_score, Counts, Job, Solver, JOKER, NO_FLOOR, NT};

pub fn value_of(t: usize) -> u32 { if t == JOKER { 30 } else { (t % 13 + 1) as u32 } }
pub fn penalty(h: &Counts) -> u32 { (0..NT).map(|t| h[t] as u32 * value_of(t)).sum() }
pub fn total(h: &Counts) -> usize { h.iter().map(|&x| x as usize).sum() }

/// Public record of a draw: what the table was, and what the player has placed since.
#[derive(Clone)]
pub struct DrawEvent {
    pub player: u8,
    pub table: Counts,
    pub opened: bool,
}

#[derive(Clone)]
pub struct Game {
    pub table: Counts,
    pub hand: [Counts; 2],
    pub n: [u8; 2],
    pub opened: [bool; 2],
    pub bag: Vec<u8>,
    pub active: usize,
    pub passes: u8,
    pub streak: [u8; 2],
    pub turn: u32,
    pub finished: bool,
    pub winner: Option<usize>,
}

/// What the player to move is allowed to know.
#[derive(Clone)]
pub struct Obs {
    pub hand: Counts,
    pub table: Counts,
    pub opp_n: u8,
    pub bag_n: u8,
    pub opened: bool,
    pub opp_opened: bool,
    pub passes: u8,
    pub streak: u8,
    pub opp_streak: u8,
}

impl Obs {
    pub fn unseen(&self) -> Counts {
        std::array::from_fn(|t| 2 - self.hand[t] - self.table[t])
    }
}

pub fn full_set() -> Vec<u8> { (0..NT as u8).flat_map(|t| [t, t]).collect() }

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut bag = full_set();
        Rng::new(seed).shuffle(&mut bag);
        let mut hand = [[0u8; NT]; 2];
        for h in hand.iter_mut() {
            for t in bag.split_off(bag.len() - 14) { h[t as usize] += 1; }
        }
        Game { table: [0; NT], hand, n: [14, 14], opened: [false; 2], bag, active: 0, passes: 0,
            streak: [0; 2], turn: 1, finished: false, winner: None }
    }
    pub fn obs(&self) -> Obs {
        let p = self.active;
        Obs { hand: self.hand[p], table: self.table, opp_n: self.n[1 - p], bag_n: self.bag.len() as u8,
            opened: self.opened[p], opp_opened: self.opened[1 - p], passes: self.passes,
            streak: self.streak[p], opp_streak: self.streak[1 - p] }
    }
    /// `None` draws (or passes on an empty pool).
    pub fn play(&mut self, mv: Option<&Counts>) {
        let p = self.active;
        match mv {
            Some(m) => {
                for t in 0..NT { self.hand[p][t] -= m[t]; self.table[t] += m[t]; }
                self.n[p] -= total(m) as u8;
                self.opened[p] = true;
                self.passes = 0;
                self.streak[p] = 0;
                if self.n[p] == 0 { self.finished = true; self.winner = Some(p); return; }
            }
            None => {
                if let Some(t) = self.bag.pop() {
                    self.hand[p][t as usize] += 1;
                    self.n[p] += 1;
                    self.passes = 0;
                } else { self.passes += 1; }
                self.streak[p] = self.streak[p].saturating_add(1);
                if self.bag.is_empty() && self.passes >= 2 {
                    self.finished = true;
                    let (a, b) = (penalty(&self.hand[0]), penalty(&self.hand[1]));
                    self.winner = if a == b { None } else { Some((a > b) as usize) };
                    return;
                }
            }
        }
        self.active = 1 - p;
        self.turn += 1;
    }
    pub fn score(&self, p: usize) -> f32 { match self.winner { None => 0.5, Some(w) => (w == p) as u8 as f32 } }
}

/// Legal placement maximising `w`; `None` if nothing (positive) can be placed.
pub fn best_play(s: &mut Solver, o: &Obs, w: &[i32; NT]) -> Option<Counts> {
    let mut hand = o.hand;
    loop {
        let r = s.solve(&o.table, &hand, w, !o.opened)?;
        if total(&r.placed) == 0 { return None; }
        if o.opened { return Some(r.placed); }
        // The web engine scores "tile + 2 jokers" as a group; make sure it also sees 30 points.
        let pts: u32 = s.melds().iter().map(|m| meld_score(m).unwrap()).sum();
        if pts >= 30 { return Some(r.placed); }
        if hand[JOKER] == 0 { return None; }
        hand[JOKER] -= 1;
    }
}

pub fn max_tiles_weights() -> [i32; NT] {
    std::array::from_fn(|t| if t == JOKER { 1000 } else { 1000 + value_of(t) as i32 })
}

/// Exact "place as many tiles as possible" policy.
pub fn greedy(s: &mut Solver, o: &Obs) -> Option<Counts> { best_play(s, o, &max_tiles_weights()) }

/// Rule bot after `hoarder99` of github.com/ngh3651/rummikub-master: opens as soon as it can, then
/// only draws until the whole hand can go down at once or the bag is empty.
pub fn hoarder(s: &mut Solver, o: &Obs) -> Option<Counts> {
    greedy(s, o).filter(|m| !o.opened || o.bag_n == 0 || total(m) == total(&o.hand))
}

/// `hoarder` that also waits when the bag is empty: it breaks its hand up only when the opponent has
/// just passed and would win the count of remaining tiles.
pub fn patient(s: &mut Solver, o: &Obs) -> Option<Counts> {
    greedy(s, o).filter(|m| !o.opened || total(m) == total(&o.hand)
        || o.bag_n == 0 && o.passes > 0 && penalty(&o.hand) >= penalty(&o.unseen()))
}

/// `hoarder` that gives away as little as it can: it opens with the fewest tiles, and with an empty
/// bag it plays the fewest tiles (then the highest), no joker, and only while it would lose the count.
pub fn miser(s: &mut Solver, o: &Obs) -> Option<Counts> {
    let all = greedy(s, o)?;
    if total(&all) == total(&o.hand) { return Some(all); }
    if o.opened && (o.bag_n > 0 || penalty(&o.hand) <= penalty(&o.unseen())) { return None; }
    let mut c = vec![];
    candidates(s, o, &mut c);
    let least = |c: &[Counts], joker: bool| c.iter().filter(|m| joker || m[JOKER] == 0).min_by_key(|m| (total(m), std::cmp::Reverse(penalty(m)))).copied();
    least(&c, false).or(if o.opened { None } else { least(&c, true) })
}

/// Whether tile `t` could possibly be placed if it were in hand (the opening uses hand tiles only).
pub fn joins_meld(o: &Obs, t: usize) -> bool {
    let near = |k: usize| o.hand[k] + if o.opened { o.table[k] } else { 0 };
    has_partners(t, near(JOKER), |k| near(k) > 0)
}

/// Diverse legal placements: the maximum play, maximal plays that avoid one tile type, and the
/// smallest plays that contain one tile type.
pub fn candidates(s: &mut Solver, o: &Obs, out: &mut Vec<Counts>) {
    out.clear();
    let base = max_tiles_weights();
    let Some(b) = best_play(s, o, &base) else { return };
    out.push(b);
    if total(&b) == total(&o.hand) { return; } // immediate win
    let singles = if o.opened { s.playable_singles(&o.table) } else { 0 };
    let single = |t: usize| singles >> t & 1 == 1;
    let small: [i16; NT] = std::array::from_fn(|k| if k == JOKER { -300 } else { -100 + value_of(k) as i16 });
    let mut found = vec![];
    // Before the opening the same questions are asked without the table; answers that miss the
    // 30 points are solved again below.
    let table = if o.opened { o.table } else { [0; NT] };
    {
        let mut jobs = vec![];
        for t in 0..NT {
            if b[t] > 0 {
                let mut hi = o.hand;
                hi[t] = 0;
                jobs.push(Job { w: MOST, lo: [0; NT], hi, floor: 0 });
            }
            if o.hand[t] > 0 && !single(t) && joins_meld(o, t) {
                let mut lo = [0; NT];
                lo[t] = 1;
                let mut w = small;
                w[t] = 5_000; // two copies rather than one
                let floor = if b[t] > 0 { (0..NT).map(|k| w[k] as i32 * b[k] as i32).sum() } else { NO_FLOOR };
                jobs.push(Job { w, lo, hi: o.hand, floor });
            }
        }
        s.solve_many(&table, &o.hand, &jobs, &mut found);
    }
    let mut found = found.into_iter().map(|x| x.map(|x| x.1));
    let legal = |m: &Option<Counts>| o.opened || m.map_or(false, |m| (0..JOKER).map(|k| m[k] as u32 * value_of(k)).sum::<u32>() >= 30);
    let mut add = |m: Option<Counts>| if let Some(m) = m.filter(|m| total(m) > 0) { if !out.contains(&m) { out.push(m); } };
    for t in 0..NT {
        if o.hand[t] == 0 { continue; }
        if b[t] > 0 {
            let m = found.next().unwrap();
            if legal(&m) { add(m); } else {
                let mut w = base;
                w[t] = -20_000;
                add(best_play(s, o, &w));
            }
        }
        if single(t) {
            let mut m = [0u8; NT];
            m[t] = 1;
            add(Some(m));
        } else if joins_meld(o, t) {
            let m = found.next().unwrap();
            if legal(&m) { add(m); } else {
                let mut w = small.map(|x| x as i32);
                w[t] = 10_000;
                add(best_play(s, o, &w));
            }
        }
    }
}

/// Adds to the `candidates` in `out` (after the opening) what lies between them: small ones without one of their tiles and
/// pairs of tiles that fit alone. For when all of `candidates` are bad: together they cost about as much again.
pub fn more_candidates(s: &mut Solver, o: &Obs, out: &mut Vec<Counts>) {
    if !o.opened { return; }
    let singles = s.playable_singles(&o.table);
    let alone: Vec<usize> = (0..NT).filter(|&t| o.hand[t] > 0 && singles >> t & 1 == 1).collect();
    let mut new = vec![];
    for (i, &a) in alone.iter().enumerate() {
        for &b in &alone[i..] {
            let mut m = [0u8; NT];
            m[a] += 1; m[b] += 1;
            if m[a] <= o.hand[a] { new.push(m); }
        }
    }
    for m in out.iter().filter(|m| (3..=7).contains(&total(m))) {
        for t in (0..NT).filter(|&t| m[t] > 0) { let mut x = *m; x[t] -= 1; new.push(x); }
    }
    for m in new {
        if out.contains(&m) { continue; }
        let all: Counts = std::array::from_fn(|t| o.table[t] + m[t]);
        if s.solve(&all, &[0; NT], &[1; NT], false).is_some() { out.push(m); }
    }
}

/// As many tiles as possible, then the highest values, in the small numbers `solve_many` wants.
pub const MOST: [i16; NT] = { let mut w = [600; NT]; let mut t = 0; while t < JOKER { w[t] += (t % 13) as i16 + 1; t += 1; } w };
