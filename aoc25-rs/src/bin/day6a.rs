use std::io::{BufRead, BufReader};

use anyhow::Result;
use aoc25_rs::input;

fn main() -> Result<()> {
    let file = input()?;
    
    let mut sums = Vec::new();
    let mut prods = Vec::new();

    let reader = BufReader::new(file);
    for line in reader.lines() {
        let line = line?;
        let numbers: Vec<i64> = line.split_whitespace()
            .map(|s| s.parse::<i64>().unwrap_or(-1)).collect();

        if numbers[0] == -1 {
            let mut res = 0;

            for (i, op) in line.split_whitespace().enumerate() {
                match op {
                    "+" => res += sums[i],
                    "*" => res += prods[i],
                    _ => println!("unknown operation '{}'", op),
                }
            }

            println!("{}", res);
            std::process::exit(0);
        }

        if sums.is_empty() {
            sums = numbers.clone();
            prods = numbers;
        } else {
            for i in 0..numbers.len() {
                sums[i] += numbers[i];
                prods[i] *= numbers[i];
            }
        }
    }

    Ok(())
}