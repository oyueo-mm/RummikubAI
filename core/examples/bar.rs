use rummi::{block::*, solver::*};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    for l in std::fs::read_to_string(&a[1]).unwrap().lines().skip(1) {
        let f: Vec<&str> = l.split(',').collect();
        for h in [f[f.len() - 2], f[f.len() - 1]] {
            let c = h.split_whitespace().fold([0u8; NT], |mut c, t| { c[if t == "J" { JOKER } else { "ABCD".find(&t[..1]).unwrap() * 13 + t[1..].parse::<usize>().unwrap() - 1 }] += 1; c });
            let b: Bits = (0..NT).fold(0, |a, t| a | ((1u128 << c[t]) - 1) << if t == JOKER { 104 } else { 8 * (t % 13) + 2 * (t / 13) });
            let mut room = 40_000_000; let t = std::time::Instant::now();
            let x = Bar::new(b, &mut room);
            let ms = t.elapsed().as_secs_f64() * 1e3; let w = 40_000_000 - room;
            println!("{} tiles {} floor {:?} arcs {} {ms:.1} ms work {w} {:.0} ns", f[0], c.iter().sum::<u8>(), x.as_ref().map(|x| x.floor()), x.as_ref().map_or(0, |x| x.arcs.iter().map(|a| a.len()).sum::<usize>()), ms * 1e6 / w as f64);
        }
    }
}
