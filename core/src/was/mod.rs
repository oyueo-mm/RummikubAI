//! The web AI of 30 December 2026 as it was deployed (main 0a5d50d), to measure a new prover against it. Not for main.
pub mod block;
pub mod cover;
pub mod proof;
use crate::endgame::{look_ahead, turned, DEEP_WORK};
use crate::game::*;
use crate::net::Net;
use crate::policy::{after_play, Agent};
use crate::solver::Counts;
use proof::{Goal, Prover, Way};
const PARTS: usize = 1 << 17;
const JUDGE: usize = 3_000_000;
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

