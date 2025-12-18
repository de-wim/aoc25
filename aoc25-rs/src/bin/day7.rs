use std::collections::HashMap;
use std::io::{BufRead, BufReader};

use anyhow::Result;
use aoc25_rs::input;

fn main() -> Result<()> {
    let file = input()?;
    let mut lasers = HashMap::<usize, usize>::new();
    let mut split_count: usize = 0;

    let reader = BufReader::new(file);
    for line in reader.lines() {
        let line = line?;
        if lasers.is_empty() {
            let (idx, _) = line
                .char_indices()
                .find(|(_, c)| *c == 'S')
                .unwrap_or_default();
            lasers.insert(idx, 1);
            continue;
        }
        let line = line.chars().collect::<Vec<char>>();
        let mut new_lasers = HashMap::new();
        for (pos, count) in lasers {
            match line[pos] {
                '^' => {
                    if pos > 0 {
                        let new_count = new_lasers.get(&(pos - 1)).map_or(0, |v| *v) + count;
                        new_lasers.insert(pos - 1, new_count);
                    }
                    if pos + 1 < line.len() {
                        let new_count = new_lasers.get(&(pos + 1)).map_or(0, |v| *v) + count;
                        new_lasers.insert(pos + 1, new_count);
                    }
                    split_count += 1;
                }
                _ => {
                    let new_count = new_lasers.get(&pos).map_or(0, |v| *v) + count;
                    new_lasers.insert(pos, new_count);
                }
            }
        }
        for i in 0..line.len() {
            match new_lasers.get(&i) {
                Some(v) => print!(" {:02}", v),
                None => print!("   ")
            }
        }
        println!();
        lasers = new_lasers;
    }

    let timeline_count = lasers.values().map(|v| *v).reduce(|a, b| a + b).unwrap_or_default();
    println!("{}", split_count);
    println!("{}", timeline_count);
    Ok(())
}
