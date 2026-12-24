//! Exact turn solver: dynamic programming over tile values 1..=13
//! (after van Rijn, Takes & Vis, "The Complexity of Rummikub Problems", arXiv:1604.07553),
//! extended with jokers, optional hand tiles, per-tile weights and the 30-point opening.
//!
//! Tile types: color*13 + (value-1) for 0..52, joker = 52. A set of tiles is a count vector.
//! At most two simultaneous runs per colour are modelled (more would need a joker overlapping
//! two natural copies of the same value).
use std::sync::OnceLock;

pub const NT: usize = 53;
pub const JOKER: usize = 52;
pub type Counts = [u8; NT];

/// Sorted pairs of run lengths (capped at 3) open in one colour.
const PAIRS: [(u8, u8); 10] =
    [(0, 0), (0, 1), (0, 2), (0, 3), (1, 1), (1, 2), (1, 3), (2, 2), (2, 3), (3, 3)];

#[derive(Clone, Copy, Debug)]
struct Opt {
    ns: u8,    // next pair state
    jr: u8,    // jokers used in runs
    used: u8,  // natural tiles used (runs + groups)
    ng: u8,    // natural tiles sent to groups
    act: u8,   // 2 bits per slot: 0 stop, 1 natural, 2 joker
}

struct Tables {
    opts: Vec<Vec<Opt>>, // [state*9 + avail*3 + mandatory]
    groups: [u8; 81],    // bitmask of joker counts completing these naturals into groups
}

fn pair_index(a: u8, b: u8) -> u8 {
    let p = if a <= b { (a, b) } else { (b, a) };
    PAIRS.iter().position(|x| *x == p).unwrap() as u8
}

fn group_ok(n: [u8; 4], j: u8) -> bool {
    if n == [0; 4] {
        return j == 0;
    }
    for mask in 1u8..16 {
        if (0..4).any(|c| mask >> c & 1 == 1 && n[c] == 0) {
            continue;
        }
        let k = mask.count_ones() as u8;
        for jj in 0..=j {
            if (3..=4).contains(&(k + jj)) {
                let mut m = n;
                for c in 0..4 {
                    m[c] -= mask >> c & 1;
                }
                if group_ok(m, j - jj) {
                    return true;
                }
            }
        }
    }
    false
}

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| {
        let mut opts = Vec::new();
        for s in 0..10 {
            for avail in 0u8..3 {
                for mand in 0u8..3 {
                    let mut list: Vec<Opt> = Vec::new();
                    let (a, b) = PAIRS[s];
                    for xa in 0u8..3 {
                        for xb in 0u8..3 {
                            if (xa == 0 && a != 0 && a != 3) || (xb == 0 && b != 0 && b != 3) {
                                continue;
                            }
                            if a == b && xa > xb {
                                continue; // identical slots
                            }
                            let r = (xa == 1) as u8 + (xb == 1) as u8;
                            let jr = (xa == 2) as u8 + (xb == 2) as u8;
                            if r > avail || mand > avail {
                                continue;
                            }
                            let na = if xa == 0 { 0 } else { (a + 1).min(3) };
                            let nb = if xb == 0 { 0 } else { (b + 1).min(3) };
                            for ng in mand.saturating_sub(r)..=(avail - r) {
                                let ns = pair_index(na, nb);
                                if !list.iter().any(|o| {
                                    o.ns == ns && o.jr == jr && o.used == r + ng && o.ng == ng
                                }) {
                                    list.push(Opt { ns, jr, used: r + ng, ng, act: xa | xb << 2 });
                                }
                            }
                        }
                    }
                    opts.push(list);
                }
            }
        }
        let mut groups = [0u8; 81];
        for i in 0..81u8 {
            let n = [i / 27, i / 9 % 3, i / 3 % 3, i % 3];
            for j in 0..3 {
                if group_ok(n, j) {
                    groups[i as usize] |= 1 << j;
                }
            }
        }
        Tables { opts, groups }
    })
}

/// Options per colour and pair state for one value layer, without those that provably strand a run.
struct Layer { list: Vec<(Opt, u8)>, range: [[(u16, u16); 10]; 4] }

