//! Endgames alone, each AI on the same positions. `ends make A B PAIRS SEED FILE` plays pairs of games until the bag is empty and
//! keeps the positions (games that end before are only counted); `ends play FILE FROM COUNT B A1 A2 ...` lets each A finish them against B, from A's seat.
use rummi::{game::*, player::Player, policy::*, rng::Rng, search::*, solver::NT};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

fn many<T: Send>(n: usize, f: impl Fn(&mut Agent, usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let mut v: Vec<(usize, T)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..std::thread::available_parallelism().unwrap().get()).map(|_| s.spawn(|| {
            let (mut ag, mut out) = (Agent::new(), vec![]);
            loop { let k = next.fetch_add(1, Relaxed); if k >= n { return out; } out.push((k, f(&mut ag, k))); }
        })).collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}
fn digits(h: &[u8; NT]) -> String { h.iter().map(|x| x.to_string()).collect() }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a[1] == "make" {
        let ps = [Player::parse(&a[2]), Player::parse(&a[3])];
        let (pairs, seed): (usize, u64) = (a[4].parse().unwrap(), a[5].parse().unwrap());
        let v = many(2 * pairs, |ag, k| {
            let (seat, s) = (k % 2, seed + k as u64 / 2);
            let mut g = Game::new(s);
            let mut ev: [Vec<Draw>; 2] = Default::default();
            let mut r = Rng::new(s * 2 + seat as u64 + 77);
            while !g.finished && !g.bag.is_empty() {
                let mv = ps[g.active ^ seat].choose(ag, &g.obs(), &ev[1 - g.active], &g.hand[1 - g.active], &mut r);
                record(&mut ev[g.active], &g, mv.as_ref());
                g.play(mv.as_ref());
            }
            if g.finished { return Err(g.score(seat)); }
            Ok(format!("{s} {seat} {} {} {} {} {} {} {} {} {}", g.active, g.opened[0] as u8, g.opened[1] as u8, g.streak[0], g.streak[1], g.turn, digits(&g.table), digits(&g.hand[0]), digits(&g.hand[1])))
        });
        let kept: Vec<String> = v.iter().filter_map(|x| x.clone().ok()).collect();
        let over: Vec<f32> = v.iter().filter_map(|x| x.clone().err()).collect();
        std::fs::write(&a[6], kept.join("\n") + "\n").unwrap();
        println!("kept {} over before {} of which won {}", kept.len(), over.len(), over.iter().sum::<f32>());
        return;
    }
    let text = std::fs::read_to_string(&a[2]).unwrap();
    let (from, count): (usize, usize) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let lines: Vec<&str> = text.lines().skip(from).take(count).collect();
    let trace = std::env::var("TRACE").is_ok();
    let foe = Player::parse(&a[5]);
    let mut first: Vec<f32> = vec![];
    for name in &a[6..] {
        let me = Player::parse(name);
        let v = many(lines.len(), |ag, k| {
            let x: Vec<&str> = lines[k].split(' ').collect();
            let n = |i: usize| x[i].parse::<u64>().unwrap();
            let h = |i: usize| -> [u8; NT] { std::array::from_fn(|t| x[i].as_bytes()[t] - b'0') };
            let hand = [h(9), h(10)];
            let mut g = Game { table: h(8), hand, n: [total(&hand[0]) as u8, total(&hand[1]) as u8], opened: [n(3) == 1, n(4) == 1], bag: vec![], active: n(2) as usize, passes: 0, streak: [n(5) as u8, n(6) as u8], turn: n(7) as u32, past: vec![], finished: false, winner: None };
            let (seat, from) = (n(1) as usize, g.turn);
            let mut r = Rng::new(n(0) * 2 + seat as u64 + 77);
            let (mut time, mut most, mut moves, mut log) = (0f64, 0f64, 0u32, String::new());
            while !g.finished && g.turn < from + 200 {
                let mine = g.active == seat;
                let t0 = Instant::now();
                let mv = if mine { &me } else { &foe }.choose(ag, &g.obs(), &[], &g.hand[1 - g.active], &mut r);
                if mine { let t = t0.elapsed().as_secs_f64(); time += t; most = most.max(t); moves += 1; }
                if trace { log += &format!(" {}{}/{}:{}/{}{}", if mine { "ME" } else { "foe" }, total(&g.hand[g.active]), penalty(&g.hand[g.active]), total(&g.hand[1 - g.active]), penalty(&g.hand[1 - g.active]), mv.map_or(" pass;".into(), |m| format!(" lays {}/{};", total(&m), penalty(&m)))); }
                if trace && !mine && g.opened == [true; 2] && !ag.roll.lies(&g.hand[seat]) {
                    let want = ag.roll.rule(&g.hand[1 - seat], &g.hand[seat], rummi::roll::Style::Plain);
                    let d = |m: Option<[u8; NT]>| m.map_or((0, 0), |m| (total(&m), penalty(&m)));
                    log += if d(want) == d(mv) { " =" } else { " #" };
                }
                g.play(mv.as_ref());
            }
            let out = g.n.contains(&0);
            if trace { println!("{k} {} {}{log}", if out { "out" } else { "count" }, g.score(seat)); }
            (if g.finished { g.score(seat) } else { 0.5 }, out, time, most, moves)
        });
        let s: Vec<f32> = v.iter().map(|x| x.0).collect();
        let n = s.len() as f32;
        if first.is_empty() { first = s.clone(); }
        let d: Vec<f32> = s.iter().zip(&first).map(|(a, b)| a - b).collect();
        let m = d.iter().sum::<f32>() / n;
        let se = (d.iter().map(|x| (x - m).powi(2)).sum::<f32>() / (n - 1.0) / n).sqrt();
        println!("{:.2}% ({:+.2} ±{:.2}) by count won {} lost {} ms {:.0} longest {:.0}  {name}", 100.0 * s.iter().sum::<f32>() / n, 100.0 * m, 196.0 * se,
            v.iter().filter(|x| !x.1 && x.0 == 1.0).count(), v.iter().filter(|x| !x.1 && x.0 == 0.0).count(), 1e3 * v.iter().map(|x| x.2).sum::<f64>() / v.iter().map(|x| x.4).sum::<u32>() as f64, 1e3 * v.iter().map(|x| x.3).fold(0.0, f64::max));
    }
}
