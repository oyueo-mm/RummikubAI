//! How does the two-player AI do at a table of N? Measurement only: nothing here is trained for more than two players.
//! Usage: multi US OPPONENTS DEALS SEED [FILE]
//! OPPONENTS is a comma list (greedy,hoarder,miser is a table of 4). Every deal is played N times, once from each
//! seat, with the opponents in the same order around the table. FILE receives one line per deal: seed and our share.
//! Agent = greedy | hoarder | patient | miser | VIEW-BAG:PATH, where VIEW says which opponent the two-player network is
//! shown (next: who moves next; few: who holds the fewest tiles; all: each in turn, estimates multiplied) and
//! BAG what it is told about the bag (real, or rest: every hidden tile that is not in the shown hand).
//! VIEW-BAG-open:PATH opens as soon as it can, like the rule bots, to measure what waiting with the opening costs.
//! With one opponent all of the others are the shipped AI, and the scores equal those of `arena`.
//! With an empty bag the shipped AI knows the opponent's hand and looks ahead; with several opponents nobody
//! knows who holds what, so the ordinary choice is used there.
use rummi::{endgame::look_ahead, game::*, net::*, policy::*, rng::Rng, solver::*};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

struct Table { table: Counts, hand: Vec<Counts>, opened: Vec<bool>, streak: Vec<u8>, bag: Vec<u8>, active: usize, passes: usize, turn: u32,
    /// Each player's share of the win once the game is over.
    result: Option<Vec<f64>>, went_out: bool }

impl Table {
    fn new(seed: u64, n: usize) -> Self {
        let mut bag = full_set();
        Rng::new(seed).shuffle(&mut bag);
        let mut hand = vec![[0u8; NT]; n];
        for h in hand.iter_mut() { for t in bag.split_off(bag.len() - 14) { h[t as usize] += 1; } }
        Table { table: [0; NT], hand, opened: vec![false; n], streak: vec![0; n], bag, active: 0, passes: 0, turn: 1, result: None, went_out: false }
    }
    fn n(&self) -> usize { self.hand.len() }
    /// What the player to move sees of the table and of player `q`.
    fn obs(&self, q: usize) -> Obs {
        let p = self.active;
        Obs { hand: self.hand[p], table: self.table, opp_n: total(&self.hand[q]) as u8, bag_n: self.bag.len() as u8,
            opened: self.opened[p], opp_opened: self.opened[q], passes: self.last_pass() as u8, streak: self.streak[p], opp_streak: self.streak[q], opp_ways: [0; 2] }
    }
    /// Everyone else has just passed on an empty bag: one more pass ends the game.
    fn last_pass(&self) -> bool { self.bag.is_empty() && self.passes + 1 == self.n() }
    /// The others in the order in which they move.
    fn others(&self) -> Vec<usize> { (1..self.n()).map(|k| (self.active + k) % self.n()).collect() }
    fn play(&mut self, mv: Option<&Counts>) {
        let (p, n) = (self.active, self.n());
        if let Some(m) = mv {
            for t in 0..NT { self.hand[p][t] -= m[t]; self.table[t] += m[t]; }
            self.opened[p] = true;
            self.passes = 0;
            self.streak[p] = 0;
            if total(&self.hand[p]) == 0 {
                self.went_out = true;
                self.result = Some((0..n).map(|q| (q == p) as u8 as f64).collect());
                return;
            }
        } else {
            match self.bag.pop() { Some(t) => { self.hand[p][t as usize] += 1; self.passes = 0; } None => self.passes += 1 }
            self.streak[p] = self.streak[p].saturating_add(1);
            if self.passes == n { self.result = Some(lowest(&self.hand)); return; }
        }
        self.active = (p + 1) % n;
        self.turn += 1;
    }
    /// All 106 tiles are somewhere, and the table can be laid out in melds.
    fn check(&self, s: &mut Solver) {
        let mut all = self.table;
        for h in &self.hand { for t in 0..NT { all[t] += h[t]; } }
        for &t in &self.bag { all[t as usize] += 1; }
        assert!(all == [2; NT], "tiles lost or doubled");
        assert!(total(&self.table) == 0 || s.solve(&self.table, &[0; NT], &[1; NT], false).is_some(), "illegal table");
    }
}

