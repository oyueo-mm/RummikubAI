//! One-ply policy: evaluate every candidate afterstate with the value network.
use crate::game::{candidates, greedy, joins_meld, penalty, total, value_of, Obs, MOST};
use crate::net::{features, Net, H1};
use std::cmp::Ordering;
use crate::rng::Rng;
use crate::solver::{has_partners, Counts, Job, Solver, JOKER, NO_EXTRA, NO_FLOOR, NT};

pub struct Agent { pub solver: Solver, pub cands: Vec<Counts>, f: Vec<u16>, found: Vec<Option<(i32, Counts)>>,
    /// Off only to measure what `look_ahead` gains by searching all moves for a defence.
    pub rescue: bool,
    /// Off only to measure what it gains: with an empty bag, `endgame::sheds` among the moves, the last pass always judged
    /// exactly, and moves found by `rescue` among the `followed`.
    pub plus: bool,
    /// Set by `look_ahead`: `evaluate_best` adds the moves of `endgame::sheds`.
    pub sheds: bool,
    /// Solver work after which `look_ahead` follows no further move (two always are).
    pub work: usize,
    /// What the last `look_ahead` found for the moves that it followed with a reply.
    pub followed: Vec<(Option<Counts>, f32)>,
    /// Gives every followed move its full value, also those that cannot be the best. Slower; for training.
    pub exact: bool,
    /// What the last `draw_value` with tiles in the bag found for each unseen tile.
    pub drawn: [f32; NT] }
impl Default for Agent { fn default() -> Self { Self::new() } }

pub fn after_play(o: &Obs, m: &Counts) -> Obs {
    let mut a = o.clone();
    for t in 0..NT { a.hand[t] -= m[t]; a.table[t] += m[t]; }
    a.opened = true; a.passes = 0; a.streak = 0;
    a
}

/// With an empty bag a second pass in a row ends the game, and the opponent holds exactly the unseen tiles.
pub fn ends_by_passing(o: &Obs) -> bool { o.bag_n == 0 && o.passes > 0 }

impl Agent {
    pub fn new() -> Self { Agent { solver: Solver::new(), cands: vec![], f: vec![], found: vec![], rescue: true, plus: true, sheds: false, work: crate::endgame::WORK, followed: vec![], exact: false, drawn: [0.0; NT] } }
    /// Tiles left in hand after the largest legal placement.
    pub fn left(&mut self, o: &Obs) -> usize {
        total(&o.hand) - greedy(&mut self.solver, o).map_or(0, |m| total(&m))
    }
    pub fn eval(&mut self, net: &Net, o: &Obs) -> f32 {
        let s = self.solver.playable_singles(&o.table);
        let left = self.left(o);
        self.eval_with(net, o, s, left)
    }
    fn eval_with(&mut self, net: &Net, o: &Obs, singles: u64, left: usize) -> f32 {
        let foe = if net.sees_foe && o.bag_n == 0 { Some(self.foe_left(o)) } else { None };
        self.eval_foe(net, o, singles, left, foe)
    }
    fn eval_foe(&mut self, net: &Net, o: &Obs, singles: u64, left: usize, foe: Option<usize>) -> f32 {
        features(o, singles, left, foe, &mut self.f);
        net.value(&self.f)
    }
    /// With an empty bag: tiles the opponent would keep after their largest play against our afterstate `o`.
    pub fn foe_left(&mut self, o: &Obs) -> usize { self.left(&crate::endgame::turned(o, o.unseen())) }

    /// `foe_left` after each of our `plays` from `o`: they share most of the work.
    fn foe_left_after(&mut self, o: &Obs, plays: &[Counts]) -> Vec<usize> {
        if !o.opp_opened { return plays.iter().map(|m| { let mut a = o.clone(); for t in 0..NT { a.hand[t] -= m[t]; a.table[t] += m[t]; } self.foe_left(&a) }).collect(); }
        let foe = o.unseen();
        let both: Counts = std::array::from_fn(|t| foe[t] + plays.iter().map(|m| m[t]).max().unwrap_or(0));
        let jobs: Vec<Job> = plays.iter().map(|m| Job { w: [1; NT], lo: *m, hi: std::array::from_fn(|t| m[t] + foe[t]), floor: total(m) as i32 }).collect();
        self.solver.solve_many(&o.table, &both, &jobs, &mut self.found);
        plays.iter().zip(&self.found).map(|(m, x)| total(&foe) + total(m) - x.as_ref().unwrap().0 as usize).collect()
    }

