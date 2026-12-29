//! How long one move takes with an empty bag, for several limits of proof work, on games the web AI plays with itself.
//! Usage: budget GAMES SEED BUDGET[:EXTRA]...
use rummi::{endgame::{proven, WORK}, game::*, net::Net, policy::*, rng::Rng};
use std::time::Instant;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (games, seed): (u64, u64) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let set: Vec<(usize, usize)> = a[3..].iter().map(|x| { let mut p = x.split(':').map(|n| n.parse().unwrap()); (p.next().unwrap(), p.next().unwrap_or(0)) }).collect();
    let mut rows: Vec<Vec<(f64, bool)>> = std::thread::scope(|s| { let hs: Vec<_> = (0..games).map(|k| { let set = &set; s.spawn(move || {
        let (net, mut ag, mut g, mut r, mut v) = (Net::load("weights/value.bin"), Agent::new(), Game::new(seed + k), Rng::new(seed + k), vec![]);
        while !g.finished && g.turn <= 250 {
            let o = g.obs();
            let mv = if o.bag_n > 0 || !o.opened || !o.opp_opened { ag.choose_safe(&net, &o, 64, 8, &mut r).0 } else {
                ag.work = 300_000;
                let x: Vec<_> = set.iter().map(|&(b, extra)| { let t = Instant::now(); let m = proven(&mut ag, &net, &o, &[5, 2], b, extra).0; (m, t.elapsed().as_secs_f64()) }).collect();
                ag.work = WORK;
                v.push(x.iter().map(|y| (y.1, y.0 != x[0].0)).collect());
                x[0].0
            };
            g.play(mv.as_ref());
        }
        v
    }) }).collect(); hs.into_iter().flat_map(|h| h.join().unwrap()).collect() });
    println!("moves {}", rows.len());
    for (i, x) in a[3..].iter().enumerate() {
        rows.sort_by(|p, q| p[i].0.total_cmp(&q[i].0));
        let at = |f: f64| rows[((rows.len() - 1) as f64 * f) as usize][i].0;
        println!("{x}: mean {:.3}s median {:.3} 90% {:.3} 99% {:.3} longest {:.3}, other moves than the first {}", rows.iter().map(|r| r[i].0).sum::<f64>() / rows.len() as f64, at(0.5), at(0.9), at(0.99), at(1.0), rows.iter().filter(|r| r[i].1).count());
    }
}
