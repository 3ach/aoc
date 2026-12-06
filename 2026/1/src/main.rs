use adventage::{day, part1demo, part2demo};
use std::collections::HashMap;

day!(2026, 1);
part1demo!("57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76", 186276);
part2demo!("57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76", 193050);


type TInput = Vec<i32>;

fn parse(input: &str) -> TInput {
    input.lines()
        .map(str::parse::<i32>)
        .map(Result::unwrap)
        .collect()
}

fn part1(input: &TInput) -> i32 {
    let mut counts: Vec<(usize, i32)> = input.iter()
        .fold(HashMap::new(), |mut set, label| {
            *set.entry(*label).or_insert(0usize) += 1;
            set
        })
    .into_iter()
    .map(|(label, count)| (count, label))
    .collect();

    counts.sort();
    counts.into_iter()
        .rev()
        .take(3)
        .map(|(_, label)| label)
        .product()
}

fn part2(input: &TInput) -> i32 {
    let mut counts: Vec<(usize, i32)> = input.iter()
        .fold(HashMap::new(), |mut set, label| {
            *set.entry(*label).or_insert(0usize) += 1;
            set
        })
    .into_iter()
    .map(|(label, count)| (count, label))
    .collect();

    counts.sort();
    counts.into_iter()
        .take(3)
        .map(|(_, label)| label)
        .product()
}
