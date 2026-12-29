//! With an empty bag the opponent's hand is exactly the unseen tiles, so the rest is a game with
//! open cards: look a few turns ahead and let the value network judge the positions reached.
use crate::game::*;
use crate::net::Net;
use crate::policy::{after_play, argmax, best_first, ends_by_passing, Agent};
use crate::proof::{Goal, Prover, Way};
use crate::rng::Rng;
use crate::solver::{Counts, Solver, JOKER, NT};

/// What the opponent sees after our move led to `a` (our afterstate).
pub(crate) fn turned(a: &Obs, hand: Counts) -> Obs {
    Obs { hand, table: a.table, opp_n: total(&a.hand) as u8, bag_n: a.bag_n, opened: a.opp_opened, opp_opened: a.opened,
        passes: a.passes, streak: a.opp_streak, opp_streak: a.streak }
}

/// How many replies get the exact inputs of the network.
const EXACT: usize = 3;
/// Solver work after which no further move is followed (two always are). Two jokers in a large hand cost the most.
pub const WORK: usize = 120_000;

/// What the shipped AI does once the bag is empty: with a network for this part (`Net::end`) it follows our 5 best moves,
/// the 2 best replies to each and then our best answer, but plays what `proof` can settle; without one the `keep` best moves and the best reply.
pub fn play_out(ag: &mut Agent, net: &Net, o: &Obs, keep: usize) -> (Option<Counts>, f32) {
    if net.end.is_none() { return look_ahead(ag, net, o, &[keep]); }
    let before = std::mem::replace(&mut ag.work, DEEP_WORK);
    let r = proven(ag, net, o, &[5, 2], PROOF, EXTRA);
    ag.work = before;
    r
}
/// What a move that led to the afterstate `a` is worth to `play_out`, which need not have followed it.
pub fn weigh(ag: &mut Agent, net: &Net, a: &Obs, foe: Counts) -> f32 {
    if net.end.is_some() && a.bag_n == 0 && a.opened && a.opp_opened {
        let mut p = Prover::new(JUDGE);
        let win = p.force(&foe, &a.hand, a.passes > 0, Goal::Win);
        if let Some(Some(_)) = win { return 0.0; }
        p.budget = JUDGE;
        match p.force(&foe, &a.hand, a.passes > 0, Goal::Draw) { Some(None) => return 1.0, Some(Some(_)) if win.is_some() => return 0.5, _ => {} }
    }
    let before = std::mem::replace(&mut ag.work, DEEP_WORK);
    let v = 1.0 - look_ahead(ag, net, &turned(a, foe), if net.end.is_some() { &[2] } else { &[] }).1;
    ag.work = before;
    v
}
/// What a move that led to the afterstate `a` is worth to `play_out`, which need not have followed it.
fn weigh_old(ag: &mut Agent, net: &Net, a: &Obs, foe: Counts) -> f32 {
    if net.end.is_some() && a.bag_n == 0 && a.opened && a.opp_opened {
        let mut p = crate::proof_old::Prover::new(1_000_000);
        let win = p.force(&foe, &a.hand, a.passes > 0, crate::proof_old::Goal::Win);
        if let Some(Some(_)) = win { return 0.0; }
        p.budget = 1_000_000;
        match p.force(&foe, &a.hand, a.passes > 0, crate::proof_old::Goal::Draw) { Some(None) => return 1.0, Some(Some(_)) if win.is_some() => return 0.5, _ => {} }
    }
    let before = std::mem::replace(&mut ag.work, DEEP_WORK);
    let v = 1.0 - look_ahead(ag, net, &turned(a, foe), if net.end.is_some() { &[2] } else { &[] }).1;
    ag.work = before;
    v
}
/// `WORK` for the deeper search.
pub const DEEP_WORK: usize = 300_000;
/// Work of `proof` on one question.
pub const PROOF: usize = 1_000_000;
/// The same for one move to be weighed, where the diagrams serve only two questions.
const JUDGE: usize = 3_000_000;
/// Work of the questions of one move beyond that.
pub const EXTRA: usize = 8_000_000;

/// Best move for `o`, whose bag is empty, and its estimated chance to win. `keep[0]` moves are
/// followed by a reply, `keep[1]` of the opponent's replies by our next move, and so on.
pub fn look_ahead(ag: &mut Agent, net: &Net, o: &Obs, keep: &[usize]) -> (Option<Counts>, f32) {
    follow(ag, net.end.as_deref().unwrap_or(net), o, keep, f32::NEG_INFINITY)
}

