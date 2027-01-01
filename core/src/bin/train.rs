//! Self-play TD(lambda) training. Usage: train OUT MINUTES GAMES_PER_ITER [INIT|-] [START_SEED]
//! Environment: T threads, LAMBDA, LR, EPS, OPP opponents separated by commas (weight files, `greedy`, `hoarder`, `patient` or `miser`),
//! TEACH share of games at the start (falling to none halfway) in which the learner's own moves are those of
//! `patient` with some random ones, so that it first learns what that style is worth.
//! MIX share of games against them,
//! SAFE hands sampled for the check of whether the opponent can go out next (as in the shipped AI) when a network moves.
//! LOOK moves that are followed by the opponent's reply once the bag is empty (as in the shipped AI); their value also
//! teaches the network, because it sees one turn further. Random moves (EPS) are cut out of the returns.
//! GUIDES weight files joined by `+`: their estimates are averaged with the learner's when it chooses moves and when
//! a later position stands in for the result, so that it learns from stronger play than its own. Only the learner changes.
//! BRANCH share of own decisions (twice that with 15 tiles or fewer in the bag) after which another good move is also
//! played out in the same deal, by the same players, for a random number of turns (half of the time one more of our own turns): its value teaches
//! the network about a move that was not chosen.
//! MID weight file: trains a network for the part after the bag has run out only. MID plays up to there, then each such position is
//! played on TIMES times by the learner. The inputs about the opponent's hand are left out of one sample in five, because moves
//! are sorted roughly without them.
//! STRAP share of the moves followed but not chosen by `look_ahead` that become samples too, each with the value that the opponent's reply gave it.
//! DEEP follows that many replies to each move of LOOK, for the learner's own moves.
//! END weight file with a network for the empty bag: trains only the part before. Once the bag is empty the learner plays by that
//! network (LOOK, DEEP and PROVE), which gives no samples; what it finds there and the result teach the moves before.
//! PROVE solver work per question for `endgame::proven` in the learner's moves with an empty bag (0: `look_ahead` only).
//! With MID a game then ends where the prover settles it, and that exact result teaches all moves before.
//! LATE minutes of MINUTES that had passed when this program started, for a machine that joins a running training.
//! LR_END share of LR that is left at the end (0.1). REPLAY how many iterations of samples the replay buffer holds,
//! SYNC shell command run every SYNC_MIN minutes (5) after OUT is saved: it shares OUT and leaves the weights of the
//! other workers in the folder `peers`; all are averaged (scripts/harness/fleet-sync.sh).
use rummi::{endgame::{look_ahead, proven}, game::*, net::*, policy::*, rng::Rng, proof::{Goal, Prover}, solver::Counts};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

/// Samples of moves that were followed but not chosen.
static STRAPPED: AtomicU64 = AtomicU64::new(0);
/// Games that ended with a proof.
static SETTLED: AtomicU64 = AtomicU64::new(0);
type Sample = (Vec<u16>, f32);
/// One own move: the features after it, its value if look-ahead gave one, and for a random move the value of the move the policy wanted.
struct Step { /// Played by the network END: passes the result on but is no sample.
    late: bool, f: Vec<u16>, looked: Option<f32>, wanted: Option<f32>, foe_random: bool }
enum Foe { Net(Net), Greedy, Hoarder, Patient, Miser }
fn env(k: &str, d: f32) -> f32 { std::env::var(k).ok().map_or(d, |s| s.parse().unwrap()) }

