use AdventOfCode2026::solve;

type Parsed = Vec<char>;

fn main() {
    solve(9, parse, part1, part2);
}

fn parse(file : &str) -> Parsed {
    file.chars().collect()
}

fn part1(parsed: Parsed) -> usize {
    panic!("No solution yet")
}

fn part2(parsed: Parsed) -> usize {
    panic!("No solution yet")
}