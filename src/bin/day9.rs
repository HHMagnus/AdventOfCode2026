use std::collections::{BTreeMap, VecDeque};
use AdventOfCode2026::solve;

type Parsed = BTreeMap<(i32, i32), char>;

fn main() {
    solve(9, parse, part1, part2);
}

fn parse(file : &str) -> Parsed {
    file.lines()
        .enumerate()
        .flat_map(|(y, line)| line.chars()
            .enumerate()
            .map(move |(x, c)| ((x as i32, y as i32), c)))
        .collect()
}

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
enum Direction {
    Right,
    Left,
    Down,
    Up,
}

impl Direction {
    fn reverse(&self) -> Direction {
        match self {
            Direction::Right => Direction::Left,
            Direction::Left => Direction::Right,
            Direction::Down => Direction::Up,
            Direction::Up => Direction::Down,
        }
    }
}

fn blocks(direction: Direction, c: char) -> bool {
    match c {
        '#' => true,
        '.' => false,
        '|' => direction == Direction::Right || direction == Direction::Left,
        '-' => direction == Direction::Down || direction == Direction::Up,
        'F' => direction == Direction::Up || direction == Direction::Left,
        '7' => direction == Direction::Up || direction == Direction::Right,
        'L' => direction == Direction::Left || direction == Direction::Down,
        'J' => direction == Direction::Down || direction == Direction::Right,
        x => panic!("Unknown char: {}", x),
    }
}

fn connects(direction: Direction, c: char) -> bool {
    match c {
        '#' => false,
        '.' => false,
        '-' => direction == Direction::Right || direction == Direction::Left,
        '|' => direction == Direction::Down || direction == Direction::Up,
        'J' => direction == Direction::Up || direction == Direction::Left,
        'L' => direction == Direction::Up || direction == Direction::Right,
        '7' => direction == Direction::Left || direction == Direction::Down,
        'F' => direction == Direction::Down || direction == Direction::Right,
        x => panic!("Unknown char: {}", x),
    }
}

fn print_time(c: char) -> i32 {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        x => panic!("Cant print char: {}", x),
    }
}

fn connect_char(dir1: Direction, dir2: Direction) -> char {
    connect_char_opt(dir1, dir2).expect("Cannot find empty in part 1")
}

fn connect_char_opt(dir1: Direction, dir2: Direction) -> Option<char> {
    match (dir1, dir2) {
        (Direction::Left, Direction::Right) => Some('-'),
        (Direction::Right, Direction::Left) => Some('-'),
        (Direction::Up, Direction::Down) => Some('|'),
        (Direction::Down, Direction::Up) => Some('|'),
        (Direction::Down, Direction::Right) => Some('F'),
        (Direction::Right, Direction::Down) => Some('F'),
        (Direction::Down, Direction::Left) => Some('7'),
        (Direction::Left, Direction::Down) => Some('7'),
        (Direction::Up, Direction::Right) => Some('L'),
        (Direction::Right, Direction::Up) => Some('L'),
        (Direction::Up, Direction::Left) => Some('J'),
        (Direction::Left, Direction::Up) => Some('J'),
        (_, _) => None
    }
}

fn print_cost((x, y): (i32, i32), c: char) -> i64 {
    let time = print_time(c) as i64;
    let (x, y) = (x as i64, y as i64);
    (1 + y + x*1000) * time
}

fn part1(mut parsed: Parsed) -> i64 {
    parsed = part1_reduct(parsed);

    print_board(parsed)
}

fn print_board(parsed: Parsed) -> i64 {
    parsed.into_iter()
        .map(|((x, y), c)| if c != '#' && c != '.' { print_cost((x, y), c) } else { 0 })
        .sum::<i64>()
}

fn part1_reduct(mut parsed: Parsed) -> Parsed {
    loop {
        let mut printed = BTreeMap::new();
        for (&(x, y), c) in &parsed {
            if *c != '.' {
                printed.insert((x, y), *c);
                continue;
            }

            let neighbours = neighbours(x, y);

            let blocked = neighbours.iter()
                .filter_map(|((x, y), dir)| {
                    let char = parsed.get(&(*x, *y))?;
                    let blocked = blocks(dir.reverse(), *char);
                    if blocked == false {
                        Some(dir)
                    } else {
                        None
                    }
                }).collect::<Vec<_>>();

            if blocked.len() == 2 {
                let new_char = connect_char(*blocked[0], *blocked[1]);
                printed.insert((x, y), new_char);
                continue;
            }

            let connected = neighbours.iter()
                .filter_map(|((x, y), dir)| {
                    let char = parsed.get(&(*x, *y))?;
                    let connected = connects(dir.reverse(), *char);
                    if connected {
                        Some(dir)
                    } else {
                        None
                    }
                }).collect::<Vec<_>>();

            if connected.len() == 2 {
                let new_char = connect_char(*connected[0], *connected[1]);
                printed.insert((x, y), new_char);
                continue;
            }

            printed.insert((x, y), *c);
        }

        if printed == parsed {
            return printed
        }

        parsed = printed;
    }
}

fn neighbours(x: i32, y: i32) -> [((i32, i32), Direction); 4] {
    [
        ((x - 1, y), Direction::Left),
        ((x + 1, y), Direction::Right),
        ((x, y + 1), Direction::Down),
        ((x, y - 1), Direction::Up),
    ]
}

fn print(parsed: &Parsed) {
    let x = parsed.iter()
        .map(|((x, _), _)| *x)
        .max()
        .unwrap();
    let y = parsed.iter()
        .map(|((_, y), _)| *y)
        .max()
        .unwrap();

    for y in 0..=y {
        for x in 0..=x {
            print!("{}", parsed.get(&(x, y)).unwrap());
        }
        println!();
    }
}

fn part2(mut parsed: Parsed) -> i64 {
    parsed = part1_reduct(parsed);

    let mut queue = VecDeque::new();
    queue.push_back(((0, 0), Direction::Up, BTreeMap::new()));

    let expected = parsed.iter()
        .filter(|(x, y)| **y == '.')
        .count();

    while let Some(((x, y), prev_dir, replacements)) = queue.pop_front() {
        if x == 0 && y == 1 && replacements.len() == expected {
            let replacements = parsed.into_iter()
                .map(|(xy, c)| {
                    if replacements.contains_key(&xy) {
                        (xy, *replacements.get(&xy).unwrap())
                    } else {
                        (xy, c)
                    }
                }).collect::<BTreeMap<_, _>>();
            return print_board(replacements);
        }
        let char = replacements.get(&(x, y))
            .or(parsed.get(&(x, y)))
            .unwrap();
        if *char == '.' {
            [
                Direction::Up,
                Direction::Down,
                Direction::Left,
                Direction::Right,
            ].into_iter()
                .filter_map(|dir| connect_char_opt(prev_dir.reverse(), dir))
                .for_each(|new_char| {
                    let mut new_replacements = replacements.clone();
                    new_replacements.insert((x, y), new_char);
                    queue.push_back(((x, y), prev_dir, new_replacements));
                });
        } else if *char == '#' {
            continue;
        } else {
            neighbours(x, y).into_iter()
                .filter(|(xy, _)| parsed.contains_key(xy))
                .filter(|(_, dir)| connects(*dir, *char))
                .for_each(|((x, y), dir)| {
                    queue.push_back(((x, y), dir.reverse(), replacements.clone()));
                })
        }
    }

    panic!("No solution found")
}
