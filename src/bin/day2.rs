use std::collections::BTreeMap;
use AdventOfCode2026::solve;

type Parsed = Vec<char>;

fn main() {
    solve(2, parse, part1, part2);
}

fn parse(input: &str) -> Parsed {
    input
        .lines()
        .next()
        .unwrap()
        .chars().collect()
}

fn part1(parsed: Parsed) -> u32 {
    let mut cycle = ['r', 'o', 'y', 'g', 'b', 'v'].into_iter()
        .cycle();

    cycle.next().unwrap();

    let mut steps = 0;

    for x in parsed {
        steps += 1;
        while cycle.next().unwrap() != x {
            steps += 1;
        }
    }

    steps
}

fn part2(parsed: Parsed) -> usize {
    parsed.len() * 6 - 5
}