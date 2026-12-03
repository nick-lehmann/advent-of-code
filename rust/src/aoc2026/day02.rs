use crate::{gym::Groups, prelude::*};
use itertools::Itertools;
use log::debug;
use std::{collections::HashMap, ops::Add};

fn color(color: char) -> usize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unknown color {}", color),
    }
}

fn travel<I: Iterator<Item = char>>(instructions: I) -> u32 {
    let mut position: usize = 0;
    let mut cur_val: usize = 0;
    for (i, chr) in instructions.enumerate() {
        if !chr.is_ascii_alphabetic() {
            continue;
        }
        let next_val = color(chr);

        let advance = if cur_val == next_val {
            6
        } else if cur_val < next_val {
            next_val - cur_val
        } else {
            (6 + next_val) - cur_val
        };

        let new_position = position + advance;
        println!(
            "Step {}: color {} next_value {} cur_val {} advance {} position {} new_position {}",
            i, chr, next_val, cur_val, advance, position, new_position
        );

        position = new_position;
        cur_val = next_val;
    }

    position as u32
}

fn part1(line: String) -> Result<u32, Error> {
    Ok(travel(line.chars()))
}

aoc_test!(part1, 2026, 2, "part1");

fn part2(line: String) -> Result<u32, Error> {
    let mut chars: Vec<char> = line.chars().filter(|c| c.is_ascii_alphabetic()).collect();

    chars.sort_by(|a, b| {
        if *a == 'r' {
            return std::cmp::Ordering::Less;
        }
        if *b == 'r' {
            return std::cmp::Ordering::Greater;
        }

        color(*a).cmp(&color(*b)).reverse()
    });

    println!("{:?}", chars);
    Ok(travel(chars.into_iter()))
}

aoc_test!(part2, 2026, 2, "part2");
