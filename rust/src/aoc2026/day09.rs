use std::{convert::TryFrom, fmt, ops::Neg};

use grid::Grid;

use crate::prelude::*;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Obstruction, // "#"
    #[default]
    Damaged, // "."
    Vertical,    // "|"
    Horizontal,  // "-"
    BelowRight,  // "F"
    BelowLeft,   // "7"
    AboveRight,  // "L"
    AboveLeft,   // "J"
}

impl TryFrom<char> for Tile {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Tile::Obstruction),
            '.' => Ok(Tile::Damaged),
            '|' => Ok(Tile::Vertical),
            '-' => Ok(Tile::Horizontal),
            'F' => Ok(Tile::BelowRight),
            '7' => Ok(Tile::BelowLeft),
            'L' => Ok(Tile::AboveRight),
            'J' => Ok(Tile::AboveLeft),
            _ => Err(format!("Unknown input character: {value}")),
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Tile::Obstruction => "#",
            Tile::Damaged => ".",
            Tile::Vertical => "|",
            Tile::Horizontal => "-",
            Tile::BelowRight => "F",
            Tile::BelowLeft => "7",
            Tile::AboveRight => "L",
            Tile::AboveLeft => "J",
        })
    }
}

impl Tile {
    fn print_time(&self) -> u64 {
        match self {
            Tile::Obstruction => 0,
            Tile::Damaged => 0,
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::BelowRight => 5,
            Tile::BelowLeft => 7,
            Tile::AboveRight => 11,
            Tile::AboveLeft => 13,
        }
    }
}

#[cfg(test)]
mod tiles_binary {
    use super::*;

    #[test]
    fn foo() {
        let mut state: u8 = 0; // We know nothing just yet.
        let d = Direction::South;

        state |= 1 << d as u8;
        assert_eq!(state, 4);
    }

    #[test]
    fn foo2() {
        let mut state: u8 = 0b00001001;
        state = !state;
        assert_eq!(state, 0b11110110);
    }

    #[test]
    fn display_grid() {
        let cells = "#.|-F7LJ"
            .chars()
            .map(|symbol| Cell::try_from(symbol).unwrap())
            .collect();
        let grid = Grid::from_vec(cells, 4);
        assert_eq!(GridDisplay(&grid).to_string(), "#.|-\nF7LJ");
    }

    #[test]
    fn test_mask() {
        let mask = direction_mask(Direction::North);
        assert_eq!(mask, 0b00010001);

        let north_closed = 0b00000001;
        let all_closed = 0b00001111;
        assert_eq!(mask & all_closed, north_closed);

        let north_opened = 0b00010000;
        let all_opened = 0b00010000;
        assert_eq!(mask & all_opened, north_opened);
    }
}

/// Represents the state of all edges of a tile.
///
/// The state is stored in a single byte on the hood, with the following layout:
///
///   ON    |   OFF  
/// W S E N | W S E N
/// 0 0 0 0 | 0 0 0 0
#[derive(Default, Debug)]
pub struct State(u8);

impl State {
    fn on(&mut self, direction: Direction) -> &mut Self {
        self.0 |= 1 << (direction as u8 + 4);
        self
    }

    fn off(&mut self, direction: Direction) -> &mut Self {
        self.0 |= 1 << (direction as u8);
        self
    }

    fn on_part(&self) -> u8 {
        self.0 >> 4
    }

    fn off_part(&self) -> u8 {
        self.0 & 0b00001111
    }

    fn on_count(&self) -> u32 {
        self.on_part().count_ones()
    }

    fn unknown(&self) -> u8 {
        !(self.on_part() | self.off_part()) & 0b00001111
    }

    fn default_for_tile(tile: &Tile) -> State {
        State(match tile {
            Tile::Obstruction => 0b00001111,
            Tile::Damaged => 0b00000000,
            Tile::Vertical => 0b01011010,
            Tile::Horizontal => 0b10100101,
            Tile::BelowRight => 0b01101001,
            Tile::BelowLeft => 0b11000011,
            Tile::AboveRight => 0b00111100,
            Tile::AboveLeft => 0b10010110,
        })
    }

