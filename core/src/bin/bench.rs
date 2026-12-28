//! Measures how well an AI plays, by other means than counting wins. Agents are named as in arena.rs.
//!   bench sets END MID GAMES SEED BUDGET AGENT...   collects positions from games between random pairs of the agents: into END
//!                                      one position a game with an empty bag that is proven to be won, but not by going out at
//!                                      once; into MID one decision a game with the number of decisions it stands for
//!   bench end FILE BUDGET AGENT...     how often the agent's move keeps the proven win
//!   bench convert FILE DEFENDER AGENT...   score of the agent when it plays the proven wins on against DEFENDER; FILE#I/N as below
//!   bench mid FILE CACHE ROLLS PLAYER REFERENCE AGENT...   score that the agent's moves gain on those of REFERENCE, in % points a
//!                                      game: every move is played out ROLLS times by two copies of PLAYER from the real deal
//!                                      with a new order of the bag, the same orders for all moves of a position. CACHE keeps
//!                                      every move and score, so that a new agent only costs what is new. FILE#I/N does only
//!                                      every N-th position from I on: put the caches of all parts together, then run without #.
//!                                      With judge:NET as PLAYER nothing is played out: `review::judge` says what each move is worth
//!   bench luck A B PAIRS SEED JUDGE    arena whose result is corrected for the luck of every drawn tile, as the network JUDGE sees it
use rummi::{game::*, net::Net, player::Player, policy::*, proof::*, rng::Rng, search::{record, Draw}, solver::{Counts, NT}};
use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::sync::{atomic::{AtomicUsize, Ordering::Relaxed}, Mutex};
use std::time::Instant;

/// Runs `f` for 0..n on all cores; results in order.
fn each<R: Send>(n: usize, f: impl Fn(&mut Agent, usize) -> R + Sync) -> Vec<R> {
    let (next, out) = (AtomicUsize::new(0), Mutex::new(BTreeMap::new()));
    std::thread::scope(|s| for _ in 0..std::thread::available_parallelism().unwrap().get() { s.spawn(|| {
        let mut ag = Agent::new();
        loop { let k = next.fetch_add(1, Relaxed); if k >= n { break; } let r = f(&mut ag, k); out.lock().unwrap().insert(k, r); }
    }); });
    out.into_inner().unwrap().into_values().collect()
}

/// A position with the cards of both sides, for the player to move. `weight`: how many decisions of its game it stands for.
#[derive(Clone)]
struct Pos { o: Obs, foe: Counts, weight: u32 }
impl Pos {
    fn of(g: &Game) -> Self { Pos { o: g.obs(), foe: g.hand[1 - g.active], weight: 1 } }
    fn write(&self) -> String {
        let c = |x: &Counts| x.iter().map(|n| n.to_string()).collect::<String>();
        let o = &self.o;
        format!("{} {} {} {} {} {} {} {} {} {}\n", c(&o.hand), c(&o.table), c(&self.foe), o.bag_n, o.opened as u8, o.opp_opened as u8, o.passes, o.streak, o.opp_streak, self.weight)
    }
    fn read(file: &str) -> Vec<Self> {
        std::fs::read_to_string(file).unwrap().lines().map(|l| {
            let x: Vec<&str> = l.split(' ').collect();
            let c = |s: &str| -> Counts { std::array::from_fn(|i| s.as_bytes()[i] - b'0') };
            let n: Vec<u32> = x[3..].iter().map(|s| s.parse().unwrap()).collect();
            let foe = c(x[2]);
            Pos { o: Obs { hand: c(x[0]), table: c(x[1]), opp_n: total(&foe) as u8, bag_n: n[0] as u8, opened: n[1] > 0, opp_opened: n[2] > 0,
                passes: n[3] as u8, streak: n[4] as u8, opp_streak: n[5] as u8 }, foe, weight: n[6] }
        }).collect()
    }
    /// The game from here on; the player to move is player 0.
    fn game(&self, r: &mut Rng) -> Game {
        let o = &self.o;
        let mut bag: Vec<u8> = (0..NT).flat_map(|t| std::iter::repeat(t as u8).take((2 - o.hand[t] - o.table[t] - self.foe[t]) as usize)).collect();
        assert_eq!(bag.len(), o.bag_n as usize);
        r.shuffle(&mut bag);
        Game { table: o.table, hand: [o.hand, self.foe], n: [total(&o.hand) as u8, o.opp_n], opened: [o.opened, o.opp_opened], bag, active: 0,
            passes: o.passes, streak: [o.streak, o.opp_streak], turn: 1, finished: false, winner: None }
    }
}