/// Lowest count wins; equal counts share it.
fn lowest(hands: &[Counts]) -> Vec<f64> {
    let p: Vec<u32> = hands.iter().map(penalty).collect();
    let least = *p.iter().min().unwrap();
    let k = p.iter().filter(|&&x| x == least).count();
    p.iter().map(|&x| if x == least { 1.0 / k as f64 } else { 0.0 }).collect()
}

#[derive(Clone, Copy, PartialEq)]
enum View { Next, Few, All }
enum P { Greedy, Hoarder, Patient, Miser, Ai(Net, View, bool, bool) }
fn parse(s: &str) -> P {
    match s {
        "greedy" => P::Greedy, "hoarder" => P::Hoarder, "patient" => P::Patient, "miser" => P::Miser,
        _ => {
            let (kind, path) = s.split_once(':').expect("unknown agent");
            let (kind, open) = kind.strip_suffix("-open").map_or((kind, false), |k| (k, true));
            let (view, bag) = kind.split_once('-').expect("VIEW-BAG:PATH");
            P::Ai(Net::load(path), match view { "next" => View::Next, "few" => View::Few, "all" => View::All, _ => panic!("unknown view {view}") },
                match bag { "real" => false, "rest" => true, _ => panic!("unknown bag {bag}") }, open)
        }
    }
}

/// What the lowest count among the others probably is, once the bag is empty (exact with one opponent).
fn rival_points(g: &Table) -> f32 {
    let n: Vec<usize> = g.others().iter().map(|&q| total(&g.hand[q])).collect();
    penalty(&g.obs(g.others()[0]).unseen()) as f32 * *n.iter().min().unwrap() as f32 / n.iter().sum::<usize>() as f32
}

/// `game::patient` and `game::miser` compare counts with the one opponent; here with the likely lowest of the others.
fn patient_n(s: &mut Solver, g: &Table, o: &Obs) -> Option<Counts> {
    greedy(s, o).filter(|m| !o.opened || total(m) == total(&o.hand) || g.last_pass() && penalty(&o.hand) as f32 >= rival_points(g))
}
fn miser_n(s: &mut Solver, g: &Table, o: &Obs) -> Option<Counts> {
    let all = greedy(s, o)?;
    if total(&all) == total(&o.hand) { return Some(all); }
    if o.opened && (o.bag_n > 0 || penalty(&o.hand) as f32 <= rival_points(g)) { return None; }
    let mut c = vec![];
    candidates(s, o, &mut c);
    let least = |joker: bool| c.iter().filter(|m| joker || m[JOKER] == 0).min_by_key(|m| (total(m), std::cmp::Reverse(penalty(m)))).copied();
    least(false).or(if o.opened { None } else { least(true) })
}

const WORLDS: usize = 64;
const KEEP: usize = 8;

