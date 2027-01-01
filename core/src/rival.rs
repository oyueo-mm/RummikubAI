//! Adaptive Hoarder (github.com/mwell45r/rummikub-strategy-lab, `AH`) written again and made stronger. An opponent
//! (`strong:KEY=VALUE,...`), and with the network's advice what the web AI does once the bag is empty (`Rival::shipped`). It has no neural network. With no keys it plays the rules of the original:
//! open with the fewest tiles, draw until the whole hand goes down, and with an empty bag pass while its points are below
//! the opponent's, else play the fewest tiles without a joker. Never train against it.
//!
//! - `open=N`   opens only when at most N tiles are left in the bag, the opponent has opened or it goes out (92: at once)
//! - `wait=N`   once the opponent has opened, opens only when at most N tiles are left (92: at once)
//! - `late=N`   with 1 to N tiles in the bag it also plays, as with an empty bag, when its points are above `pct`
//! - `pct=P`    of what the opponent holds, taken as its share of the unseen points (100)
//! - `few=0`    plays the most tiles instead of the fewest, wherever it breaks up its hand
//! - `near=N`   puts down all it can while the bag lasts and the opponent holds at most N tiles (0: never)
//! - `prove=W`  with an empty bag it asks our prover (`proof.rs`) with W work a question, and `extra=W` more a move:
//!   it plays proven wins, avoids moves that let the opponent go out or that are proven to lose, and takes proven draws
//! - `most=N`   after N moves that are proven to lose the next one is played without a question, for with large hands each takes long
//! - `mix=3`    with a network (`ends:` of player.rs) and no proven win, the moves of `endgame::look_ahead` come first where it expects at
//!   least `by` percent more than from the move of the rules
use crate::{endgame::{goes_out, follow, look_ahead, turned, DEEP_WORK, EXTRA, PROOF}, net::Net, game::*, policy::*, proof::*, roll::Style, review::after, solver::*};

#[derive(Clone, Debug, PartialEq)]
pub struct Rival { pub open: u8, pub wait: u8, pub late: u8, pub pct: u32, pub few: bool, pub near: u8, pub prove: usize, pub extra: usize, pub mix: u8, pub by: u32, pub most: usize, pub roll: u8, pub sims: usize, pub wide: u32, pub gap: u32, pub deep: usize, pub alt: bool, pub full: bool, pub joker: bool, pub sure: u8, pub solo: bool }

impl Rival {
    pub fn parse(s: &str) -> Self {
        let mut r = Rival { open: 92, wait: 92, late: 0, pct: 100, few: true, near: 0, prove: 0, extra: 0, mix: 0, by: 0, most: usize::MAX, roll: 0, sims: 0, wide: 100, gap: 0, deep: 0, alt: false, full: false, joker: true, sure: 0, solo: false };
        for (k, v) in s.split(',').filter(|x| !x.is_empty()).map(|x| x.split_once('=').expect("KEY=VALUE")) {
            let n: usize = v.parse().unwrap();
            match k {
                "open" => r.open = n as u8, "wait" => r.wait = n as u8, "late" => r.late = n as u8, "pct" => r.pct = n as u32, "few" => r.few = n != 0,
                "near" => r.near = n as u8, "prove" => r.prove = n, "extra" => r.extra = n, "mix" => { assert!(n == 0 || n == 3, "mix 1 and 2 were tried and removed"); r.mix = n as u8 } "by" => r.by = n as u32, "most" => r.most = n, "roll" => r.roll = n as u8, "sims" => r.sims = n, "wide" => r.wide = n as u32, "gap" => r.gap = n as u32, "deep" => r.deep = n, "alt" => r.alt = n != 0, "full" => r.full = n != 0, "joker" => r.joker = n != 0, "sure" => r.sure = n as u8, "solo" => r.solo = n != 0,
                _ => panic!("unknown key {k}"),
            }
        }
        r
    }

    /// The empty bag of the web AI (`endgame::play_out`).
    pub fn shipped() -> Self { Rival { open: 92, wait: 92, late: 0, pct: 100, few: true, near: 0, prove: PROOF, extra: EXTRA, mix: 3, by: 5, most: 3, roll: 0, sims: 0, wide: 100, gap: 0, deep: 0, alt: false, full: false, joker: true, sure: 0, solo: false } }

