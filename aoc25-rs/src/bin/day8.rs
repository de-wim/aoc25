use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};

use anyhow::Result;
use aoc25_rs::input;

fn main() -> Result<()> {
    let file = input()?;
    let reader = BufReader::new(file);

    let mut points = vec![];

    for line in reader.lines() {
        let line = line?;
        let numbers: Vec<i128> = line
            .split(',')
            .map(|s| s.parse::<i128>().expect("Invalid number"))
            .collect();
        points.push(numbers);
    }

    let mut distances: BTreeMap<i128, Vec<(usize, usize)>> = BTreeMap::new();
    // Distance = √[(q₁-p₁)² + (q₂-p₂)² + (q₃-p₃)² + ... ]
    for (i, p1) in points.iter().enumerate() {
        // println!("point {}: {:?}", i, p1);
        for (j, p2) in points.iter().enumerate() {
            if i == j {
                continue;
            }

            let distance = (p1[0] - p2[0]).pow(2) + (p1[1] - p2[1]).pow(2) + (p1[2] - p2[2]).pow(2);

            match distances.get_mut(&distance) {
                Some(v) => {
                    v.push((i, j));
                }
                None => {
                    distances.insert(distance, vec![(i, j)]);
                }
            }
        }
    }

    // for (&distance, ps) in distances.iter() {
    //     for (p1, p2) in ps {
    //         println!("Distance: {}, Points: {:?}, {:?}", distance, points[*p1], points[*p2]);
    //     }
    // }

    Ok(())
}
