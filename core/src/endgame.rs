//! With an empty bag the opponent's hand is exactly the unseen tiles, so the rest is a game with
//! open cards: look a few turns ahead and let the value network judge the positions reached.
use crate::game::*;
use crate::net::Net;
use crate::proof::{Goal, Prover, Way};
use crate::policy::{after_play, argmax, ends_by_passing, Agent};
use crate::rng::Rng;
use crate::solver::{Counts, Solver, JOKER, NT};

/// What the opponent sees after our move led to `a` (our afterstate).
pub fn turned(a: &Obs, hand: Counts) -> Obs {
    Obs { hand, table: a.table, opp_n: total(&a.hand) as u8, bag_n: a.bag_n, opened: a.opp_opened, opp_opened: a.opened,
        passes: a.passes, streak: a.opp_streak, opp_streak: a.streak }
}

/// How many replies get the exact inputs of the network.
const EXACT: usize = 3;
/// Solver work after which no further move is followed (two always are). Two jokers in a large hand cost the most.
pub const WORK: usize = 120_000;

/// What the shipped AI does once the bag is empty: with a network for this part (`Net::end`) it follows our 5 best moves,
/// the 2 best replies to each and then our best answer, without one the `keep` best moves and the best reply.
pub fn play_out(ag: &mut Agent, net: &Net, o: &Obs, keep: usize) -> (Option<Counts>, f32) {
    if net.end.is_none() { return look_ahead(ag, net, o, &[keep]); }
    let before = std::mem::replace(&mut ag.work, DEEP_WORK);
    let r = look_ahead(ag, net, o, &[5, 2]);
    ag.work = before;
    r
}
/// What a move that led to the afterstate `a` is worth to `play_out`, which need not have followed it.
pub fn weigh(ag: &mut Agent, net: &Net, a: &Obs, foe: Counts) -> f32 {
    let before = std::mem::replace(&mut ag.work, DEEP_WORK);
    let v = 1.0 - look_ahead(ag, net, &turned(a, foe), if net.end.is_some() { &[2] } else { &[] }).1;
    ag.work = before;
    v
}
/// `WORK` for the deeper search.
pub const DEEP_WORK: usize = 300_000;

/// Best move for `o`, whose bag is empty, and its estimated chance to win. `keep[0]` moves are
/// followed by a reply, `keep[1]` of the opponent's replies by our next move, and so on.
pub fn look_ahead(ag: &mut Agent, net: &Net, o: &Obs, keep: &[usize]) -> (Option<Counts>, f32) {
    follow(ag, net.end.as_deref().unwrap_or(net), o, keep, f32::NEG_INFINITY)
}

/// Our afterstate of a pass, which is the first in a row.
pub fn passed(o: &Obs) -> Obs { let mut a = o.clone(); a.passes = 1; a.streak = a.streak.saturating_add(1); a }

