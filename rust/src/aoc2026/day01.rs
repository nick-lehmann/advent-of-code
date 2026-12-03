use crate::{gym::Groups, prelude::*};
use itertools::Itertools;
use log::debug;
use std::{collections::HashMap, ops::Add};

fn get_counts(line: &str) -> Vec<(u32, u32)> {
    let mut counter: HashMap<u32, u32> = HashMap::new();

    for line in line.split('\n') {
        if line == "" {
            continue;
        }
        let i: u32 = line.parse().unwrap();
        let entry = counter.entry(i).or_insert(0);
        *entry += 1;
    }

    counter.into_iter().collect()
}

fn part1(line: String) -> Result<u32, Error> {
    let mut counts = get_counts(&line);
    counts.sort_by(|(_, c1), (_, c2)| c1.cmp(c2).reverse());

    let result: Vec<u32> = counts.iter().take(3).map(|(num, _)| *num).collect();
    println!("{:?}", result);
    Ok(result.iter().product())
}

aoc_test!(part1, 2026, 1, "part1");

fn part2(line: String) -> Result<u32, Error> {
    let mut counts = get_counts(&line);
    counts.sort_by(|(_, c1), (_, c2)| c1.cmp(c2));

    let result: Vec<u32> = counts.iter().take(3).map(|(num, _)| *num).collect();
    println!("{:?}", result);
    Ok(result.iter().product())
}

aoc_test!(part2, 2026, 1, "part2");
