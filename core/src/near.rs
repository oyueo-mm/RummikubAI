//! The last turns before the bag runs out: imagined games are played on until it is empty, where the tiles of both players are
//! known and `proof` can often tell who wins. An experiment; the web does not use it.
use crate::{endgame::look_ahead, game::*, net::Net, policy::*, proof::{Goal, Prover}, rng::Rng, solver::{Counts, NT}};

/// `keep` moves are tried in `worlds` deals of the hidden tiles; another than the usual one is played when it is better by
/// `z` standard errors. `budget`: work of a proof. `peek`: use the opponent's real tiles (the bag stays shuffled), only to
/// measure what knowing them would be worth. Never in a real player.
pub struct Near { pub bag: usize, pub keep: usize, pub worlds: usize, pub z: f32, pub budget: usize, pub peek: bool }

pub fn near(ag: &mut Agent, net: &Net, o: &Obs, c: &Near, foe: &Counts, r: &mut Rng) -> (Option<Counts>, f32) {
    let mut v = ag.weigh_safe(net, o, 64, 8, r);
    // The usual move stays first among equals.
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v.truncate(c.keep);
    let moves: Vec<Option<Counts>> = v.iter().map(|x| ag.cands.get(x.0).copied()).collect();
    if v.len() == 1 || moves[0].map_or(false, |m| total(&m) == total(&o.hand)) { return (moves[0], v[0].1); }
    let mut p = Prover::new(0);
    let mut got = vec![vec![0f32; c.worlds]; moves.len()];
    for w in 0..c.worlds {
        let (opp, bag) = if c.peek {
            let u = o.unseen();
            let mut bag: Vec<u8> = (0..NT).flat_map(|t| std::iter::repeat(t as u8).take((u[t] - foe[t]) as usize)).collect();
            r.shuffle(&mut bag);
            (*foe, bag)
        } else { ag.sample_world(o, &[], r, false) };
        for (m, got) in moves.iter().zip(&mut got) {
            let mut g = Game { ways: [[0; 2]; 2], table: o.table, hand: [o.hand, opp], n: [total(&o.hand) as u8, o.opp_n], opened: [o.opened, o.opp_opened], bag: bag.clone(),
                active: 0, passes: o.passes, streak: [o.streak, o.opp_streak], turn: 0, finished: false, winner: None };
            g.play(m.as_ref());
            while !g.finished && !g.bag.is_empty() && g.turn < 40 {
                let mv = ag.choose_safe(net, &g.obs(), 16, 8, r).0;
                g.play(mv.as_ref());
            }
            got[w] = if g.finished { g.score(0) } else { let x = settle(ag, net, &mut p, &g.obs(), c.budget); if g.active == 0 { x } else { 1.0 - x } };
        }
    }
    let n = c.worlds as f32;
    let mean = |x: &[f32]| x.iter().sum::<f32>() / n;
    let (mut best, mut most) = (0, 0.0);
    for i in 1..moves.len() {
        let d: Vec<f32> = got[i].iter().zip(&got[0]).map(|(a, b)| a - b).collect();
        let m = mean(&d);
        let se = (d.iter().map(|x| (x - m).powi(2)).sum::<f32>() / (n - 1.0) / n).sqrt();
        if m > most && m > c.z * se { (best, most) = (i, m); }
    }
    (moves[best], mean(&got[best]))
}

/// What the position is worth to the player to move: proven where possible, else what the network says.
fn settle(ag: &mut Agent, net: &Net, p: &mut Prover, o: &Obs, budget: usize) -> f32 {
    let (mut low, foe) = (0.0, o.unseen());
    if o.bag_n == 0 && o.opened && o.opp_opened {
        p.budget = budget;
        if let Some(Some(_)) = p.force(&o.hand, &foe, o.passes > 0, Goal::Win) { return 1.0; }
        p.budget = budget;
        match p.force(&o.hand, &foe, o.passes > 0, Goal::Draw) { Some(None) => return 0.0, Some(Some(_)) => low = 0.5, None => {} }
    }
    look_ahead(ag, net, o, &[]).1.max(low)
}
