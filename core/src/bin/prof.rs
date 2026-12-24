//! Self-play speed and a digest of the moves: prof [WEIGHTS] [GAMES] [THREADS]
//! The digest must not change when the code only gets faster.
use rummi::{game::Game, net::Net, policy::Agent};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(a.get(1).map_or("weights/value.bin", |s| s));
    let games: u64 = a.get(2).map_or(40, |s| s.parse().unwrap());
    let threads: u64 = a.get(3).map_or(4, |s| s.parse().unwrap());
    let t0 = std::time::Instant::now();
    let parts: Vec<(u64, u64)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads).map(|k| { let net = &net; s.spawn(move || {
            let (mut ag, mut n, mut h) = (Agent::new(), 0u64, 0u64);
            for seed in (k..games).step_by(threads as usize) {
                let mut g = Game::new(80_000_000 + seed);
                let mut d = seed;
                while !g.finished && g.turn < 250 {
                    let m = ag.choose(net, &g.obs());
                    for x in m.iter().flatten() { d = (d ^ *x as u64).wrapping_mul(0x100_0000_01b3); }
                    d = d.rotate_left(5) ^ m.is_some() as u64;
                    g.play(m.as_ref());
                    n += 1;
                }
                h = h.wrapping_add(d);
            }
            (n, h)
        })}).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let s = t0.elapsed().as_secs_f64();
    let n: u64 = parts.iter().map(|p| p.0).sum();
    println!("{n} moves {:.0} moves/s {:.2} games/s digest {:016x}", n as f64 / s, games as f64 / s, parts.iter().fold(0u64, |a, p| a.wrapping_add(p.1)));
}
