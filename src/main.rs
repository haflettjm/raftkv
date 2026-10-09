use lib::*;
extern crate rand;
use rand::Rng;

fn main() {
    let mut buffer = Vec::new()
    for i in 1..8{
        let mut randomData: u8 = rand::thread_rng().gen_range(0,255)
        buffer.push(randomData)
    }

    let mut memstore = MemStore::new()
    memstore.set("thing", buffer)
    println!(memstore.get("thing").to_string());
}