    pub fn choose(&self, ag: &mut Agent, o: &Obs) -> Option<Counts> { self.judge(ag, None, o).0 }
    /// The move and its worth (1 won, 0.5 drawn, 0 lost) where that is certain.
    pub fn judge(&self, ag: &mut Agent, net: Option<&Net>, o: &Obs) -> (Option<Counts>, Option<f32>) { let r = self.weighed(ag, net, o); (r.0, r.1) }
    /// The same and what the network said of the move, if it was asked.
    pub fn weighed(&self, ag: &mut Agent, net: Option<&Net>, o: &Obs) -> (Option<Counts>, Option<f32>, Option<f32>) {
        let mut said = vec![];
        let (m, v) = self.pick(ag, net, o, &mut said);
        (m, v, said.iter().find(|x| x.0 == m).map(|x| x.1))
    }
    fn pick(&self, ag: &mut Agent, net: Option<&Net>, o: &Obs, said: &mut Vec<(Option<Counts>, f32)>) -> (Option<Counts>, Option<f32>) {
        let sure = |m: Option<Counts>| {
            let count = penalty(&o.hand).cmp(&penalty(&o.unseen()));
            (m, if m.is_none() && ends_by_passing(o) { Some(if count.is_lt() { 1.0 } else if count.is_eq() { 0.5 } else { 0.0 }) } else { None })
        };
        let Some(all) = greedy(&mut ag.solver, o) else { return sure(None) };
        if total(&all) == total(&o.hand) { return (Some(all), Some(1.0)); }
        if !o.opened {
            if o.bag_n > if o.opp_opened { self.wait } else { self.open } { return sure(None); }
            ag.ready = None;
            candidates(&mut ag.solver, o, &mut ag.cands);
            // Like the original it keeps its jokers, even if it cannot open without them.
            return sure(ag.cands.iter().filter(|m| m[JOKER] == 0).min_by_key(|m| (total(m), penalty(m))).copied());
        }
        if o.bag_n > 0 {
            if o.opp_n <= self.near { return (Some(all), None); }
            // The opponent's share of the points nobody has seen.
            let theirs = penalty(&o.unseen()) * o.opp_n as u32 / (o.opp_n + o.bag_n) as u32;
            if o.bag_n > self.late || penalty(&o.hand) * 100 <= theirs * self.pct { return (None, None); }
            return (self.ranked(ag, o).into_iter().flatten().next(), None);
        }
        let foe = o.unseen();
        let ahead = penalty(&o.hand) * 100 < penalty(&foe) * self.pct;
        // Its own order of preference, best first; `None` is to pass.
        let mut order = self.ranked(ag, o);
        order.insert(if ahead { 0 } else { order.iter().take_while(|m| m.map_or(false, |m| m[JOKER] == 0)).count() }, None);
        if self.prove == 0 { return sure(order[0]); }
        let (m, v) = self.settle(ag, net, o, &foe, order, said);
        (m, v.or(sure(m).1))
    }

    /// All plays considered: without jokers first, then in the order of its rule.
    fn ranked(&self, ag: &mut Agent, o: &Obs) -> Vec<Option<Counts>> {
        candidates(&mut ag.solver, o, &mut ag.cands);
        ag.ready = Some((o.hand, o.table, o.opened));
        let v: Vec<f32> = ag.cands.iter().map(|m| {
            let n = total(m) as f32;
            penalty(m) as f32 - if m[JOKER] > 0 { 4e6 } else { 0.0 } + if self.few { -1e4 * n } else { 1e4 * n }
        }).collect();
        let mut order: Vec<usize> = (0..v.len()).collect();
        best_first(&mut order, &v);
        order.into_iter().map(|i| Some(ag.cands[i])).collect()
    }

