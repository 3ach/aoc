use adventage::{day, part1demo, part2demo};
use std::collections::HashSet;

day!(2026, 5);
part1demo!("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268);
part2demo!("[9] [*9] [/2] [1->9] [oct] [bksp]", 35332647);

type TInput = Vec<Button>;

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Swap(i32, i32),
    Octal,
    Backspace,
}

fn parse(input: &str) -> TInput {
    input.split_whitespace()
        .map(|btn| {
            let btn = &btn[1..(btn.len() - 1)];
            if btn == "oct" {
                Button::Octal
            } else if btn == "bksp" {
                Button::Backspace
            } else if &btn[0..1] == "*" {
                let operand = str::parse::<i32>(&btn[1..]).unwrap();
                Button::Multiply(operand)
            } else if &btn[0..1] == "/" {
                let operand = str::parse::<i32>(&btn[1..]).unwrap();
                Button::Divide(operand)
            } else if btn.contains("->") {
                let left_end = btn.find("->").unwrap();
                let right_start = left_end + 2;
                let left_operand = str::parse::<i32>(&btn[0..left_end]).unwrap();
                let right_operand = str::parse::<i32>(&btn[right_start..]).unwrap();
                Button::Swap(left_operand, right_operand)
            } else {
                let operand = str::parse::<i32>(btn).unwrap();
                Button::Append(operand)
            }
        })
    .collect()
}

fn press(state: i32, button: &Button) -> i32 {
    match button {
        Button::Append(v) => (state * 10) + *v,
        Button::Multiply(v) => state * *v,
        Button::Divide(v) => state / *v,
        Button::Backspace => state / 10,
        Button::Swap(from, to) => {
            state.to_string().replace(&from.to_string(), &to.to_string()).parse::<i32>().unwrap()
        },
        Button::Octal => {
            format!("{state:o}").parse::<i32>().unwrap()
        },
    }

}

fn part1(input: &TInput) -> i32 {
    let mut current = HashSet::from([0]);
    for _ in 0..3 {
        let mut next = HashSet::new();
        for state in current {
            for button in input {
                next.insert(press(state, button));
            }
        }

        current = next;
    }

    current.iter().sum()
}

fn part2(input: &TInput) -> i32 {
    let mut reachable = HashSet::from([0]);

    loop {
        let mut new = HashSet::new();
        for state in &reachable {
            for button in input {
                let next = press(*state, button);
                if next < 10000 {
                    new.insert(next);
                }
            }
        }


        let mut updated = false;
        for item in new {
            if reachable.insert(item) {
                updated = true;
            }
        }

        if !updated {
            break;
        }
    }

    reachable.iter().sum()
}
