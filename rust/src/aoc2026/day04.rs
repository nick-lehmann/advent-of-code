use crate::{gym::Groups, prelude::*};
use log::debug;

fn check_subpattern(vec: &[char], n: usize, l: usize) -> bool {
    // println!("Checking line {:?}, n={}, l={}", vec, n, l);

    // Check if every i-th char is either the same or a question mark.
    let mut c: Option<char> = None;

    for cur in vec.iter().skip(n - 1).step_by(l) {
        if *cur == '?' {
            // println!("Found question mark; skipping");
            continue;
        }
        if c.is_none() {
            c = Some(*cur);
            // println!("Found char {}, use for comparison of later elements", cur);
            continue;
        }
        if Some(*cur) != c {
            // println!(
            //     "Subpattern of length {} NOT possible; {} != {}",
            //     n,
            //     c.unwrap(),
            //     cur
            // );
            return false;
        }
    }

    // println!("Subpattern {} / {} possible", n, l);

    true
}

fn process_line(line: &str, line_num: usize) -> usize {
    let chars: Vec<char> = line.chars().collect();

    for pattern_length in 1..chars.len() + 1 {
        // Try to find a matching pattern of length l
        let fits = (1..pattern_length + 1).all(|n| check_subpattern(&chars, n, pattern_length));
        if fits {
            // println!(
            //     "Line {}: {} -> sub pattern of length {}",
            //     line_num, line, pattern_length
            // );
            return pattern_length;
        }
    }

    panic!("Line {} ({}) did not produce an answer", line_num, line);
}

fn part1(input: String) -> Result<u32, Error> {
    let mut counter = 0;
    for (line_num, line) in input.lines().enumerate() {
        counter += process_line(line, line_num);
    }
    Ok(counter as u32)
}

aoc_test!(part1, 2026, 4, "part1");

fn part2(input: String) -> Result<u32, Error> {
    let line: String = input.lines().collect();
    Ok(process_line(&line, 1) as u32)
}

aoc_test!(part2, 2026, 4, "part2");