/// Mean and 95% interval (half its width).
fn mean(v: &[f64]) -> (f64, f64) {
    let (n, m) = (v.len() as f64, v.iter().sum::<f64>() / v.len() as f64);
    (m, 1.96 * (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0) / n).sqrt())
}
fn left(o: &Obs, m: Option<&Counts>) -> Counts { m.map_or(o.hand, |m| std::array::from_fn(|t| o.hand[t] - m[t])) }

fn sets(a: &[String]) {
    let n = |i: usize| a[i].parse::<usize>().unwrap();
    let (games, seed, budget) = (n(2), n(3) as u64, n(4));
    let agents: Vec<Player> = a[5..].iter().map(|s| Player::parse(s)).collect();
    let r = each(games, |ag, k| {
        let mut r = Rng::new((seed + k as u64) * 2 + 1);
        let who = [&agents[r.below(agents.len())], &agents[r.below(agents.len())]];
        let mut g = Game::new(seed + k as u64);
        let mut ev: [Vec<Draw>; 2] = Default::default();
        let (mut end, mut mid) = (vec![], vec![]);
        while !g.finished && g.turn <= 250 {
            let (p, o) = (g.active, g.obs());
            candidates(&mut ag.solver, &o, &mut ag.cands);
            // Going out at once and turns without a choice are no decisions.
            if ag.cands.first().map_or(false, |m| total(m) < total(&o.hand)) {
                mid.push(Pos::of(&g));
                if o.bag_n == 0 && o.opened && o.opp_opened { end.push(Pos::of(&g)); }
            }
            let mv = if r.below(33) == 0 { candidates(&mut ag.solver, &o, &mut ag.cands); ag.cands.get(r.below(ag.cands.len() + 1)).copied() }
                else { who[p].choose(ag, &o, &ev[1 - p], &g.hand[1 - p], &mut r) };
            record(&mut ev[p], &g, mv.as_ref());
            g.play(mv.as_ref());
        }
        let weight = mid.len() as u32;
        let mid = (weight > 0).then(|| Pos { weight, ..mid.swap_remove(r.below(mid.len())) });
        r.shuffle(&mut end);
        let end = end.into_iter().find(|p| matches!(Prover::new(budget).force(&p.o.hand, &p.foe, p.o.passes > 0, Goal::Win), Some(Some(Way::Keep(_) | Way::Pass))));
        (end, mid)
    });
    let text = |v: Vec<Pos>| v.iter().map(Pos::write).collect::<String>();
    let (end, mid): (Vec<_>, Vec<_>) = r.into_iter().unzip();
    let (end, mid): (Vec<Pos>, Vec<Pos>) = (end.into_iter().flatten().collect(), mid.into_iter().flatten().collect());
    println!("{} proven ends, {} decisions, {:.1} decisions a game", end.len(), mid.len(), mid.iter().map(|p| p.weight).sum::<u32>() as f64 / games as f64);
    std::fs::write(&a[0], text(end)).unwrap();
    std::fs::write(&a[1], text(mid)).unwrap();
}

fn end(a: &[String]) {
    let (set, budget) = (Pos::read(&a[0]), a[1].parse::<usize>().unwrap());
    for name in &a[2..] {
        let p = Player::parse(name);
        // 1 kept, 0 given away, 2 not settled within the budget; and the seconds it took to move.
        let r = each(set.len(), |ag, k| {
            let (x, t) = (&set[k], Instant::now());
            let m = p.choose(ag, &x.o, &[], &x.foe, &mut Rng::new(k as u64));
            let t = t.elapsed().as_secs_f64();
            if m.is_none() && x.o.passes > 0 { return ((penalty(&x.o.hand) < penalty(&x.foe)) as u8, t); }
            let kept = match Prover::new(budget).force(&x.foe, &left(&x.o, m.as_ref()), m.is_none(), Goal::Draw) { Some(None) => 1, Some(_) => 0, None => 2 };
            (kept, t)
        });
        let known: Vec<f64> = r.iter().filter(|x| x.0 < 2).map(|x| x.0 as f64).collect();
        let (m, e) = mean(&known);
        println!("{name}: {:.1}% [{:.1}, {:.1}] of {} ({} not settled) {:.0} ms/move", 100.0 * m, 100.0 * (m - e), 100.0 * (m + e), known.len(), r.len() - known.len(), 1e3 * r.iter().map(|x| x.1).sum::<f64>() / r.len() as f64);
        println!("  {}", r.iter().map(|x| x.0.to_string()).collect::<String>());
    }
}