/// Most parts of a hand that `proven` goes through for a defence.
const PARTS: usize = 1 << 17;
/// `look_ahead` that leaves to `proof` what it can settle with at most `budget` work per question: a proven win is played,
/// a move that proves to lose is given up for the next best one, and a proven draw is taken when the network expects less.
pub fn proven(ag: &mut Agent, net: &Net, o: &Obs, keep: &[usize], budget: usize) -> (Option<Counts>, f32) {
    if o.bag_n > 0 || !o.opened || !o.opp_opened { return look_ahead(ag, net, o, keep); }
    let (foe, passed) = (o.unseen(), o.passes > 0);
    let mut p = Prover::new(budget);
    let laid = |r: Counts| std::array::from_fn(|t| o.hand[t] - r[t]);
    match p.force(&o.hand, &foe, passed, Goal::Win) {
        Some(Some(Way::Keep(r))) => return (Some(laid(r)), 1.0),
        Some(Some(Way::Pass)) => return (None, 1.0),
        _ => {}
    }
    let (m, v) = look_ahead(ag, net, o, keep);
    if m.map_or(false, |m| total(&m) == total(&o.hand)) { return (m, v); }
    p.budget = budget;
    let draw = match p.force(&o.hand, &foe, passed, Goal::Draw) {
        Some(Some(Way::Keep(r))) => Some(Some(laid(r))),
        Some(Some(Way::Pass)) => Some(None),
        Some(None) => return (m, 0.0), // lost against best play: the network's move asks the most of the opponent
        _ => None,
    };
    // Every move looked at lets the opponent go out at once: ask about all that there are.
    if v <= 0.0 { if let Some(r) = p.defence(&o.hand, &foe, PARTS) {
        let m = laid(r);
        let v = weigh(ag, net, &after_play(o, &m), foe);
        // The defence with the fewest points may still lose where another move draws.
        return match draw { Some(d) if v <= 0.5 => (d, 0.5), _ => (Some(m), v) };
    } }
    let mut others = ag.followed.clone();
    others.retain(|x| x.0 != m);
    others.sort_by(|a, b| b.1.total_cmp(&a.1));
    others.insert(0, (m, v));
    for (m, v) in others {
        if v < 0.5 { if let Some(d) = draw { return (d, 0.5); } }
        // Passing twice is an exact count, which the look ahead has made.
        let lost = if m.is_none() && passed { v <= 0.0 } else {
            p.budget = budget;
            let left = m.map_or(o.hand, |m| laid(m));
            matches!(p.force(&foe, &left, m.is_none(), Goal::Win), Some(Some(_)))
        };
        if !lost { return (m, v); }
    }
    draw.map_or((m, v), |d| (d, 0.5))
}

/// `other`: what the player before has already found elsewhere. Stops at the first move that leaves them less than that:
/// they would not let it come to this, so how much less does not matter.
fn follow(ag: &mut Agent, net: &Net, o: &Obs, keep: &[usize], other: f32) -> (Option<Counts>, f32) {
    ag.followed.clear();
    let mut v = if keep.is_empty() { ag.evaluate_best(net, o, EXACT) } else { ag.sheds = ag.plus; let v = ag.evaluate_best(net, o, 4 * EXACT); ag.sheds = false; v };
    let cands = ag.cands.clone();
    let hand = o.unseen();
    let b = argmax(&v);
    if v[0] >= 2.0 || keep.is_empty() || v.len() == 1 && ends_by_passing(o) { return (cands.get(b).copied(), v[b].min(1.0)); }
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by(|&a, &b| v[b].total_cmp(&v[a]));
    let start = ag.solver.work;
    let (mut followed, mut best) = (vec![], 0.0f32);
    for (rank, &i) in order.iter().enumerate() {
        if v[i] < 0.0 { continue; }
        if ag.plus && i == cands.len() && ends_by_passing(o) { continue; } // already exact, also far down the order
        if rank >= keep[0] || rank >= 2 && ag.solver.work - start > ag.work { v[i] = -1.0; continue; }
        let a = match cands.get(i) {
            Some(m) => after_play(o, m),
            None if ends_by_passing(o) => continue, // already exact
            None => passed(o)
        };
        v[i] = 1.0 - follow(ag, net, &turned(&a, hand), &keep[1..], best).1;
        if 1.0 - v[i] < other && !ag.exact { return (cands.get(i).copied(), v[i]); }
        best = best.max(v[i]);
        followed.push((cands.get(i).copied(), v[i]));
    }
    // Every move followed so far lets the opponent go out at once: look through the others for one that does not.
    if ag.rescue && v[argmax(&v)] <= 0.0 {
        let mut saved = 0;
        for i in 0..v.len() {
            if v[i] >= 0.0 { continue; }
            if saved == keep[0] { break; }
            let a = match cands.get(i) { Some(m) => after_play(o, m), None => passed(o) };
            if goes_out(&mut ag.solver, &a, &hand) { continue; }
            saved += 1;
            v[i] = 1.0 - follow(ag, net, &turned(&a, hand), &keep[1..], f32::NEG_INFINITY).1;
            if ag.plus { followed.push((cands.get(i).copied(), v[i])); }
        }
    }
    ag.followed = followed;
    let b = argmax(&v);
    (cands.get(b).copied(), v[b])
}
/// Largest block that `sheds` asks for.
const BLOCK: u8 = 12;
/// Placements that get rid of the most points and still stop the opponent from going out, for growing blocks (see
/// `Solver::sheds`). With an empty bag only our hand decides whether the opponent can go out, and the side with fewer
/// points can sit and pass; so the one behind has to come below with a hand that still blocks. `candidates` mostly does not ask for that.
pub fn sheds(s: &mut Solver, o: &Obs, out: &mut Vec<Counts>) {
    let (w, hand) = (std::array::from_fn(|t| value_of(t) as i32), o.unseen());
    for m in s.sheds(&o.table, &o.hand, &w, BLOCK) {
        if total(&m) > 0 && !out.contains(&m) && !goes_out(s, &after_play(o, &m), &hand) { out.push(m); }
    }
}

