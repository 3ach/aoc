use adventage::{day, part1demo};
use std::collections::{HashMap, HashSet};

day!(2026, 7);
part1demo!("A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B", "10185,13797");


type TInput<'a> = Vec<(&'a str, Location<'a>)>;

#[derive(Debug, Copy, Clone)]
enum Location<'a> {
    Absolute(i64, i64),
    Relative(&'a str, i64, i64),
    Between(&'a str, &'a str),
}

fn parse<'a>(input: &'a str) -> TInput<'a> {
    input.lines()
        .into_iter()
        .map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts[2] {
                "at" => {
                    let (x, y) = parts[3].split_once(',').unwrap();
                    let x: i64 = x.parse().unwrap();
                    let y: i64 = y.parse().unwrap();
                    (parts[0], Location::Absolute(x, y))
                },
                "between" =>  {
                    (parts[0], Location::Between(parts[3], parts[5]))
                },
                _ => {
                    let (x, y) = parts[2].split_once(',').unwrap();
                    let x: i64 = x.parse().unwrap();
                    let y: i64 = y.parse().unwrap();
                    (parts[0], Location::Relative(parts[4], x, y))
                }
            }
        })
    .collect()
}

fn solve<'a>(input: &TInput, goal: &str) -> (i64, i64) {
    let variables: HashSet<&str> = input.iter().map(|(s, loc)| match loc {
        Location::Absolute(..) => vec![*s],
        Location::Relative(o, ..) => vec![*s, *o],
        Location::Between(a, b) => vec![*s, *a, *b],
    }).flatten().collect();

    let variables: HashMap<&str, usize> = variables.iter().enumerate().map(|(idx, v)| (*v, idx)).collect();

    let mut x: Vec<Vec<i64>> = Vec::with_capacity(input.len());
    let mut y: Vec<Vec<i64>> = Vec::with_capacity(input.len());

    for (name, row) in input {
        let mut x_row = vec![0; variables.len() + 1];
        let mut y_row = vec![0; variables.len() + 1];

        match row {
            Location::Absolute(px, py) => {
                x_row[variables[name]] = 1;
                x_row[variables.len()] = *px;
                y_row[variables[name]] = 1;
                y_row[variables.len()] = *py;
            },
            Location::Relative(from, dx, dy) => {
                x_row[variables[name]] = 1;
                x_row[variables[from]] = -1;
                x_row[variables.len()] = *dx;
                y_row[variables[name]] = 1;
                y_row[variables[from]] = -1;
                y_row[variables.len()] = *dy;
            }
            Location::Between(a, b) => {
                x_row[variables[name]] = 2;
                x_row[variables[a]] = -1;
                x_row[variables[b]] = -1;
                y_row[variables[name]] = 2;
                y_row[variables[a]] = -1;
                y_row[variables[b]] = -1;
            }
        }

        x.push(x_row);
        y.push(y_row);
    }

    bareiss(&mut x);
    bareiss(&mut y);

    let mut goal_x = None;
    let mut goal_y = None;

    for row in x {
        if row[variables[goal]] != 0 {
            if row.iter().filter(|p| **p != 0).count() <= 2 {
                goal_x = Some(row[row.len() - 1] / row[variables[goal]])
            }
        }
    }

    for row in y {
        if row[variables[goal]] != 0 {
            if row.iter().filter(|p| **p != 0).count() <= 2 {
                goal_y = Some(row[row.len() - 1] / row[variables[goal]])
            }
        }
    }

    (goal_x.unwrap(), goal_y.unwrap())
}

fn print_matrix(m: &Vec<Vec<i64>>) {
    for row in m {
        for item in row {
            print!("{item:>8}");
        }
        println!();
    }
}
fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}


fn bareiss(m: &mut Vec<Vec<i64>>) {
    let mut col = 0;
    let mut pivots = vec![];

    for row in 0..m.len() {
        if m[row].iter().all(|x| *x == 0) {
            continue;
        }

        'search: while m[row][col] == 0 {
            for nr in (row+1)..m.len() {
                if m[nr][col] != 0 {
                    m.swap(row, nr);
                    break 'search;
                }
            }
    
            col += 1;
        }

        let pivot = m[row][col];
        for nr in (row + 1)..m.len() {
            let factor = m[nr][col];
			if factor == 0 {
                continue;
            }

            for pos in 0..m[row].len() {
                m[nr][pos] = (pivot * m[nr][pos]) - (factor * m[row][pos]);
            }

            let g = m[nr].iter().fold(0, |g, &v| gcd(g, v));
            if g > 1 {
                for v in m[nr].iter_mut() {
                    *v /= g;
                }
            }
        }

        pivots.push((row, col));
        col += 1;
    }
    
    for (row, col) in pivots.into_iter().rev() {
        if m[row][col] != 1 {
            let pivot = m[row][col];
            for i in m[row].iter_mut() {
                *i = *i / pivot;
            }
        }

        for nr in 0..row {
            if m[nr][col] != 0 {
                let pivot = m[nr][col];
                for pos in 0..m[nr].len() {
                    m[nr][pos] = m[nr][pos] - (pivot * m[row][pos]); 
                }
            }
        }
    }
}

fn part1(input: &TInput) -> String {
    let shovel = solve(input, "SHOVEL");
    format!("{},{}", shovel.0, shovel.1)
}

fn part2(input: &TInput) -> String {
    let x = solve(input, "X");
    format!("{},{}", x.0, x.1)
}
