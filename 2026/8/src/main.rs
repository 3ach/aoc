use adventage::{day, part1demo};

day!(2026, 8);
part1demo!("Seed: abcde
Password start: 60
Password length: 8", "dceacbed");

type TInput = Rules;

#[derive(Debug, Clone)]
struct Rules {
    seed: String,
    start: usize,
    length: usize,
}

fn parse(input: &str) -> TInput {
    let parts: Vec<&str> = input.lines().map(|line| line.split_once(": ").unwrap().1).collect();

    Rules {
        seed: parts[0].to_string(),
        start: parts[1].parse().unwrap(),
        length: parts[2].parse().unwrap(),
    }
}

fn find(seed: &str, mut pos: usize) -> &str {
    while pos >= seed.len() {
        let start = ((8 * (pos - seed.len()) + 1).isqrt() - 1) / 2;
        let sequence_start = ((start * (start + 1)) / 2) + seed.len();
        pos = (start) + (start) - (pos - sequence_start);
    }

    &seed[pos..pos+1]
}

fn part1(input: &TInput) -> String {
    (input.start..(input.start + input.length))
        .map(|pos| find(&input.seed, pos - 1))
        .collect()
}

fn part2(input: &TInput) -> String {
    let start = input.start + 100000000000000;

    (start..(start + input.length))
        .map(|pos| find(&input.seed, pos - 1))
        .collect()
}
