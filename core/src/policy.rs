//! One-ply policy: evaluate every candidate afterstate with the value network.
use crate::game::{candidates, total, Obs};
use crate::net::{features, Net};
use crate::solver::{Counts, Solver, NT};

pub struct Agent { pub solver: Solver, pub cands: Vec<Counts>, f: Vec<u16> }
impl Default for Agent { fn default() -> Self { Self::new() } }

pub fn after_play(o: &Obs, m: &Counts) -> Obs {
    let mut a = o.clone();
    for t in 0..NT { a.hand[t] -= m[t]; a.table[t] += m[t]; }
    a.opened = true; a.passes = 0; a.streak = 0;
    a
}

impl Agent {
    pub fn new() -> Self { Agent { solver: Solver::new(), cands: vec![], f: vec![] } }
    pub fn eval(&mut self, net: &Net, o: &Obs) -> f32 {
        let s = self.solver.playable_singles(&o.table);
        self.eval_with(net, o, s)
    }
    fn eval_with(&mut self, net: &Net, o: &Obs, singles: u64) -> f32 {
        features(o, singles, &mut self.f);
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
        let (mut s, mut n) = (0.0, 0.0);
        // The 53 possible draws share most inputs: update the first layer incrementally.
        let mut base: Vec<u16> = vec![];
        let mut acc = None;
        for t in 0..NT {
            if u[t] == 0 { continue; }
            a.hand[t] += 1;
            features(&a, singles, &mut self.f);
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
