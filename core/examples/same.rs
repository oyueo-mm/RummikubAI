//! Whether two network arguments give the same moves: same A B GAMES SEED. Both choose in every position with tiles in the bag, and the
//! usual look-ahead chooses once it is empty.
use rummi::{endgame::look_ahead, game::*, net::Net, policy::*, rng::Rng};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (x, y, mut ag, mut n, mut other) = (Net::load(&a[1]), Net::load(&a[2]), Agent::new(), [0u32; 2], [0u32; 2]);
    let (games, seed): (u64, u64) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    for k in 0..games {
        let (mut g, mut r) = (Game::new(seed + k), Rng::new(seed + k));
        while !g.finished && g.turn <= 250 {
            let o = g.obs();
            let mut one = |net: &Net| if o.bag_n > 0 { ag.choose_safe(net, &o, 64, 8, &mut r.clone()).0 } else { look_ahead(&mut ag, net, &o, &[5, 2]).0 };
            let (p, q) = (one(&x), one(&y));
            let i = (o.bag_n == 0) as usize;
            n[i] += 1; other[i] += (p != q) as u32;
            r.f32();
            g.play(p.as_ref());
        }
    }
    println!("moves {} with a bag, {} without; different: {} and {}", n[0], n[1], other[0], other[1]);
}
