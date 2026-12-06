use adventage::{day, part1demo, part2demo};
use std::collections::HashMap;

day!(2026, 2);
part1demo!("obbvb", 16);
part1demo!("roygbv", 11);
part1demo!("vbgyor", 30);
part1demo!("vvvvvv", 35);
part2demo!("rybryb", 32);
part2demo!("groovyyoyo", 55);
part2demo!("roygbvroygbvroygbv", 103);


#[repr(i32)]
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

type TInput = Vec<Waypoint>;

fn parse(input: &str) -> TInput {
    input.trim()
        .chars()
        .map(|c|
            match c {
                'r' => Waypoint::Red,
                'o' => Waypoint::Orange,
                'y' => Waypoint::Yellow,
                'g' => Waypoint::Green,
                'b' => Waypoint::Blue,
                'v' => Waypoint::Violet,
                _ => panic!("Unknown char {c}"),
            })
        .collect()
}

fn distance(from: &Waypoint, to: &Waypoint) -> i32 {
    let from_i = *from as i32;
    let to_i = *to as i32;
    if to_i > from_i {
        to_i - from_i
    } else {
        to_i - from_i + 6
    }
}

fn part1(input: &TInput) -> i32 {
    let mut from = Waypoint::Red;
    let mut traveled = 0;

    for to in input {
        traveled += distance(&from, to);
        from = *to;
    }

    traveled
}

fn part2(input: &TInput) -> usize {
    let mut waypoints: HashMap<Waypoint, usize> = input.into_iter()
        .fold(HashMap::new(), |mut waypoints, waypoint| {
            *waypoints.entry(*waypoint).or_insert(0) += 1;
            waypoints
        });

    let mut current = Waypoint::Red;
    let mut traveled = 0;
    while !waypoints.is_empty() {
        if let Some(count) = waypoints.remove(&current) {
            traveled += 6 * count;
        } else {
            let (next, steps) = waypoints.keys()
                .map(|candidate| (*candidate, distance(&current, candidate) as usize))
                .max_by(|a, b| a.1.cmp(&b.1))
                .unwrap();

            traveled += steps;
            *waypoints.entry(next).or_insert(1) -= 1;
            current = next;
        }
    }

    traveled
}