fn foe_move(f: &Foe, o: &Obs, ag: &mut Agent, safe: usize, look: usize, r: &mut Rng) -> Option<Counts> {
    match f {
        Foe::Net(n) => net_move(n, o, ag, safe, look, r).0,
        Foe::Greedy => greedy(&mut ag.solver, o),
        Foe::Hoarder => hoarder(&mut ag.solver, o),
        Foe::Patient => patient(&mut ag.solver, o),
        Foe::Miser => miser(&mut ag.solver, o),
    }
}
/// The move of a network and its value.
fn net_move(n: &Net, o: &Obs, ag: &mut Agent, safe: usize, look: usize, r: &mut Rng) -> (Option<Counts>, f32) {
    if look > 0 && o.bag_n == 0 { return look_ahead(ag, n, o, &[look]); }
    ag.choose_safe(n, o, safe.max(1), 8, r)
}
/// What player `p` sees right after its move.
fn seen_after(g: &mut Game, p: usize) -> Obs {
    let turn = std::mem::replace(&mut g.active, p);
    let mut a = g.obs();
    g.active = turn;
    a.opened = g.opened[p];
    a
}
fn feats(a: &Obs, ag: &mut Agent, sees_foe: bool) -> Vec<u16> {
    let (mut f, left) = (vec![], ag.left(a));
    let foe = (sees_foe && a.bag_n == 0).then(|| ag.foe_left(a));
    features(a, ag.solver.playable_singles(&a.table), left, foe, &mut f);
    f
}
/// The same sample, or without what is known about the opponent's hand.
fn thin(f: Vec<u16>, r: &mut Rng) -> Vec<u16> { if r.below(5) == 0 { f.into_iter().filter(|&i| (i as usize) < NF_V4).collect() } else { f } }
/// Another good move than `mv` in the position of `g`, played on in the same deal: a sample of what it is worth.
fn branch(net: &Net, foe: Option<&Foe>, g: &Game, mv: Option<&Counts>, ag: &mut Agent, safe: usize, look: usize, go_on: f32, r: &mut Rng) -> Option<Sample> {
    let (o, p) = (g.obs(), g.active);
    let v = ag.evaluate_best(net, &o, 8);
    let mut order: Vec<usize> = (0..v.len()).filter(|&i| v[i] >= 0.0 && v[i] < 2.0 && ag.cands.get(i) != mv).collect();
    order.sort_by(|&a, &b| v[b].total_cmp(&v[a]));
    order.truncate(6);
    if order.is_empty() { return None; }
    let other = ag.cands.get(order[r.below(order.len())]).copied();
    let mut g = Game { ways: [[0; 2]; 2], table: g.table, hand: g.hand, n: g.n, opened: g.opened, bag: g.bag.clone(), active: p, passes: g.passes, streak: g.streak, turn: g.turn, finished: false, winner: None };
    g.play(other.as_ref());
    if g.finished { return None; } // known without learning
    let a = seen_after(&mut g, p);
    let f = feats(&a, ag, net.sees_foe);
    while !g.finished && g.turn < 250 {
        let o = g.obs();
        if g.active != p {
            let mv = match foe { Some(f) => foe_move(f, &o, ag, safe, look, r), None => net_move(net, &o, ag, safe, look, r).0 };
            g.play(mv.as_ref());
        } else {
            let (mv, v) = net_move(net, &o, ag, safe, look, r);
            if r.f32() >= go_on { return Some((f, v)); }
            g.play(mv.as_ref());
        }
    }
    g.finished.then(|| (f, g.score(p)))
}

/// Whether the player to move, who gets 0 by `proven`, cannot even draw: 0 may also mean that all moves looked at lose at once.
fn lost(o: &Obs, prove: usize) -> bool { matches!(Prover::new(prove).force(&o.hand, &o.unseen(), o.passes > 0, Goal::Draw), Some(None)) }

/// A position in which the bag has just run out, or a finished game.
fn late(mid: &Net, seed: u64, ag: &mut Agent, r: &mut Rng) -> Game {
    let mut g = Game::new(seed);
    while !g.finished && !g.bag.is_empty() {
        let mv = ag.choose_safe(mid, &g.obs(), 16, 8, r).0;
        g.play(mv.as_ref());
    }
    g
}

