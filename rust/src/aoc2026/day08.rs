use combine::error::StringStreamError;
use combine::parser::char::{crlf, digit, newline, string};
use combine::parser::range::recognize;
use combine::parser::sequence::skip;
use combine::{choice, eof, many1, optional, satisfy, skip_many1, Parser};

use crate::prelude::*;

#[derive(Debug)]
struct Input {
    seed: String,
    start: usize,
    length: usize,
}

fn number<'a>() -> impl Parser<&'a str, Output = usize> {
    recognize(skip_many1(digit())).and_then(|digits: &str| {
        digits
            .parse::<usize>()
            .map_err(|_| StringStreamError::UnexpectedParse)
    })
}

fn parser<'a>() -> impl Parser<&'a str, Output = Input> {
    let line_end = || choice((newline(), crlf()));

    let seed = string("Seed: ")
        .with(many1(satisfy(|c: char| c.is_ascii_lowercase())))
        .skip(line_end());

    let start = string("Password start: ").with(number()).skip(line_end());

    let length = string("Password length: ")
        .with(number())
        .skip(optional(line_end()));

    (seed, start, length)
        .skip(eof())
        .map(|(seed, start, length)| Input {
            seed,
            start,
            length,
        })
}

fn parse(input: &str) -> Input {
    let (result, _) = parser().parse(input).unwrap();
    result
}

fn part1(raw: String) -> Result<String, Error> {
    let input = parse(&raw);

    println!("{input:?}");

    let mut current = input.seed.clone();
    for i in 1usize.. {
        let from = i - 1;
        let to = from + i;
        let slice = current.get(from..to).unwrap();
        let rev: String = slice.chars().rev().collect();
        println!("Round {}", i);
        println!("  Taken: {rev}");
        current.push_str(&rev);
        println!("  New: {current}");

        if current.len() > (input.start + input.length) {
            break;
        }
    }

    let from = input.start - 1;
    let to = from + input.length;
    println!("From: {from}; To: {to}");

    Ok(current.get(from..to).unwrap().to_owned())
}

aoc_test!(part1, 2026, 8, "part1");

/// Calculates the n-th triangle number.
/// 0=0, 1=1, 2=3, 3=6, 4=10, 5=15
fn triangle_number(n: usize) -> usize {
    (n * (n + 1)) / 2
}

fn triangle_root(tri: usize) -> usize {
    ((8 * tri + 1).isqrt() - 1) / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_triangle_number() {
        assert_eq!(triangle_number(0), 0);
        assert_eq!(triangle_number(1), 1);
        assert_eq!(triangle_number(2), 3);
        assert_eq!(triangle_number(3), 6);
        assert_eq!(triangle_number(4), 10);
        assert_eq!(triangle_number(5), 15);
    }

    #[test]
    fn test_triangle_root() {
        for (tn, n) in [(0, 0), (1, 1), (3, 2), (6, 3)] {
            assert_eq!(triangle_root(tn), n);
        }
    }

    #[test]
    fn test_char_at() {
        let input = Input {
            seed: "abcde".into(),
            start: 11,
            length: 4,
        };
        assert_eq!(char_at(11, &input.seed), 'c');
    }
}

fn char_at(index: usize, seed: &str) -> char {
    if index < seed.len() {
        return char::from(seed.as_bytes()[index]);
    }

    let a = index - seed.len();
    let r = triangle_root(a);

    let b_s = triangle_number(r);
    let d = a - b_s;
    let p = r + (r + 1) - d - 1;

    char_at(p, seed)
}

fn part2(raw: String) -> Result<String, Error> {
    let input = parse(&raw);

    let first = input.start + 100000000000000 - 1;

    let password: String = (first..(first + input.length))
        .map(|i| char_at(i, &input.seed))
        .collect();

    Ok(password)
}

aoc_test!(part2, 2026, 8, "part2");