    /// Puts the moves that the network has followed first, best first (see `mix`).
    fn advise(&self, ag: &mut Agent, net: &Net, o: &Obs, foe: &Counts, order: &mut Vec<Option<Counts>>) -> Vec<(Option<Counts>, f32)> {
        let before = std::mem::replace(&mut ag.work, DEEP_WORK);
        let start = ag.solver.work;
        let (m, v) = look_ahead(ag, net, o, &[5, 2]);
        let long = ag.solver.work - start > DEEP_WORK;
        let f = &ag.followed;
        let worth: Vec<f32> = f.iter().map(|x| x.1).collect();
        let mut by: Vec<usize> = (0..f.len()).filter(|&i| f[i].0 != m).collect();
        best_first(&mut by, &worth);
        let mut others = vec![(m, v)];
        others.extend(by.into_iter().map(|i| f[i]));
        let mine = order[0];
        let known = others.iter().find(|x| x.0 == mine).map(|x| x.1);
        let worth = known.unwrap_or_else(|| {
            let a = after(o, &mine);
            if mine.is_none() && o.passes > 0 { return 0.0; } // it does not win the count
            if long { return v; } // a second look would take too long: keep to the rules
            // Stops at the first reply that makes it worse than what is asked for.
            1.0 - follow(ag, net.end.as_deref().unwrap_or(net), &turned(&a, *foe), &[2], v - self.by as f32 / 100.0).1
        });
        let take = v - worth > self.by as f32 / 100.0;
        ag.work = before;
        if take {
            let rest = std::mem::replace(order, others.iter().map(|x| x.0).collect());
            order.extend(rest.into_iter().filter(|m| others.iter().all(|x| x.0 != *m)));
        }
        others
    }

    /// Puts the moves first after which the rules of both players lead to a win. `roll` adds 1: against the plain rules, 2: against safe ones.
    fn ask_ends(&self, ag: &mut Agent, o: &Obs, foe: &Counts, order: &mut Vec<Option<Counts>>) {
        if self.gap > 0 {
            let mut first: Vec<Option<Counts>> = order.iter().copied().filter(|m| (m.is_some() || o.passes == 0) && !goes_out(&mut ag.solver, &after(o, m), foe)).collect();
            let plain = |m: &Option<Counts>| m.map_or(0, |m| m[JOKER]);
            let usual = first.first().map_or(0, plain);
            if !self.joker { first.retain(|m| plain(m) <= usual); }
            if first.len() < 2 { return; }
            ag.roll.full = self.full;
            ag.roll.solo = self.solo;
            let seen = ag.roll.grow(&o.hand, foe, o.passes > 0, &first, self.sims, 40_000_000, self.wide as f32 / 100.0);
            let best = (1..first.len()).fold(0, |b, i| if seen[i].0 > seen[b].0 { i } else { b });
            // The move it would play anyway keeps its place unless the games end much better after another one.
            let gap = self.gap as f32 / 100.0;
            if seen[best].1 - seen[0].1 <= gap { return; }
            let mut pick = best;
            if self.deep > 0 {
                // Against an opponent who proves: the first move that wins there too, its own before all others.
                let mut by: Vec<usize> = (1..first.len()).filter(|&i| seen[i].1 - seen[0].1 > gap).collect();
                best_first(&mut by, &seen.iter().map(|x| x.0).collect::<Vec<_>>());
                by.truncate(3);
                if self.alt { by.push(0); } else { by.insert(0, 0); }
                let mut q = Prover::new(0);
                pick = by.into_iter().find(|&i| {
                    let kept = first[i].map_or(o.hand, |m| std::array::from_fn(|t| o.hand[t] - m[t]));
                    1.0 - ag.roll.proved(&mut q, foe, &kept, first[i].is_none(), self.deep) > 0.5
                }).unwrap_or(best);
            }
            if pick > 0 && std::env::var("LOGO").is_ok() { let d = |m: Option<Counts>| m.map_or("pass".into(), |m| format!("{}/{}{}", total(&m), penalty(&m), if m[JOKER] > 0 { "J" } else { "" })); println!("OVER {}/{}:{}/{} {} -> {} {:.2} {:.2}", total(&o.hand), penalty(&o.hand), total(foe), penalty(foe), d(first[0]), d(first[pick]), seen[0].1, seen[pick].1); }
            if pick > 0 { order.retain(|m| *m != first[pick]); order.insert(0, first[pick]); }
            return;
        }
        let worth: Vec<f32> = order.iter().map(|m| {
            if m.is_none() && o.passes > 0 { return -1.0; }
            let kept = m.map_or(o.hand, |m| std::array::from_fn(|t| o.hand[t] - m[t]));
            [Style::Plain, Style::Safe].iter().enumerate().filter(|x| self.roll >> x.0 & 1 == 1).map(|x| 1.0 - ag.roll.ends(foe, &kept, m.is_none(), [*x.1, Style::Safe])).sum()
        }).collect();
        let mut by: Vec<usize> = (0..order.len()).collect();
        best_first(&mut by, &worth);
        *order = by.into_iter().map(|i| order[i]).collect();
        if self.sims > 0 {
            let first: Vec<Option<Counts>> = order.iter().copied().filter(|m| (m.is_some() || o.passes == 0) && !goes_out(&mut ag.solver, &after(o, m), foe)).collect();
            if first.len() < 2 { return; }
            let seen = ag.roll.grow(&o.hand, foe, o.passes > 0, &first, self.sims, 40_000_000, self.wide as f32 / 100.0);
            let worth: Vec<f32> = seen.iter().map(|x| x.0 + x.1).collect();
            let mut by: Vec<usize> = (0..first.len()).collect();
            best_first(&mut by, &worth);
            let rest: Vec<_> = order.iter().copied().filter(|m| !first.contains(m)).collect();
            *order = by.into_iter().map(|i| first[i]).chain(rest).collect();
        }
    }

