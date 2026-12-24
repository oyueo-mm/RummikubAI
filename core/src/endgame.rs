//! With an empty bag the opponent's hand is exactly the unseen tiles, so the rest is a game with
//! open cards: look a few turns ahead and let the value network judge the positions reached.
use crate::game::*;
use crate::net::Net;
use crate::policy::{after_play, argmax, ends_by_passing, Agent};
use crate::solver::Counts;

/// What the opponent sees after our move led to `a` (our afterstate).
fn turned(a: &Obs, hand: Counts) -> Obs {
    Obs { hand, table: a.table, opp_n: total(&a.hand) as u8, bag_n: 0, opened: a.opp_opened, opp_opened: a.opened,
        passes: a.passes, streak: a.opp_streak, opp_streak: a.streak }
}

/// Best move for `o`, whose bag is empty, and its estimated chance to win. `keep[0]` moves are
/// followed by a reply, `keep[1]` of the opponent's replies by our next move, and so on.
pub fn look_ahead(ag: &mut Agent, net: &Net, o: &Obs, keep: &[usize]) -> (Option<Counts>, f32) {
    let mut v = ag.evaluate(net, o);
    let cands = ag.cands.clone();
    let b = argmax(&v);
    if v[0] >= 2.0 || keep.is_empty() || v.len() == 1 && ends_by_passing(o) { return (cands.get(b).copied(), v[b].min(1.0)); }
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by(|&a, &b| v[b].total_cmp(&v[a]));
    for &i in order.iter().skip(keep[0]) { v[i] = -1.0; }
    for &i in order.iter().take(keep[0]) {
        let a = match cands.get(i) {
            Some(m) => after_play(o, m),
            None if ends_by_passing(o) => continue, // already exact
            None => { let mut a = o.clone(); a.passes = 1; a.streak = a.streak.saturating_add(1); a }
        };
        v[i] = 1.0 - look_ahead(ag, net, &turned(&a, o.unseen()), &keep[1..]).1;
    }
    let b = argmax(&v);
    (cands.get(b).copied(), v[b])
}
