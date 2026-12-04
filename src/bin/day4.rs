use std::collections::HashSet;
use AdventOfCode2026::solve;

type Parsed = Vec<Vec<char>>;

fn main() {
    solve(4, parse, part1, part2);
}

fn parse(input: &str) -> Parsed {
    input
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}

fn part1(parsed: Parsed) -> usize {
    parsed.into_iter()
        .map(|line| shortest_substring(&line))
        .sum()
}

fn shortest_substring(line: &[char]) -> usize {
    let used_chars = line.iter()
        .filter(|&c| *c != '?')
        .cloned()
        .collect::<HashSet<char>>()
        .into_iter()
        .collect::<Vec<char>>();
    if used_chars.is_empty() {
        return 1;
    }
    for i in 1..=line.len() {
        let mut attempted = HashSet::new();
        for offset in 0..=line.len()-i {
            let chars = &line[offset..i+offset];
            if attempted.contains(chars) {
                continue
            }
            attempted.insert(chars);

            if check_substring(line, &used_chars, chars, 0) {
                println!("{:?}, {:?}, {}", line, chars, i);
                return i;
            }
        }
    }

    panic!("Could not find a valid substring '{}'", line.iter().collect::<String>());
}

fn check_substring(
    remaining_line: &[char],
    used_chars: &[char],
    substring: &[char],
    index: usize,
) -> bool {
    if remaining_line.is_empty() {
        return true;
    }

    let substring_next = substring[index % substring.len()];
    let line_next = remaining_line[0];
    if line_next == '?' && substring_next == '?' {
        for char in used_chars {
            let mut substring = substring.iter()
                .cloned()
                .collect::<Vec<char>>();
            substring[index] = *char;
            let works = check_substring(&remaining_line[1..], used_chars, &substring, index+1);
            if works {
                return true;
            }
        }
        return false;
    }

    if line_next != '?' && line_next != substring_next {
        return false;
    }

    check_substring(&remaining_line[1..], used_chars, &substring, index+1)
}

fn part2(parsed: Parsed) -> usize {
    let line = parsed.into_iter()
        .flatten()
        .collect::<String>()
        .chars()
        .collect::<Vec<char>>();

    shortest_substring(&line)
}
