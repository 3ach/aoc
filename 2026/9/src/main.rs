use adventage::{day, part1demo, part2demo};
use std::collections::{HashMap, HashSet};
use std::fmt::{Debug, Error, Formatter};

day!(2026, 9);
part1demo!(
    "...#..
......
F...F.
L..7..
......
...#..",
    290521
);
part1demo!(
    "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
    1853455
);
part1demo!(
    "F-7
|#|
L-J",
    50104
);
part2demo!(
    "...#..
......
F...F.
L..7..
......
...#..",
    662985
);
// part2demo!(
//     "..........
// .|.F..|...
// ..|....-..
// ...L.F-..J
// L...#...-.
// .....-...|
// ..7#L..|..
// |.........
// ..||..-.-.
// ..........",
//     2663193
// );

type TInput = Board;
type Point = (isize, isize);

#[derive(Clone)]
struct Board {
    tiles: Vec<Vec<Tile>>,
    traces: usize,
    x: isize,
    y: isize,
}

impl Debug for Board {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        for y in 0..=self.y {
            for x in 0..=self.x {
                let _ = match self.tiles[y as usize][x as usize] {
                    Tile::Damaged => write!(f, " "),
                    Tile::Obstruction => write!(f, "░"),
                    Tile::Trace(Trace::Vertical) => write!(f, "│"),
                    Tile::Trace(Trace::Horizontal) => write!(f, "─"),
                    Tile::Trace(Trace::ULTurn) => write!(f, "┘"),
                    Tile::Trace(Trace::URTurn) => write!(f, "└"),
                    Tile::Trace(Trace::DLTurn) => write!(f, "┐"),
                    Tile::Trace(Trace::DRTurn) => write!(f, "┌"),
                };
            }
            let _ = writeln!(f);
        }

        Ok(())
    }
}

impl Board {
    fn from_map(map: &HashMap<Point, Tile>) -> Self {
        let x = map.keys().map(|(x, _)| *x).max().unwrap_or(0);
        let y = map.keys().map(|(_, y)| *y).max().unwrap_or(0);
        let mut traces = 0;
        let mut tiles = vec![vec![Tile::Damaged; x as usize + 1]; y as usize + 1];

        for y in 0..=y {
            for x in 0..=x {
                if let Some(tile) = map.get(&(x, y))
                {
                    if *tile != Tile::Damaged {
                        tiles[y as usize][x as usize] = *tile;
                    } 

                    if *tile != Tile::Obstruction {
                        traces += 1;
                    }
                }

            }
        }

        Board { tiles, traces, x, y }
    }

    fn get(&self, pt: &Point) -> Option<&Tile> {
        if pt.0 < 0 || pt.0 > self.x || pt.1 < 0 || pt.1 > self.y {
            None
        } else {
            Some(&self.tiles[pt.1 as usize][pt.0 as usize])
        }
    }

    fn insert(&mut self, pt: Point, tile: Tile) {
        if pt.0 < 0 || pt.0 > self.x || pt.1 < 0 || pt.1 > self.y {
            panic!();
        } else {
            self.tiles[pt.1 as usize][pt.0 as usize] = tile;
        }
    }

    fn candidates(&self, pt: Point) -> Vec<Trace> {
        let mut candidates = vec![];

        let can_connect_above = self
            .get(&(pt.0, pt.1 - 1))
            .map_or(false, Tile::can_connect_below);
        let can_connect_below = self
            .get(&(pt.0, pt.1 + 1))
            .map_or(false, Tile::can_connect_above);
        let can_connect_left = self
            .get(&(pt.0 - 1, pt.1))
            .map_or(false, Tile::can_connect_right);
        let can_connect_right = self
            .get(&(pt.0 + 1, pt.1))
            .map_or(false, Tile::can_connect_left);
        let must_connect_above = self
            .get(&(pt.0, pt.1 - 1))
            .map_or(false, Tile::must_connect_below);
        let must_connect_below = self
            .get(&(pt.0, pt.1 + 1))
            .map_or(false, Tile::must_connect_above);
        let must_connect_left = self
            .get(&(pt.0 - 1, pt.1))
            .map_or(false, Tile::must_connect_right);
        let must_connect_right = self
            .get(&(pt.0 + 1, pt.1))
            .map_or(false, Tile::must_connect_left);

        if can_connect_above && can_connect_below && !must_connect_left && !must_connect_right {
            candidates.push(Trace::Vertical);
        }

        if can_connect_above && can_connect_left && !must_connect_below && !must_connect_right {
            candidates.push(Trace::ULTurn);
        }

        if can_connect_above && can_connect_right && !must_connect_below && !must_connect_left {
            candidates.push(Trace::URTurn);
        }

        if can_connect_below && can_connect_left && !must_connect_above && !must_connect_right {
            candidates.push(Trace::DLTurn);
        }

        if can_connect_below && can_connect_right && !must_connect_above && !must_connect_left {
            candidates.push(Trace::DRTurn);
        }

        if can_connect_left && can_connect_right && !must_connect_above && !must_connect_below {
            candidates.push(Trace::Horizontal);
        }

        candidates
    }

