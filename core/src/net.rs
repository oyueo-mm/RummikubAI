//! Small value network: P(win) for the player who has just moved, from public information
//! plus their own hand. Inputs are sparse binary features.
use crate::game::{penalty, total, value_of, Obs};
use crate::rng::Rng;
use crate::solver::NT;

pub const H1: usize = 192;
pub const H2: usize = 32;
const B: usize = 6 * NT;
const NF_V1: usize = B + 21 + 21 + 29 + 2 + 3 + 21 + 6 + 21 + 27;
const NF_V2: usize = NF_V1 + 21;
/// Inputs for large hands and long waits, added when training found that waiting wins: the older
/// inputs above stop at 20 tiles, 200 points and 5 draws in a row.
const WIDE: usize = 25;
const NF_V3: usize = NF_V2 + 6 * WIDE;
/// Our points minus what the opponent's tiles are worth on average (exactly, once the bag is empty),
/// in steps of 10: the count that decides games in which nobody goes out.
const DIFF: usize = 41;
pub const NF_V4: usize = NF_V3 + 2 * DIFF;
/// Only with an empty bag, when the opponent's hand is known: how many tiles they would keep after their largest play
/// (0: they go out next), and the difference of the two counts in single points from -20 to 20.
const FOE_LEFT: usize = 46;
const FINE: usize = 41;
pub const NF: usize = NF_V4 + FOE_LEFT + FINE;
pub const NP: usize = NF * H1 + H1 + H1 * H2 + H2 + H2 + 1;

/// Active features of an afterstate (`o` already reflects the move). `singles` is
/// `Solver::playable_singles(&o.table)`; `left` is how many tiles would stay in hand after the
/// largest legal placement on this table (the distance to going out at once).
/// `foe_left`: tiles the opponent would keep after their largest play, if known.
pub fn features(o: &Obs, singles: u64, left: usize, foe_left: Option<usize>, f: &mut Vec<u16>) {
    f.clear();
    let mut on = |i: usize| f.push(i as u16);
    let (mut mine, mut theirs) = (0usize, 0usize);
    for t in 0..NT {
        let (h, u) = (o.hand[t], 2 - o.hand[t] - o.table[t]);
        if h >= 1 { on(t); }
        if h == 2 { on(NT + t); }
        if u >= 1 { on(2 * NT + t); }
        if u == 2 { on(3 * NT + t); }
        if singles >> t & 1 == 1 {
            if h >= 1 { on(4 * NT + t); mine += 1; }
            if u >= 1 { on(5 * NT + t); theirs += u as usize; }
        }
    }
    let mut b = B;
    on(b + (o.opp_n as usize).min(20)); b += 21;
    on(b + total(&o.hand).min(20)); b += 21;
    on(b + (o.bag_n as usize / 4).min(20)); b += 21;
    if o.bag_n < 8 { on(b + o.bag_n as usize); } b += 8;
    if o.opened { on(b); }
    if o.opp_opened { on(b + 1); } b += 2;
    on(b + o.passes.min(2) as usize); b += 3;
    on(b + (penalty(&o.hand) as usize / 10).min(20)); b += 21;
    on(b + o.opp_streak.min(5) as usize); b += 6;
    on(b + (total(&o.hand) - mine).min(20)); b += 21; // tiles not directly playable
    let unseen = (o.opp_n + o.bag_n) as usize;
    on(b + (theirs * 26 / unseen.max(1)).min(26)); b += 27; // share of hidden tiles that are playable
    on(b + left.min(20)); b += 21;
    for (x, seen) in [(o.opp_n as usize, 20), (total(&o.hand), 20), (total(&o.hand) - mine, 20), (left, 20),
        (penalty(&o.hand) as usize / 10, 20), (o.opp_streak as usize, 5)] {
        if x > seen { on(b + (x - seen - 1).min(WIDE - 1)); }
        b += WIDE;
    }
    let hidden: u32 = (0..NT).map(|t| (2 - o.hand[t] - o.table[t]) as u32 * value_of(t)).sum();
    let theirs = hidden as f32 * o.opp_n as f32 / unseen.max(1) as f32;
    let step = ((penalty(&o.hand) as f32 - theirs) / 10.0).round().clamp(-20.0, 20.0) as i32 + 20;
    on(b + step as usize + if o.bag_n == 0 { DIFF } else { 0 });
    b += 2 * DIFF;
    if let Some(l) = foe_left {
        on(b + l.min(FOE_LEFT - 1));
        let d = penalty(&o.hand) as i32 - penalty(&o.unseen()) as i32;
        if d.abs() <= 20 { on(b + FOE_LEFT + (d + 20) as usize); }
    }
}

/// Apply a colour permutation to a feature list (training augmentation).
pub fn permute(f: &mut [u16], p: &[usize; 4]) {
    for x in f.iter_mut() {
        let i = *x as usize;
        if i < B && i % NT < 52 {
            let (blk, t) = (i / NT, i % NT);
            *x = (blk * NT + p[t / 13] * 13 + t % 13) as u16;
        }
    }
}

