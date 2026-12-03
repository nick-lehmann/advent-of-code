///! Name: Lobby
///! URL: https://adventofcode.com/2025/day/3
use crate::{gym::Groups, prelude::*};
use grid::Grid;
use itertools::Itertools;

fn parse(input: &str) -> Vec<Vec<u16>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| c.to_digit(10).unwrap() as u16)
                .collect()
        })
        .collect()
}

fn part1(banks: String) -> Result<u64, Error> {
    let banks = parse(&banks);
    println!("Banks: {:?}", banks);

    let mut sum = 0;

    for (row, bank) in banks.iter().enumerate() {
        println!("# Row {row}");
        let mut highest_digit = 0;
        let mut highest_digit_position = 0;
        for (i, joltage) in bank.iter().enumerate() {
            // Ignore the last digit, as we cannot form a two digit number with anything after it
            if i + 1 == bank.len() {
                continue;
            }

            if joltage > &highest_digit {
                highest_digit = *joltage;
                highest_digit_position = i;
            }
        }
        println!("Highest digit: {highest_digit}");
        println!("Highest digit position: {highest_digit_position}");

        let mut next_highest_digit = bank.iter().skip(highest_digit_position + 1).max().unwrap();
        println!("Next highest digit: {next_highest_digit}");
        sum += highest_digit * 10 + next_highest_digit
    }

    Ok(sum as u64)
}

aoc_test!(part1, 2025, 3, "part1");

#[derive(Debug)]
struct Position {
    value: u16,
    position: usize,
}

fn part2(banks: String) -> Result<u64, Error> {
    let banks = parse(&banks);
    let mut total_joltage = 0;

    for (row, bank) in banks.iter().enumerate() {
        println!("# Row {row}");
        let mut free_picks = 12;
        let mut needle = 0;
        let l = bank.len();
        let mut bank_joltage = 0;

        while free_picks > 0 {
            println!("## Pick {free_picks}");
            free_picks -= 1;

            let end = l - free_picks;
            let pickable = &bank[needle..end];

            let pickable_str = pickable.iter().join(", ");
            println!("Pickable: {pickable_str}");

            let pick = pickable.iter().enumerate().fold(
                Position {
                    value: 0,
                    position: 0,
                },
                |pos, (i, x)| {
                    if *x > pos.value {
                        Position {
                            position: i,
                            value: *x,
                        }
                    } else {
                        pos
                    }
                },
            );
            println!("Pick: {pick:#?}");

            let highest_digit = pick.value;
            bank_joltage += (highest_digit as u64) * 10_u64.pow(free_picks as u32);
            needle += pick.position + 1;
        }
        println!("Bank joltage: {bank_joltage}");

        total_joltage += bank_joltage
    }

    Ok(total_joltage)
}

aoc_test!(part2, 2025, 3, "part2");
