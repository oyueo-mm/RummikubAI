//! Checks on positions from games of the shipped AI with itself. Usage:
//!   probe play NET GAMES SEED OUT      stores every turn (both hands, so for analysis only)
//!   probe blocks NET IN EVERY          empty bag: who has fewer points with a hand that still blocks, by `candidates` and by `sheds`
//!   probe wide NET IN EVERY K1 K2      empty bag: 4 moves with K1 against K2 replies
//!   probe race NET IN EVERY            empty bag: points, fewest blocking points of both and the network's value, to fit against the result
//!   probe gaps NET IN                  moves that `candidates` leaves out: which stop an exit nothing else stops
use rummi::{endgame::*, game::*, net::Net, policy::*, rng::Rng, solver::{Counts, NT}};
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};
const REC: usize = 4 + 3 * NT + 8;

#[derive(Clone)]
struct Pos { game: u32, o: Obs, foe: Counts, score: f32 }
fn load(p: &str) -> Vec<Pos> {
    std::fs::read(p).unwrap().chunks(REC).map(|b| {
        let c = |i: usize| -> Counts { b[4 + i * NT..4 + (i + 1) * NT].try_into().unwrap() };
        let x = &b[4 + 3 * NT..];
        let foe = c(2);
        Pos { game: u32::from_le_bytes(b[..4].try_into().unwrap()), foe, score: x[6] as f32 / 2.0,
            o: Obs { hand: c(0), table: c(1), opp_n: total(&foe) as u8, bag_n: x[0], opened: x[1] > 0, opp_opened: x[2] > 0, passes: x[3], streak: x[4], opp_streak: x[5] } }
    }).collect()
}
/// Runs `f` over the items on all cores; results in no fixed order.
fn each<T: Sync, R: Send>(v: &[T], f: impl Fn(&mut Agent, usize, &T) -> R + Sync) -> Vec<R> {
    let (next, out) = (AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|s| for _ in 0..std::thread::available_parallelism().unwrap().get() { s.spawn(|| {
        let mut ag = Agent::new();
        loop { let k = next.fetch_add(1, Relaxed); if k >= v.len() { break; } let r = f(&mut ag, k, &v[k]); out.lock().unwrap().push(r); }
    }); });
    out.into_inner().unwrap()
}
fn play(net: &Net, games: usize, seed: u64, out: &str) {
    let ids: Vec<u64> = (0..games as u64).collect();
    let v = each(&ids, |ag, _, &k| {
        let mut g = Game::new(seed + k);
        let mut r = Rng::new((seed + k) * 2 + 77);
        let mut rec: Vec<(usize, Vec<u8>)> = vec![];
        while !g.finished && g.turn <= 250 {
            let (o, p) = (g.obs(), g.active);
            let mut b = (k as u32).to_le_bytes().to_vec();
            b.extend(o.hand); b.extend(o.table); b.extend(g.hand[1 - p]);
            b.extend([o.bag_n, o.opened as u8, o.opp_opened as u8, o.passes, o.streak, o.opp_streak]);
            rec.push((p, b));
            let mv = if o.bag_n == 0 { play_out(ag, net, &o, 8).0 } else { ag.choose_safe(net, &o, 64, 8, &mut r).0 };
            g.play(mv.as_ref());
        }
        rec.into_iter().flat_map(|(p, mut b)| { b.extend([(g.score(p) * 2.0) as u8, 0]); b }).collect::<Vec<u8>>()
    });
    let v = v.concat();
    std::fs::write(out, &v).unwrap();
    println!("{games} games, {} turns", v.len() / REC);
}
/// All placements of 1.. tiles, if the hand is small enough: every sub-multiset whose union with the table can be covered.
fn all_plays(ag: &mut Agent, o: &Obs) -> Vec<Counts> {
    let kinds: Vec<usize> = (0..NT).filter(|&t| o.hand[t] > 0).collect();
    let (mut out, mut m) = (vec![], [0u8; NT]);
    loop {
        let mut i = 0;
        while i < kinds.len() { let t = kinds[i]; if m[t] < o.hand[t] { m[t] += 1; break; } m[t] = 0; i += 1; }
        if i == kinds.len() { return out; }
        let all: Counts = std::array::from_fn(|t| o.table[t] + m[t]);
        if ag.solver.solve(&all, &[0; NT], &[1; NT], false).is_some() { out.push(m); }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[2]);
    if a[1] == "play" { return play(&net, a[3].parse().unwrap(), a[4].parse().unwrap(), &a[5]); }
    let v = load(&a[3]);
    let num = |i: usize| a[i].parse::<usize>().unwrap();
    match a[1].as_str() {
        "stats" => {
            let games = v.iter().map(|p| p.game).max().unwrap() + 1;
            let empty: std::collections::BTreeSet<u32> = v.iter().filter(|p| p.o.bag_n == 0).map(|p| p.game).collect();
            println!("games {games} turns {} reach empty bag {}", v.len(), empty.len());
            let e: Vec<&Pos> = v.iter().filter(|p| p.o.bag_n == 0).collect();
            let q = |mut x: Vec<usize>| { x.sort(); (x[x.len() / 10], x[x.len() / 2], x[x.len() * 9 / 10]) };
            println!("empty-bag turns {}, unopened mover {}, unopened foe {}, hand {:?} foe {:?}", e.len(), e.iter().filter(|p| !p.o.opened).count(), e.iter().filter(|p| !p.o.opp_opened).count(),
                q(e.iter().map(|p| total(&p.o.hand)).collect()), q(e.iter().map(|p| total(&p.foe)).collect()));
            let f: Vec<&Pos> = v.iter().filter(|p| p.o.bag_n > 0 && p.o.opened && p.o.opp_opened).collect();
            println!("both opened, bag left {}, hand {:?} foe {:?}", f.len(), q(f.iter().map(|p| total(&p.o.hand)).collect()), q(f.iter().map(|p| total(&p.foe)).collect()));
        }
        "blocks" => {
            let e: Vec<Pos> = v.into_iter().filter(|p| p.o.bag_n == 0 && p.o.opened && p.o.opp_opened).step_by(num(4)).collect();
            let r = each(&e, |ag, _, p| {
                let o = &p.o;
                candidates(&mut ag.solver, o, &mut ag.cands);
                let c = ag.cands.clone();
                let s = &mut ag.solver;
                let low = |s: &mut rummi::solver::Solver, m: &Counts| { let a = after_play(o, m); if goes_out(s, &a, &p.foe) { u32::MAX } else { penalty(&a.hand) } };
                let old = c.iter().map(|m| low(s, m)).min().unwrap_or(u32::MAX);
                let stay = low(s, &[0; NT]);
                let mut n = vec![];
                sheds(s, o, &mut n);
                let new = n.iter().map(|m| low(s, m)).min().unwrap_or(u32::MAX);
                (penalty(&p.foe), stay, old, new, p.score)
            });
            for (name, f) in [("ahead and blocking", 0), ("else, a candidate gets below", 1), ("else, only a shed gets below", 2), ("else, a shed still blocks", 3), ("else, a candidate blocks", 4), ("no block found", 5)] {
                let s: Vec<_> = r.iter().filter(|x| f == if x.1 < x.0 { 0 } else if x.2 < x.0 { 1 } else if x.3 < x.0 { 2 } else if x.3 < u32::MAX { 3 } else if x.2.min(x.1) < u32::MAX { 4 } else { 5 }).collect();
                println!("{name}: {} of {}, score {:.3}", s.len(), r.len(), s.iter().map(|x| x.4).sum::<f32>() / s.len().max(1) as f32);
            }
            let both: Vec<_> = r.iter().filter(|x| x.2 < u32::MAX && x.3 < u32::MAX).collect();
            println!("fewest blocking points: shed lower in {}, candidate lower in {}, mean {:.0} against {:.0}", both.iter().filter(|x| x.3 < x.2).count(), both.iter().filter(|x| x.2 < x.3).count(),
                both.iter().map(|x| x.3 as f32).sum::<f32>() / both.len() as f32, both.iter().map(|x| x.2 as f32).sum::<f32>() / both.len() as f32);
        }
        "race" => {
            let e: Vec<Pos> = v.into_iter().filter(|p| p.o.bag_n == 0 && p.o.opened && p.o.opp_opened).step_by(num(4)).collect();
            for l in each(&e, |ag, i, p| {
                let mut low = |o: &Obs| {
                    let mut c = vec![];
                    sheds(&mut ag.solver, o, &mut c);
                    let stay = if goes_out(&mut ag.solver, o, &o.unseen()) { 999 } else { penalty(&o.hand) };
                    c.iter().map(|m| penalty(&o.hand) - penalty(m)).min().unwrap_or(999).min(stay)
                };
                let (a, b) = (low(&p.o), low(&turned(&p.o, p.foe)));
                let x = look_ahead(ag, &net, &p.o, &[]).1;
                format!("R {} {} {} {} {} {} {} {x:.3} {}", i, p.game, penalty(&p.o.hand), penalty(&p.foe), a, b, p.o.passes, p.score)
            }) { println!("{l}"); }
        }
        "wide" => {
            let e: Vec<Pos> = v.into_iter().filter(|p| p.o.bag_n == 0 && p.o.opened && p.o.opp_opened).step_by(num(4)).collect();
            let (k1, k2) = (num(5), num(6));
            let r = each(&e, |ag, _, p| {
                ag.exact = true; ag.work = usize::MAX;
                let mut go = |k: usize| { let (m, x) = look_ahead(ag, &net, &p.o, &[4, k]); (m, x, std::mem::take(&mut ag.followed)) };
                let (a, b) = (go(k1), go(k2));
                let val = |f: &Vec<(Option<Counts>, f32)>, m: &Option<Counts>| f.iter().find(|x| x.0 == *m).map(|x| x.1);
                // What the wide look says about the narrow one's choice.
                let lost = if a.0 != b.0 { val(&b.2, &a.0).map(|x| b.1 - x) } else { Some(0.0) };
                let d: Vec<f32> = a.2.iter().filter_map(|(m, x)| val(&b.2, m).map(|y| x - y)).collect();
                (a.0 != b.0, lost, d, a.2.len())
            });
            let d: Vec<f32> = r.iter().flat_map(|x| x.2.clone()).collect();
            println!("{} positions with a choice of {}; other move {}, of these the wide look sees >.02 lost in {}, mean loss over all {:.4}", r.len(), r.iter().filter(|x| x.3 > 1).count(), r.iter().filter(|x| x.0).count(),
                r.iter().filter(|x| x.1.map_or(false, |l| l > 0.02)).count(), r.iter().filter_map(|x| x.1).sum::<f32>() / r.len() as f32);
            println!("moves {}: value falls by {:.4} on average, by more than .02 in {}, more than .1 in {}", d.len(), d.iter().sum::<f32>() / d.len() as f32, d.iter().filter(|x| **x > 0.02).count(), d.iter().filter(|x| **x > 0.1).count());
        }
        "gaps" => {
            for (name, lo, hi) in [("bag 0", 0, 0), ("bag 1-15", 1, 15), ("bag 16+", 16, 99)] {
                let e: Vec<Pos> = v.iter().filter(|p| p.o.bag_n >= lo && p.o.bag_n <= hi && p.o.opened && p.o.opp_opened).cloned().collect();
                let r = each(&e, |ag, _, p| {
                    candidates(&mut ag.solver, &p.o, &mut ag.cands);
                    let c = ag.cands.clone();
                    if c.first().map_or(false, |m| total(m) == total(&p.o.hand)) { return (0, 0, 0); }
                    let stops = |ag: &mut Agent, m: &Counts| !goes_out(&mut ag.solver, &after_play(&p.o, m), &p.foe);
                    let danger = goes_out(&mut ag.solver, &p.o, &p.foe);
                    if !danger { return (1, 0, 0); }
                    if c.iter().any(|m| stops(ag, m)) { return (2, 0, 0); }
                    let small: usize = (0..NT).filter(|&t| p.o.hand[t] > 0).map(|t| p.o.hand[t] as usize + 1).product();
                    if small > 1 << 17 { return (3, 0, 0); }
                    let all = all_plays(ag, &p.o);
                    (if all.iter().any(|m| stops(ag, m)) { 5 } else { 4 }, all.len(), c.len())
                });
                let n = |k: i32| r.iter().filter(|x| x.0 == k).count();
                println!("{name}: {} turns; we go out {}, foe cannot {}, a candidate stops it {}, nothing stops it {}, hand too big to tell {}, ONLY A MISSING MOVE STOPS IT {}", r.len(), n(0), n(1), n(2), n(4), n(3), n(5));
            }
        }
        _ => panic!("unknown"),
    }
}
