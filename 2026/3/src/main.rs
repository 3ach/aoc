use adventage::{day, part1demo, part2demo};
use std::collections::HashSet;

day!(2026, 3);
part1demo!(
    "#...#
.....
.....
.....
#...#",
    1
);
part1demo!(
    ".#..#
.....
.....
.#..#
.....",
    1
);
part1demo!(
    ".....
.....
.##..
.##..
.....",
    1
);
part1demo!(
    "#.###
.##.#
##.##
.#.#.
.##.#",
    1
);
part1demo!(
    "#..#
.##.
.##.
#..#",
    2
);
part1demo!(
    "#...#
.....
..#.#
.....
#.#.#",
    2
);
part1demo!(
    "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
    2
);
part1demo!(
    ".##..
.##.#
.....
#.##.
..##.",
    2
);
part1demo!(
    "#.#.#
.....
#.#.#
.....
#.#.#",
    5
);
part1demo!(
    "#####
#####
#####
#####
#####",
    30
);
part2demo!(
    "#...#
.....
.....
.....
#...#",
    1
);
part2demo!(".#...
....#
.....
#....
...#.", 1);
part2demo!(
"..#..
.....
#...#
.....
..#..", 1);
part2demo!(
"....#..
.......
#......
.......
......#
.......
..#....", 1);
part2demo!("#..#..#
.......
.......
#..#..#
.......
.......
#..#..#", 6);
part2demo!(
"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#", 6);
part2demo!(
"#.###
.##.#
##.##
.#.#.
.##.#", 5);
part2demo!(
"#######
#######
#######
#######
#######
#######
#######", 196);

type Point = (isize, isize);
type TInput = HashSet<Point>;

fn parse(input: &str) -> TInput {
    input
        .lines()
        .enumerate()
        .map(|(y, line)| {
            line.chars().enumerate().filter_map(move |(x, c)| {
                if c == '#' {
                    Some((x as isize, y as isize))
                } else {
                    None
                }
            })
        })
        .flatten()
        .collect()
}

fn part1(input: &TInput) -> i32 {
    let x_max = *input.iter()
        .map(|(x, _)| x)
        .max()
        .unwrap();
    let y_max = *input.iter()
        .map(|(_, y)| y)
        .max()
        .unwrap();


    let mut squares = 0;
    for x in 0..=x_max {
        for y in 0..=y_max {
            if !input.contains(&(x, y)) {
                continue;
            }

            for other in (x + 1)..=x_max {
                if !input.contains(&(other, y)) {
                    continue;
                }

                let side = other - x;
                if input.contains(&(x, y + side)) && input.contains(&(other, y + side)) {
                    squares += 1;
                }
            }
        }
    }

    squares
}


fn part2(input: &TInput) -> i32 {
    let x_max = *input.iter()
        .map(|(x, _)| x)
        .max()
        .unwrap();
    let y_max = *input.iter()
        .map(|(_, y)| y)
        .max()
        .unwrap();


    let mut squares = 0;
    for x in 0..=x_max {
        for y in 0..=y_max {
            if !input.contains(&(x, y)) {
                continue;
            }

            for other_x in (x + 1)..=x_max {
                for other_y in y..=y_max {
                    if !input.contains(&(other_x, other_y)) {
                        continue;
                    }

                    let down = other_y - y;
                    let over = other_x - x;

                    if input.contains(&(x - down, y + over)) && input.contains(&(other_x - down, other_y + over)) {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}
