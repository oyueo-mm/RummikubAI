//! All parts of a hand that block (`proof`), as a decision diagram: one layer a number, one edge for each way to keep its tiles.
//! After the program `prove8.cpp` that GPT wrote for 호호 (2026-12-29), checked here against `Cover` and the prover before.
//!
//! What can still be laid out is followed through the states of `cover`. A node stands for a function from the tiles kept at the
//! numbers to come to the jokers that have to be laid as well; nodes with the same function are one.
use crate::cover::{step, no_worse, trim, Mix, START};
use std::collections::HashMap;
use std::hash::BuildHasherDefault;

/// Hands as bits: a byte a number, in it two bits a colour (one for the first copy, one for the second), the jokers last.
pub type Bits = u128;
pub fn byte(x: Bits, i: usize) -> usize { (x >> (8 * i)) as usize & 255 }
/// Points of a hand.
pub fn worth(x: Bits) -> i32 { (0..13).map(|i| (i as i32 + 1) * byte(x, i).count_ones() as i32).sum::<i32>() + 30 * byte(x, 13).count_ones() as i32 }
/// The number of a row of tiles in `cover`, base 3 with the first colour in front, from their bits.
pub fn digit(b: usize) -> usize { (0..4).fold(0, |a, c| a * 3 + (b >> (2 * c) & 3).count_ones() as usize) }

/// No way to block.
pub const NEVER: i32 = 9999;
#[derive(Clone, Copy)]
pub struct Arc { pub keep: u8, pub points: i32, pub to: u32, /// fewest points kept from here on
    pub least: i32 }
/// The diagram of one hand. Layer 13 is about the jokers.
#[derive(Default)]
pub struct Bar { pub hand: Bits, pub most: i32, pub root: u32, pub first: Vec<Vec<u32>>, pub arcs: Vec<Vec<Arc>>, pub least: Vec<Vec<i32>> }
impl Bar {
    pub fn arcs(&self, i: usize, x: u32) -> &[Arc] { &self.arcs[i][self.first[i][x as usize] as usize..self.first[i][x as usize + 1] as usize] }
    /// The fewest points with which any part of the hand blocks.
    pub fn floor(&self) -> i32 { self.least[0][self.root as usize] }
    /// `None` when `room`, work in units of about 0.1 microseconds, or memory runs out. The hand has at most `DENSE` tiles.
    /// Parts with more than `most` points may be missing.
    pub fn new(hand: Bits, most: i32, room: &mut usize) -> Option<Bar> {
        let mut g = Maker { most, need: 2 - byte(hand, 13).count_ones() as u64, room: room.saturating_mul(4), size: 0, layers: vec![], seen: (0..14).map(|_| Seen::default()).collect() };
        for i in 0..13 {
            let (have, mut letters) = (byte(hand, i), vec![]);
            // Any part of the tiles of this number may be laid: both copies of a colour or the first.
            for keep in 0..256 { if keep & !have == 0 && (0..4).all(|c| keep >> (2 * c) & 3 != 2) { letters.push(keep as u8); } }
            let l = Layer { letters, nodes: vec![], slots: vec![0; 2048], known: vec![0; 1 << 16], shift: 16, far: vec![] };
            g.layers.push(l);
            for x in 0..8 { let v = [x; 81]; g.id(i, &v); }
        }
        let top = g.top();
        *room = g.room / 4;
        if g.room == 0 { return None; }
        // Only what the root reaches is kept, numbered anew; from the last layer up, with the fewest points still to keep.
        let mut b = Bar { hand, most, root: 0, first: vec![], arcs: vec![], least: vec![] };
        let mut order: Vec<Vec<u32>> = vec![vec![top]];
        let mut names: Vec<Vec<u32>> = vec![];
        for i in 0..13 {
            let l = &g.layers[i];
            let mut name = vec![u32::MAX; if i < 12 { g.layers[i + 1].count() } else { 8 }];
            let mut next = vec![];
            for &x in &order[i] { for &y in l.node(x) { if name[y as usize] == u32::MAX { name[y as usize] = next.len() as u32; next.push(y); } } }
            order.push(next);
            names.push(name);
        }
        let jokers = byte(hand, 13).count_ones() as usize;
        for i in (0..14).rev() {
            let (mut first, mut arcs, mut least) = (vec![0u32], Vec::<Arc>::new(), vec![]);
            for &x in &order[i] {
                let from = arcs.len();
                if i == 13 {
                    for j in 0..=jokers { if x & 1 << (jokers - j) == 0 { arcs.push(Arc { keep: (1u8 << j) - 1, points: 30 * j as i32, to: 0, least: 30 * j as i32 }); } }
                } else {
                    let l = &g.layers[i];
                    for (&keep, &y) in l.letters.iter().zip(l.node(x)) {
                        let (to, points) = (names[i][y as usize], (i as i32 + 1) * keep.count_ones() as i32);
                        let rest: i32 = b.least.last().map_or(0, |v: &Vec<i32>| v[to as usize]);
                        if rest < NEVER { arcs.push(Arc { keep, points, to, least: rest + points }); }
                    }
                }
                // By hand, because the library's sorts are large and the web's file must stay small.
                for j in from + 1..arcs.len() { let mut k = j; while k > from && arcs[k - 1].least > arcs[k].least { arcs.swap(k - 1, k); k -= 1; } }
                least.push(arcs.get(from).map_or(NEVER, |a| a.least));
                first.push(arcs.len() as u32);
            }
            *room = room.saturating_sub(arcs.len() / 2);
            b.first.push(first);
            b.arcs.push(arcs);
            b.least.push(least);
        }
        b.first.reverse();
        b.arcs.reverse();
        b.least.reverse();
        Some(b)
    }
}

