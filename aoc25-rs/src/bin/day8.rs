use std::cmp::{max, min};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{BufRead, BufReader};

use anyhow::Result;
use aoc25_rs::input;

const PAIR_COUNT: usize = 10000000;
const CIRCUIT_COUNT: usize = 3;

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

    let mut distances: BTreeMap<i128, HashSet<(usize, usize)>> = BTreeMap::new();
    // Distance = √[(q₁-p₁)² + (q₂-p₂)² + (q₃-p₃)² + ... ]
    for (i, p1) in points.iter().enumerate() {
        //println!("point {}: {:?}", i, p1);
        for (j, p2) in points.iter().enumerate() {
            if i == j {
                continue;
            }

            let distance = (p1[0] - p2[0]).pow(2) + (p1[1] - p2[1]).pow(2) + (p1[2] - p2[2]).pow(2);

            let (i, j) = (min(i, j), max(i, j));

            match distances.get_mut(&distance) {
                Some(v) => {
                    v.insert((i, j));
                }
                None => {
                    let mut v = HashSet::new();
                    v.insert((i, j));

                    distances.insert(distance, v);
                }
            }
        }
    }

    let mut circuit_for_point: Vec<usize> = (0..points.len()).collect();
    let mut circuits: HashMap<usize, Vec<usize>> = (0..points.len()).map(|i| (i, vec![i])).collect();

    let mut pairs_formed = 0;
    for (&distance, points_at_distance) in distances.iter_mut() {
        for ps in points_at_distance.iter() {
            let (p1, p2) = *ps;
            let mut old_circuit = circuit_for_point[p1];
            let mut new_circuit = circuit_for_point[p2];
            println!("{:?} (circuit {}) and {:?} (circuit {}) are closest together ({})", points[p1], old_circuit, points[p2], new_circuit, distance);
            if new_circuit == old_circuit {
                // p1 and p2 are already linked, so no action
                pairs_formed += 1;
                continue
            }

            // let the smallest circuit be absorbed into the largest one
            let len1 = circuits.get(&old_circuit).unwrap().len();
            let len2 = circuits.get(&new_circuit).unwrap().len();
            if len1 > len2 {
                (new_circuit, old_circuit) = (old_circuit, new_circuit);
            }

            // update all circuit identifiers to the new one
            for p in circuits.get(&old_circuit).unwrap() {
                circuit_for_point[*p] = new_circuit;
            }

            let mut points_in_circuit: Vec<usize> = circuits.remove(&old_circuit).unwrap();
            circuits.get_mut(&new_circuit).unwrap().append(&mut points_in_circuit);

            println!("connection #{}: merged {} into {}, new circuit has {} members, currently {} circuits left.", pairs_formed, old_circuit, new_circuit, len1 + len2, circuits.len());
            if circuits.len() == 1 {
                println!("single circuit achieved after {} connections!", pairs_formed);
                println!("solution = {}", points[p1][0] * points[p2][0]);
                std::process::exit(0);
            }
            pairs_formed += 1;
            if pairs_formed >= PAIR_COUNT {
                break
            }
        }
        if pairs_formed >= PAIR_COUNT {
            break
        }
    }

    for (key, value) in &circuits {
        println!("Circuit {}: {:?} ({})", key, value, value.len());
    }

    let mut sizes = circuits.iter().map(|(_, v)| v.len()).collect::<Vec<usize>>();
    sizes.sort_by(|a,b| b.cmp(a));
    let mut res = 1;
    for i in 0..min(sizes.len(), CIRCUIT_COUNT) {
        println!("{} = {}", i, sizes[i]);
        res *= sizes[i];
    }
    println!("{}", res);

    Ok(())
}
