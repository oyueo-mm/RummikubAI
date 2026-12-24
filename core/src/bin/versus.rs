//! Our engine as referee against programs written by other people, seats swapped on every deal.
//! Usage: versus A B PAIRS SEED [LOG]   (agent = greedy | hoarder | patient | net:PATH |
//! safe:PATH:WORLDS:KEEP | held-mixed | held-late | held-big | ext:COMMAND)
//!
//! An `ext` program gets one JSON line per turn and answers with one line: `D` (draw or pass) or
//! `P 1 2 3|14 27 40`, the melds of the whole table after its move (before it has opened: only
//! its new melds). Tiles are 0..51 = colour*13 + value-1 and 52 = joker. It never sees hidden
//! tiles. An illegal answer stops the match: it means a broken adapter or a rule difference.
//!
//! The `held-*` bots exist only here, to see whether training carries over to styles it never met.
//! Never train against them or choose a model by their results. All open as soon as they can.
//! - held-mixed: like `hoarder`, but on 15% of its turns puts down all it can
//! - held-late: only draws until 10 tiles are left in the bag, then puts down all it can every turn
//! - held-big: puts down all it can whenever that is at least 8 tiles, with an empty bag always
use rummi::{game::*, net::*, policy::*, rng::Rng, solver::*};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{atomic::{AtomicU64, Ordering::Relaxed}, Mutex};
use std::time::Instant;

struct Ext { _child: Child, tx: ChildStdin, rx: BufReader<ChildStdout> }
impl Ext {
    fn new(cmd: &str) -> Self {
        let mut c = Command::new("sh").arg("-c").arg(cmd).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let (tx, rx) = (c.stdin.take().unwrap(), BufReader::new(c.stdout.take().unwrap()));
        Ext { _child: c, tx, rx }
    }
    fn ask(&mut self, q: &str) -> Option<Vec<Meld>> {
        writeln!(self.tx, "{q}").unwrap();
        let mut s = String::new();
        self.rx.read_line(&mut s).unwrap();
        match s.trim().split_at_checked(1) {
            Some(("D", _)) => None,
            Some(("P", m)) => Some(m.split('|').map(|m| m.split_whitespace().map(|t| t.parse().unwrap()).collect()).collect()),
            _ => panic!("bad answer {s:?} to {q}"),
        }
    }
}

enum P { Greedy, Hoarder, Patient, HeldMixed, HeldLate, HeldBig, Net(Net), Safe(Net, usize, usize), Ext(String) }
fn parse(s: &str) -> P {
    match s.split_once(':') {
        Some(("net", p)) => P::Net(Net::load(p)),
        Some(("safe", p)) => {
            let x: Vec<&str> = p.split(':').collect();
            P::Safe(Net::load(x[0]), x[1].parse().unwrap(), x[2].parse().unwrap())
        }
        Some(("ext", c)) => P::Ext(c.into()),
        _ => match s {
            "greedy" => P::Greedy,
            "hoarder" => P::Hoarder,
            "patient" => P::Patient,
            "held-mixed" => P::HeldMixed,
            "held-late" => P::HeldLate,
            "held-big" => P::HeldBig,
            _ => panic!("unknown agent {s}"),
        },
    }
}

/// Best score of a meld whose tiles may come in any order, and the tiles in that order; `None` if
/// it is illegal.
fn in_order(m: &[u8]) -> Option<(u32, Meld)> {
    let j = JOKER as u8;
    let mut nat: Vec<u8> = m.iter().copied().filter(|&t| t != j).collect();
    nat.sort();
    let jokers = m.len() - nat.len();
    let mut group = nat.clone();
    group.resize(m.len(), j);
    let mut best = meld_score(&group).filter(|_| nat.iter().all(|t| t % 13 == nat[0] % 13)).map(|p| (p, group));
    for front in 0..=jokers {
        let (mut run, mut left) = (vec![j; front], jokers - front);
        for (i, &t) in nat.iter().enumerate() {
            while i > 0 && left > 0 && run.last().is_some() && {
                let gap = t as i32 - nat[i - 1] as i32;
                let since = run.iter().rev().take_while(|&&x| x == j).count() as i32;
                since + 1 < gap
            } { run.push(j); left -= 1; }
            run.push(t);
        }
        run.resize(m.len(), j);
        best = best.max(meld_score(&run).map(|p| (p, run)));
    }
    best
}

