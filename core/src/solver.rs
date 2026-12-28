//! Exact turn solver: dynamic programming over tile values 1..=13
//! (after van Rijn, Takes & Vis, "The Complexity of Rummikub Problems", arXiv:1604.07553),
//! extended with jokers, optional hand tiles, per-tile weights and the 30-point opening.
//!
//! Tile types: color*13 + (value-1) for 0..52, joker = 52. A set of tiles is a count vector.
//! At most two simultaneous runs per colour are modelled (more would need a joker overlapping
//! two natural copies of the same value).
use crate::cover::{Cover, DENSE};
use std::sync::OnceLock;

pub const NT: usize = 53;
pub const JOKER: usize = 52;
pub const NO_FLOOR: i32 = i32::MIN / 2;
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
    lack: u8,  // jokers the open runs still need at least (set per layer)
}

struct Tables {
    opts: Vec<Vec<Opt>>, // [state*9 + avail*3 + mandatory]
    groups: [u8; 81],    // bitmask of joker counts completing these naturals into groups
    groups3: [u8; 27],   // same for three colours: possible with at most this many jokers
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
                                    list.push(Opt { ns, jr, used: r + ng, ng, act: xa | xb << 2, lack: 0 });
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
        let mut groups3 = [0u8; 27];
        for i in 0..27 { for j in 0..3 { for x in 0..3 {
            if groups[i * 3 + x] & ((2 << j) - 1) != 0 { groups3[i] |= 1 << j; }
        } } }
        Tables { opts, groups, groups3 }
    })
}

/// Jokers that open runs in this pair state need when only `a1` and `a2` tiles of the next two values exist.
fn lack(state: u8, a1: u8, a2: u8) -> u8 {
    let p = PAIRS[state as usize];
    let one = (p.0 == 1) as u8 + (p.1 == 1) as u8;
    let two = (p.0 == 2) as u8 + (p.1 == 2) as u8;
    (one + two).saturating_sub(a1) + one.saturating_sub(a2)
}
/// Tiles of the values after `v` in colour `c`.
fn ahead(a: &Counts, c: usize, v: usize) -> (u8, u8) {
    (if v < 12 { a[c * 13 + v + 1] } else { 0 }, if v < 11 { a[c * 13 + v + 2] } else { 0 })
}

/// Options per colour and pair state for one value layer, without those that provably strand a run.
/// Each pair state is worked out when it is first asked for.
#[derive(Default)]
struct Layer {
    list: Vec<(Opt, u8)>,
    range: [[(u16, u16); 10]; 4],
    avail: [u8; 4],
    mand: [u8; 4],
    next: [(u8, u8); 4], // most tiles of the next two values that open runs may count on
    real: [(u8, u8); 4],
}
const UNSET: (u16, u16) = (u16::MAX, 0);

impl Layer {
    /// `slack` bounds the tiles that may appear beyond `avail` (jokers, or one extra tile).
    fn fill(&mut self, v: usize, avail: &Counts, mand: &Counts, slack: u8, extra: u8) {
        self.fill_with(v, avail, std::array::from_fn(|c| mand[c * 13 + v] + extra), slack, extra, 0, avail);
    }
    /// `real` counts the tiles for `lack`, which callers check across colours;
    /// `mand` is given per colour; tiles in the set `may` might still join the hand.
    fn fill_with(&mut self, v: usize, avail: &Counts, mand: [u8; 4], slack: u8, extra: u8, may: u64, real: &Counts) {
        self.list.clear();
        self.range = [[UNSET; 10]; 4];
        self.mand = mand;
        for c in 0..4 {
            let k = c * 13 + v;
            self.avail[c] = avail[k] + extra;
            self.real[c] = ahead(real, c, v);
            let (a, b) = ahead(avail, c, v);
            let may = |d: usize| (may >> (k + d) & 1) as u8;
            self.next[c] = (if v < 12 { a + slack + may(1) } else { 0 }, if v < 11 { b + slack + may(2) } else { 0 });
        }
    }
    /// The options of the four colours in these pair states.
    #[inline(always)]
    fn get(&mut self, t: &Tables, st: &[u8; 4]) -> [&[(Opt, u8)]; 4] {
        for c in 0..4 { if self.range[c][st[c] as usize] == UNSET { self.expand(t, c, st[c] as usize); } }
        std::array::from_fn(|c| self.at(c, st[c]))
    }
    #[inline(always)]
    fn at(&self, c: usize, s: u8) -> &[(Opt, u8)] {
        let r = self.range[c][s as usize];
        &self.list[r.0 as usize..r.1 as usize]
    }
    fn expand(&mut self, t: &Tables, c: usize, s: usize) {
        let a = self.list.len() as u16;
        if self.avail[c] <= 2 {
            for (i, o) in t.opts[s * 9 + self.avail[c] as usize * 3 + self.mand[c] as usize].iter().enumerate() {
                if lack(o.ns, self.next[c].0, self.next[c].1) == 0 {
                    self.list.push((Opt { lack: lack(o.ns, self.real[c].0, self.real[c].1), ..*o }, i as u8));
                }
            }
        }
        self.range[c][s] = (a, self.list.len() as u16);
    }
}

