use std::collections::{HashMap, HashSet};
use std::ops::Mul;

use combine::error::StringStreamError;
use combine::parser::char::{char, digit, string};
use combine::parser::range::recognize;
use combine::{choice, eof, many1, optional, satisfy, skip_many1, Parser};

use z3::{ast::Real, SatResult, Solver};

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

struct Variables {
    x: Real,
    y: Real,
}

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

    let all_nodes: HashSet<String> = instructions
        .iter()
        .flat_map(|(node, rule)| match rule {
            Rule::At(_) => vec![node.to_owned()],
            Rule::Offset { delta, from } => vec![node.to_owned(), from.to_owned()],
            Rule::Between { n1, n2 } => vec![node.to_owned(), n1.to_owned(), n2.to_owned()],
        })
        .collect();

    let variables: HashMap<String, Variables> = all_nodes
        .into_iter()
        .map(|node| {
            let vars = Variables {
                x: Real::new_const(format!("{node}_x")),
                y: Real::new_const(format!("{node}_y")),
            };
            (node, vars)
        })
        .collect();

    let solver = Solver::new();

    for (n, rule) in instructions.iter() {
        let Variables { x: n_x, y: n_y } = variables.get(n).unwrap();

        match rule {
            Rule::At((x, y)) => {
                solver.assert(n_x.eq(Real::from_rational(*x, 1)));
                solver.assert(n_y.eq(Real::from_rational(*y, 1)));
            }
            Rule::Offset { delta, from } => {
                let Variables {
                    x: from_x,
                    y: from_y,
                } = variables.get(from).unwrap();

                let offset_x = Real::from_rational(delta.0, 1);
                let offset_y = Real::from_rational(delta.1, 1);

                solver.assert((from_x + offset_x).eq(n_x));
                solver.assert((from_y + offset_y).eq(n_y));
            }
            Rule::Between { n1, n2 } => {
                let Variables { x: n1_x, y: n1_y } = variables.get(n1).unwrap();
                let Variables { x: n2_x, y: n2_y } = variables.get(n2).unwrap();

                let two = Real::from_rational(2, 1);

                solver.assert((n_x * &two).eq(n1_x + n2_x));
                solver.assert((n_y * &two).eq(n1_y + n2_y));
            }
        };
    }

    assert_eq!(solver.check(), SatResult::Sat);
    let model = solver
        .get_model()
        .expect("satisfiable constraints have a model");

    let Variables {
        x: target_x,
        y: target_y,
    } = variables.get("X").unwrap();

    let x_value = model.eval(target_x, true).expect("evaluate x in the model");
    let y_value = model.eval(target_y, true).expect("evaluate y in the model");

    let answer = format!("({},{})", x_value, y_value);

    Ok(answer)
}

aoc_test!(part2, 2026, 7, "part2");
