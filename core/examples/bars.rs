//! What making the diagram of each hand takes: bars FILE PART OF MOST
use rummi::{block::*, solver::*};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n = |i: usize| a[i].parse::<usize>().unwrap();
    for (_, l) in std::fs::read_to_string(&a[1]).unwrap().lines().skip(1).enumerate().filter(|x| x.0 % n(3) == n(2)) {
        let f: Vec<&str> = l.split(',').collect();
        let worth = |h: &str| h.split_whitespace().map(|t| if t == "J" { 30 } else { t[1..].parse::<i32>().unwrap() }).sum::<i32>();
        let most = worth(f[f.len() - 2]).min(worth(f[f.len() - 1]));
        for h in &f[f.len() - 2..] {
            let c = h.split_whitespace().fold([0u8; NT], |mut c, t| { c[if t == "J" { JOKER } else { "ABCD".find(&t[..1]).unwrap() * 13 + t[1..].parse::<usize>().unwrap() - 1 }] += 1; c });
            let b: Bits = (0..NT).fold(0, |a, t| a | ((1u128 << c[t]) - 1) << if t == JOKER { 104 } else { 8 * (t % 13) + 2 * (t / 13) });
            if c.iter().sum::<u8>() as usize > n(4) { continue; }
            let (mut room, t) = (400_000_000, std::time::Instant::now());
            let x = Bar::new(b, most, &mut room);
            println!("{} n{} {:.1} ms work {} arcs {} floor {}", f[0], c.iter().sum::<u8>(), t.elapsed().as_secs_f64() * 1e3, 400_000_000 - room, x.as_ref().map_or(0, |x| x.arcs.iter().map(|a| a.len()).sum::<usize>()), x.map_or(-1, |x| x.floor()));
        }
    }
}
