//! Checks on positions from games of the shipped AI with itself. Usage:
//!   probe play NET GAMES SEED OUT      stores every turn (both hands, so for analysis only)
//!   probe proof NET IN EVERY BUDGET [LIST [LOW HIGH]]  empty bag: what `proof` settles within BUDGET solver calls, and what its rules cut;
//!                                      LOW and HIGH bound the tiles in the smaller hand
//!   probe small NET IN TILES LIST      the same against playing everything out, where both hands have at most TILES
//!   probe errors NET IN TILES LIST     exact values of all positions where both hands have at most TILES, to find moves that gave some away
//!   probe time NET IN EVERY            how long the shipped AI takes; the check is the sum of its values
//!   probe pace NET IN EVERY AGENT..   empty bag: the time that each agent takes for the same positions
//!   probe risk NET IN EVERY WORLDS     bag not empty: value and risk of the followed moves, from 64 hands and from WORLDS
//!   probe odds NET IN EVERY WORLDS     the same moves as input for GPT's exact counter
use rummi::{proof::*, endgame::*, game::*, net::Net, player::Player, policy::*, rng::Rng, solver::{Counts, NT}};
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
        "pace" => {
            let kinds: Vec<Player> = a[5..].iter().map(|x| Player::parse(x)).collect();
            let e: Vec<&Pos> = v.iter().filter(|p| p.o.bag_n == 0 && p.o.opened && p.o.opp_opened).step_by(num(4)).collect();
            let r = each(&e, |_, k, p| (0..kinds.len()).map(|i| {
                let (i, mut ag) = ((i + k) % kinds.len(), Agent::new());
                let t = std::time::Instant::now();
                kinds[i].choose(&mut ag, &p.o, &[], &p.foe, &mut Rng::new(1));
                (i, t.elapsed().as_secs_f64() * 1e3)
            }).collect::<Vec<_>>());
            for i in 0..kinds.len() {
                let mut t: Vec<f64> = r.iter().map(|x| x.iter().find(|y| y.0 == i).unwrap().1).collect();
                t.sort_by(f64::total_cmp);
                let at = |q: f64| t[((t.len() - 1) as f64 * q) as usize];
                println!("{}: {} moves mean {:.0} ms, 50% {:.0}, 90% {:.0}, 99% {:.0}, longest {:.0}", a[5 + i], t.len(), t.iter().sum::<f64>() / t.len() as f64, at(0.5), at(0.9), at(0.99), at(1.0));
            }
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
                    clock("with proofs", &mut |ag| { ag.work = DEEP_WORK; let v = proven(ag, &net, o, &[5, 2], PROOF, EXTRA).1; ag.work = WORK; v });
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
        _ => panic!("unknown"),
    }
}