/// `FILE#I/N` stands for every N-th position from I on: their numbers and the whole set.
fn part(a: &str) -> (Vec<usize>, Vec<Pos>) {
    let (file, part) = a.split_once('#').unwrap_or((a, "0/1"));
    let (from, step) = part.split_once('/').map(|x| (x.0.parse::<usize>().unwrap(), x.1.parse::<usize>().unwrap())).unwrap();
    let set = Pos::read(file);
    ((from..set.len()).step_by(step).collect(), set)
}

fn convert(a: &[String]) {
    let ((ids, set), foe) = (part(&a[0]), Player::parse(&a[1]));
    for name in &a[2..] {
        let p = Player::parse(name);
        let r = each(ids.len(), |ag, i| {
            let mut r = Rng::new(ids[i] as u64);
            let mut g = set[ids[i]].game(&mut r);
            while !g.finished && g.turn <= 250 {
                let mv = if g.active == 0 { &p } else { &foe }.choose(ag, &g.obs(), &[], &g.hand[1 - g.active], &mut r);
                g.play(mv.as_ref());
            }
            if g.finished { g.score(0) as f64 } else { 0.5 }
        });
        let (m, e) = mean(&r);
        println!("{name}: converts {:.1}% [{:.1}, {:.1}] of {}", 100.0 * m, 100.0 * (m - e), 100.0 * (m + e), r.len());
        println!("  {}", r.iter().map(|x| ((x * 2.0) as u8).to_string()).collect::<String>());
    }
}

fn mid(a: &[String]) {
    let ((ids, set), rolls) = (part(&a[0]), a[2].parse::<usize>().unwrap());
    let judge = a[3].strip_prefix("judge:").map(Net::load);
    let roller = if judge.is_some() { Player::Greedy } else { Player::parse(&a[3]) };
    let word = |m: &Option<Counts>| m.map_or("-".into(), |m| m.iter().map(|n| n.to_string()).collect::<String>());
    // Lines "position move score player" and "position =agent move".
    let (mut score, mut chosen): (HashMap<(usize, String), f64>, HashMap<(usize, String), String>) = Default::default();
    for l in std::fs::read_to_string(&a[1]).unwrap_or_default().lines() {
        let x: Vec<&str> = l.split(' ').collect();
        let k = x[0].parse().unwrap();
        if let Some(name) = x[1].strip_prefix('=') { chosen.insert((k, name.into()), x[2].into()); } else if x[3] == a[3] { score.insert((k, x[1].into()), x[2].parse().unwrap()); }
    }
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&a[1]).unwrap();
    let mut moves: Vec<Vec<String>> = vec![];
    for name in &a[4..] {
        let open: Vec<usize> = ids.iter().copied().filter(|k| !chosen.contains_key(&(*k, name.clone()))).collect();
        if !open.is_empty() {
            let p = Player::parse(name);
            let new = each(open.len(), |ag, i| { let k = open[i]; word(&p.choose(ag, &set[k].o, &[], &set[k].foe, &mut Rng::new(k as u64))) });
            for (k, m) in open.iter().zip(new) { writeln!(f, "{k} ={name} {m}").unwrap(); chosen.insert((*k, name.clone()), m); }
        }
        moves.push(ids.iter().map(|k| chosen[&(*k, name.clone())].clone()).collect());
    }
    let mut open: Vec<(usize, String)> = moves.iter().flat_map(|v| ids.iter().copied().zip(v.iter().cloned())).filter(|x| !score.contains_key(x)).collect();
    open.sort();
    open.dedup();
    println!("{} moves to play out", open.len());
    let new = each(open.len(), |ag, i| {
        let (k, m) = &open[i];
        let m: Option<Counts> = (m != "-").then(|| std::array::from_fn(|t| m.as_bytes()[t] - b'0'));
        if let Some(net) = &judge { return rummi::review::judge(ag, net, &set[*k].o, m, 64, 8, &mut Rng::new(*k as u64)).mine as f64; }
        (0..rolls).map(|j| {
            let mut r = Rng::new(((*k as u64) << 20) + j as u64);
            let mut g = set[*k].game(&mut r);
            g.play(m.as_ref());
            while !g.finished && g.turn <= 250 {
                let mv = roller.choose(ag, &g.obs(), &[], &g.hand[1 - g.active], &mut r);
                g.play(mv.as_ref());
            }
            if g.finished { g.score(0) as f64 } else { 0.5 }
        }).sum::<f64>() / rolls as f64
    });
    for (x, v) in open.into_iter().zip(new) { writeln!(f, "{} {} {v} {}", x.0, x.1, a[3]).unwrap(); score.insert(x, v); }
    let parts: [(&str, fn(&Pos) -> bool); 5] = [("all", |_| true), ("before own opening", |p| !p.o.opened), ("bag over 30", |p| p.o.opened && p.o.bag_n > 30),
        ("bag 1-30", |p| p.o.opened && p.o.bag_n > 0 && p.o.bag_n <= 30), ("bag empty", |p| p.o.opened && p.o.bag_n == 0)];
    for (name, v) in a[4..].iter().zip(&moves) {
        let same = v.iter().zip(&moves[0]).filter(|x| x.0 == x.1).count();
        print!("{name}: same {:.0}%", 100.0 * same as f64 / ids.len() as f64);
        for (part, f) in parts {
            // Half of the decisions of a game are one player's.
            let d: Vec<f64> = ids.iter().enumerate().map(|(i, &k)| if f(&set[k]) { 50.0 * set[k].weight as f64 * (score[&(k, v[i].clone())] - score[&(k, moves[0][i].clone())]) } else { 0.0 }).collect();
            let (m, e) = mean(&d);
            print!(" | {part} {m:+.2} ±{e:.2}");
        }
        println!();
    }
}

