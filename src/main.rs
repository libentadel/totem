use sha2::{Digest, Sha256}; // SHA-256 hasher
use std::collections::BTreeMap; // like HashMap, but sorted
use std::fs; // file system
use std::path::Path; // file path type
use walkdir::WalkDir; // visits everything in a folder

const SAVE: &str = "totem.json"; // snapshot file

// hash one file into 64 hex characters
fn hash_file(path: &Path) -> String {
    let data = fs::read(path).expect("could not read file"); // read bytes
    Sha256::digest(&data)
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect()
}

// hash every file in a folder: path -> hash
fn scan(dir: &str) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new(); // empty map
    for entry in WalkDir::new(dir) {
        let entry = entry.expect("bad entry"); // unwrap or crash
                                               // files only, and skip the snapshot itself
        if entry.file_type().is_file() && entry.file_name() != SAVE {
            let path = entry.path();
            files.insert(path.display().to_string(), hash_file(path));
        }
    }
    files // no semicolon = returned
}

fn main() {
    let args: Vec<String> = std::env::args().collect(); // terminal words
    if args.len() != 3 {
        println!("usage: totem <spin|check> <dir>");
        return;
    }
    let now = scan(&args[2]); // current state

    match args[1].as_str() {
        "spin" => {
            // map -> JSON text -> file
            let json = serde_json::to_string_pretty(&now).expect("json failed");
            fs::write(SAVE, json).expect("could not save");
            println!("Totem spinning. {} files remembered.", now.len());
        }
        "check" => {
            // file -> JSON text -> map
            let text = fs::read_to_string(SAVE).expect("run spin first");
            let old: BTreeMap<String, String> =
                serde_json::from_str(&text).expect("bad totem.json");

            if old == now {
                println!("The top fell. You're awake.");
                return;
            }
            println!("Still spinning. You're dreaming.");
            for (path, hash) in &now {
                match old.get(path) {
                    None => println!("  added:   {path}"), // not saved before
                    Some(h) if h != hash => println!("  edited:  {path}"),
                    _ => {} // unchanged
                }
            }
            for path in old.keys() {
                if !now.contains_key(path) {
                    println!("  deleted: {path}");
                }
            }
        }
        _ => println!("unknown command, use spin or check"), // anything else
    }
}
// test
// test
// test