/// `Agent::choose_safe` at a table of N.
fn choose(ag: &mut Agent, net: &Net, view: View, rest: bool, g: &Table, r: &mut Rng) -> Option<Counts> {
    let others = g.others();
    if g.n() == 2 && g.bag.is_empty() { return look_ahead(ag, net, &g.obs(others[0]), &[8]).0; }
    let shown = match view {
        View::Next => vec![others[0]],
        View::Few => vec![*others.iter().min_by_key(|&&q| total(&g.hand[q])).unwrap()],
        View::All => others.clone(),
    };
    let unseen = g.obs(others[0]).unseen();
    let mut v: Vec<f32> = vec![];
    for &q in &shown {
        let mut o = g.obs(q);
        if rest { o.bag_n = (total(&unseen) - o.opp_n as usize) as u8; }
        let mut x = ag.evaluate(net, &o);
        if x[0] >= 2.0 { return ag.cands.first().copied(); }
        if x.len() == 1 { return None; }
        if g.bag.is_empty() && !g.last_pass() {
            // Nothing is drawn from an empty bag, whatever the network was told.
            let mut a = o.clone();
            a.passes = 1;
            a.streak = a.streak.saturating_add(1);
            *x.last_mut().unwrap() = ag.eval(net, &a);
        }
        if v.is_empty() { v = x } else { for (a, b) in v.iter_mut().zip(x) { *a *= b; } }
    }
    let mut tiles: Vec<usize> = (0..NT).flat_map(|t| std::iter::repeat(t).take(unseen[t] as usize)).collect();
    let sizes: Vec<usize> = others.iter().map(|&q| total(&g.hand[q])).collect();
    let dealt: usize = sizes.iter().sum();
    if g.last_pass() {
        // Passing now is the final count: the chance to be lowest over random deals. The network speaks of beating
        // the shown players only, so the chance to beat everyone is brought to the same scale.
        let mine = g.hand[g.active];
        let mut wins = 0.0;
        for _ in 0..4 * WORLDS {
            for i in 0..dealt { let k = i + r.below(tiles.len() - i); tiles.swap(i, k); }
            let mut hands = vec![mine];
            let mut at = 0;
            for &n in &sizes { let mut h = [0; NT]; for &t in &tiles[at..at + n] { h[t] += 1; } hands.push(h); at += n; }
            wins += lowest(&hands)[0] as f32;
        }
        *v.last_mut().unwrap() = (wins / (4 * WORLDS) as f32).powf(shown.len() as f32 / others.len() as f32);
    }
    let cands = std::mem::take(&mut ag.cands);
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by(|&a, &b| v[b].total_cmp(&v[a]));
    order.truncate(KEEP);
    // The chance that a shown opponent goes out at once, over random deals of the hidden tiles.
    let mut out = vec![0usize; order.len()];
    let watched: Vec<(usize, bool)> = shown.iter().map(|&q| (total(&g.hand[q]), g.opened[q])).collect();
    let dealt: usize = watched.iter().map(|x| x.0).sum();
    for _ in 0..WORLDS {
        for i in 0..dealt { let k = i + r.below(tiles.len() - i); tiles.swap(i, k); }
        for (x, &i) in out.iter_mut().zip(&order) {
            if i == cands.len() && g.last_pass() { continue; }
            let mut table = g.table;
            if let Some(m) = cands.get(i) { for t in 0..NT { table[t] += m[t]; } }
            let mut at = 0;
            *x += watched.iter().any(|&(n, opened)| { let h = &tiles[at..at + n]; at += n; goes_out(&mut ag.solver, &table, h, opened) }) as usize;
        }
    }
    let score = |j: usize| v[order[j]] * (1.0 - out[j] as f32 / WORLDS as f32);
    let best = (0..order.len()).fold(0, |b, j| if score(j) > score(b) { j } else { b });
    cands.get(order[best]).copied()
}

/// Whether a player holding `hand` can place all of it now (the check inside `Agent::weigh_safe`).
fn goes_out(s: &mut Solver, table: &Counts, hand: &[usize], opened: bool) -> bool {
    let mut all = if opened { *table } else { [0; NT] };
    for &t in hand { all[t] += 1; }
    if !hand.iter().all(|&t| t == JOKER || has_partners(t, all[JOKER], |k| all[k] > 0)) { return false; }
    if opened || (0..JOKER).map(|t| all[t] as u32 * value_of(t)).sum::<u32>() >= 30 { s.solve(&all, &[0; NT], &[1; NT], false).is_some() } else {
        s.solve(&[0; NT], &all, &[1; NT], true).map_or(false, |x| x.value as usize == hand.len())
    }
}