    fn infill(&mut self) {
        let mut ends: Vec<Point> = self
            .tiles
            .iter()
            .enumerate()
            .map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .filter_map(move |(x, tile)| match tile {
                        Tile::Damaged => None,
                        Tile::Obstruction | Tile::Trace(_) => {
                            Some(neighbors((x as isize, y as isize)))
                        }
                    })
                    .flatten()
            })
            .flatten()
            .chain(vec![(0, 0), (0, self.y), (self.x, 0), (self.x, self.y)])
            .filter(|pt| self.get(pt).map_or(false, |t| *t == Tile::Damaged))
            .collect();

        let mut changed = true;
        while changed {
            let mut next_ends = vec![];
            changed = false;

            while let Some(point) = ends.pop() {
                let candidates = self.candidates(point);
                if candidates.len() == 1 {
                    changed = true;
                    self.insert(point, Tile::Trace(candidates[0]));
                    for neighbor in neighbors(point) {
                        if let Some(Tile::Damaged) = self.get(&neighbor) {
                            next_ends.push(neighbor);
                        }
                    }
                } else {
                    next_ends.push(point)
                }
            }

            ends = next_ends;
        }
    }

    fn time(&self) -> i64 {
        self.tiles
            .iter()
            .enumerate()
            .map(|(r, row)| {
                row.iter()
                    .enumerate()
                    .map(|(c, tile)| {
                        (1 + r + (1000 * c)) as i64 * tile.cost()
                    })
                    .sum::<i64>()
            })
            .sum()
    }

    fn loop_length(&self, start: Point) -> usize {
        let mut visited = HashSet::new();
        let mut to_visit = vec![start];

        while let Some(point) = to_visit.pop() {
            visited.insert(point);
            let tile = self.get(&point).unwrap();
            if *tile == Tile::Obstruction || *tile == Tile::Damaged {
                return 0;
            }

            if tile.can_connect_above() && !visited.contains(&(point.0, point.1 - 1)) {
                to_visit.push((point.0, point.1 - 1))
            }

            if tile.can_connect_below() && !visited.contains(&(point.0, point.1 + 1)) {
                to_visit.push((point.0, point.1 + 1))
            }

            if tile.can_connect_left() && !visited.contains(&(point.0 - 1, point.1)) {
                to_visit.push((point.0 - 1, point.1))
            }

            if tile.can_connect_right() && !visited.contains(&(point.0 + 1, point.1)) {
                to_visit.push((point.0 + 1, point.1))
            }
        }

        visited.len()
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Tile {
    Damaged,
    Trace(Trace),
    Obstruction,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Trace {
    Vertical,
    Horizontal,
    DRTurn,
    DLTurn,
    URTurn,
    ULTurn,
}

impl Tile {
    fn cost(&self) -> i64 {
        match self {
            Tile::Trace(Trace::Vertical) => 2,
            Tile::Trace(Trace::Horizontal) => 3,
            Tile::Trace(Trace::DRTurn) => 5,
            Tile::Trace(Trace::DLTurn) => 7,
            Tile::Trace(Trace::URTurn) => 11,
            Tile::Trace(Trace::ULTurn) => 13,
            _ => 0,
        }
    }

    fn must_connect_below(&self) -> bool {
        match self {
            Tile::Trace(Trace::Vertical) => true,
            Tile::Trace(Trace::DRTurn) => true,
            Tile::Trace(Trace::DLTurn) => true,
            _ => false,
        }
    }

    fn must_connect_above(&self) -> bool {
        match self {
            Tile::Trace(Trace::Vertical) => true,
            Tile::Trace(Trace::URTurn) => true,
            Tile::Trace(Trace::ULTurn) => true,
            _ => false,
        }
    }

    fn must_connect_left(&self) -> bool {
        match self {
            Tile::Trace(Trace::Horizontal) => true,
            Tile::Trace(Trace::DLTurn) => true,
            Tile::Trace(Trace::ULTurn) => true,
            _ => false,
        }
    }

    fn must_connect_right(&self) -> bool {
        match self {
            Tile::Trace(Trace::Horizontal) => true,
            Tile::Trace(Trace::DRTurn) => true,
            Tile::Trace(Trace::URTurn) => true,
            _ => false,
        }
    }

    fn can_connect_below(&self) -> bool {
        match self {
            Tile::Damaged => true,
            Tile::Trace(Trace::Vertical) => true,
            Tile::Trace(Trace::DRTurn) => true,
            Tile::Trace(Trace::DLTurn) => true,
            _ => false,
        }
    }

    fn can_connect_above(&self) -> bool {
        match self {
            Tile::Damaged => true,
            Tile::Trace(Trace::Vertical) => true,
            Tile::Trace(Trace::URTurn) => true,
            Tile::Trace(Trace::ULTurn) => true,
            _ => false,
        }
    }

    fn can_connect_left(&self) -> bool {
        match self {
            Tile::Damaged => true,
            Tile::Trace(Trace::Horizontal) => true,
            Tile::Trace(Trace::DLTurn) => true,
            Tile::Trace(Trace::ULTurn) => true,
            _ => false,
        }
    }

    fn can_connect_right(&self) -> bool {
        match self {
            Tile::Damaged => true,
            Tile::Trace(Trace::Horizontal) => true,
            Tile::Trace(Trace::DRTurn) => true,
            Tile::Trace(Trace::URTurn) => true,
            _ => false,
        }
    }
}

fn parse(input: &str) -> TInput {
    Board::from_map(
        &input
            .lines()
            .enumerate()
            .map(|(row, line)| {
                line.chars().enumerate().map(move |(col, c)| match c {
                    '.' => ((col as isize, row as isize), Tile::Damaged),
                    '#' => ((col as isize, row as isize), Tile::Obstruction),
                    '-' => ((col as isize, row as isize), Tile::Trace(Trace::Horizontal)),
                    '|' => ((col as isize, row as isize), Tile::Trace(Trace::Vertical)),
                    'F' => ((col as isize, row as isize), Tile::Trace(Trace::DRTurn)),
                    '7' => ((col as isize, row as isize), Tile::Trace(Trace::DLTurn)),
                    'L' => ((col as isize, row as isize), Tile::Trace(Trace::URTurn)),
                    'J' => ((col as isize, row as isize), Tile::Trace(Trace::ULTurn)),
                    _ => panic!("Unknown tile {c}"),
                })
            })
            .flatten()
            .collect(),
    )
}

fn neighbors(pt: Point) -> Vec<Point> {
    vec![
        (pt.0 + 1, pt.1),
        (pt.0 - 1, pt.1),
        (pt.0, pt.1 + 1),
        (pt.0, pt.1 - 1),
    ]
}

fn part1(input: &TInput) -> i64 {
    let mut board = input.clone();
    board.infill();
    board.time()
}

fn part2(input: &TInput) -> i64 {
    let mut board = input.clone();
    board.infill();

    loop {
        for x in 0..=board.x {
            for y in 0..=board.y {
                let point = (x, y);
                if let Some(tile) = board.get(&point)
                    && *tile != Tile::Damaged
                {
                    continue;
                }

                let mut valid_candidates = vec![];
                for candidate in board.candidates(point) {
                    let mut potential = board.clone();
                    potential.insert(point, Tile::Trace(candidate));
                    potential.infill();
                    let len = potential.loop_length(point);
                    if len == 0 || len == potential.traces {
                        valid_candidates.push(candidate);
                    }
                }

                if valid_candidates.len() == 1 {
                    board.insert(point, Tile::Trace(valid_candidates[0]));
                    board.infill();
                }

                if board.loop_length(point) == board.traces {
                    return board.time();
                }
            }
        }
    }
}
