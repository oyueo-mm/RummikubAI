//! The rest of a game with an empty bag played to its end by the rules of `Rival`, both hands known: pass while the points are ahead,
//! else lay the fewest tiles, the highest first, no joker. Without a network and with the tables of `cover` a whole game takes well under
//! a millisecond, so every move can be asked how it ends. Both players must have opened.
use crate::{cover::Cover, cover::Mix, game::{penalty, total, value_of}, proof::{Goal, Prover}, solver::{Counts, JOKER, NT}};
use std::{collections::HashMap, hash::BuildHasherDefault};

/// How a player of the rules lays tiles: `Plain` like the original, `Safe` never a move after which the other goes out if there is another one.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style { Plain, Safe }

#[derive(Default)]
pub struct Roll { cover: Cover, known: HashMap<u128, bool, BuildHasherDefault<Mix>>, /// Work done, about 0.1 microseconds each.
    pub work: usize, /// The tree also lays single jokers and many tiles at once to get ahead.
    pub full: bool, /// The other player of the tree only follows the plain rules.
    pub solo: bool }

fn key(x: &Counts) -> u128 { (0..NT).fold(0, |a, t| a | (x[t] as u128) << (2 * t)) }

impl Roll {
    /// Whether everything but `off` can lie on the table.
    fn lies(&mut self, off: &Counts) -> bool {
        self.work += 1;
        let k = key(off);
        if let Some(&b) = self.known.get(&k) { return b; }
        if self.known.len() > 1 << 20 { self.known.clear(); }
        let b = self.cover.without(off);
        self.work += 2 + std::mem::take(&mut self.cover.work);
        self.known.insert(k, b);
        b
    }
    /// What the rules lay from `me` against `foe`; `None` is to pass. The hand cannot go out as a whole.
    fn rule(&mut self, me: &Counts, foe: &Counts, style: Style) -> Option<Counts> {
        if penalty(me) < penalty(foe) { return None; }
        let off: Counts = std::array::from_fn(|t| me[t] + foe[t]);
        let mut any = None;
        let mut tiles: Vec<usize> = (0..JOKER).filter(|&t| me[t] > 0).collect();
        tiles.sort_by_key(|&t| std::cmp::Reverse(value_of(t)));
        for &t in &tiles {
            let mut o = off; o[t] -= 1;
            if !self.lies(&o) { continue; }
            let mut m = [0; NT]; m[t] = 1;
            if style == Style::Plain { return Some(m); }
            let mut h = *me; h[t] -= 1;
            if !self.lies(&h) { return Some(m); }
            any = any.or(Some(m));
        }
        if any.is_some() { return any; }
        let mut two = vec![];
        for (i, &a) in tiles.iter().enumerate() { for &b in &tiles[i..] { if a != b || me[a] == 2 { two.push((value_of(a) + value_of(b), a, b)); } } }
        two.sort_by_key(|x| std::cmp::Reverse(x.0));
        for (_, a, b) in two {
            let mut o = off; o[a] -= 1; o[b] -= 1;
            if !self.lies(&o) { continue; }
            let mut m = [0; NT]; m[a] += 1; m[b] += 1;
            if style == Style::Plain { return Some(m); }
            let h: Counts = std::array::from_fn(|t| me[t] - m[t]);
            if !self.lies(&h) { return Some(m); }
            any = any.or(Some(m));
        }
        if any.is_some() { return any; }
        // Three tiles: only whole melds of the hand, which always lie.
        let mut best: Option<(u32, Counts)> = None;
        for v in 0..13 { for c in 0..4 {
            let group: Vec<usize> = (0..4).filter(|&k| k != c).map(|k| k * 13 + v).collect();
            let run: Vec<usize> = if v < 11 { (v..v + 3).map(|n| c * 13 + n).collect() } else { vec![] };
            for g in [group, run] {
                if g.is_empty() || g.iter().any(|&t| me[t] == 0) { continue; }
                let mut m = [0; NT];
                for &t in &g { m[t] = 1; }
                let h: Counts = std::array::from_fn(|t| me[t] - m[t]);
                let p = penalty(&m) + if style == Style::Safe && !self.lies(&h) { 1000 } else { 0 };
                if best.map_or(true, |b| p > b.0) { best = Some((p, m)); }
            }
        } }
        best.map(|b| b.1)
    }
    /// What the game is worth to the player to move (1, 0.5 or 0), who holds `me`, when both play by the rules from here.
    pub fn ends(&mut self, me: &Counts, foe: &Counts, mut passed: bool, styles: [Style; 2]) -> f32 {
        let mut h = [*me, *foe];
        let mut who = 0;
        loop {
            let win = if who == 0 { 1.0 } else { 0.0 };
            if self.lies(&h[1 - who]) { return win; }
            match self.rule(&h[who], &h[1 - who], styles[who]) {
                None if passed => { let (a, b) = (penalty(&h[who]), penalty(&h[1 - who])); return if a == b { 0.5 } else if a < b { win } else { 1.0 - win }; }
                None => passed = true,
                Some(m) => { for t in 0..NT { h[who][t] -= m[t]; } passed = false; }
            }
            who = 1 - who;
        }
    }
    /// `ends` for two players who also ask the prover, `budget` work a question: they play proven wins and avoid moves that are proven to lose.
    pub fn proved(&mut self, p: &mut Prover, me: &Counts, foe: &Counts, mut passed: bool, budget: usize) -> f32 {
        let mut h = [*me, *foe];
        let mut who = 0;
        let mut asked = false; // whether the move before was chosen because this player cannot prove a win now
        loop {
            let (win, a, b) = (if who == 0 { 1.0 } else { 0.0 }, h[who], h[1 - who]);
            p.budget = budget;
            if !asked { if let Some(Some(_)) = p.force(&a, &b, passed, Goal::Win) { return win; } }
            let (x, y) = (penalty(&a), penalty(&b));
            let mut m = None;
            asked = false;
            if x >= y {
                let v = self.moves(&a, &b);
                let mut all: Vec<Option<Counts>> = v.into_iter().map(|t| t.play).filter(|m| m.is_some()).collect();
                all.sort_by_key(|m| m.map_or((0, 0), |m| (total(&m), u32::MAX - penalty(&m))));
                m = all.first().copied().flatten();
                for n in all.into_iter().flatten().take(3) {
                    p.budget = budget;
                    if !matches!(p.force(&b, &std::array::from_fn(|t| a[t] - n[t]), false, Goal::Win), Some(Some(_))) { m = Some(n); asked = true; break; }
                }
            }
            match m {
                None if passed => return if x == y { 0.5 } else if x < y { win } else { 1.0 - win },
                None => passed = true,
                Some(m) => { for t in 0..NT { h[who][t] -= m[t]; } passed = false; }
            }
            who = 1 - who;
        }
    }
}

