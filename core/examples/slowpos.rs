//! Time of an empty-bag move on recorded positions (171 bytes each: 4 unused, hand, table, 53 unused, then at 163: opened, opponent opened,
//! passes and the two streaks after one unused byte). Usage: slowpos FILE FROM EVERY SECONDS KEYS...   (`web`: `endgame::proven` as shipped on 30 December)
use rummi::{endgame::*, game::*, net::Net, policy::*, rival::*};
use std::time::Instant;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (b, n) = (std::fs::read(&a[0]).unwrap(), |i: usize| a[i].parse::<usize>().unwrap());
    let net = Net::load("weights/value.bin");
    let start = Instant::now();
    let mut t = vec![vec![]; a.len() - 4];
    for k in (n(1)..b.len() / 171).step_by(n(2)) {
        if start.elapsed().as_secs() as usize > n(3) { break; }
        let b = &b[k * 171..k * 171 + 171];
        let x = &b[163..];
        let mut o = Obs { hand: b[4..57].try_into().unwrap(), table: b[57..110].try_into().unwrap(), opp_n: 0, bag_n: 0, opened: x[1] == 1, opp_opened: x[2] == 1, passes: x[3], streak: x[4], opp_streak: x[5], opp_ways: [0; 2] };
        o.opp_n = total(&o.unseen()) as u8;
        for (t, s) in t.iter_mut().zip(&a[4..]) {
            let mut ag = Agent::new();
            let t0 = Instant::now();
            if s == "web" { ag.work = DEEP_WORK; proven(&mut ag, &net, &o, &[5, 2], 1_000_000, 16_000_000); } else { Rival::parse(s).judge(&mut ag, Some(&net), &o); }
            t.push((t0.elapsed().as_secs_f64() * 1e3, k));
        }
    }
    for (t, s) in t.iter_mut().zip(&a[4..]) {
        t.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("{s}: {} positions, mean {:.0} ms, 90% {:.0}, 99% {:.0}, longest {:.0?}", t.len(), t.iter().map(|x| x.0).sum::<f64>() / t.len() as f64, t[t.len() * 9 / 10].0, t[t.len() * 99 / 100].0, &t[t.len().saturating_sub(3)..]);
    }
}
