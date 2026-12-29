//! Checks on positions from games of the shipped AI with itself. Usage:
//!   probe play NET GAMES SEED OUT      stores every turn (both hands, so for analysis only)
//!   probe blocks NET IN EVERY          empty bag: who has fewer points with a hand that still blocks, by `candidates` and by `sheds`
//!   probe wide NET IN EVERY K1 K2      empty bag: 4 moves with K1 against K2 replies
//!   probe race NET IN EVERY            empty bag: points, fewest blocking points of both and the network's value, to fit against the result
//!   probe proof NET IN EVERY BUDGET [LIST [LOW HIGH]]  empty bag: what `proof` settles within BUDGET solver calls, and what its rules cut;
//!                                      LOW and HIGH bound the tiles in the smaller hand
//!   probe small NET IN TILES LIST      the same against playing everything out, where both hands have at most TILES
//!   probe errors NET IN TILES LIST     exact values of all positions where both hands have at most TILES, to find moves that gave some away
//!   probe time NET IN EVERY            how long the shipped AI takes; the check is the sum of its values
//!   probe gaps NET IN                  moves that `candidates` leaves out: which stop an exit nothing else stops
//!   probe risk NET IN EVERY WORLDS     bag not empty: value and risk of the followed moves, from 64 hands and from WORLDS
//!   probe odds NET IN EVERY WORLDS     the same moves as input for GPT's exact counter
//!   probe locks NET IN KINDS [LIST]    which legal moves stop the opponent from going out at once, over every hand that can be kept (when there
//!                                      are at most 2^KINDS), against the moves that the AI looks at; LIST: blocking hands of up to 9 tiles
use rummi::{proof::*, endgame::*, game::*, net::Net, policy::*, rng::Rng, solver::{Counts, Solver, NT}};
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
/// The hands in a list of lists of tiles, whatever they are grouped by.
fn read(file: &str) -> Vec<Counts> {
    std::fs::read_to_string(file).unwrap().split('[').filter_map(|r| {
        let mut x = [0u8; NT];
        for t in r.split(']').next().unwrap().split(',').filter_map(|t| t.parse::<usize>().ok()) { x[t] += 1; }
        (total(&x) > 0).then_some(x)
    }).collect()
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let net = Net::load(&a[2]);
    if a[1] == "play" { return play(&net, a[3].parse().unwrap(), a[4].parse().unwrap(), &a[5]); }
    let v = if a[1] == "solve" { vec![] } else { load(&a[3]) };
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
        "small" => {
            let most = num(4);
            let e: Vec<Pos> = v.into_iter().filter(|p| p.o.bag_n == 0 && p.o.opened && p.o.opp_opened && total(&p.o.hand).max(total(&p.foe)) <= most).collect();
            let list = std::sync::Arc::new(Blockers::new(&read(&a[5])));
            for l in each(&e, |_, _, p| {
                let mut out = format!("S {} {} {}", p.game, total(&p.o.hand), total(&p.foe));
                let mut x = 0;
                for cut in [1, 2] {
                    let mut f = Full::new(cut);
                    let y = f.value(&p.o.hand, &p.foe, p.o.passes > 0);
                    assert!(cut == 1 || x == y);
                    x = y;
                    out += &format!(" {} {}", f.states.len(), f.checks);
                }
                let mut q = Prover::new(20_000_000);
                q.list = Some(list.clone());
                let t = std::time::Instant::now();
                let (w, d) = (q.force(&p.o.hand, &p.foe, p.o.passes > 0, Goal::Win), q.force(&p.o.hand, &p.foe, p.o.passes > 0, Goal::Draw));
                if let Some(w) = w { assert_eq!(w.is_some(), x == 1); }
                if let Some(d) = d { assert_eq!(d.is_some(), x >= 0); }
                out + &format!(" {x} {} {} {}", w.is_some(), d.is_some(), t.elapsed().as_micros())
            }) { println!("{l}"); }
        }
        "errors" => {
            // Consecutive turns with the exact value of each for the player to move.
            let most = num(4);
            let e: Vec<(usize, Pos)> = v.into_iter().enumerate().filter(|(_, p)| p.o.bag_n == 0 && p.o.opened && p.o.opp_opened && total(&p.o.hand).max(total(&p.foe)) <= most).collect();
            let list = std::sync::Arc::new(Blockers::new(&read(&a[5])));
            for l in each(&e, |_, _, (i, p)| {
                let t = std::time::Instant::now();
                let mut f = Full::new(2);
                f.p.list = Some(list.clone());
                let x = f.value(&p.o.hand, &p.foe, p.o.passes > 0);
                format!("E {i} {} {} {} {x} {} {} {}", p.game, total(&p.o.hand), total(&p.foe), p.score, f.states.len(), t.elapsed().as_millis())
            }) { println!("{l}"); }
        }
        "time" => {
            // One thread, so that nothing else disturbs the clock.
            let mut ag = Agent::new();
            let mut t = std::collections::BTreeMap::<(&str, &str), Vec<f64>>::new();
            let mut sum = 0.0;
            for p in v.iter().step_by(num(4)) {
                let o = &p.o;
                let part = if o.bag_n == 0 { "empty bag" } else if o.opened && o.opp_opened { "both opened" } else { "before" };
                let mut clock = |name, f: &mut dyn FnMut(&mut Agent) -> f32| { let c = std::time::Instant::now(); sum += f(&mut ag) as f64; t.entry((part, name)).or_default().push(c.elapsed().as_secs_f64() * 1e3); };
                if o.bag_n > 0 {
                    clock("evaluate", &mut |ag| ag.evaluate(&net, o)[0]);
                    clock("whole move", &mut |ag| ag.choose_safe(&net, o, 64, 8, &mut Rng::new(1)).1);
                } else {
                    clock("whole move", &mut |ag| play_out(ag, &net, o, 8).1);
                    clock("with proofs", &mut |ag| { ag.work = DEEP_WORK; let v = proven(ag, &net, o, &[5, 2], 3_000_000).1; ag.work = WORK; v });
                }
            }
            for ((a, b), mut x) in t { x.sort_by(f64::total_cmp); println!("{a}, {b}: {} turns, mean {:.1} ms, median {:.1}, longest {:.0}", x.len(), x.iter().sum::<f64>() / x.len() as f64, x[x.len() / 2], x[x.len() - 1]); }
            println!("check {sum:.6}");
        }
        "proof" => {
            // The move that was made: what the mover's hand lost until the next turn.
            let e: Vec<(Pos, Counts)> = v.windows(2).filter(|w| w[0].game == w[1].game).map(|w| (w[0].clone(), w[1].foe))
                .filter(|(p, _)| p.o.bag_n == 0 && p.o.opened && p.o.opp_opened)
                .filter(|(p, _)| a.len() < 9 || (num(7)..=num(8)).contains(&total(&p.o.hand).min(total(&p.foe)))).step_by(num(4)).collect();
            let list = a.get(6).filter(|f| f.len() > 1).map(|f| std::sync::Arc::new(Blockers::new(&read(f))));
            let r = each(&e, |ag, _, (p, next)| {
                let (o, foe) = (&p.o, &p.foe);
                let mut q = Prover::new(0);
                q.list = list.clone();
                let out = !q.blocks(foe);
                let mut cut = [0usize; 6]; // moves: all, lose at once, block but not below, left; hands kept of up to 9 tiles, up to 16 points
                if !out {
                    let mut c = vec![];
                    candidates(&mut ag.solver, o, &mut c);
                    sheds(&mut ag.solver, o, &mut c);
                    for m in &c {
                        let k = after_play(o, m).hand;
                        cut[0] += 1;
                        cut[if !q.blocks(&k) { 1 } else if penalty(&k) > penalty(foe) { 2 } else { 3 }] += 1;
                        cut[4] += (total(&k) <= 9) as usize;
                        cut[5] += (penalty(&k) <= 16) as usize;
                    }
                }
                let t = std::time::Instant::now();
                q.budget = num(5);
                let win = q.force(&o.hand, foe, o.passes > 0, Goal::Win);
                let a = num(5) - q.budget;
                q.budget = num(5);
                let draw = if matches!(win, Some(Some(_))) { win } else { q.force(&o.hand, foe, o.passes > 0, Goal::Draw) };
                let time = t.elapsed().as_micros() as usize;
                // -1 lost, 0 draw, 1 won, 2 at least a draw, -2 at most a draw, 9 open
                let f = |w: Option<Option<Way>>, d: Option<Option<Way>>| match (w, d) { (Some(Some(_)), _) => 1, (_, Some(None)) => -1, (Some(None), Some(Some(_))) => 0, (None, Some(Some(_))) => 2, (Some(None), None) => -2, _ => 9 };
                let x = f(win, draw);
                // What the move that was made left, for the opponent.
                let y = if out || x == 9 { 9 } else {
                    q.budget = num(5);
                    let pass = *next == o.hand;
                    let w = q.force(foe, next, pass, Goal::Win);
                    q.budget = num(5);
                    let d = q.force(foe, next, pass, Goal::Draw);
                    f(w, d)
                };
                format!("P {} {} {} {} {} {} {x} {y} {} {a} {time} {}", p.game, total(&o.hand), total(foe), penalty(&o.hand), penalty(foe), out as u8, p.score, cut.map(|x| x.to_string()).join(" "))
            });
            for l in r { println!("{l}"); }
            let near = v.iter().filter(|p| p.o.bag_n > 0 && p.o.opp_opened && total(&p.o.hand) + p.o.bag_n as usize <= 9).count();
            println!("turns with tiles in the bag where our hand and the bag have at most 9: {near} of {}", v.iter().filter(|p| p.o.bag_n > 0).count());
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
        "risk" => {
            // Bag not empty: the followed moves with their value and the chance that the opponent goes out next, from WORLDS hands.
            let e: Vec<Pos> = v.iter().filter(|p| p.o.bag_n > 0 && p.o.opened && p.o.opp_opened).step_by(num(4)).cloned().collect();
            let worlds: usize = num(5);
            let r = each(&e, |ag, k, p| {
                let v = ag.evaluate(&net, &p.o);
                if v[0] >= 2.0 || v.len() == 1 { return String::new(); }
                let mut line = format!("K {} {} {}", p.game, p.o.bag_n, p.score);
                // Few hands as the AI takes them, then many.
                for (n, seed) in [(64, 1), (worlds, 2)] {
                    for (i, x) in ag.weigh_safe(&net, &p.o, n, 8, &mut Rng::new(seed * 1000 + k as u64)) { line += &format!(" {i}:{:.5}:{:.5}", v[i], 1.0 - x / v[i].max(1e-9)); }
                    line += " |";
                }
                line
            });
            for l in r { if !l.is_empty() { println!("{l}"); } }
        }
        "solve" => {
            // One by one, on one core: hands from GPT's question (IN: positions.csv) with the budget EVERY.
            let t = |x: &str| x.split_whitespace().fold([0u8; NT], |mut c, t| { c[if t == "J" { rummi::solver::JOKER } else { "ABCD".find(&t[..1]).unwrap() * 13 + t[1..].parse::<usize>().unwrap() - 1 }] += 1; c });
            let rows: Vec<Vec<String>> = std::fs::read_to_string(&a[3]).unwrap().lines().skip(1).map(|l| l.split(',').map(|x| x.to_string()).collect()).collect();
            for f in rows.iter().filter(|f| a.get(5).map_or(true, |x| x == &f[0])) {
                let (h, u) = (t(&f[9]), t(&f[10]));
                let mut p = Prover::new(num(4));
                let now = std::time::Instant::now();
                let w = p.force(&h, &u, f[5] == "1", Goal::Win);
                let used = num(4) - p.budget;
                p.budget = num(4);
                let d = if matches!(w, Some(Some(_))) { w } else { p.force(&h, &u, f[5] == "1", Goal::Draw) };
                let x = match (w, d) { (Some(Some(_)), _) => "win", (_, Some(None)) => "loss", (Some(None), Some(Some(_))) => "draw", (None, Some(Some(_))) => "draw_or_win", (Some(None), None) => "draw_or_loss", _ => "open" };
                println!("{} {}/{} {} {} {:.0}ms work {used} {}", f[0], f[1], f[2], f[6], x, now.elapsed().as_secs_f64() * 1e3, num(4) - p.budget);
            }
        }
        "odds" => {
            // Bag not empty, both opened: the followed moves as input for GPT's exact exit counter (stdout), and what we count ourselves (stderr).
            let e: Vec<Pos> = v.iter().filter(|p| p.o.bag_n > 0 && p.o.opened && p.o.opp_opened).step_by(num(4)).cloned().collect();
            let worlds: usize = num(5);
            let show = |c: &Counts| (0..NT).flat_map(|t| std::iter::repeat(if t == rummi::solver::JOKER { "J".into() } else { format!("{}{}", ["A", "B", "C", "D"][t / 13], t % 13 + 1) }).take(c[t] as usize)).collect::<Vec<String>>().join(" ");
            let r = each(&e, |ag, k, p| {
                let v = ag.evaluate(&net, &p.o);
                if v[0] >= 2.0 || v.len() == 1 { return Default::default(); }
                let t = std::time::Instant::now();
                let few = ag.weigh_safe(&net, &p.o, 64, 8, &mut Rng::new(1000 + k as u64));
                let took = t.elapsed().as_secs_f64() * 1e3;
                let t = std::time::Instant::now();
                ag.evaluate(&net, &p.o);
                let base = t.elapsed().as_secs_f64() * 1e3;
                let many = ag.weigh_safe(&net, &p.o, worlds, 8, &mut Rng::new(2000 + k as u64));
                let (mut a, mut b) = (String::new(), format!("T {k} {base:.3} {took:.3}\n"));
                for (x, y) in few.iter().zip(&many) {
                    let table = ag.cands.get(x.0).map_or(p.o.table, |m| after_play(&p.o, m).table);
                    a += &format!("{k}_{} {} {} | {}\n", x.0, p.o.opp_n, if total(&table) == 0 { "-".into() } else { show(&table) }, show(&p.o.unseen()));
                    b += &format!("R {k}_{} {} {} {:.6} {:.6} {:.6}\n", x.0, p.game, p.o.bag_n, v[x.0], 1.0 - x.1 / v[x.0].max(1e-9), 1.0 - y.1 / v[x.0].max(1e-9));
                }
                (a, b)
            });
            for (a, b) in r { print!("{a}"); eprint!("{b}"); }
        }
        "locks" => {
            // One line for each turn in which both have opened and the mover cannot go out. Bag not empty: judged with the real hands, which the mover does not see.
            let e: Vec<(Pos, Option<Obs>)> = (0..v.len()).filter(|&i| v[i].o.opened && v[i].o.opp_opened)
                .map(|i| (v[i].clone(), v.get(i + 1).filter(|n| n.game == v[i].game).map(|n| n.o.clone()))).collect();
            let list: Vec<Counts> = a.get(5).map_or(vec![], |f| read(f));
            let list = (!list.is_empty()).then(|| Blockers::new(&list));
            let r = each(&e, |ag, _, (p, next)| {
                let o = &p.o;
                let bag: Counts = { let u = o.unseen(); std::array::from_fn(|t| u[t] - p.foe[t]) };
                let s = &mut ag.solver;
                let full = |off: Counts| -> Counts { std::array::from_fn(|t| 2 - off[t]) };
                // Whether the opponent cannot go out when we keep `r`.
                let stops = |s: &mut Solver, r: &Counts| { let off = std::array::from_fn(|t| r[t] + bag[t]); !surely_goes_out(&off, 0) && !s.fits(&full(off)) };
                let out = s.fits(&std::array::from_fn(|t| o.table[t] + o.hand[t]));
                if out { return String::new(); }
                let kept = |c: &[Counts]| -> Vec<Counts> { c.iter().map(|m| std::array::from_fn(|t| o.hand[t] - m[t])).collect() };
                let mut c = vec![];
                candidates(s, o, &mut c);
                let first = kept(&c);
                if o.bag_n == 0 { sheds(s, o, &mut c); }
                let web = kept(&c); // what the web AI looks at
                more_candidates(s, o, &mut c);
                let wide = kept(&c);
                let sure = |s: &mut Solver, k: &[Counts]| -> Vec<Counts> { k.iter().filter(|r| stops(s, r)).copied().collect() };
                let safe = [sure(s, &first), sure(s, &web), sure(s, &wide)];
                // Not placing: a second pass in a row is counted out, anything else must stop the opponent like a placement.
                let stay = if ends_by_passing(o) { penalty(&o.hand) <= penalty(&p.foe) } else { stops(s, &o.hand) };
                let parts = (0..NT).try_fold(1usize, |n, t| n.checked_mul(o.hand[t] as usize + 1)).unwrap_or(usize::MAX);
                let (mut n, mut legal, mut least) = (0usize, 0usize, o.hand);
                // Always where nothing that the AI looks at is a defence, unless there are too many.
                let all = parts <= 1 << num(4) || !stay && safe[2].is_empty() && parts <= 1 << 26;
                if all {
                    let mut r = [0u8; NT];
                    let mut kept: std::collections::HashSet<Counts> = Default::default();
                    let kinds: Vec<usize> = (0..NT).filter(|&t| o.hand[t] > 0).collect();
                    'all: loop {
                        let mut i = 0;
                        loop { if i == kinds.len() { break 'all; } let t = kinds[i]; if r[t] < o.hand[t] { r[t] += 1; break; } r[t] = 0; i += 1; }
                        if r == o.hand { continue; }
                        if stops(s, &r) {
                            n += 1; // blocks, legal or not
                            if s.fits(&std::array::from_fn(|t| o.table[t] + o.hand[t] - r[t])) { legal += 1; kept.insert(r); for t in 0..NT { least[t] = least[t].min(r[t]); } }
                        }
                    }
                    assert!(safe[2].iter().all(|r| kept.contains(r)));
                }
                // Tiles that every move that is not lost at once keeps; not placing keeps them all.
                let must = if all && (legal > 0 || stay) { total(&least) as i32 } else { -1 };
                let made = next.as_ref().map_or(9, |n| { let u = n.unseen(); (!surely_goes_out(&u, 0) && !s.fits(&full(u))) as u8 }); // 9: last turn
                // When the move that was made lost at once: what `proof` says of the position. 1 won, 0 draw at least, -1 lost, 9 open or not asked.
                let worth = if made != 0 || o.bag_n > 0 { 9 } else {
                    let ask = |g| Prover::new(10_000_000).force(&o.hand, &p.foe, o.passes > 0, g);
                    match (ask(Goal::Win), ask(Goal::Draw)) { (Some(Some(_)), _) => 1, (_, Some(Some(_))) => 0, (_, Some(None)) => -1, _ => 9 }
                };
                let core = list.as_ref().map_or(9, |l| l.within(&o.hand) as u8);
                format!("L {} {} {} {} {} {} {} {} {} {} {} {} {n} {legal} {must} {made} {core} {worth}", p.game, o.bag_n, total(&o.hand), total(&p.foe), parts, first.len(), web.len(), wide.len(), safe[0].len(), safe[1].len(), safe[2].len(), stay as u8)
            });
            for l in r { if !l.is_empty() { println!("{l}"); } }
        }
        _ => panic!("unknown"),
    }
}
