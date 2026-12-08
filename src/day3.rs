use std::{collections::HashSet, fs::read_to_string};

use itertools::Itertools;

pub fn part1() {
    let body = read_to_string("inputs/day3.txt").unwrap();
    let mut tree_positions = HashSet::<(usize, usize)>::new();

    let mut n = 0usize;

    for (i, line) in body.split('\n').enumerate() {
        if i == 0 {
            n = line.len();
        }

        for (j, c) in line.trim().chars().enumerate() {
            if c == '#' {
                tree_positions.insert((i, j));
            }
        }
    }

    let mut squares = 0;
    for offset in 1..(2 * n - 1) {
        let mut i = offset.clamp(0, n - 1);
        let mut j = offset - i;

        let mut corners_in_diagonal = vec![];
        loop {
            if tree_positions.contains(&(i, j)) {
                corners_in_diagonal.push((i, j));
            }

            if i == 0 {
                break;
            }

            i -= 1;
            j += 1;
        }

        for corners in corners_in_diagonal.iter().combinations(2) {
            let (i0, j0) = corners[0];
            let (i1, j1) = corners[1];

            if tree_positions.contains(&(*i0, *j1)) && tree_positions.contains(&(*i1, *j0)) {
                squares += 1;
            }
        }
    }

    print!("Part 1 answer: {}", squares);
}

pub fn part2() {
    let body = read_to_string("inputs/day3.txt").unwrap();
    let mut n = 0;

    let tree_positions = HashSet::<(isize, isize)>::from_iter(
        body.lines()
            .inspect(|line| {
                if line.trim().len() > 0 {
                    n = line.trim().len()
                }
            })
            .enumerate()
            .flat_map(|(i, line)| {
                line.trim()
                    .chars()
                    .enumerate()
                    .filter(|(_, c)| *c == '#')
                    .map(move |(j, _)| (i.try_into().unwrap(), j.try_into().unwrap()))
            }),
    );

    let mut squares = 0;
    for combination in tree_positions.iter().combinations(2) {
        let (x0, y0) = combination[0];
        let (x1, y1) = combination[1];

        if y1 - x1 == y0 - x0 {
            let p2 = (*x0, *y1);
            let p3 = (*x1, *y0);

            if tree_positions.contains(&p2) && tree_positions.contains(&p3) {
                squares += 1;
            }

            continue;
        }

        if (y1 - x1 - y0 + x0) % 2 != 0 {
            continue;
        }

        let offset = (y1 - x1 - y0 + x0) / 2;

        let p2 = (x0 - offset, y1 - offset);
        let p3 = (x1 + offset, y0 + offset);
        if tree_positions.contains(&p2) && tree_positions.contains(&p3) {
            squares += 1;
            continue;
        }
    }

    // dedupe for double counted corners
    squares /= 2;

    print!("Part 2 answer: {}", squares);
}
