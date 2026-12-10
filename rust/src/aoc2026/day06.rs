use std::{
    collections::{hash_set, HashMap, HashSet},
    convert::TryInto,
    str::FromStr,
};

use crate::{gym::Groups, prelude::*};
use itertools::Itertools;
use log::debug;
use tracing::{debug_span, event, instrument, span, Level};
use tracing_subscriber::{layer::SubscriberExt, registry::Registry, EnvFilter};
use tracing_tree::HierarchicalLayer;

type AdjacencyMatrix = HashMap<u32, HashSet<u32>>;

fn find_corners(grid: &AdjacencyMatrix) -> impl Iterator<Item = &u32> {
    grid.iter()
        .filter_map(|(from, tos)| if tos.len() == 2 { Some(from) } else { None })
}

fn walk(grid: &AdjacencyMatrix) -> u32 {
    let mut seen: HashSet<u32> = HashSet::new();
    let mut wave: HashSet<u32> = find_corners(grid).copied().collect();
    loop {
        let mut new_wave: HashSet<u32> = HashSet::new();

        for el in wave.iter() {
            let connections = grid
                .get(el)
                .unwrap_or_else(|| panic!("Failed to find element {} in grid", el));

            new_wave.extend(connections - &seen);
            seen.insert(*el);
        }

        println!("{wave:?} -> {new_wave:?}");
        if new_wave.len() == 1 {
            return *new_wave.iter().next().unwrap();
        }
        wave = new_wave;
    }
}

fn get_adjacency_matrix(input: String) -> AdjacencyMatrix {
    let connections = input.lines().map(|line| {
        let (start_part, end_part) = line.split_once("-").unwrap();
        let start: u32 = start_part.parse().unwrap();
        let ends: Vec<u32> = end_part
            .split(",")
            .map(|raw| raw.parse::<u32>().unwrap())
            .collect();
        (start, ends)
    });

    // TODO: Try with [u32; 4]
    let mut grid: AdjacencyMatrix = HashMap::new();

    for (from, tos) in connections {
        let e1 = grid.entry(from).or_default();
        e1.extend(&tos);

        for to in tos.iter() {
            let e2 = grid.entry(*to).or_default();
            e2.insert(from);
        }
    }

    grid
}

fn part1(input: String) -> Result<u32, Error> {
    let grid = get_adjacency_matrix(input);
    let l = grid.len();
    let width = (l as f32).sqrt();
    println!("Found {l} grid elements, grid is of size {width}x{width}");

    let middle = walk(&grid);

    Ok(middle)
}

aoc_test!(part1, 2026, 6, "part1");

#[instrument(skip(grid))]
fn find_edges(grid: &AdjacencyMatrix) -> [Vec<u32>; 2] {
    let width = grid.len().isqrt();

    // Choose any corner to start
    let corners: Vec<u32> = find_corners(grid).copied().collect();
    let starting_corner = corners[0];
    event!(
        Level::INFO,
        starting_corner,
        ?corners,
        width,
        "Picked starting corner"
    );

    // BFS to other corners.
    let mut edges: Vec<Vec<u32>> = Vec::new();
    let mut paths: Vec<Vec<u32>> = vec![vec![starting_corner]];

    for round in 0.. {
        let round_span = debug_span!("corner_bfs_wave", round);
        let _rsg = round_span.enter();

        event!(Level::DEBUG, paths = ?paths, "Starting wave");
        for i in 0..paths.len() {
            let path_span = debug_span!("expand_path", index = i);
            let _path_guard = path_span.enter();
            let p1 = &mut paths[i];
            event!(Level::DEBUG, path = ?p1, "Expanding path");
            let last = p1.last().unwrap();
            let (n1, n2) = grid
                .get(last)
                .unwrap()
                .iter()
                .filter(|neighbor| !p1.contains(neighbor))
                .collect_tuple()
                .unwrap();

            event!(
                Level::DEBUG,
                first = *n1,
                second = *n2,
                "Selected neighbors"
            );

            let mut p2 = p1.clone();
            p2.push(*n2);
            event!(Level::DEBUG, path = ?p2, "Created second path");

            p1.push(*n1);
            event!(Level::DEBUG, path = ?p1, "Extended original path");

            for (p, last) in [(p1, n1), (&mut p2, n2)] {
                if corners.contains(last) {
                    event!(Level::DEBUG, corner = *last, path = ?p, "Found corner");
                    edges.push(p.clone());
                }

                if edges.len() == 2 {
                    let result: [Vec<u32>; 2] = edges.try_into().unwrap();
                    event!(Level::INFO, ?result, "Found edges");
                    return result;
                }
            }

            event!(Level::DEBUG, path = ?p2, "Scheduling second path");
            paths.push(p2);
        }
    }

    panic!("Unable to find corners")
}

type Point = (i64, i64);

