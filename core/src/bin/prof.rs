use rummi::{game::*, solver::*};
fn main() {
    let mut s = Solver::new(); let mut a = vec![];
    for seed in 0..60 { let mut g = Game::new(seed); while !g.finished { let o = g.obs(); let m = greedy(&mut s, &o);
        if o.opened { let t = std::time::Instant::now(); greedy(&mut s, &o); let e = t.elapsed().as_secs_f64() * 1e6; let (n, d, k) = s.stats(); a.push((e, n, d, k, total(&o.table), o.table[JOKER] + o.hand[JOKER], total(&o.hand))); }
        g.play(m.as_ref()); } }
    a.sort_by(|x, y| x.0.total_cmp(&y.0));
    for q in [10, 30, 50, 70, 80, 90, 95, 99] { println!("{q}% {:?}", a[a.len() * q / 100]); }
    for j in 0..3 { let v: Vec<_> = a.iter().filter(|x| x.5 == j).collect(); println!("jokers {j}: n {} mean {:.1}us nodes {:.0}", v.len(), v.iter().map(|x| x.0).sum::<f64>() / v.len() as f64, v.iter().map(|x| x.1 as f64).sum::<f64>() / v.len() as f64); }
}