/// One network, or several whose estimates are averaged (`more`); training only uses the first.
#[derive(Clone)]
pub struct Net { pub w: Vec<f32>, pub more: Vec<Net>,
    /// Whether the inputs about the known hand of the opponent matter to it; they cost a solver call.
    pub sees_foe: bool,
    /// Another network that takes over once the bag is empty.
    pub end: Option<Box<Net>> }

pub struct Act { pub a1: [f32; H1], pub a2: [f32; H2], pub y: f32 }

const O1: usize = NF * H1;
const O2: usize = O1 + H1;
const O3: usize = O2 + H1 * H2;
const O4: usize = O3 + H2;

impl Net {
    pub fn new(w: Vec<f32>, more: Vec<Net>) -> Self {
        let sees_foe = w[NF_V4 * H1..NF * H1].iter().any(|x| *x != 0.0) || more.iter().any(|n| n.sees_foe);
        Net { w, more, sees_foe, end: None }
    }
    pub fn random(seed: u64) -> Self {
        let mut r = Rng::new(seed);
        let mut w = vec![0.0; NP];
        for x in &mut w[..O1] { *x = (r.f32() - 0.5) * 0.2; }
        for x in &mut w[O2..O3] { *x = (r.f32() - 0.5) * 0.25; }
        Net::new(w, vec![])
    }
    /// First-layer sums before the nonlinearity; can be updated incrementally.
    pub fn accumulate(&self, f: &[u16]) -> [f32; H1] {
        let mut a1 = [0f32; H1];
        a1.copy_from_slice(&self.w[O1..O2]);
        for &i in f { self.shift(&mut a1, i, 1.0); }
        a1
    }
    #[inline]
    pub fn shift(&self, a: &mut [f32; H1], i: u16, sign: f32) {
        let row = &self.w[i as usize * H1..][..H1];
        for k in 0..H1 { a[k] += sign * row[k]; }
    }
    pub fn members(&self) -> impl Iterator<Item = &Net> { std::iter::once(self).chain(&self.more) }
    /// The estimate, averaged over the members.
    pub fn value(&self, f: &[u16]) -> f32 { self.members().map(|n| n.forward(f).y).sum::<f32>() / (1 + self.more.len()) as f32 }
    pub fn forward(&self, f: &[u16]) -> Act { self.finish(self.accumulate(f)) }
    pub fn finish(&self, mut a1: [f32; H1]) -> Act {
        let w = &self.w[..];
        for x in &mut a1 { *x = x.max(0.0); }
        let mut a2 = [0f32; H2];
        for j in 0..H2 {
            let row = &w[O2 + j * H1..][..H1];
            let mut acc = [0f32; 8];
            for k in 0..H1 / 8 { for l in 0..8 { acc[l] += row[k * 8 + l] * a1[k * 8 + l]; } }
            a2[j] = (acc.iter().sum::<f32>() + w[O3 + j]).max(0.0);
        }
        let mut z = w[O4 + H2];
        for j in 0..H2 { z += w[O4 + j] * a2[j]; }
        Act { a1, a2, y: 1.0 / (1.0 + (-z).exp()) }
    }
    /// Accumulate the cross-entropy gradient; returns the loss.
    pub fn backward(&self, f: &[u16], target: f32, g: &mut [f32]) -> f32 {
        let a = self.forward(f);
        let w = &self.w[..];
        let dz = a.y - target;
        let mut d1 = [0f32; H1];
        g[O4 + H2] += dz;
        for j in 0..H2 {
            if a.a2[j] <= 0.0 { continue; }
            g[O4 + j] += dz * a.a2[j];
            let d = dz * w[O4 + j];
            g[O3 + j] += d;
            let (row, gr) = (&w[O2 + j * H1..][..H1], &mut g[O2 + j * H1..][..H1]);
            for k in 0..H1 { d1[k] += d * row[k]; gr[k] += d * a.a1[k]; }
        }
        for k in 0..H1 { if a.a1[k] <= 0.0 { d1[k] = 0.0; } g[O1 + k] += d1[k]; }
        for &i in f {
            let gr = &mut g[i as usize * H1..][..H1];
            for k in 0..H1 { gr[k] += d1[k]; }
        }
        let y = a.y.clamp(1e-6, 1.0 - 1e-6);
        -(target * y.ln() + (1.0 - target) * (1.0 - y).ln())
    }
    pub fn save(&self, p: &str) {
        let b: Vec<u8> = self.w.iter().flat_map(|x| x.to_le_bytes()).collect();
        std::fs::write(p, b).unwrap();
    }
    /// Mean of several networks that were trained from the same start.
    pub fn average(nets: &[Net]) -> Self {
        let mut w = vec![0.0; NP];
        for n in nets { for (a, b) in w.iter_mut().zip(&n.w) { *a += b / nets.len() as f32; } }
        Net::new(w, vec![])
    }
    /// The same network looking at the tiles with their colours exchanged: by the symmetry of the game as good an estimate.
    fn recoloured(&self, p: &[usize; 4]) -> Net {
        let mut n = Net::new(self.w.clone(), vec![]);
        for i in 0..B {
            let mut j = [i as u16];
            permute(&mut j, p);
            n.w[i * H1..][..H1].copy_from_slice(&self.w[j[0] as usize * H1..][..H1]);
        }
        n
    }
    /// Adds a network of the same file: to the average, or for the end when it uses the inputs that only exist once the bag is empty.
    pub fn join(&mut self, n: Net) {
        if !n.sees_foe || self.sees_foe { self.more.push(n); } else {
            match &mut self.end { Some(e) => e.more.push(n), None => self.end = Some(Box::new(n)) }
        }
    }
    /// `a.bin+b.bin` loads both and averages their estimates, and so does one file that holds several (bundle.rs).
    /// `a.bin*4` also averages over 4 ways to exchange the colours (at most 24), `+` first: `a.bin*4+b.bin`.
    /// `a.bin@b.bin`: b decides once the bag is empty.
    pub fn load(p: &str) -> Self {
        if let Some((mid, end)) = p.split_once('@') { return Net { end: Some(Box::new(Net::load(end))), ..Net::load(mid) }; }
        if let Some((file, k)) = p.split_once('*').filter(|_| !p.contains('+')) {
            // Every colour takes every place equally often in the first 4 and in the first 12.
            const ALL: [[usize; 4]; 24] = [[0,1,2,3],[1,0,3,2],[2,3,0,1],[3,2,1,0],[0,2,3,1],[1,3,2,0],[2,0,1,3],[3,1,0,2],[0,3,1,2],[1,2,0,3],[2,1,3,0],[3,0,2,1],
                [0,1,3,2],[1,0,2,3],[2,3,1,0],[3,2,0,1],[0,2,1,3],[1,3,0,2],[2,0,3,1],[3,1,2,0],[0,3,2,1],[1,2,3,0],[2,1,0,3],[3,0,1,2]];
            let net = Net::load(file);
            assert!(net.end.is_none(), "{p}: a file with its own network for the end cannot be averaged");
            let mut all: Vec<Net> = ALL[..k.parse().unwrap()].iter().flat_map(|c| net.members().map(|m| m.recoloured(c)).collect::<Vec<_>>()).collect();
            let first = all.remove(0);
            return Net::new(first.w, all);
        }
        if p.contains('+') {
            let mut all: Vec<Net> = p.split('+').map(Net::load).flat_map(|mut n| { assert!(n.end.is_none(), "{p}: a file with its own network for the end cannot be averaged"); let more = std::mem::take(&mut n.more); std::iter::once(n).chain(more) }).collect();
            let net = all.remove(0);
            return Net::new(net.w, all);
        }
        let b = std::fs::read(p).unwrap();
        let mut w: Vec<f32> = b.chunks(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();
        // A file of several networks from before the inputs about the opponent.
        let before = NP - (NF - NF_V4) * H1;
        if w.len() > NP && w.len() % before == 0 {
            let mut nets = w.chunks(before).map(|c| { let mut w = c.to_vec(); w.splice(NF_V4 * H1..NF_V4 * H1, vec![0.0; (NF - NF_V4) * H1]); Net::new(w, vec![]) });
            let net = nets.next().unwrap();
            return Net::new(net.w, nets.collect());
        }
        if w.len() > NP && w.len() % NP == 0 {
            let mut nets = w.chunks(NP).map(|c| Net::new(c.to_vec(), vec![]));
            let mut net = nets.next().unwrap();
            for n in nets { net.join(n); }
            return net;
        }
        // Files from before some inputs were added: those inputs start with no effect.
        for old in [NF_V1, NF_V2, NF_V3, NF_V4] {
            if w.len() == NP - (NF - old) * H1 { w.splice(old * H1..old * H1, vec![0.0; (NF - old) * H1]); }
        }
        assert_eq!(w.len(), NP, "weight file has the wrong shape");
        Net::new(w, vec![])
    }
}

pub struct Adam { m: Vec<f32>, v: Vec<f32>, t: i32 }
impl Adam {
    pub fn new() -> Self { Adam { m: vec![0.0; NP], v: vec![0.0; NP], t: 0 } }
    pub fn step(&mut self, w: &mut [f32], g: &[f32], lr: f32) {
        self.t += 1;
        let (c1, c2) = (1.0 - 0.9f32.powi(self.t), 1.0 - 0.999f32.powi(self.t));
        for i in 0..NP {
            self.m[i] = 0.9 * self.m[i] + 0.1 * g[i];
            self.v[i] = 0.999 * self.v[i] + 0.001 * g[i] * g[i];
            w[i] -= lr * (self.m[i] / c1) / ((self.v[i] / c2).sqrt() + 1e-8);
        }
    }
}
