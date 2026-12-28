//! One weight file with several networks, whose estimates are averaged: bundle OUT IN...
use rummi::net::Net;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let nets: Vec<Net> = a[1..].iter().map(|p| Net::load(p)).collect();
    assert!(nets.iter().all(|n| n.end.is_none()), "bundle the single files");
    let all: Vec<f32> = nets.iter().flat_map(|n| n.members()).flat_map(|n| n.w.iter().copied()).collect();
    std::fs::write(&a[0], all.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    println!("bundled {}", nets.iter().map(|n| n.members().count()).sum::<usize>());
}