    /// Value of drawing: average over the unseen tile we might get.
    pub fn draw_value(&mut self, net: &Net, o: &Obs) -> f32 { self.draw_value_from(net, o, 0, None) }
    /// `known`: hand tiles that are known to fit on the table now.
    fn draw_value_from(&mut self, net: &Net, o: &Obs, known: usize, foe: Option<usize>) -> f32 {
        if ends_by_passing(o) {
            return match penalty(&o.hand).cmp(&penalty(&o.unseen())) { Ordering::Less => 1.0, Ordering::Equal => 0.5, Ordering::Greater => 0.0 };
        }
        let mut a = o.clone();
        a.streak = a.streak.saturating_add(1);
        if o.bag_n == 0 {
            a.passes += 1;
            if foe.is_none() { return self.eval(net, &a); }
            let (s, left) = (self.solver.playable_singles(&a.table), self.left(&a));
            return self.eval_foe(net, &a, s, left, foe);
        }
        a.bag_n -= 1; a.passes = 0;
        let u = o.unseen();
        let singles = self.solver.playable_singles(&o.table);
        let joins: Vec<bool> = (0..NT).map(|t| u[t] > 0 && joins_meld(o, t)).collect();
        let hand = total(&o.hand);
        // Tiles left in hand after the best play that follows each draw.
        // Before the opening the pass ignores the 30 points, so it only bounds the answer from above.
        let most = {
            let want = (0..JOKER).filter(|&t| joins[t]).fold(0, |a, t| a | 1u64 << t);
            self.solver.most_placed_with_extra(if o.opened { &o.table } else { &[0; NT] }, &o.hand, want, known)
        };
        let left0 = if o.opened { hand - most[NO_EXTRA] as usize } else { self.left(o) };
        let (mut s, mut n) = (0.0, 0.0);
        // The 53 possible draws share most inputs: update the first layer incrementally.
        let mut base: Vec<u16> = vec![];
        let mut acc: Vec<[f32; H1]> = vec![];
        let (mut gone, mut new) = (vec![], vec![]);
        for t in 0..NT {
            if u[t] == 0 { continue; }
            a.hand[t] += 1;
            let left = match most[t.min(NO_EXTRA)] as usize {
                _ if !joins[t] => left0 + 1,
                // 20 tiles are always worth 30 points: at worst 2 jokers, all the 1s and 2s and two 3s.
                m if t < JOKER && (o.opened || m >= 20 || m == hand - left0) => hand + 1 - m,
                _ => {
                    if o.opened { self.solver.floor = 1000 * known as i32; }
                    let l = self.left(&a);
                    self.solver.floor = NO_FLOOR;
                    l
                }
            };
            features(&a, singles, left, None, &mut self.f);
            self.f.sort_unstable();
            if acc.is_empty() { base.clone_from(&self.f); acc.extend(net.members().map(|n| n.accumulate(&base))); }
            gone.clear();
            new.clear();
            let (mut i, mut j) = (0, 0);
            while i < base.len() || j < self.f.len() {
                match (base.get(i), self.f.get(j)) {
                    (Some(p), Some(q)) if p == q => { i += 1; j += 1; }
                    (Some(p), q) if q.map_or(true, |q| p < q) => { gone.push(*p); i += 1; }
                    (_, q) => { new.push(*q.unwrap()); j += 1; }
                }
            }
            let mut y = 0.0;
            for (m, x) in net.members().zip(&acc) {
                let mut x = *x;
                for &i in &gone { m.shift(&mut x, i, -1.0); }
                for &i in &new { m.shift(&mut x, i, 1.0); }
                y += m.finish(x).y / acc.len() as f32;
            }
            self.drawn[t] = y;
            s += u[t] as f32 * y;
            n += u[t] as f32;
            a.hand[t] -= 1;
        }
        s / n
    }