fn luck(a: &[String]) {
    let ps = [Player::parse(&a[0]), Player::parse(&a[1])];
    let (pairs, seed, judge) = (a[2].parse::<usize>().unwrap(), a[3].parse::<u64>().unwrap(), Net::load(&a[4]));
    let r = each(pairs, |ag, k| {
        let s = seed + k as u64;
        let (mut raw, mut luck) = (0.0, 0.0);
        for seat in 0..2 {
            let mut g = Game::new(s);
            let mut ev: [Vec<Draw>; 2] = Default::default();
            let mut r = Rng::new(s * 2 + seat as u64 + 77);
            while !g.finished && g.turn <= 250 {
                let (p, o) = (g.active, g.obs());
                let mv = ps[p ^ seat].choose(ag, &o, &ev[1 - p], &g.hand[1 - p], &mut r);
                if mv.is_none() && !g.bag.is_empty() {
                    // The next tile is any of those in the bag, whatever has happened so far, so the difference has mean 0 for every judge.
                    ag.draw_value(&judge, &o);
                    let all = g.bag.iter().map(|&t| ag.drawn[t as usize] as f64).sum::<f64>() / g.bag.len() as f64;
                    let x = ag.drawn[*g.bag.last().unwrap() as usize] as f64 - all;
                    luck += if p ^ seat == 0 { x } else { -x };
                }
                record(&mut ev[p], &g, mv.as_ref());
                g.play(mv.as_ref());
            }
            raw += if g.finished { g.score(seat) as f64 } else { 0.5 };
        }
        (raw / 2.0, luck / 2.0)
    });
    let (x, l): (Vec<f64>, Vec<f64>) = r.into_iter().unzip();
    let y: Vec<f64> = x.iter().zip(&l).map(|(x, l)| x - l).collect();
    let ((m, e), (c, f)) = (mean(&x), mean(&y));
    println!("{} vs {}: games {} score {:.2}% ±{:.2} without luck {:.2}% ±{:.2} (worth {:.2} times the games) mean luck {:+.2}", a[0], a[1], 2 * pairs, 100.0 * m, 100.0 * e, 100.0 * c, 100.0 * f, (e / f).powi(2), 100.0 * mean(&l).0);
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a[0].as_str() { "sets" => sets(&a[1..]), "end" => end(&a[1..]), "convert" => convert(&a[1..]), "mid" => mid(&a[1..]), "luck" => luck(&a[1..]), x => panic!("unknown task {x}") }
}
