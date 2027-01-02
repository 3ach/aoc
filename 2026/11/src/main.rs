use adventage::{day, part1demo, part2demo};
use std::collections::BTreeMap;
use std::fmt;

day!(2026, 11);
part1demo!(
    "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359",
    3545
);
part2demo!(
    "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359",
    40
);

type TInput = Vec<Instruction>;

#[derive(Debug)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

#[derive(Debug, Copy, Clone)]
enum Condition {
    Greater(i64),
    Lesser(i64),
}

#[derive(Debug, Copy, Clone)]
enum Operation {
    Subtract(i64),
    Add(i64),
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Range {
    low: i64,
    high: i64,
    count: i64,
}


impl fmt::Debug for Range {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[")?;

        if self.low == i64::MIN {
            write!(f, "-∞ - ")?;
        } else {
            write!(f, "{} - ", self.low)?;
        }

        if self.high == i64::MAX {
            write!(f, "∞; ")?;
        } else {
            write!(f, "{}; ", self.high)?;
        }

        write!(f, "{}]", self.count)
    }
}

fn parse(input: &str) -> TInput {
    input
        .lines()
        .map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            let operation = if parts[2] == "acc" {
                Operation::Add(parts[4].parse().unwrap())
            } else {
                Operation::Subtract(parts[2].parse().unwrap())
            };

            let condition = if parts.len() == 5 {
                None
            } else if parts[7] == "<" {
                Some(Condition::Lesser(parts[8].parse().unwrap()))
            } else {
                Some(Condition::Greater(parts[8].parse().unwrap()))
            };

            Instruction {
                operation,
                condition,
            }
        })
        .collect()
}

fn shift(range: Range, instruction: &Instruction) -> Range {
    match instruction.operation {
        Operation::Add(value) => Range {
            low: if range.low == i64::MIN { i64::MIN } else { range.low + value },
            high: if range.high == i64::MAX { i64::MAX } else { range.high + value },
            count: range.count,
        },
        Operation::Subtract(value) => Range {
            low: if range.high == i64::MAX { i64::MIN } else { value - range.high },
            high: if range.low == i64::MIN { i64::MAX } else { value - range.low },
            count: range.count,
        },
    }
}

fn apply(range: Range, instruction: &Instruction) -> Vec<Range> {
    match instruction.condition {
        Some(Condition::Lesser(value)) if value > range.low && value <= range.high => vec![
            shift(
                Range {
                    low: range.low,
                    high: value - 1,
                    count: range.count,
                },
                instruction,
            ),
            Range {
                low: value,
                high: range.high,
                count: range.count,
            },
        ],
        Some(Condition::Greater(value)) if value >= range.low && value < range.high => vec![
            Range {
                low: range.low,
                high: value,
                count: range.count,
            },
            shift(
                Range {
                    low: value + 1,
                    high: range.high,
                    count: range.count,
                },
                instruction,
            ),
        ],
        Some(Condition::Lesser(value)) if value > range.high => vec![shift(range, instruction)],
        Some(Condition::Greater(value)) if value < range.low => vec![shift(range, instruction)],
        Some(_) => vec![range],
        _ => vec![shift(range, instruction)],
    }
}

fn coalesce(ranges: &Vec<Range>) -> Vec<Range> {
    let mut counts = BTreeMap::new();
    for range in ranges {
        *counts.entry(range.low).or_insert(0) += range.count;
        *counts.entry(range.high.saturating_add(1)).or_insert(0) -= range.count;
    }

    let mut prev = None;
    let mut active = 0;
    let mut coalesced = vec![];
    for (point, delta) in &counts {
        if let Some(prev) = prev && active > 0 {
            let high = if *point == i64::MAX {
                i64::MAX
            } else {
                point - 1
            };

            coalesced.push(Range { low: prev, high: high, count: active });
        }

        prev = Some(*point);
        active += delta;
    }

    coalesced
}

fn part1(input: &TInput) -> i64 {
    let mut ranges = vec![Range {
        low: 2026,
        high: 2026,
        count: 1,
    }];

    for instruction in input {
        ranges = ranges
            .into_iter()
            .map(|range| apply(range, instruction))
            .flatten()
            .collect();
    }

    ranges[0].low
}

fn part2(input: &TInput) -> i64 {
    let mut ranges = vec![Range {
        low: i64::MIN,
        high: i64::MAX,
        count: 1,
    }];

    for instruction in input {
        ranges = ranges
            .into_iter()
            .map(|range| apply(range, instruction))
            .flatten()
            .collect();

        ranges.sort();
        let coalesced = coalesce(&ranges);

        ranges = coalesced;
    }

    for range in ranges {
        if range.low >= 2026 && range.high <= 2026 {
            return range.count;
        }
    }

    panic!()
}
