//! Judges a turn that was already played: the default AI weighs it on the same scale as its own choice.
//! Only what the player could see is used. Must pick the move of the default AI in `wasm::decide`
//! (tests/review.test.js compares the two turn by turn).
use crate::endgame::{play_out, weigh};
use crate::game::{penalty, total, Obs};
use crate::net::Net;
use crate::policy::{after_play, argmax, best_first, ends_by_passing, Agent};
use crate::rng::Rng;
use crate::solver::{has_partners, Counts, JOKER, NT};

pub struct Judged {
    pub best: Option<Counts>,
    /// Chance to win after the best move and after the move that was played.
    pub value: f32,
    pub mine: f32,
    /// The best of the other moves, below 0 when it is not known.
    pub second: f32,
    /// Chance that the opponent goes out next turn after each of the two, below 0 when it is not known.
    pub risk: f32,
    pub mine_risk: f32,
    /// How many different moves were compared.
    pub options: usize,
}

/// What a turn leads to with an empty bag.
#[inline(never)]
pub(crate) fn after(o: &Obs, m: &Option<Counts>) -> Obs {
    match m {
        Some(m) => after_play(o, m),
        None => { let mut a = o.clone(); a.passes = 1; a.streak = a.streak.saturating_add(1); a }
    }
}

pub fn judge(ag: &mut Agent, net: &Net, o: &Obs, mine: Option<Counts>, worlds: usize, keep: usize, r: &mut Rng) -> Judged {
    let out = |m: &Option<Counts>| m.map_or(false, |m| total(&m) == total(&o.hand));
    if o.bag_n == 0 {
        let (best, value) = play_out(ag, net, o, keep, true);
        let options = ag_options(ag, o);
        let own = if best == mine { value } else if out(&mine) { 1.0 }
            else if mine.is_none() && ends_by_passing(o) { ag.draw_value(net, o) }
            else { weigh(ag, net, &after(o, &mine), o.unseen()) };
        let best = if own > value { mine } else { best };
        return Judged { best, value: value.max(own), mine: own, second: -1.0, risk: -1.0, mine_risk: -1.0, options };
    }
    let mut v = ag.evaluate(net, o);
    let mut plays: Vec<Option<Counts>> = ag.cands.iter().copied().map(Some).collect();
    plays.push(None);
    let options = plays.len();
    // The policy skips the draw when it can go out; a player may still have drawn.
    if v[0] >= 2.0 && mine.is_none() { v[options - 1] = ag.draw_value(net, o); }
    let mut order: Vec<usize> = (0..options).collect();
    best_first(&mut order, &v);
    order.truncate(keep);
    let own = plays.iter().position(|p| *p == mine).unwrap_or_else(|| {
        v.push(if out(&mine) { 2.0 } else { ag.eval(net, &after(o, &mine)) });
        plays.push(mine);
        plays.len() - 1
    });
    let ranked = order.len();
    if !order.contains(&own) { order.push(own); }

    // The same hands, in the same order, as Agent::choose_safe.
    let u = o.unseen();
    let mut tiles: Vec<usize> = (0..NT).flat_map(|t| std::iter::repeat(t).take(u[t] as usize)).collect();
    let n = (o.opp_n as usize).min(tiles.len());
    let tables: Vec<Counts> = order.iter().map(|&i| if o.opp_opened { after(o, &plays[i]).table } else { [0; NT] }).collect();
    let mut ends = vec![0usize; order.len()];
    for _ in 0..worlds {
        for i in 0..n { let k = i + r.below(tiles.len() - i); tiles.swap(i, k); }
        for (x, table) in ends.iter_mut().zip(&tables) {
            let mut all = *table;
            for &t in &tiles[..n] { all[t] += 1; }
            if !tiles[..n].iter().all(|&t| t == JOKER || has_partners(t, all[JOKER], |k| all[k] > 0)) { continue; }
            *x += if o.opp_opened { ag.solver.solve(&all, &[0; NT], &[1; NT], false).is_some() } else {
                penalty(&all) - 30 * all[JOKER] as u32 >= 30 && ag.solver.solve(&[0; NT], &all, &[1; NT], true).map_or(false, |s| s.value as usize == n)
            } as usize;
        }
    }
    let risk: Vec<f32> = order.iter().zip(&ends).map(|(&i, &x)| if v[i] >= 2.0 { 0.0 } else { x as f32 / worlds as f32 }).collect();
    let score: Vec<f32> = order.iter().zip(&risk).map(|(&i, &x)| if v[i] >= 2.0 { 1.0 } else { v[i] * (1.0 - x) }).collect();
    let at = order.iter().position(|&i| i == own).unwrap();
    let mut b = argmax(&score[..ranked]);
    if score[at] > score[b] { b = at; }
    let second = (0..order.len()).filter(|&i| i != b).map(|i| score[i]).fold(-1.0, f32::max);
    Judged { best: plays[order[b]], value: score[b], mine: score[at], second, risk: risk[b], mine_risk: risk[at], options }
}

/// Number of moves to choose from; 1 means the player could only draw or pass.
fn ag_options(ag: &mut Agent, o: &Obs) -> usize {
    let mut c = vec![];
    crate::game::candidates(&mut ag.solver, o, &mut c);
    c.len() + 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{greedy, Game};

    fn net() -> Net { Net::load("weights/value.bin") }

    #[test]
    fn the_judge_agrees_with_the_default_ai_and_never_ranks_a_move_above_the_best() {
        let (net, mut ag) = (net(), Agent::new());
        let (mut own, mut other, mut empty, mut wins) = (0, 0, 0, 0);
        for seed in 9100..9106 {
            let mut g = Game::new(seed);
            if seed % 2 == 1 { g.bag.truncate(14); } // the bag runs empty early
            while !g.finished && g.turn < 160 {
                let o = g.obs();
                let (pick, value) = if o.bag_n == 0 { play_out(&mut ag, &net, &o, 8, true) } else { ag.choose_safe(&net, &o, 64, 8, &mut Rng::new(g.turn as u64)) };
                let j = judge(&mut ag, &net, &o, pick, 64, 8, &mut Rng::new(g.turn as u64));
                assert!(j.best == pick && j.mine == j.value, "seed {seed} turn {}", g.turn);
                if j.options > 1 { assert!((j.value - value).abs() < 1e-6); own += 1; }
                let simple = greedy(&mut ag.solver, &o);
                let j = judge(&mut ag, &net, &o, simple, 64, 8, &mut Rng::new(g.turn as u64));
                assert!((0.0..=1.0).contains(&j.mine) && j.mine <= j.value && j.second <= j.value, "seed {seed} turn {}", g.turn);
                if simple.map_or(false, |m| total(&m) == total(&o.hand)) {
                    assert_eq!(j.mine, 1.0);
                    let missed = judge(&mut ag, &net, &o, None, 64, 8, &mut Rng::new(1));
                    assert!(missed.best == simple && missed.value == 1.0 && missed.mine <= 1.0 && (o.bag_n == 0 || missed.mine > 0.0 && missed.mine < 1.0));
                    wins += 1;
                }
                if simple != pick { other += 1; }
                if o.bag_n == 0 { empty += 1; }
                g.play(if g.active == 0 { pick } else { simple }.as_ref());
            }
        }
        assert!(own > 60 && other > 30 && empty > 5 && wins > 0, "{own} {other} {empty} {wins}");
    }
}
