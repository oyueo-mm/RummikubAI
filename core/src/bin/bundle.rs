//! One weight file with several networks, whose estimates are averaged: bundle OUT IN...
use rummi::net::Net;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let nets: Vec<Net> = a[1..].iter().map(|p| Net::load(p)).collect();
    let all: Vec<f32> = nets.iter().flat_map(|n| n.members()).flat_map(|n| n.w.iter().copied()).collect();
    Net { w: all, more: vec![] }.save(&a[0]);
    println!("bundled {}", nets.iter().map(|n| n.members().count()).sum::<usize>());
}
