use std::io::{BufRead, BufReader};

use anyhow::Result;
use aoc25_rs::input;

fn main() -> Result<()> {
    let file = input()?;
    
    let mut res = 0;
    let mut nums = Vec::new();

    let reader = BufReader::new(file);
    for line in reader.lines() {
        let line = line?;

        for (i, num) in NumberIterator::new(&line).enumerate() {
            while i >= nums.len() {
                nums.push(Vec::new());
            }
            if num.starts_with(|c: char| c.is_ascii_digit() || c == ' ') {
                for (j, c) in num.char_indices() {
                    if let Some(val) = digit(c) {
                        if let Some(n) = nums[i].get_mut(j) {
                            println!("{},{}: {} + {} becomes {}", i, j, n, val, (*n * 10) + val);
                            *n = (*n * 10) + val;
                        } else {
                            println!("{},{} becomes {}", i, j, val);
                            nums[i].push(val);
                        }
                    } else {
                        while j >= nums[i].len() {
                            println!("{},{} becomes 0", i, j);
                            nums[i].push(0);
                        }
                    }
                }
            } else {
                if let Some(v) = match num {
                    "+" => nums[i].iter().map(|a| *a).reduce(|a, b| a + b),
                    "*" => nums[i].iter().map(|a| *a).reduce(|a, b| a * b),
                    _ => {
                        println!("unknown operation '{}'", num);
                        None
                    },
                } {
                    println!("{} {:?} = {}", num, nums[i], v);
                    res += v;
                };
            }
        }
    }

    println!("{}", res);

    Ok(())
}

fn digit(c: char) -> Option<i64> {
    match c {
        '0' => Some(0),
        '1' => Some(1),
        '2' => Some(2),
        '3' => Some(3),
        '4' => Some(4),
        '5' => Some(5),
        '6' => Some(6),
        '7' => Some(7),
        '8' => Some(8),
        '9' => Some(9),
        _ => None,
    }
}

struct NumberIterator<'a> {
    s: &'a str,
    chars: std::str::CharIndices<'a>,
}

impl<'a> NumberIterator<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            s: input,
            chars: input.char_indices(),
        }
    }
}


impl<'a> Iterator for NumberIterator<'a> {
    type Item = &'a str;
    
    fn next(&mut self) -> Option<Self::Item> {
        let mut seen_digits = false;
        let mut seen_operator = false;
        let mut start = None;
        while let Some((idx, c)) = self.chars.next() {
            if start == None {
                start = Some(idx);
            }
            if c == '*' || c == '+' {
                start = Some(idx);
                seen_operator = true;
            }
            if seen_operator && !c.is_whitespace() {
                let op_idx = start.unwrap();
                println!("Yielding '{}'", &self.s[op_idx..op_idx+1]);
                return Some(&self.s[op_idx..op_idx+1]);
            }
            if seen_digits && !c.is_digit(10) {
                println!("Yielding '{}'", &self.s[start.unwrap()..idx]);
                return Some(&self.s[start.unwrap()..idx]);
            }
            if c.is_digit(10) {
                seen_digits = true;
            }
        }

        None
    }
}