fn counts(ms: &[Meld]) -> Counts {
    let mut c = [0; NT];
    for &t in ms.iter().flatten() { c[t as usize] += 1; }
    c
}
fn list(x: impl IntoIterator<Item = impl ToString>) -> String { format!("[{}]", x.into_iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",")) }
fn melds_json(ms: &[Meld]) -> String { list(ms.iter().map(|m| list(m.iter()))) }

/// Checks the answer of an `ext` program and turns it into (tiles placed, melds on the table).
fn referee(o: &Obs, table: &[Meld], mut ans: Vec<Meld>) -> Result<(Counts, Vec<Meld>), String> {
    let mut pts = 0;
    for m in &mut ans {
        let (p, sorted) = in_order(m).ok_or(format!("bad meld {m:?}"))?;
        pts += p;
        *m = sorted;
    }
    let after = counts(&ans);
    let mv: Counts = if o.opened {
        if (0..NT).any(|t| after[t] < o.table[t]) { return Err("table tile missing".into()); }
        std::array::from_fn(|t| after[t] - o.table[t])
    } else {
        if pts < 30 { return Err(format!("opening worth {pts}")); }
        after
    };
    if (0..NT).any(|t| mv[t] > o.hand[t]) || total(&mv) == 0 { return Err(format!("not in hand {mv:?}")); }
    let mut ms = if o.opened { vec![] } else { table.to_vec() };
    ms.extend(ans);
    Ok((mv, ms))
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ps = [parse(&a[1]), parse(&a[2])];
    let (pairs, seed): (u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let log = a.get(5).map(|p| Mutex::new(std::fs::File::create(p).unwrap()));
    let next = AtomicU64::new(0);
    let threads = std::thread::available_parallelism().unwrap().get();
    let r: Vec<(Vec<f64>, [f64; 2], [f64; 2], [u64; 2], [u64; 3])> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads).map(|_| s.spawn(|| {
            let mut ag = Agent::new();
            let mut ex: Vec<Option<Ext>> = ps.iter().map(|p| if let P::Ext(c) = p { Some(Ext::new(c)) } else { None }).collect();
            let (mut sc, mut t, mut tmax, mut d, mut ends) = (vec![], [0f64; 2], [0f64; 2], [0u64; 2], [0u64; 3]);
            loop {
                let k = next.fetch_add(1, Relaxed);
                if k >= pairs { break; }
                let mut pair = 0.0;
                for seat in 0..2usize {
                    let mut g = Game::new(seed + k);
                    let mut melds: Vec<Meld> = vec![];
                    // Public events since each seat's last turn.
                    let mut ev: [Vec<String>; 2] = Default::default();
                    let mut fresh = [true; 2];
                    let mut r = Rng::new((seed + k) * 2 + seat as u64 + 77);
                    while !g.finished && g.turn <= 1000 {
                        let (p, who) = (g.active, g.active ^ seat);
                        let o = g.obs();
                        let t0 = Instant::now();
                        let mut placed = None;
                        let mv = match &ps[who] {
                            P::Greedy => greedy(&mut ag.solver, &o),
                            P::Hoarder => hoarder(&mut ag.solver, &o),
                            P::Patient => patient(&mut ag.solver, &o),
                            P::HeldMixed => if r.f32() < 0.15 { greedy(&mut ag.solver, &o) } else { hoarder(&mut ag.solver, &o) },
                            P::HeldLate => greedy(&mut ag.solver, &o).filter(|m| !o.opened || o.bag_n <= 10 || total(m) == total(&o.hand)),
                            P::HeldBig => greedy(&mut ag.solver, &o).filter(|m| !o.opened || o.bag_n == 0 || total(m) >= 8 || total(m) == total(&o.hand)),
                            P::Net(n) => ag.choose(n, &o),
                            P::Safe(n, w, k) => ag.choose_safe(n, &o, *w, *k, &mut r).0,
                            P::Ext(_) => {
                                let q = format!("{{\"new\":{},\"seed\":{},\"seat\":{p},\"turn\":{},\"hand\":{},\"table\":{},\"melds\":{},\"opp_n\":{},\"bag_n\":{},\"opened\":{},\"opp_opened\":{},\"passes\":{},\"events\":{}}}",
                                    std::mem::take(&mut fresh[p]), (seed + k) * 2 + seat as u64, g.turn, list(o.hand), list(o.table), melds_json(&melds),
                                    o.opp_n, o.bag_n, o.opened, o.opp_opened, o.passes, list(ev[p].drain(..)));
                                ex[who].as_mut().unwrap().ask(&q).map(|m| {
                                    let (mv, ms) = referee(&o, &melds, m).unwrap_or_else(|e| panic!("illegal move by {}: {e}\n{q}", a[1 + who]));
                                    placed = Some(ms);
                                    mv
                                })
                            }
                        };
                        let dt = t0.elapsed().as_secs_f64();
                        t[who] += dt; tmax[who] = tmax[who].max(dt); d[who] += 1;
                        if let Some(m) = &mv {
                            melds = placed.unwrap_or_else(|| {
                                let s = ag.solver.solve(&o.table, m, &max_tiles_weights(), !o.opened).unwrap();
                                assert_eq!(s.placed, *m);
                                let mut ms = if o.opened { vec![] } else { melds.clone() };
                                ms.extend(ag.solver.melds());
                                ms
                            });
                        }
                        let e = match &mv {
                            Some(m) => format!("{{\"seat\":{p},\"kind\":\"play\",\"tiles\":{},\"n\":{}}}", list(m), g.n[p] as usize - total(m)),
                            None => format!("{{\"seat\":{p},\"kind\":\"{}\",\"melds\":{},\"n\":{}}}", if o.bag_n > 0 { "draw" } else { "pass" }, melds_json(&melds), g.n[p] + (o.bag_n > 0) as u8),
                        };
                        for x in &mut ev { x.push(e.clone()); }
                        g.play(mv.as_ref());
                        assert_eq!(counts(&melds), g.table);
                    }
                    let score = if g.finished { g.score(seat) as f64 } else { 0.5 };
                    let end = if !g.finished { 2 } else if g.n.contains(&0) { 0 } else { 1 };
                    ends[end] += 1;
                    if let Some(l) = &log {
                        writeln!(l.lock().unwrap(), "{{\"seed\":{},\"a_seat\":{seat},\"a_score\":{score},\"turns\":{},\"end\":\"{}\",\"left\":[{},{}]}}",
                            seed + k, g.turn, ["out", "count", "cap"][end], g.n[seat], g.n[1 - seat]).unwrap();
                    }
                    pair += score / 2.0;
                }
                sc.push(pair);
            }
            (sc, t, tmax, d, ends)
        })).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let sc: Vec<f64> = r.iter().flat_map(|x| x.0.clone()).collect();
    let n = sc.len() as f64;
    let m = sc.iter().sum::<f64>() / n;
    let se = (sc.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0) / n).sqrt();
    let ms = |i: usize| r.iter().map(|x| x.1[i]).sum::<f64>() * 1e3 / r.iter().map(|x| x.3[i]).sum::<u64>() as f64;
    let mx = |i: usize| r.iter().map(|x| x.2[i]).fold(0.0, f64::max) * 1e3;
    let e = |i: usize| r.iter().map(|x| x.4[i]).sum::<u64>();
    println!("{} vs {}: games {} score {:.2}% 95% CI [{:.2},{:.2}] (pairs) ms/move {:.1} / {:.1} max {:.0} / {:.0} ends out {} count {} cap {}",
        a[1], a[2], 2.0 * n, 100.0 * m, 100.0 * (m - 1.96 * se), 100.0 * (m + 1.96 * se), ms(0), ms(1), mx(0), mx(1), e(0), e(1), e(2));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn meld_order_does_not_matter() {
        let j = JOKER as u8;
        let score_any_order = |m: &[u8]| in_order(m).map(|x| x.0);
        assert_eq!(in_order(&[j, 44, 46, 47]).unwrap().1, vec![44, j, 46, 47]);
        assert_eq!(score_any_order(&[4, 2, 3]), Some(12));
        assert_eq!(score_any_order(&[2, 5, j, j]), Some(18)); // 3 J J 6
        assert_eq!(score_any_order(&[2, 4, j, j]), Some(18)); // 3 J 5 J, the best place for the joker
        assert_eq!(score_any_order(&[11, 12, j]), Some(36)); // J 12 13
        assert_eq!(score_any_order(&[12, 25, j]), Some(39));
        assert_eq!(score_any_order(&[12, 25, 12]), None);
        assert_eq!(score_any_order(&[12, 13, 14]), None); // 13 of one colour, 1 2 of the next
        assert_eq!(score_any_order(&[11, 12, 0]), None); // no wrap-around
        assert_eq!(score_any_order(&[2, 6, j]), None);
    }
}