/// Most parts of a hand that `proven` goes through for a defence.
const PARTS: usize = 1 << 17;
/// `look_ahead` that leaves to `proof` what it can settle with at most `budget` work per question: a proven win is played,
/// a move that proves to lose is given up for the next best one, and a proven draw is taken when the network expects less.
/// One question may use up to half of `extra` more, all of one move together `extra`.
pub fn proven(ag: &mut Agent, net: &Net, o: &Obs, keep: &[usize], budget: usize, mut extra: usize) -> (Option<Counts>, f32) {
    if o.bag_n > 0 || !o.opened || !o.opp_opened { return look_ahead(ag, net, o, keep); }
    ag.followed.clear(); // a proof at once follows no move, and what is left is about another position
    let (foe, passed) = (o.unseen(), o.passes > 0);
    let most = extra / 2;
    let mut given = budget + extra.min(most);
    let mut p = Prover::new(given);
    let mut next = |p: &mut Prover| {
        extra -= (given - p.budget).saturating_sub(budget);
        given = budget + extra.min(most);
        p.budget = given;
    };
    let laid = |r: Counts| std::array::from_fn(|t| o.hand[t] - r[t]);
    match p.force(&o.hand, &foe, passed, Goal::Win) {
        Some(Some(Way::Keep(r))) => return (Some(laid(r)), 1.0),
        Some(Some(Way::Pass)) => return (None, 1.0),
        _ => {}
    }
    let (m, v) = look_ahead(ag, net, o, keep);
    if m.map_or(false, |m| total(&m) == total(&o.hand)) { return (m, v); }
    next(&mut p);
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
            next(&mut p);
            let kept = m.map_or(o.hand, |m| laid(m));
            matches!(p.force(&foe, &kept, m.is_none(), Goal::Win), Some(Some(_)))
        };
        if !lost { return (m, v); }
    }
    draw.map_or((m, v), |d| (d, 0.5))
}

/// `proven` with the prover before, to measure the new one: `look_ahead` that leaves to `proof` what it can settle with at most `budget` work per question: a proven win is played,
/// a move that proves to lose is given up for the next best one, and a proven draw is taken when the network expects less.
/// Questions may use up to three times `budget` more, all of one move together `extra` more.
pub fn proven_old(ag: &mut Agent, net: &Net, o: &Obs, keep: &[usize], budget: usize, mut extra: usize) -> (Option<Counts>, f32) {
    if o.bag_n > 0 || !o.opened || !o.opp_opened { return look_ahead(ag, net, o, keep); }
    ag.followed.clear(); // a proof at once follows no move, and what is left is about another position
    let (foe, passed) = (o.unseen(), o.passes > 0);
    let most = extra / 2;
    let mut given = budget + extra.min(most);
    let mut p = crate::proof_old::Prover::new(given);
    let mut next = |p: &mut crate::proof_old::Prover| {
        extra -= (given - p.budget).saturating_sub(budget);
        given = budget + extra.min(most);
        p.budget = given;
    };
    let laid = |r: Counts| std::array::from_fn(|t| o.hand[t] - r[t]);
    match p.force(&o.hand, &foe, passed, crate::proof_old::Goal::Win) {
        Some(Some(crate::proof_old::Way::Keep(r))) => return (Some(laid(r)), 1.0),
        Some(Some(crate::proof_old::Way::Pass)) => return (None, 1.0),
        _ => {}
    }
    let (m, v) = look_ahead(ag, net, o, keep);
    if m.map_or(false, |m| total(&m) == total(&o.hand)) { return (m, v); }
    next(&mut p);
    let draw = match p.force(&o.hand, &foe, passed, crate::proof_old::Goal::Draw) {
        Some(Some(crate::proof_old::Way::Keep(r))) => Some(Some(laid(r))),
        Some(Some(crate::proof_old::Way::Pass)) => Some(None),
        Some(None) => return (m, 0.0), // lost against best play: the network's move asks the most of the opponent
        _ => None,
    };
    // Every move looked at lets the opponent go out at once: ask about all that there are.
    if v <= 0.0 { if let Some(r) = p.defence(&o.hand, &foe, PARTS) {
        let m = laid(r);
        let v = weigh_old(ag, net, &after_play(o, &m), foe);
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
            next(&mut p);
            let kept = m.map_or(o.hand, |m| laid(m));
            matches!(p.force(&foe, &kept, m.is_none(), crate::proof_old::Goal::Win), Some(Some(_)))
        };
        if !lost { return (m, v); }
    }
    draw.map_or((m, v), |d| (d, 0.5))
}