/// Whether the opponent, holding `hand`, can place all of it on the table of our afterstate `a`.
pub fn goes_out(s: &mut Solver, a: &Obs, hand: &Counts) -> bool {
    if !a.opp_opened { return s.solve(&[0; NT], hand, &[1; NT], true).map_or(false, |x| x.value as usize == total(hand)); }
    if surely_goes_out(&a.hand, a.bag_n as usize) { return true; }
    let all: Counts = std::array::from_fn(|t| hand[t] + a.table[t]);
    s.solve(&all, &[0; NT], &[1; NT], false).is_some()
}

/// Tiles missing from the full set (our hand and the bag) after which an opponent who has opened can always place
/// everything: the rest of every number splits into two groups. `missing` counts our hand, `bag` the tiles in the bag.
/// Up to 6 missing tiles always leave enough. Only a sufficient condition; checked against the solver below.
pub fn surely_goes_out(missing: &Counts, bag: usize) -> bool {
    if total(missing) + bag <= 6 { return true; }
    let over: usize = (0..13).map(|v| (0..4).map(|c| missing[c * 13 + v] as usize).sum::<usize>().saturating_sub(2)).sum();
    missing[JOKER] as usize + bag + over <= 2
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sure_exits_agree_with_the_solver() {
        let (mut r, mut s, mut sure, mut open) = (Rng::new(5), Solver::new(), 0, 0);
        for k in 0..1500 {
            let (mut missing, mut hand) = ([0u8; NT], [0u8; NT]);
            let (n, bag) = (3 + k % 22, k / 22 % 4);
            // Few numbers make crowded ones likely.
            for i in 0..n + bag { loop {
                let t = if r.below(5) == 0 { JOKER } else { r.below(4) * 13 + r.below(3 + k % 11) };
                if missing[t] < 2 { missing[t] += 1; if i < n { hand[t] += 1; } break; }
            } }
            let left: Counts = std::array::from_fn(|t| 2 - missing[t]);
            let can = s.solve(&left, &[0; NT], &[1; NT], false).is_some();
            if surely_goes_out(&hand, bag) { sure += 1; assert!(can, "{missing:?}"); } else if !can { open += 1; }
        }
        assert!(sure > 100 && open > 100, "{sure} {open}");
    }

    /// Every block that `Solver::sheds` keeps, against trying all plays from small hands.
    #[test]
    fn sheds_leave_the_fewest_points() {
        let (mut r, mut s, mut c, mut checked) = (Rng::new(3), Solver::new(), vec![], 0);
        let w: [i32; NT] = std::array::from_fn(|t| value_of(t) as i32);
        let block = |h: &Counts| h[JOKER] as usize + (0..13).map(|v| (0..4).map(|c| h[c * 13 + v] as usize).sum::<usize>().saturating_sub(2)).sum::<usize>();
        for k in 0..160 {
            // A table from random play of 40 tiles, then a hand from few numbers.
            let (mut start, mut hand, mut table) = ([0u8; NT], [0u8; NT], [0u8; NT]);
            for i in 0..48 { loop {
                let t = if i < 40 { r.below(NT - (k % 8 > 0) as usize) } else { r.below(4) * 13 + k % 10 + r.below(3) };
                if start[t] + hand[t] < 2 { if i < 40 { start[t] += 1 } else { hand[t] += 1 }; break; }
            } }
            if let Some(x) = s.solve(&table, &start, &w, false) { table = x.placed; }
            let kinds: Vec<usize> = (0..NT).filter(|&t| hand[t] > 0).collect();
            let (mut m, mut best) = ([0u8; NT], [None::<u32>; 13]);
            loop {
                let left: Counts = std::array::from_fn(|t| hand[t] - m[t]);
                let all: Counts = std::array::from_fn(|t| table[t] + m[t]);
                if block(&left) >= 3 && s.solve(&all, &[0; NT], &[1; NT], false).is_some() {
                    for b in 3..=block(&left).min(12) { best[b] = Some(best[b].map_or(u32::MAX, |x| x).min(penalty(&left))); }
                }
                let Some(&t) = kinds.iter().find(|&&t| { if m[t] < hand[t] { true } else { m[t] = 0; false } }) else { break };
                m[t] += 1;
            }
            let mut want: Vec<u32> = best.iter().flatten().copied().collect();
            want.dedup();
            c.clear();
            c.extend(s.sheds(&table, &hand, &w, 12));
            let mut got: Vec<u32> = c.iter().map(|m| penalty(&hand) - penalty(m)).collect();
            got.dedup();
            assert_eq!(got, want, "{hand:?} {table:?}");
            checked += want.len();
        }
        assert!(checked > 60, "{checked}");
    }

    /// The gap that a review found (2026-12-28): two tiles that fit alone, of which only a pair stops the opponent's exit.
    fn two_openings() -> crate::game::Game {
        let t = |x: &str| x.split_whitespace().fold([0u8; NT], |mut c, t| { c["RBYK".find(&t[..1]).unwrap() * 13 + t[1..].parse::<usize>().unwrap() - 1] += 1; c });
        let mut g = crate::game::Game::new(1);
        let (a, b) = (t("R9 R10 R11 R12 R13 Y13 K13"), t("R10 B10 K10 Y10 Y11 Y12 Y10 Y11 Y12 R13 B13 Y13"));
        let (x, y) = (t("B9 B9 Y9 Y9 B10 K10 R11"), t("B13 K13"));
        g.hand = [std::array::from_fn(|i| a[i] + x[i]), std::array::from_fn(|i| b[i] + y[i])];
        g.bag = (0..NT).flat_map(|i| std::iter::repeat(i as u8).take((2 - g.hand[0][i] - g.hand[1][i]) as usize)).collect();
        g.play(Some(&a));
        g.play(Some(&b));
        g
    }
    #[test]
    fn more_candidates_hold_the_two_tiles_that_stop_an_exit() {
        let g = two_openings();
        let (o, mut s, mut c) = (g.obs(), Solver::new(), vec![]);
        assert!(!g.finished && g.bag.len() == 78 && total(&o.hand) == 7 && o.opp_n == 2);
        assert!(goes_out(&mut s, &o, &g.hand[1]));
        candidates(&mut s, &o, &mut c);
        assert!(c.iter().all(|m| goes_out(&mut s, &after_play(&o, m), &g.hand[1])));
        more_candidates(&mut s, &o, &mut c);
        let stops = c.iter().filter(|m| !goes_out(&mut s, &after_play(&o, m), &g.hand[1])).count();
        assert_eq!(stops, 2, "{} candidates", c.len());
    }
}
