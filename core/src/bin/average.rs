//! Mean of weight files trained from the same start: average OUT IN...
use rummi::net::Net;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let nets: Vec<Net> = a[1..].iter().map(|p| Net::load(p)).collect();
    assert!(nets.iter().all(|n| n.more.is_empty()), "cannot average a file with several networks");
    Net::average(&nets).save(&a[0]);
    println!("averaged {}", nets.len());
}
