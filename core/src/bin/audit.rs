//! Where does the shipped AI lose good moves? Plays games against itself and looks at every decision again without the
//! usual limits. Usage: audit WEIGHTS GAMES SEED
//! Bag not empty: only the 8 moves the network likes best are checked for the risk that the opponent goes out next.
//! Bag empty: `look_ahead` follows 8 moves at most; here every generated move is checked for the opponent going out next.
use rummi::{endgame::look_ahead, game::*, net::*, policy::*, rng::Rng, solver::*};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

const NAMES: [&str; 16] = ["decisions, bag not empty", "  other move without the limit of 8", "  its gain, total in % points", "  drawing not among the first 8", "  drawing was best but cut",
    "decisions, bag empty", "  the opponent could go out after the chosen move", "  ... although a generated move prevents it", "  ... and hand 6 or less",
    "games", "ended by going out", "ended by the count or a draw", "  lost: opponent went out with the bag empty", "  ... the loser had a preventing move in its last turn", "random deals of 6 missing tiles", "  that cannot be laid out completely"];

fn goes_out(s: &mut Solver, a: &Obs, opp: &Counts) -> bool {
    let mut all = *opp;
    if a.opp_opened { for t in 0..NT { all[t] += a.table[t]; } }
    if a.opp_opened { s.solve(&all, &[0; NT], &[1; NT], false).is_some() }
    else { s.solve(&[0; NT], &all, &[1; NT], true).map_or(false, |x| x.value as usize == total(opp)) }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[1]);
    let (games, seed): (u64, u64) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let next = AtomicU64::new(0);
    let parts: Vec<[f64; 16]> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..4).map(|w| { let (net, next) = (&net, &next); sc.spawn(move || {
            let mut c = [0f64; 16];
            let mut ag = Agent::new();
            // Tiles that are missing from a full set, 6 at most: can the rest always be laid out?
            let mut r = Rng::new(seed + w);
            for _ in 0..5000 {
                let mut all = [2u8; NT];
                for _ in 0..6 { loop { let t = r.below(NT); if all[t] > 0 { all[t] -= 1; break; } } }
                c[14] += 1.0;
                if ag.solver.solve(&all, &[0; NT], &[1; NT], false).is_none() { c[15] += 1.0; }
            }
            loop {
                let k = next.fetch_add(1, Relaxed);
                if k >= games { break; }
                let mut g = Game::new(seed + k);
                let mut r = Rng::new((seed + k) * 2 + 77);
                let mut could = [false; 2]; // had a move in its last turn that keeps the opponent from going out, and chose another
                while !g.finished && g.turn <= 250 {
                    let (o, p) = (g.obs(), g.active);
                    could[p] = false;
                    let mv = if o.bag_n > 0 {
                        let v = ag.weigh_safe(net, &o, 64, usize::MAX, &mut r);
                        let draw = ag.cands.len();
                        let best = |v: &[(usize, f32)]| v.iter().skip(1).fold(v[0], |b, x| if x.1 > b.1 { *x } else { b });
                        let (some, all) = (best(&v[..v.len().min(8)]), best(&v));
                        if v.len() > 1 {
                            c[0] += 1.0;
                            if some.0 != all.0 { c[1] += 1.0; c[2] += 100.0 * (all.1 - some.1) as f64; }
                            if v.iter().position(|x| x.0 == draw).map_or(false, |i| i >= 8) { c[3] += 1.0; if all.0 == draw { c[4] += 1.0; } }
                        }
                        ag.cands.get(some.0).copied()
                    } else {
                        let mv = look_ahead(&mut ag, net, &o, &[8]).0;
                        candidates(&mut ag.solver, &o, &mut ag.cands);
                        let opp = o.unseen();
                        let whole = mv.map_or(false, |m| total(&m) == total(&o.hand));
                        if !whole && !ag.cands.is_empty() && !(mv.is_none() && o.passes > 0) {
                            c[5] += 1.0;
                            let after = |ag: &mut Agent, m: Option<&Counts>| goes_out(&mut ag.solver, &m.map_or(o.clone(), |m| after_play(&o, m)), &opp);
                            if after(&mut ag, mv.as_ref()) {
                                c[6] += 1.0;
                                let cands = ag.cands.clone();
                                // A pass that ends the game is not a defence here: it is judged exactly already.
                                let safe = cands.iter().map(Some).chain((o.passes == 0).then_some(None)).any(|m| !after(&mut ag, m));
                                if safe { c[7] += 1.0; could[p] = true; }
                                if total(&o.hand) - mv.map_or(0, |m| total(&m)) <= 6 { c[8] += 1.0; }
                            }
                        }
                        mv
                    };
                    g.play(mv.as_ref());
                }
                c[9] += 1.0;
                let out = g.n.iter().any(|n| *n == 0);
                c[if out { 10 } else { 11 }] += 1.0;
                if out && g.bag.is_empty() { c[12] += 1.0; if could[1 - g.winner.unwrap()] { c[13] += 1.0; } }
            }
            c
        }) }).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for (i, n) in NAMES.iter().enumerate() { println!("{n}: {:.1}", parts.iter().map(|p| p[i]).sum::<f64>()); }
}
