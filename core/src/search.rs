//! Belief search at the root: sample hidden worlds consistent with public information (and with
//! the opponent's recent failures to play), then compare candidate actions by rollouts on
//! common worlds with sequential halving.
use crate::game::*;
use crate::net::Net;
use crate::policy::*;
use crate::rng::Rng;
use crate::solver::{Counts, JOKER, NT};

#[derive(Clone, Copy)]
pub struct Cfg {
    pub worlds: usize,     // rollouts per surviving action in total
    pub keep: usize,       // actions examined (best by network)
    pub horizon: u32,      // plies before bootstrapping with the network
    pub belief: bool,
    pub margin: f32,       // skip actions the network rates this much below its favourite
    pub prior: f32,        // pseudo-rollouts behind the network's own estimate
}

/// Public draw history: (player, table at that time, had opened, tiles placed by them since).
#[derive(Clone)]
pub struct Draw { pub table: Counts, pub opened: bool, pub since_draws: u8, pub since_placed: Counts }

/// Track the opponent's draws. `events` are the draws of ONE player, most recent last.
pub fn record(events: &mut Vec<Draw>, before: &Game, mv: Option<&Counts>) {
    match mv {
        None => {
            if !before.bag.is_empty() { for e in events.iter_mut() { e.since_draws += 1; } }
            events.push(Draw { table: before.table, opened: before.opened[before.active],
                since_draws: !before.bag.is_empty() as u8, since_placed: [0; NT] });
            if events.len() > 6 { events.remove(0); }
        }
        Some(m) => for e in events.iter_mut() { for t in 0..NT { e.since_placed[t] += m[t]; } },
    }
}

impl Agent {
    /// How many remembered draws contradict this hand (tiles listed oldest first).
    fn contradictions(&mut self, tiles: &[u8], ev: &[Draw], limit: u32) -> u32 {
        let mut bad = 0;
        for e in ev.iter().rev() {
            let keep = tiles.len().saturating_sub(e.since_draws as usize);
            let mut hand = e.since_placed;
            for &t in &tiles[..keep] { hand[t as usize] += 1; }
            if (0..NT).any(|t| hand[t] + e.table[t] > 2) { continue; }
            let o = Obs { hand, table: e.table, opp_n: 0, bag_n: 0, opened: e.opened, opp_opened: false,
                passes: 0, streak: 0, opp_streak: 0, opp_ways: [0; 2] };
            // Holding a joker back is common, so a play that needs one proves nothing.
            let mut o = o;
            o.hand[JOKER] = 0;
            if greedy(&mut self.solver, &o).is_some() { bad += 1; if bad >= limit { break; } }
        }
        bad
    }

    pub fn sample_world(&mut self, o: &Obs, ev: &[Draw], r: &mut Rng, belief: bool) -> (Counts, Vec<u8>) {
        let u = o.unseen();
        let mut pool: Vec<u8> = (0..NT).flat_map(|t| std::iter::repeat(t as u8).take(u[t] as usize)).collect();
        let k = o.opp_n as usize;
        let tries = if belief && !ev.is_empty() { 12 } else { 1 };
        let mut best: Option<(u32, Vec<u8>)> = None;
        for _ in 0..tries {
            r.shuffle(&mut pool);
            let lim = best.as_ref().map_or(u32::MAX, |b| b.0);
            let bad = if tries == 1 { 0 } else { self.contradictions(&pool[..k], ev, lim) };
            if bad < lim { best = Some((bad, pool.clone())); }
            if bad == 0 { break; }
        }
        let p = best.unwrap().1;
        let mut h = [0u8; NT];
        for &t in &p[..k] { h[t as usize] += 1; }
        (h, p[k..].to_vec())
    }

    fn rollout(&mut self, net: &Net, g: &mut Game, me: usize, horizon: u32) -> f32 {
        let stop = g.turn + horizon;
        while !g.finished && g.turn < stop {
            let o = g.obs();
            let mv = greedy(&mut self.solver, &o);
            g.play(mv.as_ref());
        }
        if g.finished { return g.score(me); }
        // Value from the point of view of whoever has just moved.
        let last = 1 - g.active;
        g.active = last;
        let o = g.obs();
        let v = self.eval(net, &o);
        if last == me { v } else { 1.0 - v }
    }

