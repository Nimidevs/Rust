use clap::{Parser, Subcommand, command};
use serde_json;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self};

#[derive(Parser)]
struct CliCommands {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Put { key: String, value: String },

    Get { key: String },

    Remove { key: String },
}

struct Kv {
    store: HashMap<String, String>,
}

impl Kv {
    fn save_to_file(&self, path: &str) -> Result<(), io::Error> {
        let file = File::create(path)?;
        serde_json::to_writer_pretty(file, &self.store)?;
        Ok(())
    }

    // fn save_to_file(&self, path: &str) -> Result<(), io::Error> {
    //     let file = match File::create(path){
    //         Ok(f) => f,
    //         Err(e) => return Err(e),
    //     };

    //     match serde_json::to_writer_pretty(file, &self.store) {
    //         Ok(_) => {},
    //         Err(e) => return Err(e)
    //     }

    //     Ok(())

    // }

    fn put(&mut self, key: &str, value: &str) -> Option<String> {
        let string_key = String::from(key);
        let value_string = String::from(value);
        let result = self.store.insert(string_key, value_string);
        let _ = self.save_to_file("./store.json");
        result
    }

    fn get(&self, key: &str) -> Option<&String> {
        match self.store.get(key) {
            Some(value) => {
                println!("Found value: {}", value);
                Some(value)
            }
            None => {
                println!("Key '{}' has no corresponding value", key);
                None
            }
        }
    }

    fn delete(&mut self, key: &str) -> Option<String> {
        match self.store.remove(key) {
            Some(value) => {
                println!("key {} and value {} removed successfully ", key, value);
                let _ = self.save_to_file("./store.json");
                Some(value)
            }
            None => {
                println!("key {} wasn't found ", key);
                None
            }
        }
    }
}

fn read_kv_store_from_file(path: &str) -> Result<HashMap<String, String>, io::Error> {
    let file = File::open(path)?;
    let stored_kv = serde_json::from_reader(file)?;
    Ok(stored_kv)
}

fn main() {
    let cli_commands = CliCommands::parse();

    let new_hash_map = match read_kv_store_from_file("./store.json") {
        Ok(hash_map) => hash_map,
        Err(err) => {
            println!("Couldn't read file: {}", err);
            HashMap::new()
        }
    };

    let mut kv_store = Kv {
        store: new_hash_map,
    };

    match &cli_commands.command {
        Commands::Put { key, value } => {
            kv_store.put(key, value);
        }
        Commands::Get { key } => {
            kv_store.get(key);
        }
        Commands::Remove { key } => {
            kv_store.delete(key);
        }
    };
}
