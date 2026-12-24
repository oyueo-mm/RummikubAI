//! Micro-benchmark of the solver on self-play positions.
use rummi::{game::*, solver::*};
use std::time::Instant;
fn main() {
    let mut s = Solver::new();
    let (mut tables, mut obs) = (vec![], vec![]);
    for seed in 0..100 { let mut g = Game::new(seed); while !g.finished { let o = g.obs(); let m = greedy(&mut s, &o); if o.opened { obs.push(o); } tables.push(g.table); g.play(m.as_ref()); } }
    let big = tables.iter().filter(|t| t[JOKER] > 0).count(); println!("tables {} with jokers {}", tables.len(), big);
    let t = Instant::now(); let mut x = 0u32;
    for a in &tables { x += s.playable_singles(a).count_ones(); }
    println!("singles {:.1} us (avg {:.1} types)", t.elapsed().as_secs_f64() * 1e6 / tables.len() as f64, x as f64 / tables.len() as f64);
    let t = Instant::now(); let mut x = 0;
    for o in &obs { x += greedy(&mut s, o).map_or(0, |m| total(&m)); }
    println!("greedy {:.1} us ({x})", t.elapsed().as_secs_f64() * 1e6 / obs.len() as f64);
    let t = Instant::now(); let mut x = 0; let mut c = vec![];
    for o in &obs { candidates(&mut s, o, &mut c); x += c.len(); }
    println!("candidates {:.1} us (avg {:.1})", t.elapsed().as_secs_f64() * 1e6 / obs.len() as f64, x as f64 / obs.len() as f64);
    // Profile of network play, where tiles are held back and the choice is wider.
    if let Some(p) = std::env::args().nth(1) {
        let net = rummi::net::Net::load(&p); let mut ag = rummi::policy::Agent::new(); let mut v = vec![];
        for seed in 0..30 { let mut g = Game::new(seed); while !g.finished && g.turn < 250 { let o = g.obs(); let m = ag.choose(&net, &o); v.push((o, ag.cands.len())); g.play(m.as_ref()); } }
        let mut hist = [0; 8]; for x in &v { hist[(x.1 + 3) / 4 % 8] += 1; }
        println!("moves {} avg cands {:.2} hist/4 {:?}", v.len(), v.iter().map(|x| x.1).sum::<usize>() as f64 / v.len() as f64, hist);
        let t = Instant::now(); for (o, _) in &v { ag.evaluate(&net, o); } println!("evaluate {:.0} us", t.elapsed().as_secs_f64() * 1e6 / v.len() as f64);
        let t = Instant::now(); for (o, _) in &v { candidates(&mut s, o, &mut c); } println!("candidates {:.0} us", t.elapsed().as_secs_f64() * 1e6 / v.len() as f64);
        let t = Instant::now(); for (o, _) in v.iter().filter(|x| !x.0.opened) { candidates(&mut s, o, &mut c); } println!("unopened {:.0} us (n={})", t.elapsed().as_secs_f64() * 1e6 / v.iter().filter(|x| !x.0.opened).count() as f64, v.iter().filter(|x| !x.0.opened).count());
    }
}