    /// The first move of `order` that is not known to lose, unless the prover has something better.
    fn settle(&self, ag: &mut Agent, net: Option<&Net>, o: &Obs, foe: &Counts, mut order: Vec<Option<Counts>>, said: &mut Vec<(Option<Counts>, f32)>) -> (Option<Counts>, Option<f32>) {
        let passed = o.passes > 0;
        // Passing after a pass ends the game, so its value is known.
        let count = (penalty(&o.hand), total(&o.hand)).cmp(&(penalty(foe), total(foe)));
        // `judge` counts. Equal points only draw, whatever the number of tiles: first ask for a win.
        let tie = passed && penalty(&o.hand) == penalty(foe) && count.is_lt();
        if passed && count.is_lt() && !(tie && o.opp_opened) { return (None, None); }
        let both = o.opp_opened;
        let mut extra = self.extra;
        let mut given = self.prove + extra / 2;
        let mut p = Prover::new(given);
        // One question may use half of what is left beyond its own share.
        let mut next = |p: &mut Prover| {
            extra -= (given - p.budget).saturating_sub(self.prove).min(extra);
            given = self.prove + extra / 2;
            p.budget = given;
        };
        let laid = |r: Counts| -> Counts { std::array::from_fn(|t| o.hand[t] - r[t]) };
        let mut draw = None;
        if both {
            match p.force(&o.hand, foe, passed, Goal::Win) {
                Some(Some(Way::Keep(r))) => return (Some(laid(r)), Some(1.0)),
                Some(Some(Way::Pass)) => return (None, Some(1.0)),
                _ => {}
            }
            if tie { return (None, None); }
            next(&mut p);
            draw = match p.force(&o.hand, foe, passed, Goal::Draw) {
                Some(Some(Way::Keep(r))) => Some(Some(laid(r))),
                Some(Some(Way::Pass)) => Some(None),
                _ => None,
            };
        }
        if let Some(n) = net.filter(|_| self.mix > 0) { *said = self.advise(ag, n, o, foe, &mut order); }
        if both && self.roll > 0 && (self.sure == 0 || o.opp_ways[1] == 0 && o.opp_ways[0] >= self.sure) { self.ask_ends(ag, o, foe, &mut order); }
        let (mut safe, mut lost) = (vec![], 0);
        for m in &order {
            if m.is_none() && passed { continue; } // it loses or ties the count
            if goes_out(&mut ag.solver, &after(o, m), foe) { continue; }
            safe.push(*m);
            if both && lost < self.most {
                next(&mut p);
                let kept = m.map_or(o.hand, laid);
                if let Some(Some(_)) = p.force(foe, &kept, m.is_none(), Goal::Win) { lost += 1; continue; }
            }
            return (*m, None);
        }
        if let Some(d) = draw { return (d, Some(0.5)); }
        if let Some(m) = safe.first() { return (*m, None); }
        if passed && count.is_eq() { return (None, None); }
        // Every move looked at lets the opponent go out: is there any that does not?
        next(&mut p);
        if both { if let Some(r) = p.defence(&o.hand, foe, 1 << 17) { return (Some(laid(r)), None); } }
        (order[0], None)
    }
}