    /// Fills `self.cands`; returns values for each candidate followed by the draw value.
    pub fn evaluate(&mut self, net: &Net, o: &Obs) -> Vec<f32> { self.evaluate_best(net, o, usize::MAX) }
    /// Like `evaluate`, but only the `exact` most promising candidates get their real value and the
    /// others -1. What can be added to the table alone, the slowest input, is first taken from the table before the play.
    pub fn evaluate_best(&mut self, net: &Net, o: &Obs, exact: usize) -> Vec<f32> {
        let mut c = std::mem::take(&mut self.cands);
        candidates(&mut self.solver, o, &mut c);
        if self.sheds && o.bag_n == 0 && o.opened && o.opp_opened && c.first().map_or(false, |m| total(m) < total(&o.hand)) { crate::endgame::sheds(&mut self.solver, o, &mut c); }
        let (hand, most) = (total(&o.hand), c.first().map_or(0, |m| total(m)));
        // Tiles left after the largest play that contains each candidate.
        let mut left = vec![usize::MAX; c.len()];
        {
            let mut jobs = vec![];
            for (i, m) in c.iter().enumerate() {
                let holds = |b: &&Counts| (0..NT).all(|t| m[t] <= b[t]);
                let known = c.iter().filter(holds).map(total).max().unwrap();
                if o.opened && known == most { left[i] = hand - most; } else {
                    jobs.push(Job { w: MOST, lo: *m, hi: o.hand, floor: 600 * known as i32 });
                }
            }
            self.solver.solve_many(&o.table, &o.hand, &jobs, &mut self.found);
            let mut found = self.found.iter();
            for l in left.iter_mut().filter(|l| **l == usize::MAX) {
                *l = hand - found.next().unwrap().as_ref().map(|x| total(&x.1)).unwrap();
            }
        }
        let mut skip = vec![false; c.len()];
        if c.len() > exact && c.first().map_or(false, |m| total(m) < hand) {
            let singles = self.solver.playable_singles(&o.table);
            let rough: Vec<f32> = c.iter().zip(&left).map(|(m, &l)| { features(&after_play(o, m), singles, l, None, &mut self.f); net.value(&self.f) }).collect();
            let mut order: Vec<usize> = (0..c.len()).collect();
            order.sort_by(|&a, &b| rough[b].total_cmp(&rough[a]));
            for &i in &order[exact..] { skip[i] = true; }
        }
        // What the opponent would keep after each play that is judged exactly, and last after a pass.
        let mut foes = vec![];
        if net.sees_foe && o.bag_n == 0 && c.first().map_or(true, |m| total(m) < hand) {
            let mut plays: Vec<Counts> = c.iter().zip(&skip).filter(|x| !x.1).map(|x| *x.0).collect();
            plays.push([0; NT]);
            foes = self.foe_left_after(o, &plays);
        }
        let mut next = foes.iter().copied();
        // One shared pass pays when the plays have much in common: without jokers.
        let mut after = vec![];
        let shared = c.len() <= exact && o.hand[JOKER] + o.table[JOKER] == 0;
        if shared { self.solver.singles_after(&o.table, &c, &mut after); }
        let mut v: Vec<f32> = c.iter().zip(left).enumerate().map(|(i, (m, left))| {
            if total(m) == hand { return 2.0; }
            if skip[i] { return -1.0; }
            let a = after_play(o, m);
            let singles = if shared { after[i] } else { self.solver.playable_singles(&a.table) };
            let foe = next.next();
            self.eval_foe(net, &a, singles, left, foe)
        }).collect();
        v.push(if v.first() == Some(&2.0) { 0.0 } else { self.draw_value_from(net, o, if o.opened { most } else { 0 }, foes.last().copied()) });
        self.cands = c;
        v
    }
    pub fn choose(&mut self, net: &Net, o: &Obs) -> Option<Counts> {
        let v = self.evaluate(net, o);
        let i = argmax(&v);
        self.cands.get(i).copied()
    }
}
/// Points of a set of tiles without its jokers.
fn worth(m: &Counts) -> u32 { (0..JOKER).map(|t| m[t] as u32 * value_of(t)).sum() }

