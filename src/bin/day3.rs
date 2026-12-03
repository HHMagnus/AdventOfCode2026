use AdventOfCode2026::solve;

type Parsed = Vec<Vec<char>>;

fn main() {
    solve(3, parse, part1, part2);
}

fn parse(input: &str) -> Parsed {
    input
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn part1(parsed: Parsed) -> u32 {
    let mut count = 0;

    let max_y = parsed.len();
    let max_x = parsed[0].len();

    for y in 0..max_y {
        for x in 0..max_x {
            if parsed[y][x] != '#' {
                continue;
            }

            let mut i = 1;
            while y+i < max_y && x+i < max_x {
                if parsed[y+i][x] == '#'
                    && parsed[y+i][x+i] == '#'
                    && parsed[y][x+i] == '#'{
                    count += 1;
                }
                i += 1;
            }
        }
    }

    count
}

fn part2(parsed: Parsed) -> usize {
    let mut count = 0;

    let max_y = parsed.len();
    let max_x = parsed[0].len();

    for y in 0..max_y {
        for x in 0..max_x {
            if parsed[y][x] != '#' {
                continue;
            }

            for y2 in y..max_y {
                for x2 in x+1..max_x {
                    if parsed[y2][x2] != '#' {
                        continue;
                    }

                    let vec = (x2 as i32 - x as i32, y2 as i32 - y as i32);

                    let rotated_vec = (vec.1, 0 - vec.0);
                    let rotated_x = (x as i32 + rotated_vec.0, y as i32 + rotated_vec.1);
                    let rotated_x2 = (x2 as i32 + rotated_vec.0, y2 as i32 + rotated_vec.1);

                    let hits_x = rotated_x.0 >= 0 && rotated_x.0 < max_x as i32
                        && rotated_x.1 >= 0 && rotated_x.1 < max_y as i32
                        && parsed[rotated_x.1 as usize][rotated_x.0 as usize] == '#';

                    let hits_x2 = rotated_x2.0 >= 0 && rotated_x2.0 < max_x as i32
                        && rotated_x2.1 >= 0 && rotated_x2.1 < max_y as i32
                        && parsed[rotated_x2.1 as usize][rotated_x2.0 as usize] == '#';

                    if hits_x && hits_x2 {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}
