//! One weight file with several networks, whose estimates are averaged: bundle OUT IN...
//! `bundle OUT A+B@END`: END decides once the bag is empty. The others lose their inputs about the known hand of the opponent, which
//! only exist then; that is how `Net::join` tells them from END.
use rummi::net::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut nets: Vec<Net> = a[1..].iter().map(|p| Net::load(p)).collect();
    let end = if nets.len() == 1 { nets[0].end.take() } else { None };
    assert!(nets.iter().all(|n| n.end.is_none()), "bundle the single files");
    let mut all: Vec<Vec<f32>> = nets.iter().flat_map(|n| n.members()).map(|n| n.w.clone()).collect();
    if let Some(e) = end {
        for w in &mut all { w[NF_V4 * H1..NF * H1].fill(0.0); }
        all.extend(e.members().map(|n| { assert!(n.sees_foe, "the network for the end must use the opponent's hand"); n.w.clone() }));
    }
    std::fs::write(&a[0], all.iter().flatten().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    println!("bundled {}", all.len());
}
