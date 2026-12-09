use std::{
    collections::{hash_set, HashMap, HashSet},
    str::FromStr,
};

use crate::{gym::Groups, prelude::*};
use itertools::Itertools;
use log::debug;

#[derive(Debug, Clone)]
enum Instruction {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Instruction {
    fn process(&self, input: u32) -> u32 {
        match self {
            Instruction::Append(i) => input * 10 + i,
            Instruction::Multiply(i) => input * i,
            Instruction::Divide(i) => input / i,
            Instruction::Replace(from, to) => {
                let s = input.to_string();
                let mut output = 0;
                for (i, c) in s.chars().rev().enumerate() {
                    let digit: u32 = c.to_digit(10).unwrap();
                    output += if digit == *from { *to } else { digit } * (10 as u32).pow(i as u32);
                }
                output
            }
            Instruction::Octal => format!("{input:o}").parse::<u32>().unwrap(),
            Instruction::Backspace => input / 10,
        }
    }
}

impl FromStr for Instruction {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s.strip_prefix('[').unwrap().strip_suffix(']').unwrap();

        if inner == "oct" {
            return Ok(Instruction::Octal);
        }
        if inner == "bksp" {
            return Ok(Instruction::Backspace);
        }

        if inner.starts_with('*') {
            return Ok(Instruction::Multiply(
                inner.chars().skip(1).collect::<String>().parse().unwrap(),
            ));
        }

        if inner.starts_with('/') {
            return Ok(Instruction::Divide(
                inner.chars().skip(1).collect::<String>().parse().unwrap(),
            ));
        }

        if inner.contains("->") {
            let (a, b) = inner.split_once("->").unwrap();
            return Ok(Instruction::Replace(a.parse().unwrap(), b.parse().unwrap()));
        }

        let num: u32 = inner.parse().unwrap();
        Ok(Instruction::Append(num))
    }
}

#[cfg(test)]
mod instruction_tests {
    use super::Instruction;

    #[test]
    fn replace() {
        let instr = Instruction::Replace(1, 9);
        assert_eq!(instr.process(81), 89);
    }
}

fn get_instructions(input: &str) -> Vec<Instruction> {
    let line = input.lines().next().expect("Need a single line.");
    line.split(' ')
        .map(Instruction::from_str)
        .collect::<Result<Vec<Instruction>, _>>()
        .unwrap()
}

fn part1(input: String) -> Result<u32, Error> {
    let instructions = get_instructions(&input);
    let mut possibilities: HashSet<u32> = HashSet::new();

    for instruction_set in
        itertools::repeat_n(instructions.iter().cloned(), 3).multi_cartesian_product()
    {
        println!("Instruction set: {instruction_set:?}");
        let mut value = 0;
        for instr in instruction_set {
            let new_value = instr.process(value);
            println!("Instruction {instr:?}: {} -> {}", value, new_value);
            value = new_value;
        }
        possibilities.insert(value);
    }

    let mut outcomes: Vec<u32> = possibilities.into_iter().collect();
    outcomes.sort();

    let total = outcomes.iter().sum();
    println!("Outcomes: {outcomes:?}; total {total}");

    Ok(total)
}

aoc_test!(part1, 2026, 5, "part1");

fn part2(input: String) -> Result<u32, Error> {
    let instructions = get_instructions(&input);

    let mut complete: HashSet<u32> = HashSet::new();
    let mut worklist: HashSet<u32> = HashSet::new();
    worklist.insert(0);

    let mut i: usize = 0;

    while let Some(num) = worklist.iter().next().copied() {
        worklist.remove(&num);

        let news: Vec<u32> = instructions
            .iter()
            .map(|instr| instr.process(num))
            .filter(|new| *new < 10_000 && *new != num && !complete.contains(new))
            .collect();

        complete.insert(num);
        worklist.extend(news);

        i += 1;
        if i.is_multiple_of(1_000) {
            println!("Processed {i} nums, {} completed nums", complete.len());
        }
    }

    Ok(complete.iter().sum())
}

aoc_test!(part2, 2026, 5, "part2");