/// With `opp`, one seat (alternating by seed) is played by that fixed opponent and not learned from.
fn self_play(net: Option<&Net>, opp: Option<&Foe>, seed: u64, ag: &mut Agent, teach: bool, safe: usize, look: usize, eps: f32, lambda: f32, side: f32, strap: f32, start: Option<&Game>, out: &mut Vec<Sample>) -> u32 {
    let mut g = start.cloned().unwrap_or_else(|| Game::new(seed));
    let mut r = Rng::new(seed ^ 0xABCD_EF01);
    let mut chain: [Vec<Step>; 2] = Default::default();
    let frozen = opp.map(|n| (n, (seed / 2 % 2) as usize));
    // With PROVE the game ends where the result is proven: what the player to move then gets. The prover plays the rest, so
    // the network need not learn it, and all before learns from the exact result.
    let mut settled = None;
    while !g.finished && g.turn < 250 {
        let o = g.obs();
        let p = g.active;
        if let Some((n, _)) = frozen.filter(|x| x.1 == p) {
            let mv = foe_move(n, &o, ag, safe, look, &mut r);
            g.play(mv.as_ref());
            continue;
        }
        let (mut looked, mut wanted) = (None, None);
        let mv: Option<Counts> = match net {
            Some(_) if teach => {
                if r.f32() < 0.15 {
                    candidates(&mut ag.solver, &o, &mut ag.cands);
                    ag.cands.get(r.below(ag.cands.len() + 1)).copied()
                } else { patient(&mut ag.solver, &o) }
            }
            Some(n) => {
                // No random moves in the part that a fixed network plays.
                if !(n.end.is_some() && o.bag_n == 0) && r.f32() < eps {
                    let v = net_move(n, &o, ag, safe, look, &mut r).1;
                    candidates(&mut ag.solver, &o, &mut ag.cands);
                    let whole = ag.cands.first().map_or(false, |m| total(m) == total(&o.hand));
                    if !whole { wanted = Some(v); }
                    ag.cands.get(if whole { 0 } else { r.below(ag.cands.len() + 1) }).copied()
                } else if look > 0 && o.bag_n == 0 {
                    // DEEP replies to each move are followed by our best answer.
                    let deep = env("DEEP", 0.0) as usize;
                    (ag.exact, ag.work) = (strap > 0.0, if deep > 0 { 300_000 } else { rummi::endgame::WORK });
                    let (keep, prove) = (&[look, deep][..1 + (deep > 0) as usize], env("PROVE", 0.0) as usize);
                    let (mv, v) = if prove > 0 { proven(ag, n, &o, keep, prove, 0) } else { look_ahead(ag, n, &o, keep) };
                    (ag.exact, ag.work) = (false, rummi::endgame::WORK);
                    looked = Some(v);
                    if start.is_some() && prove > 0 && o.opened && o.opp_opened && (v >= 1.0 || v <= 0.0 && lost(&o, prove)) { settled = Some((p, v)); }
                    if strap > 0.0 { for (m, v) in std::mem::take(&mut ag.followed) {
                        // The chosen move is a sample anyway.
                        if m == mv || r.f32() >= strap || m.map_or(0, |m| total(&m)) == total(&o.hand) { continue; }
                        STRAPPED.fetch_add(1, Relaxed);
                        let a = match m { Some(m) => after_play(&o, &m), None => { let mut a = o.clone(); a.passes = 1; a.streak = a.streak.saturating_add(1); a } };
                        let f = feats(&a, ag, n.sees_foe);
                        out.push((f, v));
                    } }
                    mv
                } else if safe > 0 { ag.choose_safe(n, &o, safe, 8, &mut r).0 } else { ag.choose(n, &o) }
            }
            None => {
                candidates(&mut ag.solver, &o, &mut ag.cands);
                let k = ag.cands.len();
                if r.f32() < 0.15 { ag.cands.get(r.below(k + 1)).copied() } else { ag.cands.first().copied() }
            }
        };
        if settled.is_some() { SETTLED.fetch_add(1, Relaxed); break; }
        let late = o.bag_n == 0 && net.map_or(false, |n| n.end.is_some());
        if let Some(n) = net.filter(|_| !teach && !late && r.f32() < if o.bag_n <= 15 { 2.0 * side } else { side }) {
            // Its own random numbers, so that the game itself goes on as without it.
            let mut r = Rng::new(seed ^ (g.turn as u64) << 40 ^ 0xB4A);
            let sample = branch(n, frozen.map(|x| x.0), &g, mv.as_ref(), ag, safe.min(16), look.min(2), 0.5, &mut r);
            out.extend(sample);
        }
        if wanted.is_some() { if let Some(s) = chain[1 - p].last_mut() { s.foe_random = true; } }
        g.play(mv.as_ref());
        if g.finished && g.winner == Some(p) && g.n[p] == 0 { break; }
        let a = seen_after(&mut g, p);
        let f = feats(&a, ag, net.map_or(false, |n| n.sees_foe));
        chain[p].push(Step { f, looked, wanted, foe_random: false, late });
    }
    if !g.finished && settled.is_none() { return g.turn; }
    for p in 0..2 {
        let mut t = match settled { Some((q, v)) => if p == q { v } else { 1.0 - v }, None => g.score(p) };
        for s in std::mem::take(&mut chain[p]).into_iter().rev() {
            let own = net.map(|n| n.value(&s.f));
            // What follows a random reply says little about this position: no sample, start again from the estimate.
            if let (true, Some(v)) = (s.foe_random, own) { t = v; } else if !s.late { out.push((s.f, t)); }
            if let Some(v) = s.looked.or(own) { t = lambda * t + (1.0 - lambda) * v; }
            if let Some(v) = s.wanted { t = v; }
        }
    }
    g.turn
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (out, minutes, games) = (&a[1], a[2].parse::<f32>().unwrap(), a[3].parse::<u64>().unwrap());
    let init = a.get(4).filter(|s| *s != "-");
    let mut net = init.map_or_else(|| Net::random(1), |p| Net::load(p));
    assert!(net.more.is_empty(), "INIT must be one network");
    let mut have = init.is_some();
    let counter = AtomicU64::new(a.get(5).map_or(1_000_000_000, |s| s.parse().unwrap()));
    let foes: Vec<Foe> = std::env::var("OPP").unwrap_or_default().split(',').filter(|p| !p.is_empty() && *p != "-")
        .map(|p| match p { "greedy" => Foe::Greedy, "hoarder" => Foe::Hoarder, "patient" => Foe::Patient, "miser" => Foe::Miser, _ => Foe::Net(Net::load(p)) }).collect();
    let guides: Vec<Net> = std::env::var("GUIDES").unwrap_or_default().split('+').filter(|p| !p.is_empty() && *p != "-").flat_map(|p| { let n = Net::load(p); n.members().map(|m| Net::new(m.w.clone(), vec![])).collect::<Vec<_>>() }).collect();
    let (mix, teach) = (env("MIX", 0.0), env("TEACH", 0.0));
    let threads = std::env::var("T").ok().map_or(4, |s| s.parse().unwrap());
    let mid = std::env::var("MID").ok().filter(|p| !p.is_empty() && p != "-").map(|p| Net::load(&p));
    let end_net = std::env::var("END").ok().filter(|p| !p.is_empty() && p != "-").map(|p| { let mut n = Net::load(&p); n.end.take().unwrap_or(Box::new(n)) });
    assert!(end_net.is_none() || mid.is_none(), "END and MID train different parts");
    let mut adam = Adam::new();
    let mut buffer: Vec<Sample> = vec![];
    let mut rng = Rng::new(99);
    let t0 = Instant::now();
    let (lambda, lr, eps) = (env("LAMBDA", 0.8), env("LR", 1e-3), env("EPS", 0.06));
    let late_start = env("LATE", 0.0);
    let (sync, every, mut last) = (std::env::var("SYNC").ok(), env("SYNC_MIN", 5.0) * 60.0, 0.0);
    for it in 0.. {
        let frac = (t0.elapsed().as_secs_f32() / 60.0 + late_start) / minutes;
        if frac >= 1.0 { break; }
        let end = counter.load(Relaxed) + games;
        let actor = { let mut n = Net::new(net.w.clone(), guides.clone()); n.sees_foe |= mid.is_some(); n.end = end_net.clone(); n };
        let cur = if have { Some(&actor) } else { None };
        let parts: Vec<(Vec<Sample>, u64)> = std::thread::scope(|s| {
            let hs: Vec<_> = (0..threads).map(|_| s.spawn(|| {
                let (mut ag, mut v, mut turns) = (Agent::new(), vec![], 0u64);
                loop {
                    let k = counter.fetch_add(1, Relaxed);
                    if k >= end { break; }
                    let mut r = Rng::new(k ^ 0x5EED);
                    let against = if have && !foes.is_empty() && r.f32() < mix { Some(&foes[r.below(foes.len())]) } else { None };
                    let (teach, side, strap) = (r.f32() < teach * (1.0 - 2.0 * frac), env("BRANCH", 0.0), env("STRAP", 0.0));
                    let start = mid.as_ref().map(|m| late(m, k, &mut ag, &mut r));
                    if start.as_ref().map_or(false, |g| g.finished) { continue; }
                    let first = v.len();
                    for i in 0..if start.is_some() { env("TIMES", 4.0) as u64 } else { 1 } {
                        turns += self_play(cur, against, k ^ i << 48, &mut ag, teach, env("SAFE", 0.0) as usize, env("LOOK", 0.0) as usize, eps * (1.0 - frac), lambda, side, strap, start.as_ref(), &mut v) as u64;
                    }
                    if start.is_some() { for x in &mut v[first..] { x.0 = thin(std::mem::take(&mut x.0), &mut r); } }
                }
                (v, turns)
            })).collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        counter.store(end, Relaxed);
        let turns: u64 = parts.iter().map(|p| p.1).sum();
        let tg = t0.elapsed().as_secs_f32();
        let mut fresh = 0;
        for (v, _) in parts { fresh += v.len(); buffer.extend(v); }
        let cap = fresh * env("REPLAY", 6.0) as usize;
        if !have { /* keep everything */ } else if buffer.len() > cap { let d = buffer.len() - cap; buffer.drain(..d); }
        // Each fresh sample is visited about four times in total.
        const BATCH: usize = 512;
        let steps = if have { fresh * 4 / BATCH } else { fresh * 6 / BATCH };
        let lr0 = lr * (1.0 - (1.0 - env("LR_END", 0.1)) * frac);
        let mut loss = 0.0f64;
        for _ in 0..steps {
            let picks: Vec<(usize, usize)> = (0..BATCH).map(|_| (rng.below(buffer.len()), rng.below(24))).collect();
            let gs: Vec<(Vec<f32>, f32)> = std::thread::scope(|s| {
                let hs: Vec<_> = picks.chunks(BATCH / threads).map(|c| { let (net, buffer) = (&net, &buffer); s.spawn(move || {
                    let (mut g, mut l) = (vec![0f32; NP], 0.0);
                    for &(i, mut k) in c {
                        let mut rest = vec![0, 1, 2, 3];
                        let mut p = [0; 4];
                        for j in 0..4 { p[j] = rest.remove(k % (4 - j)); k /= 4 - j; }
                        let mut f = buffer[i].0.clone();
                        permute(&mut f, &p);
                        l += net.backward(&f, buffer[i].1, &mut g);
                    }
                    (g, l)
                })}).collect();
                hs.into_iter().map(|h| h.join().unwrap()).collect()
            });
            let mut g = vec![0f32; NP];
            for (x, l) in gs { loss += l as f64; for i in 0..NP { g[i] += x[i] / BATCH as f32; } }
            adam.step(&mut net.w, &g, lr0);
        }
        have = true;
        net.save(out);
        if let Some(cmd) = sync.as_ref().filter(|_| t0.elapsed().as_secs_f32() - last >= every) {
            last = t0.elapsed().as_secs_f32();
            let ok = std::process::Command::new("sh").arg("-c").arg(cmd).status().map_or(false, |s| s.success());
            let mut all = vec![net.clone()];
            let size = (NP * 4) as u64;
            for f in std::fs::read_dir("peers").into_iter().flatten().flatten() {
                if f.metadata().map_or(false, |m| m.len() == size) { all.push(Net::load(f.path().to_str().unwrap())); }
            }
            net = Net::average(&all);
            net.save(out);
            println!("sync ok={ok} with {} others", all.len() - 1);
        }
        println!("it {it} fresh {fresh} (not chosen {}, games proven {}) buf {} turns/game {:.1} loss {:.4} gen@{tg:.0}s end@{:.0}s",
            STRAPPED.swap(0, Relaxed), SETTLED.swap(0, Relaxed), buffer.len(), turns as f32 / games as f32, loss / (steps * BATCH) as f64, t0.elapsed().as_secs_f32());
    }
}
