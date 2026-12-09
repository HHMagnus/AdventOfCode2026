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
            let new_char = if *c == '.' {
                reduce_cell(&parsed, x, y).unwrap_or('.')
            } else {
                *c
            };
            printed.insert((x, y), new_char);
        }

        if printed == parsed {
            return printed
        }

        parsed = printed;
    }
}

fn open_dirs(parsed: &Parsed, x: i32, y: i32) -> Vec<Direction> {
    neighbours(x, y).into_iter()
        .filter(|(xy, dir)| parsed.get(xy).is_some_and(|c| !blocks(dir.reverse(), *c)))
        .map(|(_, dir)| dir)
        .collect()
}

fn connected_dirs(parsed: &Parsed, x: i32, y: i32) -> Vec<Direction> {
    neighbours(x, y).into_iter()
        .filter(|(xy, dir)| parsed.get(xy).is_some_and(|c| connects(dir.reverse(), *c)))
        .map(|(_, dir)| dir)
        .collect()
}

fn reduce_cell(parsed: &Parsed, x: i32, y: i32) -> Option<char> {
    let open = open_dirs(parsed, x, y);
    if open.len() == 2 {
        return Some(connect_char(open[0], open[1]));
    }

    let connected = connected_dirs(parsed, x, y);
    if connected.len() == 2 {
        return Some(connect_char(connected[0], connected[1]));
    }

    None
}

fn consistent(parsed: &Parsed, x: i32, y: i32) -> bool {
    let c = parsed[&(x, y)];
    match c {
        '#' => true,
        '.' => open_dirs(parsed, x, y).len() >= 2 && connected_dirs(parsed, x, y).len() <= 2,
        _ => neighbours(x, y).into_iter().all(|(xy, dir)| {
            let neighbour = parsed.get(&xy).copied().unwrap_or('#');
            if connects(dir, c) {
                !blocks(dir.reverse(), neighbour)
            } else {
                !connects(dir.reverse(), neighbour)
            }
        }),
    }
}

fn loop_len(parsed: &Parsed, start: (i32, i32)) -> Option<usize> {
    let (mut xy, mut from) = (start, None);
    let mut len = 0;
    loop {
        let c = parsed[&xy];
        if c == '.' || c == '#' {
            return None;
        }
        let (next, dir) = neighbours(xy.0, xy.1).into_iter()
            .find(|(_, dir)| connects(*dir, c) && Some(*dir) != from)?;
        if !parsed.contains_key(&next) {
            return None;
        }
        len += 1;
        if next == start {
            return Some(len);
        }
        xy = next;
        from = Some(dir.reverse());
    }
}

fn propagate(parsed: &mut Parsed, (x, y): (i32, i32), expected: usize) -> bool {
    let mut placed = vec![(x, y)];
    let mut todo = vec![(x, y)];
    todo.extend(neighbours(x, y).map(|(xy, _)| xy));

    while let Some((x, y)) = todo.pop() {
        if !parsed.contains_key(&(x, y)) {
            continue;
        }
        if !consistent(parsed, x, y) {
            return false;
        }
        if parsed[&(x, y)] != '.' {
            continue;
        }
        if let Some(new_char) = reduce_cell(parsed, x, y) {
            parsed.insert((x, y), new_char);
            placed.push((x, y));
            todo.push((x, y));
            todo.extend(neighbours(x, y).map(|(xy, _)| xy));
        }
    }

    placed.into_iter()
        .all(|xy| loop_len(parsed, xy).is_none_or(|len| len == expected))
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

fn xcandidates(parsed: &Parsed, x: i32, y: i32) -> Vec<char> {
    let open = open_dirs(parsed, x, y);
    let connected = connected_dirs(parsed, x, y);

    open.iter()
        .enumerate()
        .flat_map(|(i, dir1)| open[i + 1..].iter().map(move |dir2| (*dir1, *dir2)))
        .filter(|(dir1, dir2)| connected.iter().all(|dir| dir == dir1 || dir == dir2))
        .filter_map(|(dir1, dir2)| connect_char_opt(dir1, dir2))
        .collect()
}

fn shave(parsed: &mut Parsed, expected: usize) -> bool {
    loop {
        let mut changed = false;
        let dots = parsed.iter()
            .filter(|(_, c)| **c == '.')
            .map(|(xy, _)| *xy)
            .collect::<Vec<_>>();

        for (x, y) in dots {
            if parsed[&(x, y)] != '.' {
                continue;
            }

            let mut possible = candidates(parsed, x, y).into_iter()
                .filter_map(|c| {
                    let mut board = parsed.clone();
                    board.insert((x, y), c);
                    propagate(&mut board, (x, y), expected).then_some(board)
                })
                .collect::<Vec<_>>();

            match possible.len() {
                0 => return false,
                1 => {
                    *parsed = possible.pop().unwrap();
                    changed = true;
                }
                _ => {}
            }
        }

        if !changed {
            return true;
        }
    }
}

fn part2(mut parsed: Parsed) -> i64 {
    parsed = part1_reduct(parsed);

    let expected = parsed.values()
        .filter(|c| **c != '#')
        .count();

    if !shave(&mut parsed, expected) {
        panic!("No solution found");
    }

    let start = parsed.iter()
        .find(|(_, c)| **c != '#')
        .map(|(xy, _)| *xy)
        .expect("No cells to print");
    if loop_len(&parsed, start) != Some(expected) {
        panic!("Could not reduce to a single loop");
    }

    print_board(parsed)
}
