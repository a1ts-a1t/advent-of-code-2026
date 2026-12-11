use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::read_to_string,
};

use itertools::Itertools;
use numbers::{Matrix, Vector, solve};

pub fn part1() {
    let body = read_to_string("inputs/day6.txt").unwrap();

    // construct the graph
    let mut lights = HashMap::<&str, HashSet<&str>>::new();
    for line in body.lines() {
        let (id, edges) = line.trim().split("-").collect_tuple().unwrap();
        let edge_nodes: Vec<&str> = edges.split(",").collect();

        for edge_node in edge_nodes.iter() {
            lights
                .entry(edge_node)
                .and_modify(|edges| {
                    edges.insert(id);
                })
                .or_insert_with(|| HashSet::from_iter([id]));
        }

        lights
            .entry(id)
            .and_modify(|prev_edges| {
                prev_edges.extend(edge_nodes.clone());
            })
            .or_insert_with(|| HashSet::from_iter(edge_nodes));
    }

    let mut corners = VecDeque::from_iter(
        lights
            .extract_if(|_, edges| edges.len() == 2)
            .map(|(id, _)| id),
    );

    let center = loop {
        let corner = corners.pop_front().unwrap();
        if corners.is_empty() {
            break corner;
        }
        for (id, _) in lights.extract_if(|_, edges| edges.remove(&corner) && edges.len() == 2) {
            corners.push_back(id)
        }
    };

    print!("Part 1 answer: {}", center);
}

// manhattan distance between two lights
// calculated using bfs, giving the shortest possible path between two points
fn distance(graph: &HashMap<&str, HashSet<&str>>, start: &str, end: &str) -> i64 {
    // bfs from start to end
    if start == end {
        return 0;
    }

    let mut queue = VecDeque::from_iter([(start, 0)]);

    let mut explored = HashSet::new();
    explored.insert(start);

    while let Some((node, len)) = queue.pop_front() {
        if node == end {
            return len;
        }

        for edge in graph.get(node).unwrap() {
            if explored.contains(edge) {
                continue;
            }

            explored.insert(edge);
            queue.push_back((edge, len + 1));
        }
    }

    panic!()
}

pub fn part2() {
    let body = read_to_string("inputs/day6.txt").unwrap();
    let mut lights = HashMap::<&str, HashSet<&str>>::new();
    for line in body.lines() {
        let (id, edges) = line.trim().split("-").collect_tuple().unwrap();
        let edge_nodes: Vec<&str> = edges.split(",").collect();

        for edge_node in edge_nodes.iter() {
            lights
                .entry(edge_node)
                .and_modify(|edges| {
                    edges.insert(id);
                })
                .or_insert_with(|| HashSet::from_iter([id]));
        }

        lights
            .entry(id)
            .and_modify(|prev_edges| {
                prev_edges.extend(edge_nodes.clone());
            })
            .or_insert_with(|| HashSet::from_iter(edge_nodes));
    }

    let corners: Vec<&str> = lights
        .iter()
        .filter(|(_, edges)| edges.len() == 2)
        .map(|(node, _)| *node)
        .collect();

    // we want adjacent corners!
    // and we're arbitrarily assigning them coordinates (implicitly)
    // these arbitrary coordinates form the basis from which we can transform
    // say, c0 = (-side_length / 2, -side_length / 2)
    //      c1 = (-side_length / 2, side_length / 2)
    // specifically, since these are corners, these points' coords provide some bounds
    // for the rest of the points we're looking at
    // in our case, namely, for any point p,
    // p_x >= c0_x, px >= c1_x,
    // p_y >= c0_y, py >= c0_y
    // we can pick x/y and leq/geq WLOG here
    let c0 = corners[0];
    let c1 =
        if distance(&lights, corners[0], corners[1]) == distance(&lights, corners[0], corners[2]) {
            corners[1]
        } else {
            corners[3]
        };

    let side_length = distance(&lights, c0, c1) as f64;

    // this function depends on knowing that there are two ways to find the manhattan/l1 distance
    // of two points p = (x, y) and p0 = (x0, y0):
    // abs(x - x0) + abs(y - y0) = breadth first search length(p, p0)
    // with the constraints we set above, we can strip the absolute values away when applying
    // this equation to our corners in question
    // x - c0_x + y - c0_y = d(p, c0)
    // x - c1_x + c1_y - y = d(p, c1)
    // and sorting out a bit of math
    // x + y = d(p, c0) - side_length
    // x - y = d(p, c1) - side_lenth
    // this is a system of linear equations. pick your method to solve for x, y
    let get_coords_in_original_basis = |node: &str| {
        // find the coordinates of p1 in this basis
        let d01 = distance(&lights, c0, node) as f64;
        let d11 = distance(&lights, c1, node) as f64;

        // x + y = d01 - 40
        // x - y = d11 - 40
        let a = Matrix::try_from_iter([[1.0, 1.0], [1.0, -1.0]]).unwrap();
        let b = Vector::from_iter([d01 - side_length, d11 - side_length]);
        let solution = solve(&a, &b).unwrap();
        (solution[0], solution[1])
    };

    let (x1, y1) = get_coords_in_original_basis("1");
    let (x2, y2) = get_coords_in_original_basis("2");
    let (x3, y3) = get_coords_in_original_basis("3");

    // this function takes coordinates in the original basis and applies
    // the change of basis transformation to put them into the new basis
    // defined by the given coordinates in the problem
    // https://en.wikipedia.org/wiki/Change_of_basis
    // https://en.wikipedia.org/wiki/Affine_transformation
    let apply_change_of_basis = |x: f64, y: f64| {
        let p1: (f64, f64) = (47.0, 30.0);
        let p2: (f64, f64) = (29.0, 59.0);
        let p3: (f64, f64) = (56.0, 35.0);

        // convert to standard basis
        let x = x - x1;
        let y = y - y1;

        let a = x2 - x1;
        let b = x3 - x1;
        let c = y2 - y1;
        let d = y3 - y1;

        // lol my crate doesn't have matrix inverses yet
        let det = a * d - b * c;
        let m_inv = Matrix::try_from_iter([[d, -b], [-c, a]]).unwrap() * det.recip();

        let v = m_inv * &Vector::from_iter([x, y]);

        // apply new basis
        let m = Matrix::try_from_iter([[p2.0 - p1.0, p3.0 - p1.0], [p2.1 - p1.1, p3.1 - p1.1]])
            .unwrap();
        let v_basis = (m * &v) + Vector::from_iter([p1.0, p1.1]);

        (v_basis[0], v_basis[1])
    };

    // so in the end, this reads: "find the cordinates in the original basis (given
    // by the corners) and apply the change of basis transformation that puts
    // points into the (affine) basis given by the given points
    let (x2026, y2026) = get_coords_in_original_basis("2026");
    let (x, y) = apply_change_of_basis(x2026, y2026);

    print!("Part 2 answer: {},{}", x, y);
}
