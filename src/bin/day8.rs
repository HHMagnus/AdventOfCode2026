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
    find(parsed)
}

fn find(parsed: Parsed) -> String {
    let seed = parsed.0.chars().collect::<Vec<char>>();
    (parsed.1 - 1..parsed.1 + parsed.2 - 1)
        .map(|p| seed[resolve(p, seed.len())])
        .collect()
}

fn resolve(mut p: usize, seed_len: usize) -> usize {
    while p >= seed_len {
        let q = p - seed_len;
        // Block k (length k) starts at offset k(k-1)/2 past the seed.
        let mut k = (2.0 * q as f64).sqrt() as usize + 1;
        while k * (k - 1) / 2 > q {
            k -= 1;
        }
        while k * (k + 1) / 2 <= q {
            k += 1;
        }
        let i = q - k * (k - 1) / 2;
        // Block k is chars[k-1..2k-1] reversed.
        p = 2 * k - 2 - i;
    }
    p
}

fn part2(parsed: Parsed) -> String {
    find((parsed.0, parsed.1 + 100000000000000, parsed.2))
}