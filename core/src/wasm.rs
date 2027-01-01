//! Minimal C ABI for JavaScript. All data goes through one byte buffer.
//! Input layout (IO): hand[53] table[53] oppN bagN opened oppOpened passes streak oppStreak nEvents,
//! then per event: table[53] opened sinceDraws sincePlaced[53].
use crate::{game::*, net::*, policy::Agent, rng::Rng, search::*, solver::*};

static mut IO: [u8; 4096] = [0; 4096];
static mut RAW: [i16; NP] = [0; NP];
struct State { net: Net, ag: Agent, value: f32, judged: [f32; 6] }
static mut ST: Option<State> = None;

#[allow(static_mut_refs)]
fn io() -> &'static mut [u8; 4096] { unsafe { &mut IO } }
#[allow(static_mut_refs)]
fn st() -> &'static mut State {
    unsafe { ST.get_or_insert_with(|| State { net: Net::new(vec![0.0; NP], vec![]), ag: Agent::new(), value: 0.0, judged: [0.0; 6] }) }
}

#[no_mangle] pub extern "C" fn io_ptr() -> *mut u8 { io().as_mut_ptr() }
#[no_mangle] pub extern "C" fn weights_ptr() -> *mut i16 { &raw mut RAW as *mut i16 }
#[no_mangle] pub extern "C" fn weights_len() -> usize { NP }
/// Call after filling the weight buffer with fixed-point values of step `scale`. Network 0 replaces what was loaded;
/// the ones after it are averaged with it, or judge the game once the bag is empty (`Net::join`).
#[no_mangle] #[allow(static_mut_refs)]
pub extern "C" fn load_weights(scale: f32, index: usize) {
    let s = st();
    let w = (0..NP).map(|i| unsafe { RAW[i] } as f32 * scale).collect();
    if index == 0 { s.net = Net::new(w, vec![]); } else { s.net.join(Net::new(w, vec![])); }
}

fn counts(b: &[u8]) -> Counts { b[..NT].try_into().unwrap() }

fn seen(b: &[u8]) -> Obs {
    let m = &b[2 * NT..];
    Obs { hand: counts(b), table: counts(&b[NT..]), opp_n: m[0], bag_n: m[1], opened: m[2] == 1,
        opp_opened: m[3] == 1, passes: m[4], streak: m[5], opp_streak: m[6], opp_ways: [0; 2] }
}

/// worlds = 0: network only. horizon = 0: network, weighed by the opponent's chance to go out next. worlds < 0: exact "most tiles" policy.
/// Returns 1 and writes the placed counts to IO, or 0 to draw.
#[no_mangle]
pub extern "C" fn decide(worlds: i32, keep: u32, horizon: u32, prior: f32, margin: f32, seed: u32) -> i32 {
    let b = io();
    let m = &b[2 * NT..];
    let o = seen(b);
    let ev: Vec<Draw> = (0..m[7] as usize).map(|i| {
        let e = &m[8 + i * (2 * NT + 2)..];
        Draw { table: counts(e), opened: e[NT] == 1, since_draws: e[NT + 1], since_placed: counts(&e[NT + 2..]) }
    }).collect();
    let s = st();
    let mv = if worlds < 0 { s.value = 0.5; greedy(&mut s.ag.solver, &o) }
    else if worlds == 0 {
        let v = s.ag.evaluate(&s.net, &o);
        let i = crate::policy::argmax(&v);
        s.value = v[i].min(1.0);
        s.ag.cands.get(i).copied()
    } else if horizon == 0 {
        let (mv, v) = if o.bag_n == 0 { crate::endgame::play_out(&mut s.ag, &s.net, &o, keep as usize, false) } else {
            s.ag.choose_safe(&s.net, &o, worlds as usize, keep as usize, &mut Rng::new(seed as u64))
        };
        s.value = v;
        mv
    } else {
        let cfg = Cfg { worlds: worlds as usize, keep: keep as usize, horizon, belief: true, prior, margin };
        let (mv, v) = s.ag.search(&s.net, &o, &ev, &cfg, &mut Rng::new(seed as u64));
        s.value = v;
        mv
    };
    match mv { Some(p) => { b[..NT].copy_from_slice(&p); 1 } None => 0 }
}
#[no_mangle] pub extern "C" fn last_value() -> f32 { st().value }

/// Judge a turn that was played: the input of `decide` without events, then 1 and the placed counts, or 0 for a draw.
/// Returns like `decide` the move that would have been best; `judged` holds the numbers.
#[no_mangle]
pub extern "C" fn judge(worlds: u32, keep: u32, seed: u32) -> i32 {
    let b = io();
    let o = seen(b);
    let m = &b[2 * NT + 8..];
    let mine = if m[0] == 1 { Some(counts(&m[1..])) } else { None };
    let s = st();
    let j = crate::review::judge(&mut s.ag, &s.net, &o, mine, worlds as usize, keep as usize, &mut Rng::new(seed as u64));
    s.judged = [j.value, j.mine, j.second, j.risk, j.mine_risk, j.options as f32];
    match j.best { Some(p) => { b[..NT].copy_from_slice(&p); 1 } None => 0 }
}
#[no_mangle] pub extern "C" fn judged(i: usize) -> f32 { st().judged[i] }

/// Split IO[0..53] (every tile mandatory) into melds. Writes [n, len, tiles.., len, tiles..].
/// Returns 0 if impossible. With `opening`, scores must reach 30.
#[no_mangle]
pub extern "C" fn arrange(opening: i32) -> i32 {
    let b = io();
    let all = counts(b);
    let s = &mut st().ag.solver;
    let r = if opening == 1 { s.solve(&[0; NT], &all, &[1; NT], true) } else { s.solve(&all, &[0; NT], &[1; NT], false) };
    match r {
        Some(r) if opening == 0 || r.placed == all => {}
        _ => return 0,
    }
    let ms = s.melds();
    b[0] = ms.len() as u8;
    let mut i = 1;
    for m in ms {
        b[i] = m.len() as u8;
        b[i + 1..i + 1 + m.len()].copy_from_slice(&m);
        i += 1 + m.len();
    }
    1
}
