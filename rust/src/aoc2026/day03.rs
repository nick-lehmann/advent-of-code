use crate::prelude::*;
use grid::Grid;
use itertools::Itertools;
use log::debug;
use std::{collections::HashMap, convert::TryFrom, ops::Add};

#[derive(Debug, PartialEq, Default)]
#[repr(i8)]
pub enum Tile {
    #[default]
    Empty,
    Tree,
}

impl TryFrom<char> for Tile {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Tile::Tree),
            '.' => Ok(Tile::Empty),
            _ => Err(format!("Invalid tile: {:?}", value)),
        }
    }
}

#[derive(Debug)]
struct Square<'g> {
    c1: Cell<&'g Tile>,
    c2: Cell<&'g Tile>,
    c3: Cell<&'g Tile>,
    c4: Cell<&'g Tile>,
}

impl std::fmt::Display for Square<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}, {}, {}, {}", self.c1, self.c2, self.c3, self.c4)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Cell<T> {
    value: T,
    coordinate: Coordinate,
}

impl<T> std::fmt::Display for Cell<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.coordinate.row, self.coordinate.col)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct Coordinate {
    row: usize,
    col: usize,
}

impl std::fmt::Display for Coordinate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.row, self.col)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Direction {
    row: i32,
    col: i32,
}

impl Direction {
    fn clockwise(&self) -> Self {
        Direction {
            row: self.col,
            col: -self.row,
        }
    }

    fn counter_clockwise(&self) -> Self {
        Direction {
            row: -self.col,
            col: self.row,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Direction;
    #[test]
    fn test_rotation() {
        let right = Direction { row: 0, col: 1 };
        let bottom = Direction { row: 1, col: 0 };
        let left = Direction { row: 0, col: -1 };
        let top = Direction { row: -1, col: 0 };

        // Clockwise rotations
        assert_eq!(
            right.clockwise(),
            bottom,
            "right rotated clockwise should be bottom"
        );
        assert_eq!(
            bottom.clockwise(),
            left,
            "bottom rotated clockwise should be left"
        );
        assert_eq!(
            left.clockwise(),
            top,
            "left rotated clockwise should be top"
        );
        assert_eq!(
            top.clockwise(),
            right,
            "top rotated clockwise should be right"
        );

        // Counter-clockwise rotations
        assert_eq!(
            right.counter_clockwise(),
            top,
            "right rotated counter-clockwise should be top"
        );
        assert_eq!(
            top.counter_clockwise(),
            left,
            "top rotated counter-clockwise should be left"
        );
        assert_eq!(
            left.counter_clockwise(),
            bottom,
            "left rotated counter-clockwise should be bottom"
        );
        assert_eq!(
            bottom.counter_clockwise(),
            right,
            "bottom rotated counter-clockwise should be top"
        );
    }
}

impl std::ops::Add for Direction {
    type Output = Direction;

    fn add(self, rhs: Self) -> Self::Output {
        Direction {
            row: self.row + rhs.row,
            col: self.col + rhs.col,
        }
    }
}

impl std::ops::Sub for Coordinate {
    type Output = Direction;

    fn sub(self, rhs: Self) -> Self::Output {
        Direction {
            row: (rhs.row as i32) - (self.row as i32),
            col: (rhs.col as i32) - (self.col as i32),
        }
    }
}

impl std::ops::Add<Direction> for Coordinate {
    type Output = Option<Coordinate>;

    fn add(self, rhs: Direction) -> Self::Output {
        Some(Coordinate {
            row: offset(self.row, rhs.row)?,
            col: offset(self.col, rhs.col)?,
        })
    }
}

fn offset(coord: usize, delta: i32) -> Option<usize> {
    let magnitude = usize::try_from(delta.unsigned_abs()).ok()?;

    if delta < 0 {
        coord.checked_sub(magnitude)
    } else {
        coord.checked_add(magnitude)
    }
}

trait CoordinateAccess<'this, T> {
    fn get_cell(&'this self, row: usize, col: usize) -> Option<Cell<&'this T>>;
    fn get_coordinate(&'this self, coordinate: &Coordinate) -> Option<Cell<&'this T>>;
}

impl<'grid, T> CoordinateAccess<'grid, T> for Grid<T> {
    fn get_cell(&'grid self, row: usize, col: usize) -> Option<Cell<&'grid T>> {
        self.get(row, col).map(|value| Cell {
            value,
            coordinate: Coordinate { row, col },
        })
    }

    fn get_coordinate(&'grid self, coordinate: &Coordinate) -> Option<Cell<&'grid T>> {
        self.get(coordinate.row, coordinate.col).map(|value| Cell {
            value,
            coordinate: coordinate.clone(),
        })
    }
}

fn get_square(grid: &Grid<Tile>, row: usize, col: usize, size: usize) -> Option<Square<'_>> {
    let c1 = grid.get_cell(row, col)?;
    let c2 = grid.get_cell(row, col + size)?;
    let c3 = grid.get_cell(row + size, col)?;
    let c4 = grid.get_cell(row + size, col + size)?;
    Some(Square { c1, c2, c3, c4 })
}

fn part1(grid: Grid<Tile>) -> Result<i64, Error> {
    let rows = grid.rows();
    let cols = grid.cols();
    print!("Grid with {} rows and {} columns", rows, cols);
    let mut square_count = 0;

    for row in 0..rows {
        for col in 0..cols - 1 {
            let cell = grid.get(row, col).unwrap();

            if *cell == Tile::Empty {
                continue;
            }

            for size in 1..(rows - row) {
                if let Some(sq) = get_square(&grid, row, col, size) {
                    let is_square = [sq.c1.value, sq.c2.value, sq.c3.value, sq.c4.value]
                        .iter()
                        .all(|t| **t == Tile::Tree);

                    if is_square {
                        square_count += 1;
                        println!("Found square: {}", sq)
                    }
                }
            }
        }
    }

    // print!("{:?}", grid);
    Ok(square_count)
}

aoc_test!(part1, 2026, 3, "part1");

fn part2(grid: Grid<Tile>) -> Result<i64, Error> {
    let rows = grid.rows();
    let cols = grid.cols();
    println!("Grid with {} rows and {} columns", rows, cols);
    let mut square_count = 0;

    let mut filled: Vec<_> = vec![];

    for row in 0..rows {
        for col in 0..cols {
            let cell = grid.get_cell(row, col).unwrap();
            if cell.value != &Tile::Tree {
                continue;
            }
            filled.push(cell);
        }
    }

    for c1 in filled.iter() {
        for c2 in filled.iter() {
            if c1 == c2 {
                continue;
            }

            // Only search to the right in the current row
            if !((c1.coordinate.row == c2.coordinate.row && c1.coordinate.col < c2.coordinate.col)
                || c1.coordinate.row < c2.coordinate.row)
            {
                continue;
            }

            let d1 = c2.coordinate - c1.coordinate;

            for d2 in [d1.clockwise(), d1.counter_clockwise()] {
                let c3 = (c1.coordinate + d2.clone()).and_then(|c| grid.get_coordinate(&c));
                let c4 = (c2.coordinate + d2.clone()).and_then(|c| grid.get_coordinate(&c));

                if let (Some(t3), Some(t4)) = (c3, c4) {
                    if *t3.value == Tile::Tree && *t4.value == Tile::Tree {
                        println!(
                            "Found square: {}, {}, {}, {}",
                            c1.coordinate, c2.coordinate, t3.coordinate, t4.coordinate
                        );
                        square_count += 1;
                    }
                }
            }
        }
    }

    Ok(square_count / 4)
}

aoc_test!(part2, 2026, 3, "part2");
