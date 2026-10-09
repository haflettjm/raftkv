use std::collections::HashMap;

pub struct MemStore {
    store: HashMap<String, Vec<u8>>,
}

impl MemStore {
    pub fn new() -> MemStore {
        MemStore {
            store: HashMap::new(),
        }
    }

    pub fn get(&self, key: &str) -> Option<&Vec<u8>> {
        self.store.get(key)
    }

    pub fn set(&mut self, key: &str, value: Vec<u8>) -> Option<Vec<u8>> {
        self.store.insert(key.to_string(), value)
    }

    pub fn remove(&mut self, key: &str) -> Option<Vec<u8>> {
        self.store.remove(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_then_get() {
        let mut mem = MemStore::new();
        mem.set("thingaling", vec![1, 2, 3]);
        assert_eq!(mem.get("thingaling"), Some(&vec![1, 2, 3]));
    }

    #[test]
    fn get_missing_key_is_none() {
        let mem = MemStore::new();
        assert_eq!(mem.get("nope"), None);
    }

    #[test]
    fn set_returns_old_value_on_update() {
        let mut mem = MemStore::new();
        assert_eq!(mem.set("k", vec![1]), None);
        assert_eq!(mem.set("k", vec![2]), Some(vec![1]));
    }

    #[test]
    fn remove_deletes_the_key() {
        let mut mem = MemStore::new();
        mem.set("k", vec![9]);
        assert_eq!(mem.remove("k"), Some(vec![9]));
        assert_eq!(mem.get("k"), None);
    }
}
