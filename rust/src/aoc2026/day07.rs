use combine::error::StringStreamError;
use combine::parser::char::{char, digit, string};
use combine::parser::range::recognize;
use combine::{choice, eof, many1, optional, satisfy, skip_many1, Parser};

use crate::{gym::Groups, prelude::*};

type Point = (i64, i64);

#[derive(Debug)]
enum Rule {
    // A is at 10606,13707
    At(Point),
    // B is +17,-161 from A
    Offset { delta: Point, from: String },
    // D is between E and B
    Between { n1: String, n2: String },
}

type Instruction = (String, Rule);
type Instructions = Vec<Instruction>;

fn name<'a>() -> impl Parser<&'a str, Output = String> {
    many1(satisfy(|c: char| c.is_ascii_uppercase()))
}

fn integer<'a>() -> impl Parser<&'a str, Output = i64> {
    let sign = optional(choice((char('+'), char('-'))));

    recognize((sign, skip_many1(digit()))).and_then(|text: &str| {
        text.parse::<i64>()
            .map_err(|_| StringStreamError::UnexpectedParse)
    })
}

fn point<'a>() -> impl Parser<&'a str, Output = Point> {
    (integer().skip(char(',')), integer())
}

fn instruction<'a>() -> impl Parser<&'a str, Output = Instruction> {
    let at = string("at ").with(point()).map(Rule::At);
    let offset =
        (point().skip(string(" from ")), name()).map(|(delta, from)| Rule::Offset { delta, from });
    let between = string("between ")
        .with((name().skip(string(" and ")), name()))
        .map(|(n1, n2)| Rule::Between { n1, n2 });

    (name().skip(string(" is ")), choice((at, offset, between))).skip(eof())
}

fn resolve(instructions: &Instructions, node: &String) -> Point {
    let (_, rule) = instructions
        .iter()
        .find(|(n, _)| n == node)
        .unwrap_or_else(|| panic!("Failed to find rule for {}", node));

    match rule {
        Rule::At(point) => *point,
        Rule::Offset { delta, from } => {
            let point = resolve(instructions, from);
            (point.0 + delta.0, point.1 + delta.1)
        }
        Rule::Between { n1, n2 } => {
            let p1 = resolve(instructions, n1);
            let p2 = resolve(instructions, n2);

            let r1 = (p1.0 + p2.0) / 2;
            let r2 = (p1.1 + p2.1) / 2;

            (r1, r2)
        }
    }
}

fn part1(input: String) -> Result<String, Error> {
    let instructions = input
        .lines()
        .enumerate()
        .map(|(i, l)| {
            instruction()
                .parse(l)
                .map(|(value, _rest)| value)
                .map_err(|err| format!("line {i}: {err:?} {l:?}"))
        })
        .collect::<Result<Vec<Instruction>, String>>()
        .unwrap();

    println!("Instructions");
    for (node, rule) in instructions.iter() {
        println!("{node}: {rule:?}");
    }

    let result = resolve(&instructions, &"SHOVEL".into());

    Ok(format!("{},{}", result.0, result.1))
}

aoc_test!(part1, 2026, 7, "part1");

fn part2(input: String) -> Result<String, Error> {
    let instructions = input
        .lines()
        .enumerate()
        .map(|(i, l)| {
            instruction()
                .parse(l)
                .map(|(value, _rest)| value)
                .map_err(|err| format!("line {i}: {err:?} {l:?}"))
        })
        .collect::<Result<Vec<Instruction>, String>>()
        .unwrap();

    println!("Instructions");
    for (node, rule) in instructions.iter() {
        println!("{node}: {rule:?}");
    }

    let result = resolve(&instructions, &"X".into());

    Ok(format!("{},{}", result.0, result.1))
}

aoc_test!(part2, 2026, 7, "part2");
