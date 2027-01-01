//! Paired-seat native arena. Usage: arena A B PAIRS SEED   (agent = greedy | hoarder | patient | net:PATH |
//! safe:PATH:WORLDS:KEEP[:K1-K2..] (moves looked at per turn ahead once the bag is empty) | search:PATH:WORLDS:KEEP:HORIZON:BELIEF:PRIOR:MARGIN |
//! think:PATH:QUICK:WORLDS:KEEP:HORIZON:PRIOR:MARGIN (imagined games between copies of the network QUICK, horizon even; deep:PATH:K1-K2..:WORK is
//! safe:PATH:64:8:K1-K2.. with another limit of solver work; web19:… is the same; prove:PATH:K1-K2..:WORK:BUDGET[:EXTRA] is that with `endgame::proven`; old:PATH is safe:PATH:64:8:8 without the search
//! for a defence among all moves; strong:KEYS, late:OPEN:LEAST:AFTER:AGENT and ends:KEYS:BOTH:AGENT are explained in player.rs; peek:… is the same but sees the
//! opponent's tiles, to measure what that is worth))
use rummi::{game::*, player::Player, policy::*, rng::Rng, search::*};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ps = [Player::parse(&a[1]), Player::parse(&a[2])];
    let (pairs, seed): (u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let next = AtomicU64::new(0);
    let threads = std::thread::available_parallelism().unwrap().get();
    let r: Vec<(Vec<(u64, f64)>, [f64; 2], [u64; 2], u64, u64)> = std::thread::scope(|s| {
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
                        let mv = ps[who].choose(&mut ag, &o, &ev[1 - g.active], &g.hand[1 - g.active], &mut r);
                        t[who] += t0.elapsed().as_secs_f64(); d[who] += 1;
                        if who == 0 && mv.is_none() && !ps[0].is_bot() && !ag.cands.is_empty() { hold += 1; }
                        record(&mut ev[g.active], &g, mv.as_ref());
                        g.play(mv.as_ref());
                    }
                    turns += g.turn as u64;
                    pair += if g.finished { g.score(seat) as f64 } else { 0.5 } / 2.0;
                }
                sc.push((k, pair));
            }
            (sc, t, d, turns, hold)
        })).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut sc: Vec<(u64, f64)> = r.iter().flat_map(|x| x.0.clone()).collect();
    sc.sort_by_key(|x| x.0);
    let sc: Vec<f64> = sc.into_iter().map(|x| x.1).collect();
    // Quarters of a point a pair, in the order of the deals, to compare two runs on the same deals.
    println!("DEALS {} {}", seed, sc.iter().map(|x| (4.0 * x).to_string()).collect::<String>());
    let n = sc.len() as f64;
    let m = sc.iter().sum::<f64>() / n;
    let se = (sc.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0) / n).sqrt();
    let ms = |i: usize| r.iter().map(|x| x.1[i]).sum::<f64>() * 1e3 / r.iter().map(|x| x.2[i]).sum::<u64>() as f64;
    println!("SUM pairs {} total {} squares {}", n, sc.iter().sum::<f64>(), sc.iter().map(|x| x * x).sum::<f64>());
    println!("{} vs {}: games {} score {:.2}% 95% CI [{:.2},{:.2}] (pairs) ms/move {:.3} / {:.3} turns {:.1} A-holds/game {:.2}",
        a[1], a[2], 2.0 * n, 100.0 * m, 100.0 * (m - 1.96 * se), 100.0 * (m + 1.96 * se), ms(0), ms(1),
        r.iter().map(|x| x.3).sum::<u64>() as f64 / 2.0 / n, r.iter().map(|x| x.4).sum::<u64>() as f64 / 2.0 / n);
}
