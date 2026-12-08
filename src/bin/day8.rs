use AdventOfCode2026::solve;

type Parsed = (String, usize, usize);

fn main() {
    solve(8, parse, part1, part2);
}

fn parse(file: &str) -> Parsed {
    let mut lines = file.lines();
    let seed = lines.next().unwrap()
        .replace("Seed: ", "");
    let start = lines.next().unwrap()
        .replace("Password start: ", "")
        .parse().unwrap();
    let length = lines.next().unwrap()
        .replace("Password length: ", "")
        .parse().unwrap();
    (seed, start, length)
}

fn part1(parsed: Parsed) -> String {
    let mut n = 0;
    let mut l = 1;
    let mut chars = parsed.0.chars().collect::<Vec<char>>();
    while chars.len() < parsed.1+parsed.2 {
        let seq = chars[n..n+l].into_iter()
            .cloned()
            .collect::<Vec<_>>();
        for i in 0..l {
            chars.push(seq[l-1-i]);
        }
        n += 1;
        l += 1;
    }
    chars[parsed.1-1..parsed.1+parsed.2-1].into_iter().collect::<String>()
}

fn part2(parsed: Parsed) -> usize {
    0
}