impl Layer {
    fn new() -> Self { Layer { list: Vec::with_capacity(256), range: [[(0, 0); 10]; 4] } }
    /// `slack` bounds the tiles that may appear beyond `avail` (jokers, or one extra tile).
    fn fill(&mut self, t: &Tables, v: usize, avail: &Counts, mand: &Counts, slack: u8, extra: u8) {
        self.list.clear();
        for c in 0..4 {
            let k = c * 13 + v;
            let n1 = if v < 12 { avail[k + 1] + slack } else { 0 };
            let n2 = if v < 11 { avail[k + 2] + slack } else { 0 };
            for s in 0..10 {
                let a = self.list.len() as u16;
                if avail[k] + extra <= 2 {
                    for (i, o) in t.opts[s * 9 + (avail[k] + extra) as usize * 3 + (mand[k] + extra) as usize].iter().enumerate() {
                        let p = PAIRS[o.ns as usize];
                        let one = (p.0 == 1) as u8 + (p.1 == 1) as u8;
                        let two = (p.0 == 2) as u8 + (p.1 == 2) as u8;
                        if one + two <= n1 && one <= n2 { self.list.push((*o, i as u8)); }
                    }
                }
                self.range[c][s] = (a, self.list.len() as u16);
            }
        }
    }
    #[inline]
    fn get(&self, c: usize, s: u8) -> &[(Opt, u8)] {
        let r = self.range[c][s as usize];
        &self.list[r.0 as usize..r.1 as usize]
    }
}

/// Pair states one step better: an open run of length 3+ can do anything a length 2 run or an
/// empty slot can, and length 2 anything a length 1 can. Dominated states are never expanded.
const BETTER: [[u8; 2]; 10] = [
    [3, 3], [6, 2], [8, 3], [9, 9], [5, 5], [6, 7], [8, 9], [8, 8], [9, 9], [9, 9],
];

fn better(st: &[u8; 4]) -> impl Iterator<Item = [u8; 4]> + '_ {
    (0..8).filter_map(move |i| {
        let (c, k) = (i / 2, i % 2);
        let b = BETTER[st[c] as usize][k];
        if b == st[c] || (k == 1 && b == BETTER[st[c] as usize][0]) { return None; }
        let mut n = *st;
        n[c] = b;
        Some(n)
    })
}

fn state_key(s: &[u8; 4], j: u8) -> usize {
    (((s[0] as usize * 10 + s[1] as usize) * 10 + s[2] as usize) * 10 + s[3] as usize) * 3 + j as usize
}

#[derive(Clone, Copy)]
struct Node {
    st: [u8; 4],
    j: u8,
    pts: u8,
    val: i32,
    parent: u32,
    opt: [u8; 4],
    gj: u8,
    dead: bool,
}

#[derive(Clone, Debug)]
pub struct Solution {
    pub value: i32,
    /// Hand tiles placed.
    pub placed: Counts,
    pub points: u32,
}

/// One meld: list of (type, or JOKER). Runs are in ascending order.
pub type Meld = Vec<u8>;

pub struct Solver {
    nodes: Vec<Node>,
    start: [usize; 15],
    index: Vec<u32>,
    touched: Vec<u32>,
    open_index: Vec<u32>,
    cache: [(Counts, u64); 8],
    cache_at: usize,
    lay: [Layer; 4],
    lay_x: [Layer; 3],
    keep: Vec<u64>,
    layer: Vec<([u8; 4], u8, u64)>,
    layer2: Vec<([u8; 4], u8, u64)>,
    best: u32,
    avail: Counts,
    mand: Counts,
}

impl Default for Solver {
    fn default() -> Self {
        Self::new()
    }
}