impl Agent {
    /// Like `choose`, but the `keep` best moves are weighed by the chance that the opponent goes out
    /// at once, counted over `worlds` random hands from the unseen tiles.
    pub fn choose_safe(&mut self, net: &Net, o: &Obs, worlds: usize, keep: usize, r: &mut Rng) -> (Option<Counts>, f32) {
        let v = self.weigh_safe(net, o, worlds, keep, r);
        let best = v.iter().skip(1).fold(v[0], |b, x| if x.1 > b.1 { *x } else { b });
        (self.cands.get(best.0).copied(), best.1)
    }
    /// The `keep` best moves (index into `self.cands`, or its length for drawing) with their values as `choose_safe` sees them.
    pub fn weigh_safe(&mut self, net: &Net, o: &Obs, worlds: usize, keep: usize, r: &mut Rng) -> Vec<(usize, f32)> {
        let v = self.evaluate(net, o);
        if v[0] >= 2.0 || v.len() == 1 { return vec![(0, v[0].min(1.0))]; }
        let mut order: Vec<usize> = (0..v.len()).collect();
        order.sort_by(|&a, &b| v[b].total_cmp(&v[a]));
        order.truncate(keep);
        let u = o.unseen();
        let mut tiles: Vec<usize> = (0..NT).flat_map(|t| std::iter::repeat(t).take(u[t] as usize)).collect();
        let n = (o.opp_n as usize).min(tiles.len());
        let mut out = vec![0usize; order.len()];
        // With an empty bag every sample is the same hand, the one the opponent really has.
        let worlds = if n == tiles.len() { 1 } else { worlds };
        for _ in 0..worlds {
            for i in 0..n { let k = i + r.below(tiles.len() - i); tiles.swap(i, k); }
            for (x, &i) in out.iter_mut().zip(&order) {
                if i == self.cands.len() && ends_by_passing(o) { continue; } // no next turn
                let mut all = match self.cands.get(i) { Some(m) if o.opp_opened => after_play(o, m).table, None if o.opp_opened => o.table, _ => [0; NT] };
                for &t in &tiles[..n] { all[t] += 1; }
                // Most random hands hold a tile that cannot join anything: no need to solve those.
                let done = tiles[..n].iter().all(|&t| t == JOKER || has_partners(t, all[JOKER], |k| all[k] > 0)) && if o.opp_opened || worth(&all) >= 30 { self.solver.solve(&all, &[0; NT], &[1; NT], false).is_some() } else {
                    self.solver.solve(&[0; NT], &all, &[1; NT], true).map_or(false, |s| s.value as usize == n)
                };
                *x += done as usize;
            }
        }
        order.iter().zip(&out).map(|(&i, &x)| (i, v[i] * (1.0 - x as f32 / worlds as f32))).collect()
    }
}
pub fn argmax(v: &[f32]) -> usize { (0..v.len()).fold(0, |b, i| if v[i] > v[b] { i } else { b }) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;

    #[test]
    fn tiles_without_partners_stay_in_hand() {
        let mut ag = Agent::new();
        let mut skipped = 0;
        for seed in 0..40 {
            let mut g = Game::new(seed);
            while !g.finished {
                let o = g.obs();
                if g.turn % 4 == 0 {
                    let left = ag.left(&o);
                    let u = o.unseen();
                    for t in (0..NT).filter(|&t| u[t] > 0 && !joins_meld(&o, t)) {
                        let mut a = o.clone();
                        a.hand[t] += 1;
                        assert_eq!(ag.left(&a), left + 1);
                        skipped += 1;
                    }
                    if o.opened {
                        let m = ag.solver.most_placed_with_extra(&o.table, &o.hand, (0..NT).filter(|&t| u[t] > 0).fold(0, |a, t| a | 1 << t), 0);
                        assert_eq!(total(&o.hand) - m[NO_EXTRA] as usize, left);
                        for t in (0..NT).filter(|&t| u[t] > 0) {
                            let mut a = o.clone();
                            a.hand[t] += 1;
                            assert_eq!(total(&a.hand) - m[t] as usize, ag.left(&a), "seed {seed} turn {} tile {t}", g.turn);
                        }
                    }
                }
                // Hold tiles back now and then so that hands grow.
                let mv = if (g.turn + seed as u32) % 3 == 0 { None } else { greedy(&mut ag.solver, &o) };
                g.play(mv.as_ref());
            }
        }
        assert!(skipped > 200, "{skipped}");
    }

    /// Before the opening several questions are answered together without the 30 points; they must
    /// agree with one solve per question.
    #[test]
    fn answers_before_the_opening_match_single_solves() {
        let mut ag = Agent::new();
        let mut checked = [0; 2];
        for seed in 500..530 {
            let mut g = Game::new(seed);
            while !g.finished && g.turn < 70 {
                let o = g.obs();
                let mut c = vec![];
                candidates(&mut ag.solver, &o, &mut c);
                let best = c.first().map_or(0, |m| total(m));
                assert_eq!(best, total(&o.hand) - ag.left(&o));
                let jobs: Vec<Job> = c.iter().map(|m| Job { w: MOST, lo: *m, hi: o.hand, floor: 0 }).collect();
                let mut found = vec![];
                ag.solver.solve_many(&o.table, &o.hand, &jobs, &mut found);
                for (m, f) in c.iter().zip(&found) {
                    let a = after_play(&o, m);
                    assert_eq!(total(&o.hand) - total(&f.as_ref().unwrap().1), ag.left(&a));
                    let mut h = o.clone();
                    h.hand = *m;
                    assert_eq!(ag.left(&h), 0, "an opening candidate must be playable as a whole");
                    checked[0] += 1;
                }
                let u = o.unseen();
                let most = ag.solver.most_placed_with_extra(&[0; NT], &o.hand, (0..JOKER).filter(|&t| u[t] > 0).fold(0, |a, t| a | 1 << t), 0);
                for t in (0..JOKER).filter(|&t| u[t] > 0) {
                    let mut a = o.clone();
                    a.hand[t] += 1;
                    let real = total(&a.hand) - ag.left(&a);
                    assert!(real <= most[t] as usize);
                    if most[t] >= 20 || most[t] as usize == best { assert_eq!(real, most[t] as usize); checked[1] += 1; }
                }
                g.play(None); // nobody opens, so hands grow
            }
        }
        assert!(checked[0] > 5000 && checked[1] > 5000, "{checked:?}");
    }
}