/// `other`: what the player before has already found elsewhere. Stops at the first move that leaves them less than that:
/// they would not let it come to this, so how much less does not matter.
fn follow(ag: &mut Agent, net: &Net, o: &Obs, keep: &[usize], other: f32) -> (Option<Counts>, f32) {
    ag.followed.clear();
    let mut v = if keep.is_empty() { ag.evaluate_best(net, o, EXACT) } else { ag.evaluate_best(net, o, 4 * EXACT) };
    let cands = ag.cands.clone();
    let b = argmax(&v);
    if v[0] >= 2.0 || keep.is_empty() || v.len() == 1 && ends_by_passing(o) { return (cands.get(b).copied(), v[b].min(1.0)); }
    let mut order: Vec<usize> = (0..v.len()).collect();
    best_first(&mut order, &v);
    let start = ag.solver.work;
    let (mut followed, mut best) = (vec![], 0.0f32);
    for (rank, &i) in order.iter().enumerate() {
        if v[i] < 0.0 { continue; }
        if rank >= keep[0] || rank >= 2 && ag.solver.work - start > ag.work { v[i] = -1.0; continue; }
        let a = match cands.get(i) {
            Some(m) => after_play(o, m),
            None if ends_by_passing(o) => continue, // already exact
            None => { let mut a = o.clone(); a.passes = 1; a.streak = a.streak.saturating_add(1); a }
        };
        v[i] = 1.0 - follow(ag, net, &turned(&a, o.unseen()), &keep[1..], best).1;
        if 1.0 - v[i] < other && !ag.exact { return (cands.get(i).copied(), v[i]); }
        best = best.max(v[i]);
        followed.push((cands.get(i).copied(), v[i]));
    }
    // Every move followed so far lets the opponent go out at once: look through the others for one that does not.
    if ag.rescue && v[argmax(&v)] <= 0.0 {
        let hand = o.unseen();
        let mut saved = 0;
        for i in 0..v.len() {
            if v[i] >= 0.0 { continue; }
            if saved == keep[0] { break; }
            let a = match cands.get(i) { Some(m) => after_play(o, m), None => { let mut a = o.clone(); a.passes = 1; a.streak = a.streak.saturating_add(1); a } };
            if goes_out(&mut ag.solver, &a, &hand) { continue; }
            saved += 1;
            v[i] = 1.0 - follow(ag, net, &turned(&a, hand), &keep[1..], f32::NEG_INFINITY).1;
        }
    }
    ag.followed = followed;
    let b = argmax(&v);
    (cands.get(b).copied(), v[b])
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
    best_first(&mut order, &v);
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

    /// Both have opened, the bag is empty and all tiles but the two hands are on the table.
    fn last_tiles(hand: &str, foe: &str, passes: u8) -> Obs {
        let t = |x: &str| x.split_whitespace().fold([0u8; NT], |mut c, t| { c[if t == "J" { JOKER } else { "ABCD".find(&t[..1]).unwrap() * 13 + t[1..].parse::<usize>().unwrap() - 1 }] += 1; c });
        let (hand, foe) = (t(hand), t(foe));
        Obs { hand, table: std::array::from_fn(|i| 2 - hand[i] - foe[i]), opp_n: total(&foe) as u8, bag_n: 0, opened: true, opp_opened: true, passes, streak: 0, opp_streak: passes }
    }
    /// Two positions that GPT made for 호호 (2026-12-28), each with a win that `proof` finds.
    #[test]
    fn proven_wins_are_played_and_weighed_as_wins() {
        let (net, mut ag) = (Net::load("weights/value.bin"), Agent::new());
        // Seven tiles must stay; all the others together bring the points from 154 below the opponent's 40.
        let o = last_tiles("A1 A1 B1 B1 C2 C2 J A6 B7 C8 D9 A10 B11 C12 D13 B6 C7 D8 A9 B10", "C1 C1 D1 D1 A3 A3 J", 0);
        let (m, v) = play_out(&mut ag, &net, &o, 8);
        let a = after_play(&o, &m.unwrap());
        assert!(v == 1.0 && penalty(&a.hand) < 40 && !goes_out(&mut ag.solver, &a, &o.unseen()));
        assert_eq!(weigh(&mut ag, &net, &a, o.unseen()), 1.0);
        let mut one = [0; NT];
        one[1 + 2 * 13] = 1; // C2 is one of the seven
        assert_eq!(weigh(&mut ag, &net, &after_play(&o, &one), o.unseen()), 0.0);
        // Each of the 71,470 placements lets the opponent go out: only passing wins.
        let o = last_tiles("A2 A2 A3 A4 A6 A6 A7 A7 A9 B3 B3 B7 B7 B8 B8 C4 C8 D3 D5 D6", "A5 A8 A8 A10 A10 A11 A12 A12 B2 B4 B6 B9 B10 B12 B13 C3 C13 D4 D9 D13 D13", 0);
        assert_eq!(play_out(&mut ag, &net, &o, 8), (None, 1.0));
        // From a game of this AI with itself, which it lost: only one placement does not lose at once, and it wins, but it is not
        // among the candidates and too deep for a proof within `PROOF`.
        let o = last_tiles("A1 A2 B2 B2 B3 B3 B6 C1 C2 C3 C4 C4 C6 D4 D5 D8 D8 J", "A4 A4 A5 A5 A6 B1 B4 C2 C5 D1 D2 D2 D3 D4 D6 D6 J", 1);
        let mut twos = [0; NT];
        for c in 0..3 { twos[c * 13 + 1] = 1; }
        assert_eq!(play_out(&mut ag, &net, &o, 8).0, Some(twos));
        // The verifier's position: the defence that sheds the most points loses, another placement draws. With no hope from the network.
        let o = last_tiles("A7 A12 A12 B13 B13 C12 D9 D13 D13 J", "A13 A13 B12 C11 C13 C13 D12 D12 J", 1);
        let (m, v) = play_out(&mut ag, &net, &o, 8);
        assert!(v >= 0.5 && weigh(&mut ag, &net, &after_play(&o, &m.unwrap()), o.unseen()) >= 0.5);
    }
}
