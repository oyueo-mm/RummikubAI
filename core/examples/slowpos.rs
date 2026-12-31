use rummi::{game::*, policy::*, rival::*};
fn main() {
    let b = std::fs::read("/tmp/verify/pos.bin").unwrap();
    for k in std::env::args().skip(1) {
        let k: usize = k.parse().unwrap(); let b = &b[k * 171..k * 171 + 171]; let x = &b[163..];
        let mut o = Obs { hand: b[4..57].try_into().unwrap(), table: b[57..110].try_into().unwrap(), opp_n: 0, bag_n: 0, opened: x[1] == 1, opp_opened: x[2] == 1, passes: x[3], streak: x[4], opp_streak: x[5] };
        o.opp_n = total(&o.unseen()) as u8;
        eprintln!("== {k} hands {} {} points {} {}", total(&o.hand), o.opp_n, penalty(&o.hand), penalty(&o.unseen()));
        let t = std::time::Instant::now();
        let (m, v) = Rival::shipped().judge(&mut Agent::new(), None, &o);
        eprintln!("laid {} {v:?} {}ms", m.map_or(0, |m| total(&m)), t.elapsed().as_millis());
    }
}