/// When to wait while the bag lasts, for an AI that decides everything else itself. An experiment.
/// - `open`: before the opponent has opened, opens only when at most this many tiles are left in the bag (92: no rule)
/// - `least`: opens as `Rival` does, at once and with the fewest tiles
/// - `after`: once open, plays only when at most this many tiles are left (92: no rule, 0: only draws until the bag is empty)
/// Going out is always allowed.
#[derive(Clone, Debug)]
pub struct Late { pub open: u8, pub least: bool, pub after: u8 }
impl Late {
    /// The move that the rules demand, or `None` where they leave the choice to the AI.
    pub fn rule(&self, ag: &mut Agent, o: &Obs) -> Option<Option<Counts>> {
        if o.bag_n == 0 { return None; }
        let wait = if o.opened { o.bag_n > self.after } else { !o.opp_opened && o.bag_n > self.open };
        if !wait && (o.opened || !self.least) { return None; }
        let all = greedy(&mut ag.solver, o);
        if all.map_or(true, |m| total(&m) == total(&o.hand)) { return Some(all); }
        if wait { return Some(None); }
        ag.ready = None;
        candidates(&mut ag.solver, o, &mut ag.cands);
        Some(ag.cands.iter().filter(|m| m[JOKER] == 0).min_by_key(|m| (total(m), penalty(m))).copied())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without keys it plays the original's rules, seen here on the ones that are easy to state.
    #[test]
    fn no_keys_are_the_rules_of_adaptive_hoarder() {
        let (mut ag, plain) = (Agent::new(), Rival::parse(""));
        let mut played = 0;
        for seed in 0..40 {
            let mut g = Game::new(seed);
            while !g.finished && g.turn < 400 {
                let o = g.obs();
                let a = plain.choose(&mut ag, &o);
                if let Some(m) = a.filter(|m| total(m) < total(&o.hand)) {
                    assert_eq!(m[JOKER], 0);
                    if o.opened { played += 1; assert!(o.bag_n == 0 && penalty(&o.hand) >= penalty(&o.unseen())); }
                }
                g.play(a.as_ref());
            }
        }
        assert!(played > 40, "{played}");
    }
    /// The keys under which `arena` has measured the web AI's endgame.
    #[test]
    fn the_shipped_rules_are_the_measured_ones() {
        assert_eq!(Rival::shipped(), Rival::parse("prove=1500000,extra=12000000,mix=3,by=5,most=3"));
    }
    /// Equal points after a pass would draw, but D7 wins (found by the reviewer of 31 December and by trying everything).
    #[test]
    fn a_tie_is_not_taken_where_a_win_is_proven() {
        let t = |s: &str| { let mut h = [0; NT]; for x in s.split(' ') { h[if x == "J" { JOKER } else { (x.as_bytes()[0] - b'A') as usize * 13 + x[1..].parse::<usize>().unwrap() - 1 }] += 1; } h };
        let (hand, foe) = (t("A13 A13 C13 C13 D7 D11 D11 J"), t("B13 B13 C2 C12 C12 D3 D13 D13 J"));
        let o = Obs { hand, table: std::array::from_fn(|i| 2 - hand[i] - foe[i]), opp_n: 9, bag_n: 0, opened: true, opp_opened: true, passes: 1, streak: 0, opp_streak: 1, opp_ways: [0; 2] };
        let (m, v) = Rival::shipped().judge(&mut Agent::new(), None, &o);
        assert!(m.is_some() && v == Some(1.0));
    }
    /// With the prover it always finishes a legal game and wins more than half against itself without it.
    #[test]
    fn the_prover_helps() {
        let mut ag = Agent::new();
        let ps = [Rival::parse("prove=30000,extra=60000"), Rival::parse("")];
        let mut won = 0.0;
        for k in 0..24 {
            let mut g = Game::new(900 + k / 2);
            let seat = (k % 2) as usize;
            while !g.finished && g.turn < 1000 {
                let m = ps[g.active ^ seat].choose(&mut ag, &g.obs());
                g.play(m.as_ref());
            }
            won += if g.finished { g.score(seat) } else { 0.5 };
        }
        assert!(won > 12.0, "{won} of 24");
    }
    /// While the bag lasts `late:40:1:0` plays exactly like the rival with `open=40`.
    #[test]
    fn waiting_rules_match_the_rival() {
        let (mut ag, a, l) = (Agent::new(), Rival::parse("open=40"), Late { open: 40, least: true, after: 0 });
        let mut seen = 0;
        for seed in 0..40 {
            let mut g = Game::new(3000 + seed);
            while !g.finished && g.turn < 400 {
                let o = g.obs();
                let m = a.choose(&mut ag, &o);
                if o.bag_n > 0 { assert_eq!(l.rule(&mut ag, &o), Some(m)); seen += 1; }
                g.play(m.as_ref());
            }
        }
        assert!(seen > 1000, "{seen}");
    }
}
