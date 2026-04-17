
////phase 5//////////////////////
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::sync::{Arc, RwLock};

const WAL_FILE: &str = "kv_store.log";  // the log file lives next to your binary

#[derive(Clone)]
pub struct KvStore {
    data: Arc<RwLock<HashMap<String, String>>>,
    log: Arc<RwLock<File>>,  // the WAL file — also shared across threads
}

impl KvStore {
    pub fn new() -> KvStore {
        // Replay the log first — rebuild state from disk
        let data = replay_log();

        // Open the log file in append mode
        // append = never overwrite, always add to end
        let file = OpenOptions::new()
            .create(true)   // create if doesn't exist
            .append(true)   // always write to end
            .open(WAL_FILE)
            .expect("Failed to open WAL file");

        KvStore {
            data: Arc::new(RwLock::new(data)),
            log: Arc::new(RwLock::new(file)),
        }
    }

    pub fn set(&self, key: String, value: String) {
        // Step 1: write to log FIRST (before touching HashMap)
        // If we crash after this but before step 2, the log has the entry
        // and replay will apply it on next startup — data is safe
        self.write_log(&format!("SET {} {}\n", key, value));

        // Step 2: update the in-memory HashMap
        let mut map = self.data.write().unwrap();
        map.insert(key, value);
    }

    pub fn get(&self, key: &str) -> Option<String> {
        // GET never touches the log — reads are not persisted
        let map = self.data.read().unwrap();
        map.get(key).cloned()
    }

    pub fn delete(&self, key: &str) -> Option<String> {
        // Step 1: log the delete
        self.write_log(&format!("DEL {}\n", key));

        // Step 2: remove from HashMap
        let mut map = self.data.write().unwrap();
        map.remove(key)
    }

    fn write_log(&self, entry: &str) {
        let mut file = self.log.write().unwrap();
        file.write_all(entry.as_bytes())
            .expect("Failed to write to WAL");
        // flush() forces the OS to actually write to disk immediately
        // without this, data might sit in an OS buffer and be lost on crash
        file.flush().expect("Failed to flush WAL");
    }
}

// Reads the log file and replays every command to rebuild the HashMap
// Called once on startup before the server begins accepting connections
fn replay_log() -> HashMap<String, String> {
    let mut map = HashMap::new();

    if !Path::new(WAL_FILE).exists() {
        println!("No WAL file found — starting fresh");
        return map;
    }

    println!("Replaying WAL file to restore state...");

    let file = File::open(WAL_FILE).expect("Failed to open WAL for replay");
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        let parts: Vec<&str> = line.splitn(3, ' ').collect();

        match parts[0] {
            "SET" if parts.len() == 3 => {
                map.insert(parts[1].to_string(), parts[2].to_string());
            }
            "DEL" if parts.len() >= 2 => {
                map.remove(parts[1]);
            }
            _ => {
                // skip malformed lines — don't crash on bad data
                println!("Skipping malformed log line: {}", line);
            }
        }
    }

    println!("WAL replay complete — {} keys restored", map.len());
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_set_and_get() {
        let store = KvStore::new();
        store.set(String::from("name"), String::from("Alice"));
        assert_eq!(store.get("name"), Some(String::from("Alice")));
    }

    #[test]
    fn test_get_missing_key() {
        let store = KvStore::new();
        assert_eq!(store.get("ghost"), None);
    }

    #[test]
    fn test_overwrite_key() {
        let store = KvStore::new();
        store.set(String::from("city"), String::from("Delhi"));
        store.set(String::from("city"), String::from("Noida"));
        assert_eq!(store.get("city"), Some(String::from("Noida")));
    }

    #[test]
    fn test_delete_existing_key() {
        let store = KvStore::new();
        store.set(String::from("y"), String::from("10"));
        let removed = store.delete("y");
        assert_eq!(removed, Some(String::from("10")));
        assert_eq!(store.get("y"), None);
    }

    #[test]
    fn test_delete_missing_key() {
        let store = KvStore::new();
        assert_eq!(store.delete("nope"), None);
    }

    #[test]
    fn test_concurrent_writes() {
        let store = KvStore::new();
        let mut handles = vec![];
        for i in 0..10 {
            let s = store.clone();
            let handle = thread::spawn(move || {
                s.set(format!("key{}", i), format!("val{}", i));
            });
            handles.push(handle);
        }
        for handle in handles {
            handle.join().unwrap();
        }
        for i in 0..10 {
            assert_eq!(store.get(&format!("key{}", i)), Some(format!("val{}", i)));
        }
    }
}