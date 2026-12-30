use adventage::{day, part1demo, part2demo};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::convert::From;
use std::fmt;

day!(2026, 10);
part1demo!(
    "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################",
    48384
);
part2demo!(
    "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################",
11424
);

type TInput = Vec<Map<Tile>>;

#[derive(Copy, Clone, PartialEq)]
enum Tile {
    Blocked,
    Open,
    Robot,
    Shelter,
}

impl From<&Tile> for char {
    fn from(tile: &Tile) -> char {
        match tile {
            Tile::Blocked => '#',
            Tile::Open => '.',
            Tile::Robot => '@',
            Tile::Shelter => 'S',
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = char;

    fn try_from(c: char) -> Result<Tile, Self::Error> {
        match c {
            '#' => Ok(Tile::Blocked),
            '.' => Ok(Tile::Open),
            '@' => Ok(Tile::Robot),
            'S' => Ok(Tile::Shelter),
            _ => Err(c),
        }
    }
}

impl fmt::Debug for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", char::from(self))
    }
}

type Point = (usize, usize);

struct Map<T> {
    map: Vec<Vec<Option<T>>>,
    y_max: usize,
    x_max: usize,
}

impl<T: Copy + Clone + PartialEq> Map<T> {
    fn new() -> Self {
        Self {
            map: vec![vec![None]],
            x_max: 1,
            y_max: 1,
        }
    }

    fn fit(&mut self, x: usize, y: usize) {
        while x >= self.x_max {
            self.x_max *= 2;
            for row in self.map.iter_mut() {
                row.resize(self.x_max, None);
            }
        }

        while y >= self.y_max {
            self.y_max *= 2;
            self.map.resize(self.y_max, vec![None; self.x_max]);
        }
    }

    fn add(&mut self, x: usize, y: usize, element: T) {
        self.fit(x, y);
        self.map[y][x] = Some(element);
    }

    fn find(&self, element: T) -> Vec<Point> {
        let mut results = vec![];
        for (y, row) in self.map.iter().enumerate() {
            for (x, pos) in row.iter().enumerate() {
                if let Some(e) = pos
                    && *e == element
                {
                    results.push((x, y));
                }
            }
        }

        results
    }

    fn get(&self, x: usize, y: usize) -> Option<T> {
        if x > self.x_max || y > self.y_max {
            None
        } else {
            self.map[y][x]
        }
    }

    fn neighbors(&self, x: usize, y: usize) -> Vec<Point> {
        let mut neighbors = vec![];
        if x > 0 {
            neighbors.push((x - 1, y));
        }

        if y > 0 {
            neighbors.push((x, y - 1));
        }

        if y < self.y_max {
            neighbors.push((x + 1, y));
        }

        if y < self.y_max {
            neighbors.push((x, y + 1));
        }

        neighbors
    }

    fn bfs(
        &self,
        start: Point,
        target: fn(T) -> bool,
        traversable: fn(T) -> bool,
    ) -> Result<Vec<Point>, &str> {
        let mut to_explore = VecDeque::from([(start, vec![start])]);
        let mut explored = vec![vec![false; self.x_max]; self.y_max];

        while let Some((current, path)) = to_explore.pop_front() {
            if let Some(element) = self.get(current.0, current.1)
                && target(element)
            {
                return Ok(path);
            }

            for neighbor in self.neighbors(current.0, current.1) {
                if explored[neighbor.1][neighbor.0] {
                    continue;
                }

                explored[neighbor.1][neighbor.0] = true;
                if let Some(element) = self.get(neighbor.0, neighbor.1)
                    && traversable(element)
                {
                    let mut path = path.clone();
                    path.push(neighbor);
                    to_explore.push_back((neighbor, path));
                }
            }
        }

        Err("No path found.")
    }
}

impl<T: fmt::Debug> fmt::Debug for Map<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in &self.map {
            write!(f, "R -> ")?;
            for pos in row {
                match pos {
                    Some(tile) => write!(f, "{tile:?}")?,
                    None => write!(f, " ")?,
                };
            }
            write!(f, "\n")?;
        }

        Ok(())
    }
}

fn parse(input: &str) -> TInput {
    let mut regions = vec![];
    let mut map = Map::new();

    for (y, row) in input.lines().enumerate() {
        if row.len() == 0 {
            regions.push(map);
            map = Map::new();
        }

        for (x, c) in row.chars().enumerate() {
            map.add(x, y, c.try_into().unwrap());
        }
    }

    regions.push(map);
    regions
}

fn part1(input: &TInput) -> usize {
    input
        .into_iter()
        .map(|region| {
            region
                .find(Tile::Robot)
                .into_iter()
                .map(|robot| region.bfs(robot, |t| t == Tile::Shelter, |t| t != Tile::Blocked))
                .map(|path| path.unwrap().len() - 1)
                .sum::<usize>()
        })
        .product()
}

fn score(positions: &[Point], shelters: &[Point]) -> usize {
    if positions.len() != shelters.len() {
        panic!();
    }

    let mut max = usize::MIN;
    for idx in 0..positions.len() {
        let robot = positions[idx];
        let shelter = shelters[idx];
        let distance = robot.0.abs_diff(shelter.0) + robot.1.abs_diff(shelter.1);

        if distance > max {
            max = distance;
        }
    }

    max 
}

fn broadcast(region: &Map<Tile>) -> usize {
    let robots = region.find(Tile::Robot);
    let shelters: Vec<Point> = robots.iter()
        .map(|robot| region.bfs(*robot, |t| t == Tile::Shelter, |t| t != Tile::Blocked).unwrap())
        .map(|path| path[path.len() - 1])
        .collect();
    let starting_score = score(&robots, &shelters);
    let mut to_explore = BinaryHeap::from([(Reverse(starting_score), robots, 0)]);
    let mut explored = HashMap::new(); 

    while let Some((Reverse(_), robots, length)) = to_explore.pop() {
        if score(&robots, &shelters) == 0 {
            println!("{region:?} solved in {length}");
            return length;
        }


        for (dx, dy) in [(1, 0), (-1isize, 0), (0, 1), (0, -1isize)] {
            let next_robots: Vec<Point> = robots.iter().map(|robot| match region.get((robot.0 as isize + dx) as usize, (robot.1 as isize + dy) as usize) {
                Some(Tile::Robot) | Some(Tile::Open) | Some(Tile::Shelter) => ((robot.0 as isize + dx) as usize, (robot.1 as isize + dy) as usize),
                _ => *robot
            }).collect();

            let entry = explored.entry(next_robots.clone()).or_insert(usize::MAX);
            if *entry > length + 1 {
                *entry = length + 1;
                to_explore.push((Reverse(length + 1 + score(&next_robots, &shelters)), next_robots, length + 1));
            }
        }
    }

    panic!();
}

fn part2(input: &TInput) -> usize {
    input.into_iter()
        .map(|region| broadcast(&region))
        .product()
}
