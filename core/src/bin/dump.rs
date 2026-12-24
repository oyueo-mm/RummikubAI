//! Labelled positions for offline network comparisons: dump OUT GAMES START_SEED [WEIGHTS]
//! Each record is REC bytes: hand[53] table[53] opp_n bag_n opened opp_opened passes opp_streak left
//! singles[8, little endian] won(0/1/2 = loss/draw/win) mover's style (0 net, 1 patient, 2 hoarder)
//! game[4, little endian]. Positions are afterstates of the player who just moved, public information only.
use rummi::{game::*, net::Net, policy::*, rng::Rng, solver::{Counts, NT}};
use std::sync::{atomic::{AtomicU64, Ordering::Relaxed}, Mutex};
const REC: usize = 2 * NT + 7 + 8 + 2 + 4;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (games, start): (u64, u64) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let net = Net::load(a.get(4).map_or("weights/value.bin", |s| s));
    let next = AtomicU64::new(0);
    let out = Mutex::new(Vec::<u8>::new());
    std::thread::scope(|s| for _ in 0..std::thread::available_parallelism().unwrap().get() { s.spawn(|| {
        let mut ag = Agent::new();
        loop {
            let k = next.fetch_add(1, Relaxed);
            if k >= games { break; }
            let mut g = Game::new(start + k);
            let mut r = Rng::new((start + k) ^ 0xD0_3B);
            // Half of the seats are the network, a quarter each of the two waiting bots.
            let style: [u8; 2] = std::array::from_fn(|_| [0, 0, 1, 2][r.below(4)]);
            let mut recs: Vec<(usize, Vec<u8>)> = vec![];
            while !g.finished && g.turn < 250 {
                let o = g.obs();
                let p = g.active;
                let mv: Option<Counts> = if r.f32() < 0.05 {
                    candidates(&mut ag.solver, &o, &mut ag.cands);
                    ag.cands.get(r.below(ag.cands.len() + 1)).copied()
                } else { match style[p] { 0 => ag.choose(&net, &o), 1 => patient(&mut ag.solver, &o), _ => hoarder(&mut ag.solver, &o) } };
                g.play(mv.as_ref());
                if g.finished { break; }
                g.active = p;
                let mut a = g.obs();
                g.active = 1 - p;
                a.opened = g.opened[p];
                let left = ag.left(&a);
                let mut b = Vec::with_capacity(REC);
                b.extend(a.hand);
                b.extend(a.table);
                b.extend([a.opp_n, a.bag_n, a.opened as u8, a.opp_opened as u8, a.passes, a.opp_streak, left as u8]);
                b.extend(ag.solver.playable_singles(&a.table).to_le_bytes());
                recs.push((p, b));
            }
            if !g.finished { continue; }
            let mut all = vec![];
            for (p, b) in recs { all.extend(b); all.extend([(g.score(p) * 2.0) as u8, style[p]]); all.extend((k as u32).to_le_bytes()); }
            out.lock().unwrap().extend(all);
        }
    }); });
    let v = out.into_inner().unwrap();
    std::fs::write(&a[1], &v).unwrap();
    println!("{games} games, {} positions of {REC} bytes", v.len() / REC);
}
