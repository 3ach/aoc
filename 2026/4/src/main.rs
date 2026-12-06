use adventage::{day, part1demo, part2demo};

day!(2026, 4);
part1demo!(
    "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
    16
);
part2demo!(
    "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r", 16);

type TInput = Vec<Barcode>;
type Barcode = Vec<Option<Color>>;

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn parse(input: &str) -> TInput {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    'r' => Some(Color::Red),
                    'o' => Some(Color::Orange),
                    'y' => Some(Color::Yellow),
                    'g' => Some(Color::Green),
                    'b' => Some(Color::Blue),
                    'v' => Some(Color::Violet),
                    '?' => None,
                    _ => panic!("Unknown char {c:?}"),
                })
                .collect()
        })
        .collect()
}


fn compatible(requirements: &mut [Option<Color>], candidate: &[Option<Color>]) -> bool {
    for idx in 0..candidate.len() {
        if let Some(candidate_color) = &candidate[idx] {
            if let Some(required_color) = &requirements[idx] {
                if candidate_color != required_color {
                    return false;
                }
            } else {
                requirements[idx] = Some(*candidate_color);
            }
        }
    }

    return true;
}

fn instructions(barcode: &Barcode) -> usize {
    'overall: for length in 1..(barcode.len() + 1) {
        let mut sequence = barcode[0..length].to_vec();
        for start in (length..barcode.len()).step_by(length) {
            let candidate_len = if start + length > barcode.len() {
                barcode.len()
            } else {
                start + length
            };

            let candidate = &barcode[start..candidate_len];
            if !compatible(&mut sequence, candidate) {
                continue 'overall;
            }
        }

        return length;
    }

    panic!();
}

fn part1(input: &TInput) -> usize {
    input.iter().map(instructions).sum()
}

fn part2(input: &TInput) -> usize {
    let barcode = input.iter().cloned().flatten().collect();
    instructions(&barcode)
}
