use std::collections::BTreeMap;
use AdventOfCode2026::solve;

type Parsed = Vec<u32>;

fn main() {
    solve(1, parse, part1, part2);
}

fn parse(input: &str) -> Parsed {
    let mut map = BTreeMap::new();
    for line in input.lines() {
        let parsed = line.parse::<u32>().unwrap();
        map.entry(parsed)
            .and_modify(|v| *v += 1)
            .or_insert(1u32);
    }
    let mut pair_list = map.into_iter()
        .collect::<Vec<_>>();
    pair_list.sort_by_key(|(_, v)| *v);
    pair_list.into_iter()
        .map(|(k, _)| k)
        .collect()
}

fn part1(parsed: Parsed) -> u32 {
    let len = parsed.len();
    parsed[len - 1] * parsed[len - 2] * parsed[len - 3]
}

fn part2(parsed: Parsed) -> u32 {
    parsed[0] * parsed[1] * parsed[2]
}