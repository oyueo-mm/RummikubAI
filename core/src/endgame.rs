//! With an empty bag the opponent's hand is exactly the unseen tiles, so the rest is a game with
//! open cards: look a few turns ahead and let the value network judge the positions reached.
use crate::game::*;
use crate::net::Net;
use crate::policy::{after_play, argmax, ends_by_passing, Agent};
use crate::rng::Rng;
use crate::solver::{Counts, NT};

/// What the opponent sees after our move led to `a` (our afterstate).
pub(crate) fn turned(a: &Obs, hand: Counts) -> Obs {
    Obs { hand, table: a.table, opp_n: total(&a.hand) as u8, bag_n: a.bag_n, opened: a.opp_opened, opp_opened: a.opened,
        passes: a.passes, streak: a.opp_streak, opp_streak: a.streak }
}

/// How many replies get the exact inputs of the network.
const EXACT: usize = 3;
/// Solver work after which no further move is followed (two always are). Two jokers in a large hand cost the most.
const WORK: usize = 120_000;

/// Best move for `o`, whose bag is empty, and its estimated chance to win. `keep[0]` moves are
/// followed by a reply, `keep[1]` of the opponent's replies by our next move, and so on.
pub fn look_ahead(ag: &mut Agent, net: &Net, o: &Obs, keep: &[usize]) -> (Option<Counts>, f32) {
    let mut v = if keep.is_empty() { ag.evaluate_best(net, o, EXACT) } else { ag.evaluate_best(net, o, 4 * EXACT) };
    let cands = ag.cands.clone();
    let b = argmax(&v);
    if v[0] >= 2.0 || keep.is_empty() || v.len() == 1 && ends_by_passing(o) { return (cands.get(b).copied(), v[b].min(1.0)); }
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by(|&a, &b| v[b].total_cmp(&v[a]));
    let start = ag.solver.work;
    for (rank, &i) in order.iter().enumerate() {
        if v[i] < 0.0 { continue; }
        if rank >= keep[0] || rank >= 2 && ag.solver.work - start > WORK { v[i] = -1.0; continue; }
        let a = match cands.get(i) {
            Some(m) => after_play(o, m),
            None if ends_by_passing(o) => continue, // already exact
            None => { let mut a = o.clone(); a.passes = 1; a.streak = a.streak.saturating_add(1); a }
        };
        v[i] = 1.0 - look_ahead(ag, net, &turned(&a, o.unseen()), &keep[1..]).1;
    }
    let b = argmax(&v);
    (cands.get(b).copied(), v[b])
}

/// Like `look_ahead` while the bag still holds tiles: each of the `keep` best moves is followed by
/// the opponent's best reply in `worlds` random deals of the hidden tiles. The same deals for all moves.
pub fn sampled(ag: &mut Agent, net: &Net, o: &Obs, keep: usize, worlds: usize, r: &mut Rng) -> (Option<Counts>, f32) {
    let v = ag.evaluate(net, o);
    let cands = ag.cands.clone();
    if v[0] >= 2.0 || v.len() == 1 { return (cands.first().copied(), v[0].min(1.0)); }
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by(|&a, &b| v[b].total_cmp(&v[a]));
    order.truncate(keep);
    let u = o.unseen();
    let mut tiles: Vec<usize> = (0..NT).flat_map(|t| std::iter::repeat(t).take(u[t] as usize)).collect();
    let n = o.opp_n as usize;
    let mut sum = vec![0.0; order.len()];
    for _ in 0..worlds {
        // The first n tiles are the opponent's hand, the next one is what a draw would bring.
        for i in 0..=n { let k = i + r.below(tiles.len() - i); tiles.swap(i, k); }
        let mut hand = [0; NT];
        for &t in &tiles[..n] { hand[t] += 1; }
        for (s, &i) in sum.iter_mut().zip(&order) {
            let a = match cands.get(i) {
                Some(m) => after_play(o, m),
                None => { let mut a = o.clone(); a.hand[tiles[n]] += 1; a.bag_n -= 1; a.passes = 0; a.streak = a.streak.saturating_add(1); a }
            };
            // The opponent replies by what it can see. The result is judged by our own best next move:
            // the opponent's estimate would not know our hand.
            let q = turned(&a, hand);
            let (reply, v) = look_ahead(ag, net, &q, &[]);
            if reply.map_or(false, |m| total(&m) == n) { continue; }
            let mut next = a.clone();
            match reply {
                Some(m) => {
                    for t in 0..NT { next.table[t] += m[t]; }
                    next.opp_n -= total(&m) as u8;
                    (next.opp_opened, next.opp_streak, next.passes) = (true, 0, 0);
                }
                None => {
                    if a.bag_n > 0 { next.opp_n += 1; next.bag_n -= 1; next.passes = 0; } else if a.passes > 0 { *s += 1.0 - v; continue; } else { next.passes = 1; }
                    next.opp_streak = next.opp_streak.saturating_add(1);
                }
            }
            *s += look_ahead(ag, net, &next, &[]).1;
        }
    }
    let b = argmax(&sum);
    (cands.get(order[b]).copied(), sum[b] / worlds as f32)
}
