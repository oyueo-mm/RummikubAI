//! Paired-seat native arena. Usage: arena A B PAIRS SEED   (agent = greedy | hoarder | patient | net:PATH |
//! safe:PATH:WORLDS:KEEP[:K1-K2..] (moves looked at per turn ahead once the bag is empty) | search:PATH:WORLDS:KEEP:HORIZON:BELIEF:PRIOR:MARGIN |
//! think:PATH:QUICK:WORLDS:KEEP:HORIZON:PRIOR:MARGIN (imagined games between copies of the network QUICK, horizon even; deep:PATH:K1-K2..:WORK is
//! safe:PATH:64:8:K1-K2.. with another limit of solver work; web19:… is the same without what `Agent::plus` adds; old:PATH is safe:PATH:64:8:8 without the search
//! prove:PATH:K1-K2..:WORK:BUDGET is web19 with `endgame::proven`;
//! for a defence among all moves; peek:… is the same but sees the
//! opponent's tiles, to measure what that is worth))
use rummi::{game::*, net::*, policy::*, rng::Rng, search::*};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

enum P { Greedy, Hoarder, Patient, Miser, Net(Net), Safe(Net, usize, usize, Vec<usize>), Search(Net, Cfg), Think(Net, Net, Cfg, bool), Old(Net), Deep(Net, Vec<usize>, usize, bool), Prove(Net, Vec<usize>, usize, usize) }
fn parse(s: &str) -> P {
    let x: Vec<&str> = s.split(':').collect();
    match x[0] {
        "net" => P::Net(Net::load(x[1])),
        "safe" => P::Safe(Net::load(x[1]), x[2].parse().unwrap(), x[3].parse().unwrap(),
            x.get(4).map_or(vec![], |s| s.split('-').map(|k| k.parse().unwrap()).collect())),
        "search" => P::Search(Net::load(x[1]), Cfg { worlds: x[2].parse().unwrap(), keep: x[3].parse().unwrap(),
            horizon: x[4].parse().unwrap(), belief: x[5] == "1", prior: x[6].parse().unwrap(), margin: x[7].parse().unwrap() }),
        "think" | "peek" => { let n = |i: usize| x[i].parse::<f32>().unwrap(); P::Think(Net::load(x[1]), Net::load(x[2]), Cfg { worlds: n(3) as usize, keep: n(4) as usize,
            horizon: n(5) as u32, belief: false, prior: n(6), margin: n(7) }, x[0] == "peek") }
        "deep" | "web19" => P::Deep(Net::load(x[1]), x[2].split('-').map(|k| k.parse().unwrap()).collect(), x[3].parse().unwrap(), x[0] == "deep"),
        "prove" => P::Prove(Net::load(x[1]), x[2].split('-').map(|k| k.parse().unwrap()).collect(), x[3].parse().unwrap(), x[4].parse().unwrap()),
        "old" => P::Old(Net::load(x[1])),
        "greedy" => P::Greedy,
        "hoarder" => P::Hoarder,
        "patient" => P::Patient,
        "miser" => P::Miser,
        _ => panic!("unknown agent {s}"),
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ps = [parse(&a[1]), parse(&a[2])];
    let (pairs, seed): (u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let next = AtomicU64::new(0);
    let threads = std::thread::available_parallelism().unwrap().get();
    let r: Vec<(Vec<f64>, [f64; 2], [u64; 2], u64, u64)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads).map(|_| s.spawn(|| {
            let mut ag = Agent::new();
            let (mut sc, mut t, mut d, mut turns, mut hold) = (vec![], [0f64; 2], [0u64; 2], 0u64, 0u64);
            loop {
                let k = next.fetch_add(1, Relaxed);
                if k >= pairs { break; }
                let mut pair = 0.0;
                for seat in 0..2usize {
                    let mut g = Game::new(seed + k);
                    let mut ev: [Vec<Draw>; 2] = Default::default();
                    let mut r = Rng::new((seed + k) * 2 + seat as u64 + 77);
                    while !g.finished && g.turn <= 250 {
                        let who = g.active ^ seat;
                        let o = g.obs();
                        let t0 = Instant::now();
                        let mv = match &ps[who] { P::Greedy => greedy(&mut ag.solver, &o), P::Hoarder => hoarder(&mut ag.solver, &o), P::Patient => patient(&mut ag.solver, &o), P::Miser => miser(&mut ag.solver, &o), P::Net(n) => ag.choose(n, &o), P::Safe(n, _, _, e) if !e.is_empty() && o.bag_n == 0 => rummi::endgame::look_ahead(&mut ag, n, &o, if e.len() == 4 { &e[..1] } else { e }).0,
                            P::Safe(n, _, _, e) if e.len() == 4 && o.bag_n > 0 && o.bag_n as usize <= e[1] => rummi::endgame::sampled(&mut ag, n, &o, e[2], e[3], &mut r).0,
                            P::Deep(n, k, w, plus) if o.bag_n == 0 => { (ag.work, ag.plus) = (*w, *plus); let m = rummi::endgame::look_ahead(&mut ag, n, &o, k).0; (ag.work, ag.plus) = (rummi::endgame::WORK, true); m }
                            P::Prove(n, k, w, b) if o.bag_n == 0 => { (ag.work, ag.plus) = (*w, false); let m = rummi::endgame::proven(&mut ag, n, &o, k, *b).0; (ag.work, ag.plus) = (rummi::endgame::WORK, true); m }
                            P::Deep(n, ..) | P::Prove(n, ..) => ag.choose_safe(n, &o, 64, 8, &mut r).0,
                            P::Old(n) if o.bag_n == 0 => { ag.rescue = false; let m = rummi::endgame::look_ahead(&mut ag, n, &o, &[8]).0; ag.rescue = true; m }
                            P::Old(n) => ag.choose_safe(n, &o, 64, 8, &mut r).0,
                            P::Safe(n, w, k, _) => ag.choose_safe(n, &o, *w, *k, &mut r).0,
                            P::Search(n, c) => ag.search(n, &o, &ev[1 - g.active], c, &mut r).0,
                            P::Think(n, ..) if o.bag_n == 0 => rummi::endgame::look_ahead(&mut ag, n, &o, &[8]).0,
                            P::Think(n, q, c, peek) => ag.think(n, q, &o, c, if *peek { Some(&g.hand[1 - g.active]) } else { None }, &mut r).0 };
                        t[who] += t0.elapsed().as_secs_f64(); d[who] += 1;
                        if who == 0 && mv.is_none() && !matches!(ps[0], P::Greedy | P::Hoarder | P::Patient | P::Miser) && !ag.cands.is_empty() { hold += 1; }
                        record(&mut ev[g.active], &g, mv.as_ref());
                        g.play(mv.as_ref());
                    }
                    turns += g.turn as u64;
                    pair += if g.finished { g.score(seat) as f64 } else { 0.5 } / 2.0;
                }
                sc.push(pair);
            }
            (sc, t, d, turns, hold)
        })).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let sc: Vec<f64> = r.iter().flat_map(|x| x.0.clone()).collect();
    let n = sc.len() as f64;
    let m = sc.iter().sum::<f64>() / n;
    let se = (sc.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0) / n).sqrt();
    let ms = |i: usize| r.iter().map(|x| x.1[i]).sum::<f64>() * 1e3 / r.iter().map(|x| x.2[i]).sum::<u64>() as f64;
    println!("SUM pairs {} total {} squares {}", n, sc.iter().sum::<f64>(), sc.iter().map(|x| x * x).sum::<f64>());
    println!("{} vs {}: games {} score {:.2}% 95% CI [{:.2},{:.2}] (pairs) ms/move {:.3} / {:.3} turns {:.1} A-holds/game {:.2}",
        a[1], a[2], 2.0 * n, 100.0 * m, 100.0 * (m - 1.96 * se), 100.0 * (m + 1.96 * se), ms(0), ms(1),
        r.iter().map(|x| x.3).sum::<u64>() as f64 / 2.0 / n, r.iter().map(|x| x.4).sum::<u64>() as f64 / 2.0 / n);
}