/// A position of the search: `me` is to move. Each move with how likely it is at first, how often it was tried and what it brought.
struct Spot { mine: bool, me: Counts, foe: Counts, passed: bool, moves: Vec<Try>, open: bool }
struct Try { play: Option<Counts>, prior: f32, n: f32, sum: f32, to: usize }

impl Roll {
    /// Grows a tree of the moves of both players, judged by how the rules end the game, until `sims` games or `most` work are spent.
    /// `first`: the moves at the root, the likely ones first. Returns for each how often it was tried and its mean.
    pub fn grow(&mut self, me: &Counts, foe: &Counts, passed: bool, first: &[Option<Counts>], sims: usize, most: usize, c: f32) -> Vec<(f32, f32)> {
        let n = first.len();
        let mut t = vec![Spot { mine: true, me: *me, foe: *foe, passed, open: true, moves: vec![] }];
        t[0].moves = first.iter().enumerate().map(|(i, m)| Try { play: *m, prior: if i == 0 { 0.5 } else { 0.5 / (n - 1) as f32 }, n: 0.0, sum: 0.0, to: 0 }).collect();
        let start = self.work;
        for _ in 0..sims {
            if self.work - start > most { break; }
            let (mut at, mut path) = (0, vec![]);
            // The worth to the player to move at `at`.
            let mut v = loop {
                if !t[at].open {
                    let x = &t[at];
                    let (a, b, p) = (x.me, x.foe, x.passed);
                    if self.lies(&b) { break 1.0; }
                    let other = self.solo && !x.mine;
                    let v = self.ends(&a, &b, p, if other { [Style::Plain, Style::Safe] } else if self.solo { [Style::Safe, Style::Plain] } else { [Style::Safe; 2] });
                    t[at].moves = if other { vec![Try { play: self.rule(&a, &b, Style::Plain), prior: 1.0, n: 0.0, sum: 0.0, to: 0 }] } else { self.moves(&a, &b) };
                    t[at].open = true;
                    break v;
                }
                let x = &t[at];
                if x.moves.is_empty() { break 1.0; } // it goes out
                let all = x.moves.iter().map(|m| m.n).sum::<f32>();
                let mean = if all > 0.0 { x.moves.iter().map(|m| m.sum).sum::<f32>() / all } else { 0.5 };
                let (mut best, mut most) = (0, f32::MIN);
                for (i, m) in x.moves.iter().enumerate() {
                    let u = if m.n > 0.0 { m.sum / m.n } else { mean - 0.2 } + c * m.prior * (all + 1.0).sqrt() / (1.0 + m.n);
                    if u > most { most = u; best = i; }
                }
                path.push((at, best));
                let m = &x.moves[best];
                if m.play.is_none() && x.passed {
                    let (a, b) = (penalty(&x.me), penalty(&x.foe));
                    path.pop();
                    let w = if a < b { 1.0 } else if a == b { 0.5 } else { 0.0 };
                    let m = &mut t[at].moves[best]; m.n += 1.0; m.sum += w;
                    break w;
                }
                if m.to == 0 {
                    let kept = m.play.map_or(x.me, |p| std::array::from_fn(|k| x.me[k] - p[k]));
                    let new = Spot { mine: !x.mine, me: x.foe, foe: kept, passed: m.play.is_none(), moves: vec![], open: false };
                    t.push(new);
                    let k = t.len() - 1;
                    t[at].moves[best].to = k;
                    at = k;
                } else { at = m.to; }
            };
            for &(s, i) in path.iter().rev() { v = 1.0 - v; let m = &mut t[s].moves[i]; m.n += 1.0; m.sum += v; }
        }
        t[0].moves.iter().map(|m| (m.n, if m.n > 0.0 { m.sum / m.n } else { 0.0 })).collect()
    }
    /// From behind: the highest tiles one after the other, or a meld of the hand where none fits, until the points are ahead.
    fn leap(&mut self, me: &Counts, foe: &Counts) -> Option<Counts> {
        let mut h = *me;
        while penalty(&h) >= penalty(foe) {
            let m = self.rule(&h, foe, Style::Safe)?;
            for t in 0..NT { h[t] -= m[t]; }
            if self.lies(&h) { return None; }
        }
        Some(std::array::from_fn(|t| me[t] - h[t])).filter(|m| total(m) > 0)
    }
    /// To pass, every single tile that fits, and what the rules lay, which is the likeliest.
    fn moves(&mut self, me: &Counts, foe: &Counts) -> Vec<Try> {
        let off: Counts = std::array::from_fn(|t| me[t] + foe[t]);
        let likely = self.rule(me, foe, Style::Safe);
        let mut v = vec![likely];
        if likely.is_some() { v.push(None); }
        for t in (0..JOKER).filter(|&t| me[t] > 0) {
            let mut o = off; o[t] -= 1;
            let mut m = [0; NT]; m[t] = 1;
            if likely == Some(m) || !self.lies(&o) { continue; }
            let mut h = *me; h[t] -= 1;
            if !self.lies(&h) { v.push(Some(m)); }
        }
        if self.full {
            if me[JOKER] > 0 {
                let (mut o, mut h, mut m) = (off, *me, [0; NT]);
                o[JOKER] -= 1; h[JOKER] -= 1; m[JOKER] = 1;
                if self.lies(&o) && !self.lies(&h) { v.push(Some(m)); }
            }
            if let Some(m) = self.leap(me, foe) { if !v.contains(&Some(m)) { v.push(Some(m)); } }
        }
        let n = v.len();
        v.into_iter().enumerate().map(|(i, play)| Try { play, prior: if n == 1 { 1.0 } else if i == 0 { 0.5 } else { 0.5 / (n - 1) as f32 }, n: 0.0, sum: 0.0, to: 0 }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{endgame::goes_out, game::{Game, Obs}, policy::Agent, rival::Rival, review::after};

    /// Positions with an empty bag where both have opened, from games between rule players.
    fn positions(n: u64) -> Vec<Obs> {
        let (mut ag, p) = (Agent::new(), Rival::parse(""));
        let mut v = vec![];
        for seed in 0..n {
            let mut g = Game::new(5000 + seed);
            while !g.finished && g.turn < 400 {
                let o = g.obs();
                if o.bag_n == 0 && o.opened && o.opp_opened { v.push(o.clone()); }
                let m = p.choose(&mut ag, &o);
                g.play(m.as_ref());
            }
        }
        v
    }
    /// The quick rules lay as many tiles and points as those of `Rival`, wherever these lay up to three; a safe move is safe.
    #[test]
    fn quick_rules_are_the_rules() {
        let (mut ag, mut r, p) = (Agent::new(), Roll::default(), Rival::parse(""));
        let (mut laid, mut passed, mut safe) = (0, 0, 0);
        for o in positions(12) {
            let foe = o.unseen();
            let slow = p.choose(&mut ag, &o);
            if slow.map_or(false, |m| total(&m) == total(&o.hand)) { assert!(r.lies(&foe)); continue; }
            assert!(!r.lies(&foe));
            let quick = r.rule(&o.hand, &foe, Style::Plain);
            match (slow, quick) {
                // `candidates` leaves some pairs out, so these may find a higher one.
                (Some(a), Some(b)) if total(&a) <= 2 => { assert!(total(&b) < total(&a) || total(&b) == total(&a) && penalty(&b) >= penalty(&a), "{a:?} {b:?}"); if total(&b) == 1 { assert_eq!(penalty(&a), penalty(&b)); } laid += 1; }
                (None, None) => passed += 1,
                (None, Some(_)) => panic!("lays where the rules pass"),
                _ => {}
            }
            for (i, t) in r.moves(&o.hand, &foe).iter().enumerate() {
                if let Some(m) = t.play {
                    assert!((0..NT).all(|k| m[k] <= o.hand[k]));
                    assert!(r.lies(&std::array::from_fn(|k| o.hand[k] - m[k] + foe[k])));
                    if i > 0 { assert!(!goes_out(&mut ag.solver, &after(&o, &t.play), &foe)); safe += 1; }
                }
            }
        }
        assert!(laid > 60 && passed > 30 && safe > 300, "{laid} {passed} {safe}");
    }
    /// `ends` is the score of the game that two plain players play.
    #[test]
    fn a_quick_game_ends_like_the_real_one() {
        let (mut ag, mut r, p) = (Agent::new(), Roll::default(), Rival::parse(""));
        let (mut same, mut all) = (0, 0);
        for seed in 0..16 {
            let mut g = Game::new(7000 + seed);
            let mut said = None;
            while !g.finished && g.turn < 400 {
                let o = g.obs();
                if said.is_none() && o.bag_n == 0 && o.opened && o.opp_opened { said = Some((g.active, r.ends(&o.hand, &o.unseen(), o.passes > 0, [Style::Plain; 2]))); }
                let m = p.choose(&mut ag, &o);
                g.play(m.as_ref());
            }
            if let Some((who, v)) = said { all += 1; same += (v == g.score(who)) as usize; }
        }
        assert!(all > 10 && same * 10 >= all * 9, "{same} of {all}"); // tiles of equal points may be laid in another order
    }
}
