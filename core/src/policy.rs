//! One-ply policy: evaluate every candidate afterstate with the value network.
use crate::game::{candidates, greedy, total, Obs};
use crate::net::{features, Net};
use crate::solver::{Counts, Solver, JOKER, NT};

pub struct Agent { pub solver: Solver, pub cands: Vec<Counts>, f: Vec<u16> }
/// Necessary condition for one more tile `t` to be placed: enough partners on the table and in hand.
fn joins_meld(o: &Obs, t: usize) -> bool {
    let have = |k: usize| (o.hand[k] + o.table[k] > 0) as u8;
    let jokers = o.hand[JOKER] + o.table[JOKER];
    if t == JOKER || jokers >= 2 { return true; }
    let (c, v) = (t / 13 * 13, t % 13);
    let need = 2 - jokers;
    (v.saturating_sub(2)..=v.min(10)).any(|a| (a..a + 3).filter(|&x| x != v).map(|x| have(c + x)).sum::<u8>() >= need)
        || (0..4).filter(|x| x * 13 != c).map(|x| have(x * 13 + v)).sum::<u8>() >= need
}
impl Default for Agent { fn default() -> Self { Self::new() } }

pub fn after_play(o: &Obs, m: &Counts) -> Obs {
    let mut a = o.clone();
    for t in 0..NT { a.hand[t] -= m[t]; a.table[t] += m[t]; }
    a.opened = true; a.passes = 0; a.streak = 0;
    a
}

impl Agent {
    pub fn new() -> Self { Agent { solver: Solver::new(), cands: vec![], f: vec![] } }
    /// Tiles left in hand after the largest legal placement.
    pub fn left(&mut self, o: &Obs) -> usize {
        total(&o.hand) - greedy(&mut self.solver, o).map_or(0, |m| total(&m))
    }
    pub fn eval(&mut self, net: &Net, o: &Obs) -> f32 {
        let s = self.solver.playable_singles(&o.table);
        self.eval_with(net, o, s)
    }
    fn eval_with(&mut self, net: &Net, o: &Obs, singles: u64) -> f32 {
        let left = self.left(o);
        features(o, singles, left, &mut self.f);
        net.forward(&self.f).y
    }

    /// Value of drawing: average over the unseen tile we might get.
    pub fn draw_value(&mut self, net: &Net, o: &Obs) -> f32 {
        let mut a = o.clone();
        a.streak = a.streak.saturating_add(1);
        if o.bag_n == 0 { a.passes += 1; return self.eval(net, &a); }
        a.bag_n -= 1; a.passes = 0;
        let u = o.unseen();
        let singles = self.solver.playable_singles(&o.table);
        let left0 = self.left(o);
        let (mut s, mut n) = (0.0, 0.0);
        // The 53 possible draws share most inputs: update the first layer incrementally.
        let mut base: Vec<u16> = vec![];
        let mut acc = None;
        for t in 0..NT {
            if u[t] == 0 { continue; }
            a.hand[t] += 1;
            let left = if o.opened && !joins_meld(o, t) { left0 + 1 } else { self.left(&a) };
            features(&a, singles, left, &mut self.f);
            self.f.sort_unstable();
            let mut x = match acc { None => { base.clone_from(&self.f); let x = net.accumulate(&base); acc = Some(x); x } Some(x) => x };
            let (mut i, mut j) = (0, 0);
            while i < base.len() || j < self.f.len() {
                match (base.get(i), self.f.get(j)) {
                    (Some(p), Some(q)) if p == q => { i += 1; j += 1; }
                    (Some(p), q) if q.map_or(true, |q| p < q) => { net.shift(&mut x, *p, -1.0); i += 1; }
                    (_, q) => { net.shift(&mut x, *q.unwrap(), 1.0); j += 1; }
                }
            }
            s += u[t] as f32 * net.finish(x).y;
            n += u[t] as f32;
            a.hand[t] -= 1;
        }
        s / n
    }

    /// Fills `self.cands`; returns values for each candidate followed by the draw value.
    pub fn evaluate(&mut self, net: &Net, o: &Obs) -> Vec<f32> {
        let mut c = std::mem::take(&mut self.cands);
        candidates(&mut self.solver, o, &mut c);
        let mut v: Vec<f32> = c.iter().map(|m| {
            if total(m) == total(&o.hand) { 2.0 } else { self.eval(net, &after_play(o, m)) }
        }).collect();
        v.push(if v.first() == Some(&2.0) { 0.0 } else { self.draw_value(net, o) });
        self.cands = c;
        v
    }
    pub fn choose(&mut self, net: &Net, o: &Obs) -> Option<Counts> {
        let v = self.evaluate(net, o);
        let i = argmax(&v);
        self.cands.get(i).copied()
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
                if o.opened && g.turn % 4 == 0 {
                    let left = ag.left(&o);
                    let u = o.unseen();
                    for t in (0..NT).filter(|&t| u[t] > 0 && !joins_meld(&o, t)) {
                        let mut a = o.clone();
                        a.hand[t] += 1;
                        assert_eq!(ag.left(&a), left + 1);
                        skipped += 1;
                    }
                }
                // Hold tiles back now and then so that hands grow.
                let mv = if (g.turn + seed as u32) % 3 == 0 { None } else { greedy(&mut ag.solver, &o) };
                g.play(mv.as_ref());
            }
        }
        assert!(skipped > 200, "{skipped}");
    }
}