// Counters of a run, in order: our seconds, our moves, turns, games someone went out, games ended by the count, unfinished, our share when counted,
// games we opened, our round when we opened, games an opponent opened (each counted), their round when they opened, our tiles left when another went out.

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ps: Vec<P> = std::iter::once(a[1].as_str()).chain(a[2].split(',')).map(parse).collect();
    let n = ps.len();
    assert!((2..=4).contains(&n), "2 to 4 players");
    let (deals, seed): (u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let next = AtomicU64::new(0);
    let threads = std::thread::available_parallelism().unwrap().get();
    let parts: Vec<(Vec<(u64, f64)>, [f64; 12])> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..threads).map(|_| sc.spawn(|| {
            let mut ag = Agent::new();
            let (mut scores, mut st) = (vec![], [0f64; 12]);
            loop {
                let k = next.fetch_add(1, Relaxed);
                if k >= deals { break; }
                let mut sum = 0.0;
                for seat in 0..n {
                    let mut g = Table::new(seed + k, n);
                    let mut r = Rng::new((seed + k) * n as u64 + seat as u64 + 77);
                    while g.result.is_none() && g.turn <= 125 * n as u32 {
                        let who = (g.active + n - seat) % n;
                        let o = g.obs(g.others()[0]);
                        let t0 = Instant::now();
                        let mv = match &ps[who] {
                            P::Greedy => greedy(&mut ag.solver, &o),
                            P::Hoarder => hoarder(&mut ag.solver, &o),
                            P::Patient => patient_n(&mut ag.solver, &g, &o),
                            P::Miser => miser_n(&mut ag.solver, &g, &o),
                            P::Ai(_, _, _, true) if !o.opened => greedy(&mut ag.solver, &o),
                            P::Ai(net, view, rest, _) => choose(&mut ag, net, *view, *rest, &g, &mut r),
                        };
                        if who == 0 { st[0] += t0.elapsed().as_secs_f64(); st[1] += 1.0; }
                        if mv.is_some() && !o.opened {
                            let i = if who == 0 { 7 } else { 9 };
                            st[i] += 1.0;
                            st[i + 1] += ((g.turn - 1) / n as u32 + 1) as f64;
                        }
                        g.play(mv.as_ref());
                        if k % 20 == 0 { g.check(&mut ag.solver); }
                    }
                    st[2] += g.turn as f64;
                    st[if g.result.is_none() { 5 } else if g.went_out { 3 } else { 4 }] += 1.0;
                    let share = g.result.as_ref().map_or(1.0 / n as f64, |x| x[seat]);
                    if g.result.is_some() && !g.went_out { st[6] += share; }
                    if g.went_out && share == 0.0 { st[11] += total(&g.hand[seat]) as f64; }
                    sum += share;
                }
                scores.push((seed + k, sum / n as f64));
            }
            (scores, st)
        })).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut sc: Vec<(u64, f64)> = parts.iter().flat_map(|x| x.0.clone()).collect();
    sc.sort_by_key(|x| x.0);
    if let Some(f) = a.get(5) { std::fs::write(f, sc.iter().map(|x| format!("{} {}\n", x.0, x.1)).collect::<String>()).unwrap(); }
    let st: Vec<f64> = (0..12).map(|i| parts.iter().map(|x| x.1[i]).sum()).collect();
    let d = sc.len() as f64;
    let m = sc.iter().map(|x| x.1).sum::<f64>() / d;
    let se = (sc.iter().map(|x| (x.1 - m).powi(2)).sum::<f64>() / (d - 1.0) / d).sqrt();
    println!("{} at a table with {}: games {} wins {:.2}% 95% CI [{:.2},{:.2}] (deals; equal strength {:.0}%) ms/move {:.2} turns {:.1}",
        a[1], a[2], d * n as f64, 100.0 * m, 100.0 * (m - 1.96 * se), 100.0 * (m + 1.96 * se), 100.0 / n as f64, 1e3 * st[0] / st[1], st[2] / d / n as f64);
    let went = st[3] - (m * d * n as f64 - st[6] - st[5] / n as f64); // games another player ended by going out
    println!("  went out {} counted {} unfinished {}; our share when counted {:.1}; we opened in {:.1}% of games, on average in our round {:.1}, opponents {:.1}%, round {:.1}; tiles we held when another went out {:.1}",
        st[3], st[4], st[5], st[6], 100.0 * st[7] / d / n as f64, st[8] / st[7], 100.0 * st[9] / d / (n * (n - 1)) as f64, st[10] / st[9], st[11] / went.max(1.0));
}
