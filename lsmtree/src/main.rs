use lsmtree::{LsmTree, Config};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        println!("LSM-Tree KV Store");
        println!("Usage: {} <command> [args...]", args[0]);
        println!("Commands:");
        println!("  set <key> <value>  - Set a key-value pair");
        println!("  get <key>          - Get a value by key");
        println!("  del <key>          - Delete a key");
        println!("  scan               - Scan all keys");
        return;
    }

    let config = Config::default();
    let mut tree = LsmTree::new(config).expect("Failed to create LSM tree");

    match args[1].as_str() {
        "set" => {
            if args.len() != 4 {
                println!("Usage: {} set <key> <value>", args[0]);
                return;
            }
            tree.set(args[2].clone(), args[3].clone()).expect("Failed to set");
            println!("OK");
        }
        "get" => {
            if args.len() != 3 {
                println!("Usage: {} get <key>", args[0]);
                return;
            }
            match tree.get(&args[2]) {
                Some(v) => println!("{}", v),
                None => println!("Not Found"),
            }
        }
        "del" => {
            if args.len() != 3 {
                println!("Usage: {} del <key>", args[0]);
                return;
            }
            tree.delete(&args[2]).expect("Failed to delete");
            println!("OK");
        }
        "scan" => {
            for (k, v) in tree.scan() {
                println!("{}: {}", k, v);
            }
        }
        _ => {
            println!("Unknown command: {}", args[1]);
        }
    }
}