/// One small number per possible extra tile; negative = impossible. Lane `NO_EXTRA` = no extra tile.
type Lanes = [i8; 64];
pub const NO_EXTRA: usize = 63;
const DEAD: i8 = -128;
#[inline(always)]
fn raise(to: &mut Lanes, from: &Lanes, gain: i8) {
    for i in 0..64 { to[i] = to[i].max(from[i].saturating_add(gain)); }
}

/// One question for `solve_many`: maximise the summed weights of the placed hand tiles while
/// placing between `lo` and `hi` of every type. Weights must stay within about 700.
#[derive(Clone)]
pub struct Job { pub w: [i16; NT], pub lo: Counts, pub hi: Counts, /// value of a known play, or `NO_FLOOR`
    pub floor: i32 }
/// Jobs solved side by side in one pass.
const L: usize = 32;
type Vals = [i16; L];
const NO: i16 = i16::MIN;
const ALIVE: i16 = -16_000;
#[derive(Default)]
struct Step { st: Vec<([u8; 4], u8)>, val: Vec<Vals>, from: Vec<[u16; L]> }

/// Calls `each(options, jokers used, jokers in groups, jokers used + lacking)` for every way to
/// combine one option per colour. At most `jmax` jokers are used and `cap` used or lacking.
/// `pair` can reject the first two options early.
#[inline(always)]
fn combos<'a>(t: &Tables, l: [&'a [(Opt, u8)]; 4], j: u8, jmax: u8, cap: u8,
    pair: impl Fn(&Opt, &Opt) -> bool, mut each: impl FnMut([&'a (Opt, u8); 4], u8, u8, u8)) {
    let cost = |o: &Opt| o.jr + o.lack;
    let mut low = [0u8; 4];
    for c in 0..4 {
        let Some(m) = l[c].iter().map(|o| cost(&o.0)).min() else { return };
        low[c] = m;
    }
    let (r1, r2) = (low[1] + low[2] + low[3], low[2] + low[3]);
    for p0 in l[0] {
        let o0 = &p0.0;
        let c0 = j + cost(o0);
        if c0 + r1 > cap { continue; }
        for p1 in l[1] {
            let o1 = &p1.0;
            let c1 = c0 + cost(o1);
            if c1 + r2 > cap || !pair(o0, o1) { continue; }
            for p2 in l[2] {
                let o2 = &p2.0;
                let c2 = c1 + cost(o2);
                if c2 + low[3] > cap { continue; }
                let n = o0.ng * 27 + o1.ng * 9 + o2.ng * 3;
                // Not even with every spare joker could these form groups.
                if t.groups3[(n / 3) as usize] >> (cap - c2 - low[3]).min(2) & 1 == 0 { continue; }
                for p3 in l[3] {
                    let o3 = &p3.0;
                    let open = c2 + cost(o3);
                    let used = j + o0.jr + o1.jr + o2.jr + o3.jr;
                    let g = t.groups[(n + o3.ng) as usize];
                    if open > cap || used > jmax || g == 0 { continue; }
                    for gj in 0..=(jmax - used).min(cap - open) {
                        if g >> gj & 1 == 1 { each([p0, p1, p2, p3], used + gj, gj, open + gj); }
                    }
                }
            }
        }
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

/// Necessary condition for tile `t` to be in a meld: two partners, or jokers in their place.
pub fn has_partners(t: usize, jokers: u8, have: impl Fn(usize) -> bool) -> bool {
    if t == JOKER || jokers >= 2 { return true; }
    let (c, v) = (t / 13 * 13, t % 13);
    let need = 2 - jokers;
    (v.saturating_sub(2)..=v.min(10)).any(|a| (a..a + 3).filter(|&x| x != v && have(c + x)).count() as u8 >= need)
        || (0..4).filter(|x| x * 13 != c && have(x * 13 + v)).count() as u8 >= need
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

impl Node {
    /// No run is left with fewer than three tiles.
    fn closed(&self) -> bool { !self.st.iter().any(|&s| { let p = PAIRS[s as usize]; (p.0 != 0 && p.0 != 3) || (p.1 != 0 && p.1 != 3) }) }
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
    lay_s: [Layer; 3],
    lanes: Vec<Lanes>,
    lanes2: Vec<Lanes>,
    steps: Vec<Step>,
    raw: Vec<Vals>,
    keep: Vec<u64>,
    layer: Vec<([u8; 4], u8, u64)>,
    layer2: Vec<([u8; 4], u8, u64)>,
    best: u32,
    /// `solve` may ignore everything worth less than this; set it to the value of a known play.
    pub floor: i32,
    /// Grows with the states that `solve_many` visits: a clock that runs alike on every machine.
    pub work: usize,
    avail: Counts,
    mand: Counts,
    cover: Cover,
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
            lay: std::array::from_fn(|_| Layer::default()),
            lay_x: std::array::from_fn(|_| Layer::default()),
            lay_s: std::array::from_fn(|_| Layer::default()),
            lanes: Vec::new(),
            lanes2: Vec::new(),
            raw: Vec::new(),
            steps: (0..14).map(|_| Step::default()).collect(),
            keep: Vec::new(),
            layer: Vec::new(),
            layer2: Vec::new(),
            best: 0,
            floor: NO_FLOOR,
            work: 0,
            avail: [0; NT],
            mand: [0; NT],
            cover: Cover::default(),
        }
    }
    /// Whether exactly these tiles can be split into melds.
    pub fn fits(&mut self, all: &Counts) -> bool {
        let off = std::array::from_fn(|t| 2 - all[t]);
        if crate::game::total(&off) <= DENSE { self.cover.without(&off) } else { self.solve(all, &[0; NT], &[1; NT], false).is_some() }
    }

    /// Maximise the summed weights of placed hand tiles, keeping every table tile on the table.
    /// `None` when the table itself cannot be covered. With `opening`, the table is ignored and
    /// the melds must be worth at least 30 points.
    pub fn solve(&mut self, table: &Counts, hand: &Counts, w: &[i32; NT], opening: bool) -> Option<Solution> {
        self.solve_for(table, hand, w, opening, if opening { 30 } else { 0 })
    }
    /// For after the opening: the best placement for every block from 3 to `most` that must stay in the hand, without repeats.
    /// A joker counts one, and so does every tile of a number beyond the second (`endgame::surely_goes_out`: less than 3 never blocks).
    pub fn sheds(&mut self, table: &Counts, hand: &Counts, w: &[i32; NT], most: u8) -> Vec<Counts> {
        let mut out: Vec<Counts> = vec![];
        if self.solve_for(table, hand, w, false, most).is_none() && self.start[14] == usize::MAX { return out; }
        let jokers = self.avail[JOKER];
        for block in 3..=most {
            let best = (self.start[13]..self.start[14]).filter(|&i| {
                let n = &self.nodes[i];
                n.j >= self.mand[JOKER] && n.pts + jokers - n.j >= block && n.closed()
            }).max_by_key(|&i| (self.nodes[i].val + w[JOKER] * (self.nodes[i].j - self.mand[JOKER]) as i32, std::cmp::Reverse(i)));
            let Some(i) = best else { break };
            let m = self.trace(i).0;
            if !out.contains(&m) { out.push(m); }
        }
        out
    }
    /// `need`: points when `opening`, else the block that must stay in the hand.
    fn solve_for(&mut self, table: &Counts, hand: &Counts, w: &[i32; NT], opening: bool, need: u8) -> Option<Solution> {
        let t = tables();
        let dim = need as usize + 1;
        if need > 0 && self.open_index.is_empty() {
            self.open_index = vec![u32::MAX; 30_000 * 31];
        }
        self.mand = if opening { [0; NT] } else { *table };
        for i in 0..NT {
            self.avail[i] = self.mand[i] + hand[i];
        }
        let jmax = self.avail[JOKER];
        let index = if need > 0 { &mut self.open_index } else { &mut self.index };
        // Upper bound on what the layers after v can still add.
        let mut more = [w[JOKER].max(0) * hand[JOKER] as i32; 13];
        for v in (0..12).rev() {
            more[v] = more[v + 1] + (0..4).map(|c| w[c * 13 + v + 1].max(0) * hand[c * 13 + v + 1] as i32).sum::<i32>();
        }
        let floor = self.floor;
        self.nodes.clear();
        self.nodes.push(Node { st: [0; 4], j: 0, pts: 0, val: 0, parent: 0, opt: [0; 4], gj: 0, dead: false });
        self.start[0] = 0;
        self.start[1] = 1;
        self.start[14] = usize::MAX; // until the last value is done
        for v in 0..13usize {
            let (lo, hi) = (self.start[v], self.start[v + 1]);
            for k in 0..=jmax { self.lay[k as usize].fill(v, &self.avail, &self.mand, k, 0); }
            let mut base = 0i32;
            let here: u8 = (0..4).map(|c| self.avail[c * 13 + v]).sum();
            for c in 0..4 {
                let k = c * 13 + v;
                base -= w[k] * self.mand[k] as i32;
            }
            self.touched.clear();
            for ni in lo..hi {
                let n = self.nodes[ni];
                if n.dead { continue; }
                let l: [&[(Opt, u8)]; 4] = self.lay[(jmax - n.j) as usize].get(t, &n.st);
                let nodes = &mut self.nodes;
                let touched = &mut self.touched;
                combos(t, l, n.j, jmax, jmax, |_, _| true, |[(o0, i0), (o1, i1), (o2, i2), (o3, i3)], j, gj, _| {
                    let val = n.val + base + w[v] * o0.used as i32 + w[13 + v] * o1.used as i32
                        + w[26 + v] * o2.used as i32 + w[39 + v] * o3.used as i32;
                    if val + more[v] < floor { return; }
                    let pts = if opening {
                        let cnt = o0.used + o1.used + o2.used + o3.used + j - n.j;
                        (n.pts as usize + cnt as usize * (v + 1)).min(30) as u8
                    } else if need > 0 {
                        (n.pts + (here - o0.used - o1.used - o2.used - o3.used).saturating_sub(2)).min(need)
                    } else { 0 };
                    let st = [o0.ns, o1.ns, o2.ns, o3.ns];
                    let key = state_key(&st, j) * dim + pts as usize;
                    let node = Node { st, j, pts, val, parent: ni as u32, opt: [*i0, *i1, *i2, *i3], gj, dead: false };
                    let e = index[key];
                    if e == u32::MAX {
                        index[key] = nodes.len() as u32;
                        touched.push(key as u32);
                        nodes.push(node);
                    } else if nodes[e as usize].val < val {
                        nodes[e as usize] = node;
                    }
                });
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
            if self.start[v + 2] == hi { return None; } // nothing fits any more
        }
        let mut best: Option<(i32, usize)> = None;
        for i in self.start[13]..self.start[14] {
            let n = &self.nodes[i];
            if n.j < self.mand[JOKER] || n.pts + if opening { 0 } else { jmax - n.j } < need { continue; }
            if !n.closed() { continue; }
            let val = n.val + w[JOKER] * (n.j - self.mand[JOKER]) as i32;
            if best.map_or(true, |b| val > b.0) {
                best = Some((val, i));
            }
        }
        let (value, bi) = best?;
        self.best = bi as u32;
        let (placed, points) = self.trace(bi);
        Some(Solution { value, placed, points })
    }
    /// Hand tiles placed on the way to the state `bi` of the last value, and the points of all melds.
    fn trace(&self, bi: usize) -> (Counts, u32) {
        let t = tables();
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
        (placed, points)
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
        let want = (0..JOKER).filter(|&k| table[k] < 2 && has_partners(k, goal, |x| table[x] > 0)).fold(0, |a, k| a | 1u64 << k);
        if want == 0 { return 0; }
        let mut cur = std::mem::take(&mut self.layer);
        let mut next = std::mem::take(&mut self.layer2);
        cur.clear();
        cur.push(([0; 4], 0, NONE));
        for v in 0..13 {
            next.clear();
            let mand: [u8; 4] = std::array::from_fn(|c| table[c * 13 + v]);
            for k in 0..=goal {
                self.lay[k as usize].fill(v, table, table, k, 0);
                self.lay_s[k as usize].fill_with(v, table, mand, k, 0, want, table);
            }
            for k in 0..=goal { self.lay_x[k as usize].fill(v, table, table, k, 1); }
            for &(st, j, mask) in &cur {
                for extra in 0..5 {
                    let left = (goal - j) as usize;
                    let spare = (extra == 4 && mask & NONE != 0) as u8;
                    let bits = if extra == 4 { mask } else {
                        if mask & NONE == 0 || want >> (extra * 13 + v) & 1 == 0 { continue; }
                        1u64 << (extra * 13 + v)
                    };
                    let rest = if spare == 1 { &mut self.lay_s[left] } else { &mut self.lay[left] };
                    let mut l = rest.get(t, &st);
                    if extra < 4 {
                        self.lay_x[left].get(t, &st);
                        l[extra] = self.lay_x[left].at(extra, st[extra]);
                    }
                    let index = &mut self.index;
                    combos(t, l, j, goal, goal + spare, |_, _| true, |[(o0, _), (o1, _), (o2, _), (o3, _)], nj, _, open| {
                        // A gap that no table tile fills is left to the extra tile.
                        let bits = if open > goal { NONE } else { bits };
                        let st = [o0.ns, o1.ns, o2.ns, o3.ns];
                        let key = state_key(&st, nj);
                        let e = index[key];
                        if e == u32::MAX {
                            index[key] = next.len() as u32;
                            next.push((st, nj, bits));
                        } else { next[e as usize].2 |= bits; }
                    });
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

    /// Answers many jobs about the same table and hand (after the opening): the value and the placed
    /// tiles of a best play for each, or `None` when there is none.
    pub fn solve_many(&mut self, table: &Counts, hand: &Counts, jobs: &[Job], out: &mut Vec<Option<(i32, Counts)>>) {
        out.clear();
        // Sums over more tiles than this could overflow the lanes' 16 bits.
        if hand.iter().map(|&x| x as usize).sum::<usize>() > 50 {
            for q in jobs {
                let must: Counts = std::array::from_fn(|k| table[k] + q.lo[k]);
                let free: Counts = std::array::from_fn(|k| hand[k].min(q.hi[k]) - q.lo[k]);
                let w = q.w.map(|x| x as i32);
                out.push(self.solve(&must, &free, &w, false).map(|r| {
                    let placed: Counts = std::array::from_fn(|k| r.placed[k] + q.lo[k]);
                    (r.value + (0..NT).map(|k| q.lo[k] as i32 * w[k]).sum::<i32>(), placed)
                }));
            }
            return;
        }
        let mut steps = std::mem::take(&mut self.steps);
        for part in jobs.chunks(L) { self.solve_lanes(table, hand, part, &mut steps, out); }
        self.steps = steps;
    }
    fn solve_lanes(&mut self, table: &Counts, hand: &Counts, jobs: &[Job], steps: &mut [Step], out: &mut Vec<Option<(i32, Counts)>>) {
        let t = tables();
        let mut avail = *table;
        for i in 0..NT { avail[i] += hand[i]; }
        let jmax = avail[JOKER];
        // What the layers after v can still add at most.
        let mut need = [[i32::MIN; L]; 13];
        for (i, q) in jobs.iter().enumerate() {
            let top = |k: usize| q.w[k].max(0) as i32 * hand[k].min(q.hi[k]) as i32;
            let mut more = top(JOKER);
            for v in (0..13).rev() {
                need[v][i] = q.floor - more;
                more += (0..4).map(|c| top(c * 13 + v)).sum::<i32>();
            }
        }
        steps[0].st.clear();
        steps[0].val.clear();
        steps[0].st.push(([0; 4], 0));
        steps[0].val.push(std::array::from_fn(|i| if i < jobs.len() { 0 } else { NO }));
        for v in 0..13 {
            let mand: [u8; 4] = std::array::from_fn(|c| table[c * 13 + v]);
            for k in 0..=jmax { self.lay[k as usize].fill(v, &avail, table, k, 0); }
            let (a, b) = steps.split_at_mut(v + 1);
            let (cur, next) = (&a[v], &mut b[0]);
            let (nst, nval, nfrom) = (&mut next.st, &mut next.val, &mut next.from);
            nst.clear();
            nval.clear();
            nfrom.clear();
            // Gains per number of hand tiles placed of each colour.
            let mut gains = [[NO; L]; 81];
            let mut known = [false; 81];
            self.work += cur.st.len();
            for (ni, (&(st, j), src)) in cur.st.iter().zip(&cur.val).enumerate() {
                let l: [&[(Opt, u8)]; 4] = self.lay[(jmax - j) as usize].get(t, &st);
                let index = &mut self.index;
                combos(t, l, j, jmax, jmax, |_, _| true, |[(o0, _), (o1, _), (o2, _), (o3, _)], nj, _, _| {
                    let h = [o0.used - mand[0], o1.used - mand[1], o2.used - mand[2], o3.used - mand[3]];
                    let gi = (h[0] * 27 + h[1] * 9 + h[2] * 3 + h[3]) as usize;
                    if !known[gi] {
                        known[gi] = true;
                        for (i, q) in jobs.iter().enumerate() {
                            if (0..4).all(|c| { let k = c * 13 + v; q.lo[k] <= h[c] && h[c] <= q.hi[k] }) {
                                gains[gi][i] = (0..4).map(|c| h[c] as i16 * q.w[c * 13 + v]).sum();
                            }
                        }
                    }
                    let gain = &gains[gi];
                    let mut x = [NO; L];
                    for i in 0..L { x[i] = if gain[i] == NO { NO } else { src[i].saturating_add(gain[i]) }; }
                    let ns = [o0.ns, o1.ns, o2.ns, o3.ns];
                    let key = state_key(&ns, nj);
                    let e = index[key];
                    if e == u32::MAX {
                        index[key] = nst.len() as u32;
                        nst.push((ns, nj));
                        nval.push(x);
                        nfrom.push([ni as u16; L]);
                    } else {
                        let (y, f) = (&mut nval[e as usize], &mut nfrom[e as usize]);
                        for i in 0..L {
                            let up = x[i] > y[i];
                            y[i] = if up { x[i] } else { y[i] };
                            f[i] = if up { ni as u16 } else { f[i] };
                        }
                    }
                });
            }
            // Drop what cannot reach the known value or is matched by a better state, lane by lane.
            let low: Vals = std::array::from_fn(|i| need[v][i].max(ALIVE as i32) as i16);
            let raw = std::mem::take(&mut self.raw);
            let mut raw = raw;
            raw.clear();
            raw.extend_from_slice(nval);
            let mut n = 0;
            for r in 0..raw.len() {
                let (st, j) = nst[r];
                let mut x = raw[r];
                for i in 0..L { if x[i] < low[i] { x[i] = NO; } }
                if x.iter().all(|&a| a == NO) { continue; }
                for b in better(&st) {
                    let e = self.index[state_key(&b, j)];
                    if e != u32::MAX {
                        let y = &raw[e as usize];
                        for i in 0..L { if y[i] >= x[i] { x[i] = NO; } }
                    }
                }
                if x.iter().all(|&a| a == NO) { continue; }
                self.keep.push(n as u64 | (r as u64) << 32);
                nval[n] = x;
                nfrom[n] = nfrom[r];
                n += 1;
            }
            for (st, j) in nst.iter() { self.index[state_key(st, *j)] = u32::MAX; }
            for (k, r) in self.keep.drain(..).enumerate() { nst[k] = nst[(r >> 32) as usize]; }
            nst.truncate(n);
            nval.truncate(n);
            nfrom.truncate(n);
            self.raw = raw;
        }
        let last = &steps[13];
        for (i, q) in jobs.iter().enumerate() {
            let mut best: Option<(i32, usize)> = None;
            for (k, (st, j)) in last.st.iter().enumerate() {
                if last.val[k][i] == NO || *j < table[JOKER] + q.lo[JOKER] || *j > table[JOKER] + q.hi[JOKER] { continue; }
                if st.iter().any(|&s| { let p = PAIRS[s as usize]; p.0 % 3 != 0 || p.1 % 3 != 0 }) { continue; }
                let val = last.val[k][i] as i32 + q.w[JOKER] as i32 * (*j - table[JOKER]) as i32;
                if best.map_or(true, |b| val > b.0) { best = Some((val, k)); }
            }
            let Some((val, mut k)) = best else { out.push(None); continue };
            let mut placed = [0u8; NT];
            placed[JOKER] = last.st[k].1 - table[JOKER];
            for v in (0..13).rev() {
                let p = steps[v + 1].from[k][i] as usize;
                let ((st, j), (ns, nj)) = (steps[v].st[p], steps[v + 1].st[k]);
                let gain = steps[v + 1].val[k][i] - steps[v].val[p][i];
                let l: [Vec<&Opt>; 4] = std::array::from_fn(|c| {
                    let k = c * 13 + v;
                    t.opts[st[c] as usize * 9 + avail[k] as usize * 3 + table[k] as usize].iter()
                        .filter(|o| o.ns == ns[c] && (q.lo[k]..=q.hi[k]).contains(&(o.used - table[k]))).collect()
                });
                'found: for o0 in &l[0] { for o1 in &l[1] { for o2 in &l[2] { for o3 in &l[3] {
                    let o = [o0, o1, o2, o3];
                    let jr: u8 = o.iter().map(|o| o.jr).sum();
                    if j + jr > nj || t.groups[(o0.ng * 27 + o1.ng * 9 + o2.ng * 3 + o3.ng) as usize] >> (nj - j - jr) & 1 == 0 { continue; }
                    let h: [u8; 4] = std::array::from_fn(|c| o[c].used - table[c * 13 + v]);
                    if (0..4).map(|c| h[c] as i16 * q.w[c * 13 + v]).sum::<i16>() != gain { continue; }
                    for c in 0..4 { placed[c * 13 + v] = h[c]; }
                    break 'found;
                } } } }
                k = p;
            }
            out.push(Some((val, placed)));
        }
    }

    /// For every tile type in `want` (bit `JOKER` included), how many hand tiles could be placed if
    /// one more such tile were in hand (lane `NO_EXTRA`: without it). One forward pass instead of a
    /// solve per tile. The table must be coverable, and `floor` tiles known to fit without extras.
    pub fn most_placed_with_extra(&mut self, table: &Counts, hand: &Counts, want: u64, floor: usize) -> Lanes {
        let t = tables();
        let mut avail: Counts = std::array::from_fn(|k| table[k] + hand[k]);
        let own = avail[JOKER];
        let real = avail;
        for k in 0..NT { avail[k] += (want >> k & 1) as u8; }
        let jmax = avail[JOKER];
        let mut cur = std::mem::take(&mut self.layer);
        let mut next = std::mem::take(&mut self.layer2);
        let mut lc = std::mem::take(&mut self.lanes);
        let mut ln = std::mem::take(&mut self.lanes2);
        cur.clear();
        lc.clear();
        cur.push(([0; 4], 0, 0));
        lc.push(std::array::from_fn(|i| if i == NO_EXTRA || (i < NT && want >> i & 1 == 1) { 0 } else { DEAD }));
        for v in 0..13 {
            next.clear();
            ln.clear();
            let k: [usize; 4] = std::array::from_fn(|c| c * 13 + v);
            let must: u8 = k.iter().map(|&k| table[k]).sum();
            for x in 0..=jmax { self.lay[x as usize].fill_with(v, &avail, k.map(|k| table[k]), x, 0, 0, &real); }
            for (&(st, j, _), from) in cur.iter().zip(&lc) {
                let l: [&[(Opt, u8)]; 4] = self.lay[(jmax - j) as usize].get(t, &st);
                // How many tiles a colour uses beyond the hand: at most one in total.
                let beyond = |c: usize, o: &Opt| (o.used > table[k[c]] + hand[k[c]]) as u8;
                let index = &mut self.index;
                // Only a tile that is still to come can fill one more gap.
                combos(t, l, j, jmax, jmax + 1, |a, b| beyond(0, a) + beyond(1, b) < 2, |[(o0, _), (o1, _), (o2, _), (o3, _)], nj, _, open| {
                    let x = [beyond(0, o0), beyond(1, o1), beyond(2, o2), beyond(3, o3)];
                    let extra: u8 = x.iter().sum();
                    if extra > 1 || extra == 1 && open > jmax { return; }
                    // The one lane that has the extra tile, if this uses it.
                    let lane = (0..4).find(|&c| x[c] == 1).map(|c| k[c]);
                    if lane.map_or(false, |i| from[i] < 0) { return; }
                    let gain = (o0.used + o1.used + o2.used + o3.used - must) as i8;
                    let ns = [o0.ns, o1.ns, o2.ns, o3.ns];
                    let key = state_key(&ns, nj);
                    let mut e = index[key] as usize;
                    if e == u32::MAX as usize {
                        e = next.len();
                        index[key] = e as u32;
                        next.push((ns, nj, 0));
                        ln.push([DEAD; 64]);
                    }
                    match lane {
                        None => raise(&mut ln[e], from, gain),
                        Some(i) => ln[e][i] = ln[e][i].max(from[i] + gain),
                    }
                });
            }
            let later: u8 = hand[JOKER] + (0..4).map(|c| hand[c * 13 + v + 1..c * 13 + 13].iter().sum::<u8>()).sum::<u8>();
            let low: Lanes = std::array::from_fn(|i| (floor as i32 - later as i32 - (i == JOKER || (i < 52 && i % 13 > v)) as i32).max(0) as i8);
            // Keep a state only for the extra tiles for which no better state does as well.
            cur.clear();
            lc.clear();
            for (&(st, j, _), x) in next.iter().zip(&ln) {
                let mut x = *x;
                if j > own { for i in 0..64 { if i != JOKER { x[i] = DEAD; } } }
                for i in 0..64 { if x[i] < low[i] { x[i] = DEAD; } }
                // Open runs that hand, table and jokers cannot complete need the right extra tile.
                let lacks: u8 = (0..4).map(|c| { let (a, b) = ahead(&real, c, v); lack(st[c], a, b) }).sum();
                if j + lacks > own {
                    for i in 0..64 { if i >= 52 && i != JOKER || i < 52 && (i % 13 <= v || i % 13 > v + 2) { x[i] = DEAD; } }
                }
                if x.iter().all(|&a| a < 0) { continue; }
                for b in better(&st) {
                    let e = self.index[state_key(&b, j)];
                    if e != u32::MAX {
                        let y = &ln[e as usize];
                        for i in 0..64 { if y[i] >= x[i] { x[i] = DEAD; } }
                    }
                }
                if x.iter().any(|&a| a >= 0) { cur.push((st, j, 0)); lc.push(x); }
            }
            for (st, j, _) in &next { self.index[state_key(st, *j)] = u32::MAX; }
        }
        let mut best = [DEAD; 64];
        for (&(st, j, _), x) in cur.iter().zip(&lc) {
            if j >= table[JOKER] && st.iter().all(|&s| { let p = PAIRS[s as usize]; p.0 % 3 == 0 && p.1 % 3 == 0 }) {
                raise(&mut best, x, (j - table[JOKER]) as i8);
            }
        }
        self.layer = cur;
        self.layer2 = next;
        self.lanes = lc;
        self.lanes2 = ln;
        best
    }

    /// `playable_singles` of the table after each of `plays` (parts of the hand) in shared passes.
    pub fn singles_after(&mut self, table: &Counts, plays: &[Counts], out: &mut Vec<u64>) {
        out.clear();
        for part in plays.chunks(L) { self.singles_lanes(table, part, out); }
    }
    fn singles_lanes(&mut self, table: &Counts, plays: &[Counts], out: &mut Vec<u64>) {
        const NONE: u64 = 1 << 63;
        type Sets = [u64; L];
        let t = tables();
        let most: Counts = std::array::from_fn(|k| plays.iter().map(|m| m[k]).max().unwrap());
        let full: Counts = std::array::from_fn(|k| table[k] + most[k]);
        let want = (0..JOKER).filter(|&k| table[k] < 2 && has_partners(k, full[JOKER], |x| full[x] > 0)).fold(0, |a, k| a | 1u64 << k);
        let mut avail = full;
        for k in 0..JOKER { avail[k] = 2.min(avail[k] + (want >> k & 1) as u8); }
        let jmax = avail[JOKER];
        let mut cur: Vec<([u8; 4], u8)> = vec![([0; 4], 0)];
        let mut sets: Vec<Sets> = vec![std::array::from_fn(|i| if i < plays.len() { NONE } else { 0 })];
        let mut next: Vec<([u8; 4], u8)> = vec![];
        let mut raw: Vec<Sets> = vec![];
        for v in 0..13 {
            next.clear();
            raw.clear();
            let k: [usize; 4] = std::array::from_fn(|c| c * 13 + v);
            for x in 0..=jmax { self.lay[x as usize].fill_with(v, &avail, k.map(|k| table[k]), x, 0, 0, &full); }
            // For each number of tiles added per colour: plays that add exactly these, and plays
            // that add these but one, which then is the single.
            let mut pass = [[0u64; L]; 81];
            let mut single = [[0u64; L]; 81];
            let (mut some, mut some2) = ([false; 81], [false; 9]);
            for (i, m) in plays.iter().enumerate() {
                let at = [27, 9, 3, 1];
                let gi: usize = (0..4).map(|c| m[k[c]] as usize * at[c]).sum();
                let mut mark = |g: usize| { some[g] = true; some2[g / 9] = true; };
                pass[gi][i] = !0;
                mark(gi);
                for c in 0..4 {
                    if want >> k[c] & 1 == 1 && table[k[c]] + m[k[c]] < 2 { single[gi + at[c]][i] = 1 << k[c]; mark(gi + at[c]); }
                }
            }
            for (&(st, j), from) in cur.iter().zip(&sets) {
                let l: [&[(Opt, u8)]; 4] = self.lay[(jmax - j) as usize].get(t, &st);
                let index = &mut self.index;
                let at = |c: usize, o: &Opt| (o.used - table[k[c]]) as usize;
                combos(t, l, j, jmax, jmax + 1, |a, b| some2[at(0, a) * 3 + at(1, b)], |[(o0, _), (o1, _), (o2, _), (o3, _)], nj, _, _| {
                    let gi = ((at(0, o0) * 3 + at(1, o1)) * 3 + at(2, o2)) * 3 + at(3, o3);
                    if !some[gi] { return; }
                    let (p, q) = (&pass[gi], &single[gi]);
                    let mut x = [0u64; L];
                    let mut any = 0;
                    for i in 0..L {
                        x[i] = (from[i] & p[i]) | (((from[i] as i64) >> 63) as u64 & q[i]);
                        any |= x[i];
                    }
                    if any == 0 { return; }
                    let ns = [o0.ns, o1.ns, o2.ns, o3.ns];
                    let key = state_key(&ns, nj);
                    let e = index[key];
                    if e == u32::MAX {
                        index[key] = next.len() as u32;
                        next.push((ns, nj));
                        raw.push(x);
                    } else { let y = &mut raw[e as usize]; for i in 0..L { y[i] |= x[i]; } }
                });
            }
            // Per play: the jokers that open runs lack on its own table.
            let mut lacks = [[[0u8; L]; 10]; 4];
            for (i, m) in plays.iter().enumerate() {
                for c in 0..4 {
                    let (a, b) = (ahead(table, c, v), ahead(m, c, v));
                    for s in 0..10 { lacks[c][s][i] = lack(s as u8, a.0 + b.0, a.1 + b.1); }
                }
            }
            let jokers: [u8; L] = std::array::from_fn(|i| plays.get(i).map_or(0, |m| table[JOKER] + m[JOKER]));
            for (&(st, j), x) in next.iter().zip(&mut raw) {
                let y: [&[u8; L]; 4] = std::array::from_fn(|c| &lacks[c][st[c] as usize]);
                for i in 0..L {
                    let short = j + y[0][i] + y[1][i] + y[2][i] + y[3][i];
                    if short > jokers[i] { x[i] &= if j <= jokers[i] && short == jokers[i] + 1 { NONE } else { 0 }; }
                }
            }
            cur.clear();
            sets.clear();
            for (&(st, j), x) in next.iter().zip(&raw) {
                let mut x = *x;
                for b in better(&st) {
                    let e = self.index[state_key(&b, j)];
                    if e != u32::MAX { let y = &raw[e as usize]; for i in 0..L { x[i] &= !y[i]; } }
                }
                if x.iter().fold(0, |a, b| a | b) != 0 { cur.push((st, j)); sets.push(x); }
            }
            for (st, j) in &next { self.index[state_key(st, *j)] = u32::MAX; }
        }
        for (i, m) in plays.iter().enumerate() {
            let mut res = 0;
            for ((st, j), x) in cur.iter().zip(&sets) {
                if *j == table[JOKER] + m[JOKER] && st.iter().all(|&s| { let p = PAIRS[s as usize]; p.0 % 3 == 0 && p.1 % 3 == 0 }) { res |= x[i]; }
            }
            out.push(res & !NONE);
        }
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
    fn many_answers_match_single_solves() {
        use crate::game::{candidates, greedy, total, Game, MOST};
        let mut s = Solver::new();
        let (mut c, mut out, mut after) = (vec![], vec![], vec![]);
        let mut checked = 0;
        for seed in 0..60u64 {
            let mut g = Game::new(seed);
            while !g.finished {
                let o = g.obs();
                if o.opened && g.turn % 6 == 0 {
                    candidates(&mut s, &o, &mut c);
                    let mut jobs = vec![];
                    for t in (0..NT).filter(|&t| o.hand[t] > 0) {
                        let mut hi = o.hand;
                        hi[t] = 0; // leave t out
                        jobs.push(Job { w: MOST, lo: [0; NT], hi, floor: NO_FLOOR });
                    }
                    let w = MOST.map(|x| x as i32);
                    s.solve_many(&o.table, &o.hand, &jobs, &mut out);
                    for (q, r) in jobs.iter().zip(&out) {
                        let (value, placed) = r.unwrap();
                        assert_eq!(value, s.solve(&o.table, &q.hi, &w, false).unwrap().value);
                        assert_eq!(value, (0..NT).map(|k| placed[k] as i32 * w[k]).sum::<i32>());
                    }
                    // Every candidate leaves a legal table, and the largest play containing it is found.
                    let jobs: Vec<Job> = c.iter().map(|m| Job { w: MOST, lo: *m, hi: o.hand, floor: 600 * total(m) as i32 }).collect();
                    s.solve_many(&o.table, &o.hand, &jobs, &mut out);
                    s.singles_after(&o.table, &c, &mut after);
                    for (i, m) in c.iter().enumerate() {
                        let a = crate::policy::after_play(&o, m);
                        let more = s.solve(&a.table, &a.hand, &[1; NT], false).unwrap().value as usize;
                        assert_eq!(total(&out[i].unwrap().1), total(m) + more, "seed {seed} turn {}", g.turn);
                        assert_eq!(after[i], s.playable_singles(&a.table), "seed {seed} turn {}", g.turn);
                        checked += 1;
                    }
                }
                // Hold tiles back now and then so that hands grow.
                let mv = if (g.turn + seed as u32) % 3 == 0 { None } else { greedy(&mut s, &o) };
                g.play(mv.as_ref());
            }
        }
        assert!(checked > 500, "{checked}");
    }

    #[test]
    fn huge_hands_do_not_overflow() {
        let mut s = Solver::new();
        let mut hand = [0u8; NT];
        for t in 0..60 { hand[t % 52] += 1; } // everything once, 1..=8 of the first colour twice
        let job = |t: usize| { let mut lo = [0; NT]; lo[t] = 1; Job { w: crate::game::MOST, lo, hi: hand, floor: NO_FLOOR } };
        let mut out = vec![];
        s.solve_many(&[0; NT], &hand, &[job(0), job(51)], &mut out);
        for r in &out {
            let (value, placed) = r.unwrap();
            assert_eq!(placed, hand);
            assert_eq!(value, (0..NT).map(|k| hand[k] as i32 * crate::game::MOST[k] as i32).sum::<i32>());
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
