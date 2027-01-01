//! 한 국면에서 기본 AI가 견준 수를 보여 준다. README의 "수를 고르는 방법" 그림에 쓴다.
//! 표준 입력 한 줄: seed hand[53] table[53] oppN bagN opened oppOpened passes streak oppStreak
//! 출력: 후보마다 낸 타일(53칸의 개수), 신경망의 예측, 상대가 바로 끝낸 표본 수(상위 8수가 아니면 -1)
use rummi::{game::*, net::*, policy::*, rng::Rng, solver::*};
const WORLDS: usize = 64;
const KEEP: usize = 8;

fn main() {
    let net = Net::load("weights/value.bin");
    let mut ag = Agent::new();
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).unwrap();
    let v: Vec<u64> = line.split_whitespace().map(|x| x.parse().unwrap()).collect();
    let counts = |i: usize| -> Counts { std::array::from_fn(|t| v[i + t] as u8) };
    let m = &v[1 + 2 * NT..];
    let o = Obs { hand: counts(1), table: counts(1 + NT), opp_n: m[0] as u8, bag_n: m[1] as u8, opened: m[2] == 1,
        opp_opened: m[3] == 1, passes: m[4] as u8, streak: m[5] as u8, opp_streak: m[6] as u8, opp_ways: [0; 2] };
    assert!(o.opp_opened && o.bag_n > 0, "상대가 첫 등록을 했고 더미가 남은 국면만 다룬다");

    let value = ag.evaluate(&net, &o);
    let plays = ag.cands.clone();
    let mut order: Vec<usize> = (0..value.len()).collect();
    order.sort_by(|&a, &b| value[b].total_cmp(&value[a]));

    // Agent::choose_safe와 같은 순서로 상대의 손패를 뽑는다.
    let unseen = o.unseen();
    let mut tiles: Vec<usize> = (0..NT).flat_map(|t| std::iter::repeat(t).take(unseen[t] as usize)).collect();
    let (n, mut r) = (o.opp_n as usize, Rng::new(v[0]));
    let mut ends = vec![0i32; value.len()];
    for _ in 0..WORLDS {
        for i in 0..n { let k = i + r.below(tiles.len() - i); tiles.swap(i, k); }
        for &i in order.iter().take(KEEP) {
            let mut all = o.table;
            if let Some(p) = plays.get(i) { for t in 0..NT { all[t] += p[t]; } }
            for &t in &tiles[..n] { all[t] += 1; }
            ends[i] += ag.solver.solve(&all, &[0; NT], &[1; NT], false).is_some() as i32;
        }
    }
    let score = |i: usize| value[i] * (1.0 - ends[i] as f32 / WORLDS as f32);
    let best = order.iter().take(KEEP).copied().fold(order[0], |b, i| if score(i) > score(b) { i } else { b });
    let (choice, expected) = ag.choose_safe(&net, &o, WORLDS, KEEP, &mut Rng::new(v[0]));
    assert!(choice == plays.get(best).copied() && (expected - score(best)).abs() < 1e-6, "기본 AI의 선택과 다르다");
    for (rank, &i) in order.iter().enumerate() {
        let placed = plays.get(i).copied().unwrap_or([0; NT]);
        println!("{} {:.4} {} {}", (i == best) as u8, value[i], if rank < KEEP { ends[i] } else { -1 }, placed.map(|x| x.to_string()).join(" "));
    }
}
