use std::io::{BufRead, BufReader};

use anyhow::Result;
use aoc25_rs::input;

fn solve_one(op: char, first_char: usize, last_char: usize, buf: &Vec<Vec<char>>) -> i64 {
    let mut subres = match op {
        '*' => 1,
        _ => 0,
    };
    for ci in first_char..last_char {
        let mut num = 0;
        for n in 0..buf.len() {
            if let Some(d) = digit(buf[n][ci]) {
                num = num * 10 + d;
            }
        }
        match op {
            '+' => subres += num,
            '*' => subres *= num,
            _ => (),
        }
        println!("{} {} = {} ", op, num, subres);
    }

    subres
}

fn solve(line: String, buf: Vec<Vec<char>>) -> () {
    let mut res = 0;

    let mut current_op: Option<char> = None;
    let mut first_char_current_op = 0;

    println!("{:?}", buf);

    for (i, c) in line.char_indices() {
        match c {
            '+' | '*' => {
                if let Some(op) = current_op {
                    res += solve_one(op, first_char_current_op, i -1, &buf);
                }
                current_op = Some(c);
                first_char_current_op = i;
            }
            _ => (),
        }
    }

    let last_char = buf.iter().map(|l| l.len()).max().unwrap_or_default();
    res += solve_one(current_op.unwrap_or('+'), first_char_current_op, last_char, &buf);

    println!("{}", res);
}

fn main() -> Result<()> {
    let file = input()?;
    let mut buf = Vec::new();

    let reader = BufReader::new(file);
    for line in reader.lines() {
        let line = line?;
        if line.starts_with(|c| c == '+' || c == '*') {
            solve(line, buf);
            break;
        } else {
            let l: Vec<char> = line.chars().collect();
            buf.push(l);
        }
    }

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