    /// Returns the chosen move and the estimated win probability.
    pub fn search(&mut self, net: &Net, o: &Obs, ev: &[Draw], cfg: &Cfg, r: &mut Rng) -> (Option<Counts>, f32) {
        let v = self.evaluate(net, o);
        if v[0] >= 2.0 { return (Some(self.cands[0]), 1.0); }
        let nc = self.cands.len();
        if nc == 0 { return (None, v[0]); }
        let mut order: Vec<usize> = (0..=nc).collect();
        best_first(&mut order, &v);
        order.truncate(cfg.keep);
        let top = v[order[0]];
        order.retain(|&a| v[a] >= top - cfg.margin);
        if order.len() == 1 { return (self.cands.get(order[0]).copied(), top); }
        let cands = self.cands.clone();
        let mut sum: Vec<f32> = v.iter().map(|x| x * cfg.prior).collect();
        let mut cnt = vec![cfg.prior; nc + 1];
        let rounds = (order.len() as f32).log2().ceil().max(1.0) as usize;
        let mut done = 0;
        for round in 0..rounds {
            let target = cfg.worlds * (round + 1) / rounds;
            for _ in done..target {
                let (opp, bag) = self.sample_world(o, ev, r, cfg.belief);
                for &a in &order {
                    let mut g = Game { ways: [[0; 2]; 2], table: o.table, hand: [o.hand, opp], n: [total(&o.hand) as u8, o.opp_n],
                        opened: [o.opened, o.opp_opened], bag: bag.clone(), active: 0, passes: o.passes,
                        streak: [o.streak, o.opp_streak], turn: 0, finished: false, winner: None };
                    g.play(cands.get(a));
                    sum[a] += self.rollout(net, &mut g, 0, cfg.horizon);
                    cnt[a] += 1.0;
                }
            }
            done = target;
            order.sort_by(|a, b| (sum[*b] / cnt[*b]).total_cmp(&(sum[*a] / cnt[*a])));
            order.truncate(((order.len() + 1) / 2).max(2));
        }
        let b = order[0];
        (cands.get(b).copied(), sum[b] / cnt[b])
    }

    /// Like `search`, but in the imagined games both sides play by the network `quick` instead of always placing the most,
    /// and the starting values are those of `choose_safe`. `horizon` must be even: the last imagined move is ours.
    /// `peek`: the opponent's real tiles, only to measure what knowing them would be worth. Never in a real player.
    pub fn think(&mut self, net: &Net, quick: &Net, o: &Obs, cfg: &Cfg, peek: Option<&Counts>, r: &mut Rng) -> (Option<Counts>, f32) {
        let mut v = self.weigh_safe(net, o, 64, 8, r);
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v.truncate(cfg.keep);
        let top = v[0].1;
        v.retain(|x| x.1 >= top - cfg.margin);
        if v.len() == 1 { return (self.cands.get(v[0].0).copied(), top); }
        let cands = self.cands.clone();
        // (move, sum of values, weight)
        let mut arms: Vec<(usize, f32, f32)> = v.iter().map(|x| (x.0, x.1 * cfg.prior, cfg.prior)).collect();
        let rounds = (arms.len() as f32).log2().ceil().max(1.0) as usize;
        let mut done = 0;
        for round in 0..rounds {
            let target = cfg.worlds * (round + 1) / rounds;
            for _ in done..target {
                let (opp, bag) = match peek {
                    None => self.sample_world(o, &[], r, false),
                    Some(h) => {
                        let u = o.unseen();
                        let mut bag: Vec<u8> = (0..NT).flat_map(|t| std::iter::repeat(t as u8).take((u[t] - h[t]) as usize)).collect();
                        r.shuffle(&mut bag);
                        (*h, bag)
                    }
                };
                for a in arms.iter_mut() {
                    let mut g = Game { ways: [[0; 2]; 2], table: o.table, hand: [o.hand, opp], n: [total(&o.hand) as u8, o.opp_n],
                        opened: [o.opened, o.opp_opened], bag: bag.clone(), active: 0, passes: o.passes,
                        streak: [o.streak, o.opp_streak], turn: 0, finished: false, winner: None };
                    g.play(cands.get(a.0));
                    a.1 += self.imagine(quick, &mut g, cfg.horizon);
                    a.2 += 1.0;
                }
            }
            done = target;
            arms.sort_by(|a, b| (b.1 / b.2).total_cmp(&(a.1 / a.2)));
            arms.truncate(((arms.len() + 1) / 2).max(2));
        }
        (cands.get(arms[0].0).copied(), arms[0].1 / arms[0].2)
    }

    /// Plays on by the network for `horizon` turns; the estimate behind the last move, ours, is the value.
    fn imagine(&mut self, net: &Net, g: &mut Game, horizon: u32) -> f32 {
        for i in 1..=horizon {
            if g.finished { break; }
            let v = self.evaluate(net, &g.obs());
            let b = argmax(&v);
            if i == horizon { return v[b].min(1.0); }
            let mv = self.cands.get(b).copied();
            g.play(mv.as_ref());
        }
        g.score(0)
    }
}