    fn matching_tile(&self) -> Option<Tile> {
        match self.on_part() {
            0b0101 => Some(Tile::Vertical),
            0b1010 => Some(Tile::Horizontal),
            0b0110 => Some(Tile::BelowRight),
            0b1100 => Some(Tile::BelowLeft),
            0b0011 => Some(Tile::AboveRight),
            0b1001 => Some(Tile::AboveLeft),
            _ => None,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Direction {
    North = 0,
    East = 1,
    South = 2,
    West = 3,
}

impl Neg for Direction {
    type Output = Direction;

    fn neg(self) -> Self::Output {
        match self {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
            Direction::West => Direction::East,
        }
    }
}

impl Direction {
    fn delta(&self) -> (isize, isize) {
        match self {
            Direction::North => (-1, 0),
            Direction::East => (0, 1),
            Direction::South => (1, 0),
            Direction::West => (0, -1),
        }
    }
}

#[derive(Default, Debug)]
pub struct Cell {
    tile: Tile,
    state: State,
}

impl TryFrom<char> for Cell {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        let tile = Tile::try_from(value)?;
        let state = State::default_for_tile(&tile);
        Ok(Cell { tile, state })
    }
}

struct GridDisplay<'a>(&'a Grid<Cell>);

impl fmt::Display for GridDisplay<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..self.0.rows() {
            if row > 0 {
                writeln!(f)?;
            }
            for cell in self.0.iter_row(row) {
                write!(f, "{}", cell.tile)?;
            }
        }
        Ok(())
    }
}

fn direction_mask(direction: Direction) -> u8 {
    1 << (direction as u8 + 4) | 1 << (direction as u8)
}

fn neighbors(row: usize, col: usize) -> impl Iterator<Item = (Direction, (usize, usize))> {
    DELTAS.iter().map(move |(direction, (dr, dc))| {
        let rn = (row as isize) + dr;
        let cn = (col as isize) + dc;
        (*direction, (rn as usize, cn as usize))
    })
}

const DELTAS: [(Direction, (isize, isize)); 4] = [
    (Direction::North, (-1, 0)),
    (Direction::East, (0, 1)),
    (Direction::South, (1, 0)),
    (Direction::West, (0, -1)),
];

fn part1(mut grid: Grid<Cell>) -> Result<u64, Error> {
    let rows = grid.rows();
    let cols = grid.cols();

    let out_of_bounds = Cell {
        tile: Tile::Obstruction,
        state: State(0b00001111),
    };

    for round in 0.. {
        println!("Starting round {round}");
        let mut changed = false;
        for r in 0..rows {
            for c in 0..cols {
                let mut learned = State::default();

                if grid.get(r, c).unwrap().tile != Tile::Damaged {
                    continue;
                }

                for (direction, (rn, cn)) in neighbors(r, c) {
                    let neighbor = grid.get(rn, cn).unwrap_or(&out_of_bounds);
                    let reverse = -direction;
                    let facing = neighbor.state.0 & direction_mask(reverse);
                    let off_bit = 1u8 << (reverse as u8);
                    let on_bit = off_bit << 4;

                    if facing & on_bit != 0 {
                        learned.on(direction);
                    }
                    if facing & off_bit != 0 {
                        learned.off(direction);
                    }
                }

                let cell = grid.get_mut(r, c).unwrap();
                let before = cell.state.0;
                cell.state.0 |= learned.0;

                let unknown = cell.state.unknown();
                if cell.state.on_count() + unknown.count_ones() == 2 {
                    cell.state.0 |= unknown << 4;
                }

                if cell.state.on_count() == 2 {
                    let replaced = cell.state.matching_tile().unwrap();
                    cell.tile = replaced;
                    cell.state = State::default_for_tile(&replaced);
                    changed = true;

                    println!("Setting cell ({r}/{c}) to {replaced}");
                    println!("{}\n", GridDisplay(&grid));
                } else {
                    changed |= cell.state.0 != before;
                }
            }
        }

        if !changed {
            break;
        }
    }

    let mut solution = 0;
    for r in 0..rows {
        for c in 0..cols {
            let cell = grid.get(r, c).unwrap();
            solution += (1 + (r as u64) + 1000 * (c as u64)) * cell.tile.print_time();
        }
    }

    Ok(solution)
}

aoc_test!(part1, 2026, 9, "part1");

fn part2(raw: String) -> Result<String, Error> {
    todo!()
}

aoc_test!(part2, 2026, 9, "part2");
