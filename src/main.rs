use raftkv::MemStore;
use rand::RngExt;

fn main() {
    let mut buffer = Vec::new();
    for _ in 1..8{
        let random_data: u8 = rand::rng().random_range(0..=255);
        buffer.push(random_data)
    }

    let mut memstore = MemStore::new();
    memstore.set("thing", buffer);
    println!("{:?}", memstore.get("thing"));
}
