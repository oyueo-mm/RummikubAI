//! Positions from a file (id,mine,theirs,pm,pt,passed,known,..,hand,foe) solved one by one, as `prove8.cpp` does: solve FILE WORK [PART OF]
//! Prints id, smaller hand, answer, ms, work, and what making the two diagrams alone takes (ms, work, arcs).
use rummi::{block::*, proof::*, solver::*};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n = |i: usize, d: usize| a.get(i).map_or(d, |x| x.parse().unwrap());
    let (work, part, of) = (n(2, 0), n(3, 0), n(4, 1));
    for (_, l) in std::fs::read_to_string(&a[1]).unwrap().lines().skip(1).enumerate().filter(|x| x.0 % of == part) {
        let f: Vec<&str> = l.split(',').collect();
        let t = |h: &str| h.split_whitespace().fold([0u8; NT], |mut c, t| { c[if t == "J" { JOKER } else { "ABCD".find(&t[..1]).unwrap() * 13 + t[1..].parse::<usize>().unwrap() - 1 }] += 1; c });
        let (h, u) = (t(f[f.len() - 2]), t(f[f.len() - 1]));
        let now = std::time::Instant::now();
        let mut p = Prover::new(work);
        let w = p.force(&h, &u, f[5] == "1", Goal::Win);
        let mut used = work - p.budget;
        p.budget = work;
        let d = if matches!(w, Some(Some(_))) { w } else { p.force(&h, &u, f[5] == "1", Goal::Draw) };
        used += work - p.budget;
        let ms = now.elapsed().as_secs_f64() * 1e3;
        let x = match (w, d) { (Some(Some(_)), _) => "win", (_, Some(None)) => "loss", (Some(None), Some(Some(_))) => "draw", (None, Some(Some(_))) => "draw_or_win", (Some(None), None) => "draw_or_loss", _ => "open" };
        let mut bars = String::new();
        for c in [h, u] {
            let b: Bits = (0..NT).fold(0, |a, t| a | ((1u128 << c[t]) - 1) << if t == JOKER { 104 } else { 8 * (t % 13) + 2 * (t / 13) });
            let (mut room, now) = (200_000_000, std::time::Instant::now());
            let x = if std::env::var("BARS").is_ok() { Bar::new(b, &mut room) } else { None };
            bars += &format!(",{:.1},{},{}", now.elapsed().as_secs_f64() * 1e3, 200_000_000 - room, x.map_or(-1, |x| x.arcs.iter().map(|a| a.len() as i64).sum()));
        }
        println!("{},{},{x},{ms:.1},{used}{bars}", f[0], h.iter().sum::<u8>().min(u.iter().sum()));
    }
}