/// `nodes`: for each node, where each of the `letters` leads. The first eight are the same everywhere: bit j of their number says
/// that j jokers of the hand laid too are enough.
struct Layer { letters: Vec<u8>, nodes: Vec<u32>, slots: Vec<u32>, /// unions by a hash that loses nothing: the number's upper half is the place, the lower half is kept
    known: Vec<u32>, shift: u32, /// the same for large numbers
    far: Vec<u64> }
impl Layer {
    fn count(&self) -> usize { self.nodes.len() / self.letters.len() }
    fn node(&self, x: u32) -> &[u32] { &self.nodes[x as usize * self.letters.len()..(x as usize + 1) * self.letters.len()] }
}
/// Most numbers in all nodes, 100 MB.
const FULL: usize = 24_000_000;
struct Maker { most: i32, need: u64, room: usize, size: usize, layers: Vec<Layer>, seen: Vec<Seen> }
impl Maker {
    fn id(&mut self, i: usize, v: &[u32; 81]) -> u32 {
        let l = &mut self.layers[i];
        let n = l.letters.len();
        let v = &v[..n];
        let hash = |v: &[u32]| { let h = v.iter().fold(0u64, |h, &x| (h ^ x as u64).wrapping_mul(0x100_0000_01b3)); (h ^ h >> 32) as usize };
        let count = l.nodes.len() / n;
        if (count + 1) * 10 > l.slots.len() * 7 {
            let size = l.slots.len() * 2;
            l.slots = vec![0; size];
            for x in 0..count {
                let mut k = hash(&l.nodes[x * n..(x + 1) * n]) & (size - 1);
                while l.slots[k] > 0 { k = (k + 1) & (size - 1); }
                l.slots[k] = x as u32 + 1;
            }
        }
        let mut k = hash(v) & (l.slots.len() - 1);
        while l.slots[k] > 0 {
            let x = l.slots[k] as usize - 1;
            if l.nodes[x * n..(x + 1) * n] == *v { return x as u32; }
            k = (k + 1) & (l.slots.len() - 1);
        }
        // A larger table of unions for more nodes; one below 2^16 would lose part of the hash.
        let most = if (3..9).contains(&i) { 19 } else if (9..11).contains(&i) { 18 } else { 16 };
        if l.shift > 32 - most && l.known.len() < count * 8 {
            l.shift = (l.shift - 3).max(32 - most);
            l.known = vec![0; 1 << (32 - l.shift)];
        }
        self.size += n;
        self.room = self.room.saturating_sub(4 + n / 2 + if count >= 1 << 16 { 60 + 2 * n } else { 0 });
        if self.room == 0 || self.size > FULL || count >= 1 << 20 { self.room = 0; return 0; }
        l.slots[k] = count as u32 + 1;
        l.nodes.extend_from_slice(v);
        count as u32
    }
    /// What is enough for one of two is enough.
    #[inline(always)]
    fn union(&mut self, i: usize, a: u32, b: u32) -> u32 {
        if a == 0 || a == b || b == 7 { return b; }
        if b == 0 || a == 7 { return a; }
        if a < 8 && b < 8 { return a | b; }
        let (a, b) = if a < b { (a, b) } else { (b, a) };
        let l = &self.layers[i];
        if b < 1 << 16 {
            let h = (a << 16 | b).wrapping_mul(0x9e37_79b9);
            let e = l.known[(h >> l.shift) as usize];
            if (e ^ h) & 0xffff == 0 && e >> 16 > 0 { return e >> 16; }
        } else if !l.far.is_empty() {
            let k = (a as u64) << 20 | b as u64;
            let e = l.far[(k.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 46) as usize];
            if e >> 20 == k { return e as u32 & 0xf_ffff; }
        }
        self.unite(i, a, b)
    }
    #[inline(never)]
    fn unite(&mut self, i: usize, a: u32, b: u32) -> u32 {
        let n = self.layers[i].letters.len();
        // Large layers do not fit the processor's memory.
        let large = if i < 12 { self.layers[i + 1].nodes.len() >> 18 } else { 0 };
        self.room = self.room.saturating_sub(1 + n / 16 + n * large.min(40) / 4);
        if self.room == 0 { return 0; }
        let (mut v, mut open, mut left) = ([0u32; 81], [(0u8, 0u32, 0u32); 81], 0);
        let (low, high) = self.layers.split_at(i + 1);
        let (x, y) = (low[i].node(a), low[i].node(b));
        match high.first() {
            None => for k in 0..n { v[k] = x[k] | y[k]; },
            Some(d) => {
                // Nearly all unions are known.
                let known = &d.known[..1 << (32 - d.shift)];
                for (k, (&x, &y)) in x.iter().zip(y).enumerate() {
                    let (a, b) = if x < y { (x, y) } else { (y, x) };
                    let h = (a << 16 | b & 0xffff).wrapping_mul(0x9e37_79b9);
                    let e = known[(h >> d.shift) as usize];
                    v[k] = if a == 0 || a == b { b } else if b < 8 { a | b } else if a == 7 { 7 } else if b < 1 << 16 && (e ^ h) & 0xffff == 0 && e >> 16 > 0 { e >> 16 } else { open[left] = (k as u8, a, b); left += 1; 0 };
                }
            }
        }
        for &(k, a, b) in &open[..left] { v[k as usize] = self.union(i + 1, a, b); }
        let l = &self.layers[i];
        let r = if v[..n] == *l.node(a) { a } else if v[..n] == *l.node(b) { b } else { self.id(i, &v) };
        let l = &mut self.layers[i];
        if b < 1 << 16 && r < 1 << 16 {
            let h = (a << 16 | b).wrapping_mul(0x9e37_79b9);
            l.known[(h >> l.shift) as usize] = r << 16 | h & 0xffff;
        } else if b >= 1 << 16 {
            if l.far.is_empty() { l.far = vec![0; 1 << 18]; }
            let k = (a as u64) << 20 | b as u64;
            l.far[(k.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 46) as usize] = k << 20 | r as u64;
        }
        r
    }
    /// Where state `x` before number `i` can go with letter `k`: a piece of `seen[i].ways`. `None` when one of these states is sure;
    /// the others are then not looked for.
    #[inline(always)]
    fn grow(&mut self, i: usize, x: u32, k: usize) -> Option<(usize, usize)> {
        let (from, to) = self.seen[i].cells[self.seen[i].base[x as usize] as usize + k];
        if from < SURE { Some((from as usize, to as usize)) } else if from == SURE { None } else { self.fresh(i, x, k) }
    }
    #[inline(never)]
    fn fresh(&mut self, i: usize, x: u32, k: usize) -> Option<(usize, usize)> {
        let (s, row, mut v, mut sure) = (self.seen[i].states[x as usize], 80 - digit(self.layers[i].letters[k] as usize), vec![], false);
        // What needs more jokers never makes a state with fewer unnecessary.
        for j in 0..=2 - (s >> 48) {
            self.room = self.room.saturating_sub(4);
            let from = v.len();
            step(s, row, j, false, i < 10, |t| if let Some(t) = trim(t) {
                if !(i == 11 && t & 0x7777 > 0 || i == 12 && t & 0xffff_ffff > 0) { add(&mut v, t); }
            });
            sure = (from..v.len()).any(|t| { let y = self.state(i + 1, v[t]); self.sure(i + 1, y) });
            if sure { break; }
        }
        let from = self.seen[i].ways.len();
        if !sure { for t in v { let y = self.state(i + 1, t); self.seen[i].ways.push(y); } }
        let (to, l) = (self.seen[i].ways.len(), &mut self.seen[i]);
        l.cells[l.base[x as usize] as usize + k] = (if sure { SURE } else { from as u32 }, to as u32);
        (!sure).then_some((from, to))
    }
    /// The number of a state before number `i`.
    fn state(&mut self, i: usize, s: u64) -> u32 {
        let l = &mut self.seen[i];
        let place = |s: u64| { let h = (s ^ s >> 29).wrapping_mul(0x9e37_79b9_7f4a_7c15); (h ^ h >> 32) as usize };
        if (l.states.len() + 1) * 2 > l.slots.len() {
            let size = (l.slots.len() * 2).max(256);
            l.slots = vec![0; size];
            for (x, &s) in l.states.iter().enumerate() {
                let mut k = place(s) & (size - 1);
                while l.slots[k] > 0 { k = (k + 1) & (size - 1); }
                l.slots[k] = x as u32 + 1;
            }
        }
        let mut k = place(s) & (l.slots.len() - 1);
        while l.slots[k] > 0 {
            let x = l.slots[k] - 1;
            if l.states[x as usize] == s { return x; }
            k = (k + 1) & (l.slots.len() - 1);
        }
        l.states.push(s);
        l.cost.push(NEVER);
        l.slots[k] = l.states.len() as u32;
        l.base.push(l.cells.len() as u32);
        if l.cells.len() > FULL / 2 { self.room = 0; }
        if i < 13 { l.cells.extend(self.layers[i].letters.iter().map(|_| (SURE + 1, 0))); }
        // After the last number nothing is open and only the jokers count.
        l.sure.push(if i < 13 { 2 } else { (s >> 48 <= self.need) as u8 });
        l.node.push(if i < 13 { u32::MAX } else { 7 << (s >> 48).saturating_sub(self.need) & 7 });
        l.states.len() as u32 - 1
    }
    /// Whether state `x` before number `i` goes on to the end whatever is kept, even when the tiles to come are seen only one
    /// number at a time. Then its node is 7. Hardly any other state has that node.
    fn sure(&mut self, i: usize, x: u32) -> bool {
        let r = self.seen[i].sure[x as usize];
        if r < 2 { return r == 1; }
        self.room = self.room.saturating_sub(1);
        // With the fewest tiles laid it fails first.
        let r = self.room > 0 && (0..self.layers[i].letters.len()).rev().all(|k| self.grow(i, x, k).is_none());
        self.seen[i].sure[x as usize] = r as u8;
        r
    }
    /// Points of what letter `k` keeps.
    fn points(&self, i: usize, k: usize) -> i32 { (i as i32 + 1) * self.layers[i].letters[k].count_ones() as i32 }
    /// The node of one state before number `i`.
    fn node(&mut self, i: usize, x: u32) -> u32 {
        if self.room == 0 { return 0; }
        let r = self.seen[i].node[x as usize];
        if r != u32::MAX { return r; }
        let r = if self.sure(i, x) { 7 } else {
            let mut v = [0; 81];
            for k in 0..self.layers[i].letters.len() {
                // Whatever led here kept no fewer points.
                if self.seen[i].cost[x as usize] + self.points(i, k) > self.most { v[k] = 7; continue; }
                let Some((from, to)) = self.grow(i, x, k) else { v[k] = 7; continue };
                for t in from..to {
                    let a = self.node(i + 1, self.seen[i].ways[t]);
                    v[k] = self.union(i + 1, v[k], a);
                    if v[k] == 7 { break; }
                }
                self.room = self.room.saturating_sub(1);
                if self.room == 0 { return 0; }
            }
            self.id(i, &v)
        };
        self.seen[i].node[x as usize] = r;
        r
    }
    /// The first node. As long as they are few, the sets of states that some tiles kept lead to are followed: most have a sure state
    /// and need no more. Only the states in the others get nodes.
    fn top(&mut self) -> u32 {
        // For each number the sets before it with the fewest points kept so far, and where each letter leads: a set or `u32::MAX`.
        let first = self.state(0, START);
        let (mut sets, mut ways): (Vec<(Vec<u32>, i32)>, Vec<Vec<u32>>) = (vec![(vec![first], 0)], vec![]);
        while ways.len() < 13 && sets.len() <= WIDE {
            let i = ways.len();
            let mut ids: HashMap<Vec<u32>, u32, BuildHasherDefault<Mix>> = HashMap::default();
            let (mut next, mut way, mut w): (Vec<(Vec<u32>, i32)>, _, _) = (vec![], vec![], vec![]);
            for (z, cost) in &sets { for k in 0..self.layers[i].letters.len() {
                let cost = cost + self.points(i, k);
                if cost > self.most || z.iter().any(|&s| self.grow(i, s, k).is_none()) { way.push(u32::MAX); continue; }
                w.clear();
                for &s in z {
                    let (from, to) = self.grow(i, s, k).unwrap();
                    for t in from..to { add(&mut w, self.seen[i + 1].states[self.seen[i].ways[t] as usize]); }
                }
                self.room = self.room.saturating_sub(1 + w.len());
                if self.room == 0 { return 0; }
                w.sort_unstable();
                let z: Vec<u32> = w.iter().map(|&s| self.state(i + 1, s)).collect();
                way.push(match ids.get(&z) {
                    Some(&x) => { let c = &mut next[x as usize].1; *c = cost.min(*c); x }
                    None => { let x = next.len() as u32; ids.insert(z.clone(), x); next.push((z, cost)); x }
                });
            } }
            sets = next;
            ways.push(way);
        }
        // The fewest points kept before each state that still matters.
        for &(ref z, cost) in &sets { for &x in z { let c = &mut self.seen[ways.len()].cost[x as usize]; *c = cost.min(*c); } }
        for i in ways.len()..13 { for x in 0..self.seen[i].states.len() as u32 {
            let cost = self.seen[i].cost[x as usize];
            if cost > self.most || self.sure(i, x) { continue; }
            for k in 0..self.layers[i].letters.len() {
                let cost = cost + self.points(i, k);
                if cost > self.most { continue; }
                let Some((from, to)) = self.grow(i, x, k) else { continue };
                for t in from..to { let y = self.seen[i].ways[t]; let c = &mut self.seen[i + 1].cost[y as usize]; *c = cost.min(*c); }
            }
            if self.room == 0 { return 0; }
        } }
        let i = ways.len();
        let mut names: Vec<u32> = sets.iter().map(|z| z.0.iter().fold(0, |a, &s| { let b = self.node(i, s); if i < 13 { self.union(i, a, b) } else { a | b } })).collect();
        for i in (0..i).rev() {
            let n = self.layers[i].letters.len();
            names = ways[i].chunks(n).map(|w| { let mut v = [0; 81]; for (v, &x) in v.iter_mut().zip(w) { *v = if x == u32::MAX { 7 } else { names[x as usize] }; } self.id(i, &v) }).collect();
        }
        names[0]
    }
}
/// The states before one number. For each: whether it is sure (2: not known yet), its node, and where its letters begin in `cells`.
#[derive(Default)]
struct Seen { states: Vec<u64>, slots: Vec<u32>, sure: Vec<u8>, cost: Vec<i32>, node: Vec<u32>, base: Vec<u32>, cells: Vec<(u32, u32)>, ways: Vec<u32> }
/// In place of where a letter leads: to a sure state. One more: not known yet.
const SURE: u32 = u32::MAX - 1;
/// Adds a state unless one of them is no worse, and takes out what it makes unnecessary.
#[inline(always)]
fn add(v: &mut Vec<u64>, n: u64) {
    if v.iter().any(|&a| no_worse(a, n)) { return; }
    v.retain(|&a| !no_worse(n, a));
    v.push(n);
}
/// Most sets of states before one number to follow.
const WIDE: usize = 1000;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{cover::Cover, game::penalty, rng::Rng, solver::{Counts, JOKER, NT}};
    fn bits(x: &Counts) -> Bits { (0..NT).fold(0, |a, t| a | ((1u128 << x[t]) - 1) << if t == JOKER { 104 } else { 8 * (t % 13) + 2 * (t / 13) }) }
    /// The points of a part when the diagram has it.
    fn find(b: &Bar, part: Bits) -> Option<i32> {
        let (mut x, mut points) = (b.root, 0);
        for i in 0..14 { let a = b.arcs(i, x).iter().find(|a| a.keep as usize == byte(part, i))?; x = a.to; points += a.points; }
        Some(points)
    }
    #[test]
    fn a_diagram_has_the_parts_that_block_and_no_others() {
        let (mut r, mut c, mut n) = (Rng::new(5), Cover::default(), [0; 2]);
        for i in 0..60 {
            let mut x: Counts = [0; NT];
            x[JOKER] = (i % 3) as u8;
            for _ in 0..8 + r.below(24) { let t = r.below(NT - 1); if x[t] < 2 { x[t] += 1; } }
            let most = if i % 2 == 0 { NEVER } else { penalty(&x) as i32 * (2 + i % 5) / 7 };
            let b = Bar::new(bits(&x), most, &mut 40_000_000).unwrap();
            for _ in 0..400 {
                let share = 1 + r.below(100);
                let y: Counts = std::array::from_fn(|t| (0..x[t]).filter(|_| r.below(100) < share).count() as u8);
                let blocks = !c.without(&y);
                let got = find(&b, bits(&y));
                if penalty(&y) as i32 > most && got.is_none() { continue; }
                assert_eq!(got, blocks.then(|| penalty(&y) as i32), "{x:?} {y:?}");
                if blocks { assert!(b.floor() <= penalty(&y) as i32); }
                n[blocks as usize] += 1;
            }
        }
        assert!(n[0] > 1000 && n[1] > 300, "{n:?}");
    }
}
