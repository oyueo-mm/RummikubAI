//! With an empty bag the opponent's hand is exactly the unseen tiles, so the rest is a game with
//! open cards: search it with alpha-beta over the candidate placements, deeper while the budget lasts.
use crate::game::*;
use crate::solver::{Counts, Solver, NT};

/// Position from the side to move: `hand[0]` is theirs.
struct Node { hand: [Counts; 2], opened: [bool; 2], table: Counts, passed: bool }

pub struct Endgame<'a> { solver: &'a mut Solver, left: usize, cut: bool }

/// Chance to win if both stopped now: fewer points in hand wins.
fn count_up(n: &Node) -> f32 {
    match penalty(&n.hand[0]).cmp(&penalty(&n.hand[1])) { std::cmp::Ordering::Less => 1.0, std::cmp::Ordering::Equal => 0.5, _ => 0.0 }
}

impl Endgame<'_> {
    /// Value for the side to move, and its move (`None` passes).
    fn value(&mut self, n: &Node, depth: u32, mut lo: f32, hi: f32) -> (f32, Option<Counts>) {
        if self.left == 0 { self.cut = true; return (0.5, None); }
        self.left -= 1;
        let o = Obs { hand: n.hand[0], table: n.table, opp_n: total(&n.hand[1]) as u8, bag_n: 0, opened: n.opened[0],
            opp_opened: n.opened[1], passes: n.passed as u8, streak: 0, opp_streak: 0 };
        if depth == 0 {
            if let Some(m) = greedy(self.solver, &o).filter(|m| total(m) == total(&o.hand)) { return (1.0, Some(m)); }
            let d = penalty(&n.hand[1]) as f32 - penalty(&n.hand[0]) as f32;
            return (0.5 + 0.45 * (d / 40.0).tanh(), None);
        }
        let mut c = vec![];
        candidates(self.solver, &o, &mut c);
        if c.first().map_or(false, |m| total(m) == total(&o.hand)) { return (1.0, c.first().copied()); }
        let mut best = (-1.0, None);
        for i in 0..=c.len() {
            let mv = if i == 0 { None } else { Some(c[i - 1]) };
            let v = match &mv {
                None if n.passed => count_up(n),
                _ => {
                    let mut h = n.hand[0];
                    let mut table = n.table;
                    if let Some(m) = &mv { for t in 0..NT { h[t] -= m[t]; table[t] += m[t]; } }
                    let next = Node { hand: [n.hand[1], h], opened: [n.opened[1], n.opened[0] || mv.is_some()], table, passed: mv.is_none() };
                    1.0 - self.value(&next, depth - 1, 1.0 - hi, 1.0 - lo).0
                }
            };
            if self.cut { return best; }
            if v > best.0 { best = (v, mv); }
            lo = lo.max(v);
            if lo >= hi { break; }
        }
        best
    }
}

/// Best move for `o` (whose bag is empty) within about `nodes` positions, and its estimated value.
pub fn solve(solver: &mut Solver, o: &Obs, nodes: usize) -> (Option<Counts>, f32) {
    let root = Node { hand: [o.hand, o.unseen()], opened: [o.opened, o.opp_opened], table: o.table, passed: o.passes > 0 };
    let mut e = Endgame { solver, left: nodes, cut: false };
    let mut best = (0.5, None);
    for depth in 1..=12 {
        let r = e.value(&root, depth, 0.0, 1.0);
        if e.cut { break; }
        best = r;
        if r.0 <= 0.0 || r.0 >= 1.0 { break; }
    }
    (best.1, best.0)
}
