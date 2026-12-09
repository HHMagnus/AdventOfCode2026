use std::collections::BTreeMap;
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
    match (dir1, dir2) {
        (Direction::Left, Direction::Right) => '-',
        (Direction::Right, Direction::Left) => '-',
        (Direction::Up, Direction::Down) => '|',
        (Direction::Down, Direction::Up) => '|',
        (Direction::Down, Direction::Right) => 'F',
        (Direction::Right, Direction::Down) => 'F',
        (Direction::Down, Direction::Left) => '7',
        (Direction::Left, Direction::Down) => '7',
        (Direction::Up, Direction::Right) => 'L',
        (Direction::Right, Direction::Up) => 'L',
        (Direction::Up, Direction::Left) => 'J',
        (Direction::Left, Direction::Up) => 'J',
        (_, _) => panic!("Cannot construct direction: {:?}, {:?}", dir1, dir2)
    }
}

fn print_cost((x, y): (i32, i32), c: char) -> i64 {
    let time = print_time(c) as i64;
    let (x, y) = (x as i64, y as i64);
    (1 + y + x*1000) * time
}

fn part1(mut parsed: Parsed) -> i64 {
    loop {
        print(&parsed);
        println!();
        let mut printed = BTreeMap::new();
        for (&(x, y), c) in &parsed {
            if *c != '.' {
                printed.insert((x, y), *c);
                continue;
            }

            let neighbours = [
                ((x - 1, y), Direction::Left),
                ((x + 1, y), Direction::Right),
                ((x, y + 1), Direction::Down),
                ((x, y - 1), Direction::Up),
            ];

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
            break;
        }

        parsed = printed;
    }

    print(&parsed);

    let part1 = parsed.into_iter()
        .map(|((x, y), c)| if c != '#' && c != '.' { print_cost((x, y), c) } else { 0 })
        .sum::<i64>();

    part1
}

fn part2(parsed: Parsed) -> usize {
    panic!("No solution yet")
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