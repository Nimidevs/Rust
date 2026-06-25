use std::{io};
use std::fs::File;
use std::collections::HashMap;
use std::cmp::Ordering;
use clap::Parser;
use rand::Rng;
use serde_json;


#[derive(Parser, Default, Debug)]
struct Flags {
    #[arg(long)]
    hard: bool,

    #[arg(short, long)]
    seed: Option<i32>
}



fn read_scores (path: &str) -> Result<HashMap<String, u32>, Box<dyn std::error::Error>> {
    let json_file = File::open(path)?;
    let scores_data = serde_json::from_reader(json_file)?;
    Ok(scores_data)
}


fn main() {
    let args = Flags::parse();
    //println!("{:?}", args);

    println!("Guess the number!");

    println!("Please input your name.... ");

    let mut user_name = String::new();

    io::stdin().read_line(&mut user_name).expect("failed to read line");

    user_name = match user_name.trim().parse() {
        Ok(name) => name,
        Err(_) => {
            println!("Wrong format entered");
            return;
        }
    };

    let mut scores = match read_scores("./scores.json") {
        Ok(s) => s,
        Err(e) => {
            println!("couldn't parse scores: {}", e);
            HashMap::new()
        }
    };

     match scores.get(&user_name) {
        Some(high_score) => {
            println!("Your current lowest guess count is {}", high_score);
        },
        None => {
            println!("You currently do not have any score");
        }
    };


    // Up the range based on if the user selected hard mode using the --hard flag
    let mut upper_bound: u32 = 100;
    if args.hard {
        upper_bound = 1000;
    }
    let secret_number = rand::thread_rng().gen_range(1..=upper_bound);
    //println!("The secret number is: {secret_number}");

    let mut count = 0;
    loop {
    println!("Please input your guess... ");

    let mut guess = String::new();

    io::stdin().read_line(&mut guess).expect("failed to read line");

    let guess: u32 = match guess.trim().parse() {
        Ok(number) => number,
        Err(_) => {
            println!("Enter numbers only");
            continue;
        },
    };

    count += 1;

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Your guess is smaller"),
        Ordering::Greater => println!("Your guess is greater"),
        Ordering::Equal => {
            println!("Spot on!");
            break
        }
    }
    };

    if scores.get(&user_name) == None || count < scores[&user_name] {
        scores.insert(user_name, count);
    }
    let file = File::create("./scores.json").unwrap();
    serde_json::to_writer_pretty(file, &scores).unwrap();
}