#[instrument(skip(grid, anchors))]
fn locate_light(
    grid: &AdjacencyMatrix,
    anchors: [(u32, Point); 3],
    target: u32,
) -> Result<Point, Error> {
    let width = grid.len().isqrt();
    if width < 3 || width * width != grid.len() {
        return Err("Expected a square grid at least 3 cells wide".into());
    }
    let corner = *find_corners(grid).next().ok_or("No corner found")?;
    let starts: Vec<_> = grid[&corner].iter().copied().collect();
    if starts.len() != 2 {
        return Err("Expected two neighbors at the corner".into());
    }

    let mut edges = Vec::new();
    for start in starts {
        let mut edge = vec![corner, start];
        while edge.len() < width {
            let current = *edge.last().unwrap();
            let previous = edge[edge.len() - 2];
            let candidates: Vec<_> = grid[&current]
                .iter()
                .copied()
                .filter(|&id| id != previous && grid[&id].len() <= 3)
                .collect();
            if candidates.len() != 1 {
                return Err(format!("Ambiguous boundary at {current}: {candidates:?}"));
            }
            edge.push(candidates[0]);
        }
        if grid[edge.last().unwrap()].len() != 2 {
            return Err("Boundary did not end at a corner".into());
        }
        event!(Level::DEBUG, ?edge, "Found boundary");
        edges.push(edge);
    }

    let mut cells = vec![vec![0; width]; width];
    let mut assigned = HashSet::new();
    for i in 0..width {
        cells[0][i] = edges[0][i];
        cells[i][0] = edges[1][i];
        assigned.insert(edges[0][i]);
        assigned.insert(edges[1][i]);
    }
    if assigned.len() != 2 * width - 1 {
        return Err("Boundaries overlap unexpectedly".into());
    }

    for diagonal in 2..=(2 * (width - 1)) {
        let wave_span = debug_span!("grid_wave", diagonal);
        let _guard = wave_span.enter();
        for row in 1..width {
            if diagonal <= row {
                continue;
            }
            let col = diagonal - row;
            if col == 0 || col >= width {
                continue;
            }
            let above = cells[row - 1][col];
            let left = cells[row][col - 1];
            let candidates: Vec<_> = grid[&above]
                .intersection(&grid[&left])
                .copied()
                .filter(|id| !assigned.contains(id))
                .collect();
            event!(
                Level::DEBUG,
                row,
                col,
                above,
                left,
                ?candidates,
                "Assigning cell"
            );
            if candidates.len() != 1 {
                return Err(format!("Ambiguous cell ({row}, {col}): {candidates:?}"));
            }
            cells[row][col] = candidates[0];
            assigned.insert(candidates[0]);
        }
    }

    // Verify that the embedding accounts for every edge, not just the edges used to build it.
    for row in 0..width {
        for col in 0..width {
            let mut expected = HashSet::new();
            if row > 0 {
                expected.insert(cells[row - 1][col]);
            }
            if row + 1 < width {
                expected.insert(cells[row + 1][col]);
            }
            if col > 0 {
                expected.insert(cells[row][col - 1]);
            }
            if col + 1 < width {
                expected.insert(cells[row][col + 1]);
            }
            if grid[&cells[row][col]] != expected {
                return Err(format!("Invalid neighbors for {}", cells[row][col]));
            }
        }
    }
    let positions: HashMap<u32, Point> = cells
        .iter()
        .enumerate()
        .flat_map(|(row, cells)| {
            cells
                .iter()
                .enumerate()
                .map(move |(col, &id)| (id, (row as i64, col as i64)))
        })
        .collect();
    let point = |id| {
        positions
            .get(&id)
            .copied()
            .ok_or_else(|| format!("Light {id} not found"))
    };
    let original = [
        point(anchors[0].0)?,
        point(anchors[1].0)?,
        point(anchors[2].0)?,
    ];
    let target_point = point(target)?;
    let mut matches = Vec::new();
    for flip in [false, true] {
        for rotations in 0..4 {
            let transform = |(mut x, mut y): Point| {
                if flip {
                    x = -x;
                }
                for _ in 0..rotations {
                    (x, y) = (-y, x);
                }
                (x, y)
            };
            let (x, y) = transform(original[0]);
            let offset = (anchors[0].1 .0 - x, anchors[0].1 .1 - y);
            let align = |p| {
                let (x, y) = transform(p);
                (x + offset.0, y + offset.1)
            };
            if (0..3).all(|i| align(original[i]) == anchors[i].1) {
                let result = align(target_point);
                event!(
                    Level::DEBUG,
                    flip,
                    rotations,
                    ?offset,
                    ?result,
                    "Matched orientation"
                );
                matches.push(result);
            }
        }
    }
    match matches.as_slice() {
        [result] => Ok(*result),
        _ => Err(format!("Expected one orientation, found {}", matches.len())),
    }
}

fn part2(input: String) -> Result<String, Error> {
    let subscriber = Registry::default()
        .with(HierarchicalLayer::new(2))
        .with(EnvFilter::from_default_env());

    tracing::subscriber::with_default(subscriber, || {
        let grid = get_adjacency_matrix(input);
        let (anchors, target) = if grid.len() == 9 {
            ([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7)
        } else {
            ([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
        };
        let (x, y) = locate_light(&grid, anchors, target)?;
        Ok(format!("{x},{y}"))
    })
}

aoc_test!(part2, 2026, 6, "part2");