impl Solver {
    pub fn new() -> Self {
        Solver {
            nodes: Vec::with_capacity(4096),
            start: [0; 15],
            index: vec![u32::MAX; 30_000],
            touched: Vec::new(),
            open_index: Vec::new(),
            cache: [([255; NT], 0); 8],
            cache_at: 0,
            lay: std::array::from_fn(|_| Layer::new()),
            lay_x: std::array::from_fn(|_| Layer::new()),
            keep: Vec::new(),
            layer: Vec::new(),
            layer2: Vec::new(),
            best: 0,
            avail: [0; NT],
            mand: [0; NT],
        }
    }

    /// Maximise the summed weights of placed hand tiles, keeping every table tile on the table.
    /// `None` when the table itself cannot be covered. With `opening`, the table is ignored and
    /// the melds must be worth at least 30 points.
    pub fn solve(&mut self, table: &Counts, hand: &Counts, w: &[i32; NT], opening: bool) -> Option<Solution> {
        let t = tables();
        let need: u8 = if opening { 30 } else { 0 };
        let dim = need as usize + 1;
        if opening && self.open_index.is_empty() {
            self.open_index = vec![u32::MAX; 30_000 * 31];
        }
        self.mand = if opening { [0; NT] } else { *table };
        for i in 0..NT {
            self.avail[i] = self.mand[i] + hand[i];
        }
        let jmax = self.avail[JOKER];
        let index = if opening { &mut self.open_index } else { &mut self.index };
        self.nodes.clear();
        self.nodes.push(Node { st: [0; 4], j: 0, pts: 0, val: 0, parent: 0, opt: [0; 4], gj: 0, dead: false });
        self.start[0] = 0;
        self.start[1] = 1;
        for v in 0..13usize {
            let (lo, hi) = (self.start[v], self.start[v + 1]);
            for k in 0..=jmax { self.lay[k as usize].fill(t, v, &self.avail, &self.mand, k, 0); }
            let mut base = 0i32;
            for c in 0..4 {
                let k = c * 13 + v;
                base -= w[k] * self.mand[k] as i32;
            }
            self.touched.clear();
            for ni in lo..hi {
                let n = self.nodes[ni];
                if n.dead { continue; }
                let l: [&[(Opt, u8)]; 4] = std::array::from_fn(|c| self.lay[(jmax - n.j) as usize].get(c, n.st[c]));
                if l.iter().any(|x| x.is_empty()) { continue; }
                for (o0, i0) in l[0] {
                    let j0 = n.j + o0.jr;
                    if j0 > jmax { continue; }
                    let v0 = n.val + base + w[v] * o0.used as i32;
                    for (o1, i1) in l[1] {
                        let j1 = j0 + o1.jr;
                        if j1 > jmax { continue; }
                        let v1 = v0 + w[13 + v] * o1.used as i32;
                        for (o2, i2) in l[2] {
                            let j2 = j1 + o2.jr;
                            if j2 > jmax { continue; }
                            let v2 = v1 + w[26 + v] * o2.used as i32;
                            for (o3, i3) in l[3] {
                                let j3 = j2 + o3.jr;
                                if j3 > jmax { continue; }
                                let g = t.groups[(o0.ng * 27 + o1.ng * 9 + o2.ng * 3 + o3.ng) as usize];
                                if g == 0 { continue; }
                                let val = v2 + w[39 + v] * o3.used as i32;
                                for gj in 0..=(jmax - j3) {
                                    if g >> gj & 1 == 0 { continue; }
                                    let j = j3 + gj;
                                    let pts = if opening {
                                        let cnt = o0.used + o1.used + o2.used + o3.used + j - n.j;
                                        (n.pts as usize + cnt as usize * (v + 1)).min(30) as u8
                                    } else { 0 };
                                    let key = ((((o0.ns as usize * 10 + o1.ns as usize) * 10 + o2.ns as usize) * 10
                                        + o3.ns as usize) * 3 + j as usize) * dim + pts as usize;
                                    let node = Node {
                                        st: [o0.ns, o1.ns, o2.ns, o3.ns], j, pts, val,
                                        parent: ni as u32, opt: [*i0, *i1, *i2, *i3], gj, dead: false,
                                    };
                                    let e = index[key];
                                    if e == u32::MAX {
                                        index[key] = self.nodes.len() as u32;
                                        self.touched.push(key as u32);
                                        self.nodes.push(node);
                                    } else if self.nodes[e as usize].val < val {
                                        self.nodes[e as usize] = node;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            for i in hi..self.nodes.len() {
                let n = self.nodes[i];
                if better(&n.st).any(|b| {
                    let e = index[state_key(&b, n.j) * dim + n.pts as usize];
                    e != u32::MAX && self.nodes[e as usize].val >= n.val
                }) { self.nodes[i].dead = true; }
            }
            for &k in &self.touched {
                index[k as usize] = u32::MAX;
            }
            self.start[v + 2] = self.nodes.len();
        }
        let mut best: Option<(i32, usize)> = None;
        for i in self.start[13]..self.start[14] {
            let n = &self.nodes[i];
            if n.j < self.mand[JOKER] || n.pts < need { continue; }
            if n.st.iter().any(|&s| { let p = PAIRS[s as usize]; (p.0 != 0 && p.0 != 3) || (p.1 != 0 && p.1 != 3) }) {
                continue;
            }
            let val = n.val + w[JOKER] * (n.j - self.mand[JOKER]) as i32;
            if best.map_or(true, |b| val > b.0) {
                best = Some((val, i));
            }
        }
        let (value, bi) = best?;
        self.best = bi as u32;
        let mut placed = [0u8; NT];
        let mut points = 0u32;
        placed[JOKER] = self.nodes[bi].j - self.mand[JOKER];
        let mut i = bi;
        for v in (0..13).rev() {
            let n = self.nodes[i];
            let p = self.nodes[n.parent as usize];
            points += (n.j - p.j) as u32 * (v as u32 + 1);
            for c in 0..4 {
                let k = c * 13 + v;
                let o = &t.opts[p.st[c] as usize * 9 + self.avail[k] as usize * 3 + self.mand[k] as usize][n.opt[c] as usize];
                placed[k] = o.used - self.mand[k];
                points += o.used as u32 * (v as u32 + 1);
            }
            i = n.parent as usize;
        }
        Some(Solution { value, placed, points })
    }

    /// Bitmask of natural tile types that could be added to this table on their own (with free
    /// rearrangement). One forward pass; every state carries the set of single extra tiles that
    /// can lead to it (bit 63 = no extra tile yet).
    pub fn playable_singles(&mut self, table: &Counts) -> u64 {
        if table.iter().all(|&x| x == 0) { return 0; }
        if let Some(e) = self.cache.iter().find(|e| e.0 == *table) { return e.1; }
        const NONE: u64 = 1 << 63;
        let t = tables();
        let goal = table[JOKER];
        let mut cur = std::mem::take(&mut self.layer);
        let mut next = std::mem::take(&mut self.layer2);
        cur.clear();
        cur.push(([0; 4], 0, NONE));
        for v in 0..13 {
            next.clear();
            for k in 0..=goal + 1 { self.lay[k as usize].fill(t, v, table, table, k, 0); }
            for k in 0..=goal { self.lay_x[k as usize].fill(t, v, table, table, k, 1); }
            for &(st, j, mask) in &cur {
                for extra in 0..5 {
                    let left = (goal - j) as usize;
                    let spare = (extra == 4 && mask & NONE != 0) as usize;
                    let bits = if extra == 4 { mask } else {
                        if mask & NONE == 0 { continue; }
                        1u64 << (extra * 13 + v)
                    };
                    let l: [&[(Opt, u8)]; 4] = std::array::from_fn(|c| {
                        if c == extra { self.lay_x[left].get(c, st[c]) } else { self.lay[left + spare].get(c, st[c]) }
                    });
                    if l.iter().any(|x| x.is_empty()) { continue; }
                    for (o0, _) in l[0] { for (o1, _) in l[1] {
                        let j1 = j + o0.jr + o1.jr;
                        if j1 > goal { continue; }
                        for (o2, _) in l[2] { for (o3, _) in l[3] {
                            let jj = j1 + o2.jr + o3.jr;
                            if jj > goal { continue; }
                            let g = t.groups[(o0.ng * 27 + o1.ng * 9 + o2.ng * 3 + o3.ng) as usize];
                            if g == 0 { continue; }
                            for gj in 0..=(goal - jj) {
                                if g >> gj & 1 == 0 { continue; }
                                let key = (((o0.ns as usize * 10 + o1.ns as usize) * 10 + o2.ns as usize) * 10
                                    + o3.ns as usize) * 3 + (jj + gj) as usize;
                                let e = self.index[key];
                                if e == u32::MAX {
                                    self.index[key] = next.len() as u32;
                                    next.push(([o0.ns, o1.ns, o2.ns, o3.ns], jj + gj, bits));
                                } else { next[e as usize].2 |= bits; }
                            }
                        } }
                    } }
                }
            }
            for i in 0..next.len() {
                let (st, j, m) = next[i];
                let mut left = m;
                for b in better(&st) {
                    let e = self.index[state_key(&b, j)];
                    if e != u32::MAX { left &= !next[e as usize].2; }
                }
                self.keep.push(left);
            }
            for (s, j, _) in &next {
                self.index[(((s[0] as usize * 10 + s[1] as usize) * 10 + s[2] as usize) * 10 + s[3] as usize) * 3 + *j as usize] = u32::MAX;
            }
            for (x, m) in next.iter_mut().zip(self.keep.drain(..)) { x.2 = m; }
            next.retain(|x| x.2 != 0);
            std::mem::swap(&mut cur, &mut next);
        }
        let mut res = 0;
        for (st, j, m) in &cur {
            if *j == goal && st.iter().all(|&s| { let p = PAIRS[s as usize]; p.0 % 3 == 0 && p.1 % 3 == 0 }) { res |= m; }
        }
        self.layer = cur;
        self.layer2 = next;
        res &= !NONE;
        self.cache_at = (self.cache_at + 1) % self.cache.len();
        self.cache[self.cache_at] = (*table, res);
        res
    }

    /// (nodes, dominated nodes, widest layer) of the last solve.
    pub fn stats(&self) -> (usize, usize, usize) {
        (self.nodes.len(), self.nodes.iter().filter(|n| n.dead).count(), (0..14).map(|i| self.start[i + 1] - self.start[i]).max().unwrap())
    }

    /// Melds of the last successful `solve`.
    pub fn melds(&self) -> Vec<Meld> {
        let t = tables();
        let mut path = vec![];
        let mut i = self.best as usize;
        for _ in 0..13 {
            path.push(i);
            i = self.nodes[i].parent as usize;
        }
        path.reverse();
        let mut out: Vec<Meld> = vec![];
        let mut open: [[Meld; 2]; 4] = Default::default();
        for (v, &i) in path.iter().enumerate() {
            let n = self.nodes[i];
            let p = self.nodes[n.parent as usize];
            let mut ng = [0u8; 4];
            for c in 0..4 {
                let k = c * 13 + v;
                let o = t.opts[p.st[c] as usize * 9 + self.avail[k] as usize * 3 + self.mand[k] as usize][n.opt[c] as usize];
                ng[c] = o.ng;
                for s in 0..2 {
                    match o.act >> (2 * s) & 3 {
                        0 => {
                            let m = std::mem::take(&mut open[c][s]);
                            if !m.is_empty() { out.push(m); }
                        }
                        1 => open[c][s].push(k as u8),
                        _ => open[c][s].push(JOKER as u8),
                    }
                }
                if open[c][0].len().min(3) > open[c][1].len().min(3) {
                    open[c].swap(0, 1);
                }
            }
            split_groups(ng, n.gj, v, &mut out);
        }
        for c in open {
            for m in c {
                if !m.is_empty() { out.push(m); }
            }
        }
        out
    }
}

fn split_groups(n: [u8; 4], j: u8, v: usize, out: &mut Vec<Meld>) -> bool {
    if n == [0; 4] {
        return j == 0;
    }
    for mask in 1u8..16 {
        if (0..4).any(|c| mask >> c & 1 == 1 && n[c] == 0) { continue; }
        for jj in 0..=j {
            if (3..=4).contains(&(mask.count_ones() as u8 + jj)) {
                let mut m = n;
                for c in 0..4 { m[c] -= mask >> c & 1; }
                if group_ok(m, j - jj) {
                    let mut meld: Meld = (0..4).filter(|c| mask >> c & 1 == 1).map(|c| (c * 13 + v) as u8).collect();
                    meld.extend(std::iter::repeat(JOKER as u8).take(jj as usize));
                    out.push(meld);
                    return split_groups(m, j - jj, v, out);
                }
            }
        }
    }
    false
}

/// Score with the rules of the web engine, `None` if the meld is illegal.
pub fn meld_score(m: &[u8]) -> Option<u32> {
    let nat: Vec<(usize, u8)> = m.iter().enumerate().filter(|x| *x.1 != JOKER as u8).map(|(i, x)| (i, *x)).collect();
    if m.len() < 3 || m.len() > 13 || nat.is_empty() { return None; }
    let val = |t: u8| (t % 13 + 1) as i32;
    let v0 = val(nat[0].1);
    if m.len() <= 4 && nat.iter().all(|x| val(x.1) == v0)
        && nat.iter().fold(0u8, |a, x| a | 1 << (x.1 / 13)).count_ones() as usize == nat.len() {
        return Some(m.len() as u32 * v0 as u32);
    }
    let s = v0 - nat[0].0 as i32;
    if s < 1 || s + m.len() as i32 - 1 > 13 { return None; }
    if nat.iter().all(|x| x.1 / 13 == nat[0].1 / 13 && val(x.1) == s + x.0 as i32) {
        return Some((m.len() as i32 * (2 * s + m.len() as i32 - 1) / 2) as u32);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    /// Independent oracle: enumerate sub-multisets recursively by removing whole melds.
    fn all_melds() -> Vec<Counts> {
        let mut set = std::collections::HashSet::new();
        let mut push = |tiles: &[usize]| {
            for mask in 0..1u32 << tiles.len() {
                if mask.count_ones() > 2 || mask.count_ones() as usize == tiles.len() { continue; }
                let mut c = [0u8; NT];
                for (i, &t) in tiles.iter().enumerate() {
                    c[if mask >> i & 1 == 1 { JOKER } else { t }] += 1;
                }
                set.insert(c);
            }
        };
        for c in 0..4 { for a in 0..13usize { for b in a + 2..13 {
            push(&(a..=b).map(|v| c * 13 + v).collect::<Vec<_>>());
        } } }
        for v in 0..13 { for m in 0u8..16 { if m.count_ones() >= 3 {
            push(&(0..4).filter(|c| m >> c & 1 == 1).map(|c| c * 13 + v).collect::<Vec<_>>());
        } } }
        set.into_iter().collect()
    }
    fn fits(m: &Counts, a: &Counts) -> bool { (0..NT).all(|i| m[i] <= a[i]) }

    /// Max number of tiles in disjoint melds, covering all mandatory tiles. -1 = impossible.
    fn brute(avail: Counts, mand: Counts, ms: &[Counts], memo: &mut std::collections::HashMap<(Counts, Counts), i32>) -> i32 {
        if let Some(&r) = memo.get(&(avail, mand)) { return r; }
        let r = match (0..NT).find(|&i| avail[i] > 0) {
            None => 0,
            Some(i) => {
                let mut best = -1;
                if avail[i] > mand[i] { // leave one copy out
                    let mut a = avail; a[i] -= 1;
                    best = brute(a, mand, ms, memo);
                }
                for m in ms.iter().filter(|m| m[i] > 0 && fits(m, &avail)) {
                    let (mut a, mut d) = (avail, mand);
                    let mut n = 0;
                    for k in 0..NT { a[k] -= m[k]; d[k] = d[k].saturating_sub(m[k]); n += m[k] as i32; }
                    let s = brute(a, d, ms, memo);
                    if s >= 0 { best = best.max(s + n); }
                }
                best
            }
        };
        memo.insert((avail, mand), r);
        r
    }

    #[test]
    fn matches_brute_force() {
        let ms = all_melds();
        let mut rng = Rng::new(7);
        let mut s = Solver::new();
        let (mut placed_some, mut infeasible) = (0, 0);
        for case in 0..3000 {
            // Dense small universe so that rearrangements are common.
            let (colors, lo, hi) = [(4, 0, 5), (2, 4, 13), (3, 8, 13), (4, 0, 13)][case % 4];
            let pool: Vec<usize> = (0..colors).flat_map(|c| (lo..hi).map(move |v| c * 13 + v))
                .flat_map(|t| [t, t]).chain([JOKER, JOKER]).collect();
            let mut p = pool.clone();
            rng.shuffle(&mut p);
            let mut left = [0u8; NT];
            for &t in &p { left[t] += 1; }
            let mut table = [0u8; NT];
            if case % 5 == 4 {
                for _ in 0..6 { let t = p.pop().unwrap(); table[t] += 1; left[t] -= 1; } // often infeasible
            } else {
                for _ in 0..rng.below(4) {
                    let f: Vec<&Counts> = ms.iter().filter(|m| fits(m, &left)).collect();
                    if f.is_empty() { break; }
                    let m = f[rng.below(f.len())];
                    for k in 0..NT { left[k] -= m[k]; table[k] += m[k]; }
                }
            }
            let mut rest: Vec<usize> = (0..NT).flat_map(|k| std::iter::repeat(k).take(left[k] as usize)).collect();
            rng.shuffle(&mut rest);
            let mut hand = [0u8; NT];
            for &t in rest.iter().take(1 + rng.below(9)) { hand[t] += 1; }
            let mut avail = table;
            for k in 0..NT { avail[k] += hand[k]; }
            let b = brute(avail, table, &ms, &mut Default::default());
            let got = s.solve(&table, &hand, &[1; NT], false);
            let nt: i32 = table.iter().map(|&x| x as i32).sum();
            match got {
                None => { infeasible += 1; assert_eq!(b, -1, "case {case} {table:?} {hand:?}"); }
                Some(g) => {
                    assert_eq!(g.value + nt, b, "case {case} {table:?} {hand:?}");
                    if g.value > 0 { placed_some += 1; }
                    let mut c = [0u8; NT];
                    for m in s.melds() {
                        assert!(meld_score(&m).is_some(), "{m:?}");
                        for t in m { c[t as usize] += 1; }
                    }
                    for k in 0..NT { assert_eq!(c[k], table[k] + g.placed[k]); }
                }
            }
        }
        assert!(placed_some > 500 && infeasible > 100, "{placed_some} {infeasible}");
    }

    #[test]
    fn singles_match_solver() {
        let mut s = Solver::new();
        for seed in 0..60 {
            let mut g = crate::game::Game::new(seed);
            while !g.finished {
                let mv = crate::game::greedy(&mut s, &g.obs());
                g.play(mv.as_ref());
                if g.turn % 5 != 0 { continue; }
                let got = s.playable_singles(&g.table);
                for t in 0..52 {
                    let mut h = [0u8; NT];
                    h[t] = 1;
                    let ok = g.table[t] < 2 && s.solve(&g.table, &h, &[1; NT], false).unwrap().value == 1;
                    assert_eq!(got >> t & 1 == 1, ok, "seed {seed} turn {} tile {t}", g.turn);
                }
            }
        }
    }

    #[test]
    fn opening_needs_thirty() {
        let mut s = Solver::new();
        let mut h = [0u8; NT];
        for v in [8, 9, 10] { h[v] = 1; } // 9+10+11 = 30
        let r = s.solve(&[0; NT], &h, &[1; NT], true).unwrap();
        assert_eq!((r.value, r.points), (3, 30));
        h[10] = 0; h[7] = 1; // 8+9+10 = 27
        assert!(s.solve(&[0; NT], &h, &[1; NT], true).is_none());
        for v in 0..3 { h[13 + v] = 1; } // +1+2+3 = 33
        assert_eq!(s.solve(&[0; NT], &h, &[1; NT], true).unwrap().value, 6);
    }
}
