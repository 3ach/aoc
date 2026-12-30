use adventage::{day, part1demo, part2demo};
use std::cmp::max;

day!(2026, 6);
part1demo!(
    "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
    6
);
part2demo!(
    "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
    "12,22"
);

type TInput = Vec<Vec<usize>>;
type Point = (isize, isize);

fn parse(input: &str) -> TInput {
    let mut connections = Vec::new();
    for instruction in input.lines() {
        let (from, to) = instruction.split_once('-').unwrap();
        let from = from.parse::<usize>().unwrap() - 1;
        for to in to.split(",") {
            let to = to.parse::<usize>().unwrap() - 1;

            let biggest = max(from, to) + 1;
            if connections.len() <= biggest {
                connections.resize(biggest, Vec::new());
            }

            connections[from].push(to);
            connections[to].push(from);
        }
    }

    connections
}

fn layout(input: &TInput) -> Vec<Option<Point>> {
    let mut grid: Vec<Option<Point>> = vec![None; input.len()];
    let origin = input
        .iter()
        .enumerate()
        .find_map(|(idx, adj)| if adj.len() == 2 { Some(idx) } else { None })
        .unwrap();

    let mut max_col = isize::MIN;
    let mut row = 0;
    let mut col = 0;
    let mut last_start = origin;
    let mut current = origin;
    loop {
        grid[current] = Some((row, col));
        let unplaced_neighbors: Vec<usize> = input[current]
            .iter()
            .filter(|n| grid[**n].is_none())
            .cloned()
            .collect();


        if unplaced_neighbors.len() == 1 && row < max_col {
            row += 1;
            col = 0;

            current = *input[last_start]
                .iter()
                .filter(|n| grid[**n].is_none())
                .next()
                .unwrap();
            last_start = current;
        } else if !unplaced_neighbors.is_empty() {
            current = *unplaced_neighbors
                .iter()
                .max_by_key(|n| (input[**n].iter().filter(|on| grid[**on].is_some()).count(), -1 * (input[**n].len() as isize)))
                .unwrap();

            col += 1;
            max_col = max(col, max_col);
        } else {
            break;
        }
    }

    grid
}

fn part1(input: &TInput) -> usize {
    let grid = layout(input);
    let mut max_x = isize::MIN;
    let mut max_y = isize::MIN;

    for item in &grid {
        if item.is_none() {
            continue;
        }
        let (x, y) = item.unwrap();
        max_x = max(max_x, x);
        max_y = max(max_y, y);
    }

    grid.iter()
        .enumerate()
        .find_map(|(idx, p)| {
            if *p == Some((max_x / 2, max_y / 2)) {
                Some(idx + 1)
            } else {
                None
            }
        })
        .unwrap()
}

fn part2_targets(size: usize) -> (Point, Point, Point, usize) {
    if size > 100 {
        ((47, 30), (29, 59), (56, 35), 2026 - 1)
    } else {
        ((11, 20), (10, 22), (12, 20), 7 - 1)
    }
}

fn cross(a: (isize, isize), b: (isize, isize)) -> isize {
    a.0 * b.1 - b.0 * a.1
}

fn part2(input: &TInput) -> String {
    let grid = layout(input);
    let (one, two, three, target_idx) = part2_targets(input.len());
    let (a, b, c) = (grid[0].unwrap(), grid[1].unwrap(), grid[2].unwrap());

    let target = grid[target_idx].unwrap();

    let u_src = (b.0 - a.0, b.1 - a.1);
    let v_src = (c.0 - a.0, c.1 - a.1);

    let det = cross(u_src, v_src);
    let target_src = (target.0 - a.0, target.1 - a.1);

    let u_target = (two.0 - one.0, two.1 - one.1);
    let v_target = (three.0 - one.0, three.1 - one.1);

    let u_num = cross(target_src, v_src);
    let v_num = cross(u_src, target_src);

    let x = one.0 + (u_target.0 * u_num + v_target.0 * v_num) / det;
    let y = one.1 + (u_target.1 * u_num + v_target.1 * v_num) / det;

    let point = (x, y);
    format!("{},{}", point.0, point.1)
}
