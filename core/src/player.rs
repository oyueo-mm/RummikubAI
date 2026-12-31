//! Every kind of AI that can be measured, named by one string (listed in bin/arena.rs).
use crate::{near::{near, Near}, endgame::{look_ahead, proven, sampled, WORK}, game::*, net::*, policy::*, rival::{Late, Rival}, rng::Rng, search::*, solver::Counts};

pub enum Player { Greedy, Hoarder, Patient, Miser, Net(Net), Safe(Net, usize, usize, Vec<usize>), Search(Net, Cfg), Think(Net, Net, Cfg, bool), Old(Net), Deep(Net, Vec<usize>, usize), Prove(Net, Vec<usize>, usize, usize, usize), Near(Box<Player>, Near), Strong(Rival), Late(Box<Player>, Late), Ends(Box<Player>, Rival, bool) }
impl Player {
    pub fn parse(s: &str) -> Self {
        let x: Vec<&str> = s.split(':').collect();
        match x[0] {
            "net" => Player::Net(Net::load(x[1])),
            "safe" => Player::Safe(Net::load(x[1]), x[2].parse().unwrap(), x[3].parse().unwrap(),
                x.get(4).map_or(vec![], |s| s.split('-').map(|k| k.parse().unwrap()).collect())),
            "search" => Player::Search(Net::load(x[1]), Cfg { worlds: x[2].parse().unwrap(), keep: x[3].parse().unwrap(),
                    horizon: x[4].parse().unwrap(), belief: x[5] == "1", prior: x[6].parse().unwrap(), margin: x[7].parse().unwrap() }),
            "think" | "peek" => { let n = |i: usize| x[i].parse::<f32>().unwrap(); Player::Think(Net::load(x[1]), Net::load(x[2]), Cfg { worlds: n(3) as usize, keep: n(4) as usize,
                        horizon: n(5) as u32, belief: false, prior: n(6), margin: n(7) }, x[0] == "peek") }
            "deep" | "web19" => Player::Deep(Net::load(x[1]), x[2].split('-').map(|k| k.parse().unwrap()).collect(), x[3].parse().unwrap()),
            "prove" => Player::Prove(Net::load(x[1]), x[2].split('-').map(|k| k.parse().unwrap()).collect(), x[3].parse().unwrap(), x[4].parse().unwrap(), x.get(5).map_or(0, |b| b.parse().unwrap())),
            // near:BAG:KEEP:WORLDS:Z:BUDGET:prove:… is that AI with `near` while the bag holds 1 to BAG tiles; know:… is the same but sees the
            // opponent's tiles, to measure what that is worth
            "near" | "know" => Player::Near(Box::new(Player::parse(&x[6..].join(":"))), Near { bag: x[1].parse().unwrap(), keep: x[2].parse().unwrap(), worlds: x[3].parse().unwrap(), z: x[4].parse().unwrap(), budget: x[5].parse().unwrap(), peek: x[0] == "know" }),
            // strong:KEY=VALUE,... : `Rival`. late:OPEN:PICK:AFTER:prove:... : that AI with the waiting rules of `Late`
            "strong" => Player::Strong(Rival::parse(x[1])),
            "late" => Player::Late(Box::new(Player::parse(&x[4..].join(":"))), Late { open: x[1].parse().unwrap(), least: x[2] == "1", after: x[3].parse().unwrap() }),
            // ends:KEYS:BOTH:prove:... : that AI until the bag is empty and then `Rival` with KEYS, with BOTH=1 only if both have opened
            "ends" => Player::Ends(Box::new(Player::parse(&x[3..].join(":"))), Rival::parse(x[1]), x[2] == "1"),
            "old" => Player::Old(Net::load(x[1])),
            "greedy" => Player::Greedy,
            "hoarder" => Player::Hoarder,
            "patient" => Player::Patient,
            "miser" => Player::Miser,
            _ => panic!("unknown agent {s}"),
        }
    }
    /// The move for `o`. `ev`: the opponent's draws so far; `foe`: their hand, which only `peek` looks at.
    pub fn choose(&self, ag: &mut Agent, o: &Obs, ev: &[Draw], foe: &Counts, r: &mut Rng) -> Option<Counts> {
        match self { Player::Greedy => greedy(&mut ag.solver, o), Player::Hoarder => hoarder(&mut ag.solver, o), Player::Patient => patient(&mut ag.solver, o), Player::Miser => miser(&mut ag.solver, o), Player::Net(n) => ag.choose(n, o), Player::Safe(n, _, _, e) if !e.is_empty() && o.bag_n == 0 => look_ahead(ag, n, o, if e.len() == 4 { &e[..1] } else { e }).0,
            Player::Safe(n, _, _, e) if e.len() == 4 && o.bag_n > 0 && o.bag_n as usize <= e[1] => sampled(ag, n, o, e[2], e[3], r).0,
            Player::Deep(n, k, w) if o.bag_n == 0 => { ag.work = *w; let m = look_ahead(ag, n, o, k).0; ag.work = WORK; m }
            Player::Prove(n, k, w, b, extra) if o.bag_n == 0 => { ag.work = *w; let m = proven(ag, n, o, k, *b, *extra).0; ag.work = WORK; m }
            Player::Deep(n, ..) | Player::Prove(n, ..) => ag.choose_safe(n, o, 64, 8, r).0,
            Player::Near(p, c) => match &**p {
                Player::Prove(n, ..) if o.bag_n > 0 && o.bag_n as usize <= c.bag => near(ag, n, o, c, foe, r).0,
                p => p.choose(ag, o, ev, foe, r) },
            Player::Strong(a) => a.choose(ag, o),
            Player::Late(p, l) => match l.rule(ag, o) { Some(m) => m, None => p.choose(ag, o, ev, foe, r) },
            Player::Ends(p, a, both) if o.bag_n == 0 && (!both || o.opened && o.opp_opened) => a.judge(ag, if let Player::Prove(n, ..) | Player::Old(n) = &**p { Some(n) } else { None }, o).0,
            Player::Ends(p, ..) => p.choose(ag, o, ev, foe, r),
            Player::Old(n) if o.bag_n == 0 => { ag.rescue = false; let m = look_ahead(ag, n, o, &[8]).0; ag.rescue = true; m }
            Player::Old(n) => ag.choose_safe(n, o, 64, 8, r).0,
            Player::Safe(n, w, k, _) => ag.choose_safe(n, o, *w, *k, r).0,
            Player::Search(n, c) => ag.search(n, o, ev, c, r).0,
            Player::Think(n, ..) if o.bag_n == 0 => look_ahead(ag, n, o, &[8]).0,
            Player::Think(n, q, c, peek) => ag.think(n, q, o, c, if *peek { Some(foe) } else { None }, r).0 }
    }
    /// Rule bots do not estimate anything.
    pub fn is_bot(&self) -> bool { matches!(self, Player::Greedy | Player::Hoarder | Player::Patient | Player::Miser | Player::Strong(_)) }
}
