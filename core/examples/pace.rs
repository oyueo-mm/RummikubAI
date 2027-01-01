//! Empty bag: the time that each agent takes for the same positions, and how often they differ from the first. pace FILE EVERY FROM AGENT..
//! FILE: turns of the web AI with itself (4 + 3 * 53 + 8 bytes each).
use rummi::{game::*, player::Player, policy::*, rng::Rng, solver::{Counts, NT}};
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let kinds: Vec<Player> = a[4..].iter().map(|x| Player::parse(x)).collect();
    let e: Vec<(Obs, Counts)> = std::fs::read(&a[1]).unwrap().chunks(4 + 3 * NT + 8).map(|b| {
        let c = |i: usize| -> Counts { b[4 + i * NT..4 + (i + 1) * NT].try_into().unwrap() };
        let (x, foe) = (&b[4 + 3 * NT..], c(2));
        (Obs { hand: c(0), table: c(1), opp_n: total(&foe) as u8, bag_n: x[0], opened: x[1] > 0, opp_opened: x[2] > 0, passes: x[3], streak: x[4], opp_streak: x[5], opp_ways: [0; 2] }, foe)
    }).filter(|p| p.0.bag_n == 0 && p.0.opened && p.0.opp_opened).skip(a[3].parse().unwrap()).step_by(a[2].parse().unwrap()).collect();
    let (next, out) = (AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| loop {
        let k = next.fetch_add(1, Relaxed);
        let Some((o, foe)) = e.get(k) else { break };
        let mut r = vec![(0.0, None); kinds.len()];
        for i in 0..kinds.len() {
            let (i, mut ag) = ((i + k) % kinds.len(), Agent::new());
            let t = std::time::Instant::now();
            let m = kinds[i].choose(&mut ag, o, &[], foe, &mut Rng::new(1));
            r[i] = (t.elapsed().as_secs_f64() * 1e3, m);
        }
        out.lock().unwrap().push(r);
    }); });
    let r = out.into_inner().unwrap();
    for i in 0..kinds.len() {
        let mut t: Vec<f64> = r.iter().map(|x| x[i].0).collect();
        t.sort_by(f64::total_cmp);
        let at = |q: f64| t[((t.len() - 1) as f64 * q) as usize];
        println!("{}: {} moves mean {:.0} ms, 50% {:.0}, 90% {:.0}, 99% {:.0}, longest {:.0}, other moves {}", a[4 + i], t.len(), t.iter().sum::<f64>() / t.len() as f64, at(0.5), at(0.9), at(0.99), at(1.0), r.iter().filter(|x| x[i].1 != x[0].1).count());
    }
}
