use std::collections::{HashSet, VecDeque};
use AdventOfCode2026::solve;

type Parsed = Vec<Instruction>;

fn main() {
    solve(5, parse, part1, part2);
}

#[derive(Clone)]
enum Instruction {
    Add(i32),
    Mul(i32),
    Div(i32),
    Bksp,
    Oct,
    Rep(i32, i32)
}

fn parse(input: &str) -> Parsed {
    input.lines().next().unwrap().split(" ")
        .map(|line| {
            let removed = line.replace("[", "")
                .replace("]", "");
            if removed.starts_with("*") {
                let parsed = removed.replace("*", "").parse().unwrap();
                return Instruction::Mul(parsed);
            }
            if removed.starts_with("/") {
                let parsed = removed.replace("/", "").parse().unwrap();
                return Instruction::Div(parsed);
            }
            if removed.eq("oct") {
                return Instruction::Oct;
            }
            if removed.eq("bksp") {
                return Instruction::Bksp;
            }
            if removed.contains("->") {
                let mut split = removed.split("->");
                return Instruction::Rep(split.next().unwrap().parse().unwrap(), split.next().unwrap().parse().unwrap());
            }
            return Instruction::Add(removed.parse().unwrap());
        })
        .collect()
}

fn part1(parsed: Parsed) -> i32 {
    let mut result = vec![0];

    for _ in 0..3 {
        let mut new_result = result.clone();
        for instruction in parsed.iter() {
            for &value in result.iter() {
                let new_value = exec(instruction, value);
                new_result.push(new_value);
            }
        }
        result = new_result
    }

    result.into_iter()
        .collect::<HashSet<_>>()
        .into_iter()
        .sum()
}

fn exec(instruction: &Instruction, value: i32) -> i32 {
    match instruction {
        Instruction::Add(x) => add(value, *x),
        Instruction::Mul(x) => mul(value, *x),
        Instruction::Div(x) => div(value, *x),
        Instruction::Bksp => bksp(value),
        Instruction::Oct => oct(value),
        Instruction::Rep(x, y) => replace(value, *x, *y)
    }
}

fn add(value: i32, x: i32) -> i32 {
    value * 10 + x
}

fn mul(value: i32, x: i32) -> i32 {
    value * x
}

fn div(value: i32, x: i32) -> i32 {
    value / x
}

fn replace(value: i32, x: i32, y: i32) -> i32 {
    value.to_string()
        .replace(&x.to_string(), &y.to_string())
        .parse()
        .unwrap()
}

fn oct(value: i32) -> i32 {
    format!("{:o}", value).parse().unwrap()
}

fn bksp(value: i32) -> i32 {
    if value == 0 {
        return 0;
    }
    value / 10
}

fn part2(parsed: Parsed) -> i32 {
    let mut seen = HashSet::new();
    seen.insert(0);

    let mut queue = VecDeque::new();
    queue.push_back(0);
    while let Some(value) = queue.pop_front() {
        for instruction in parsed.iter() {
            let new_value = exec(instruction, value);
            if new_value.to_string().len() > 4 {
                continue;
            }
            if seen.contains(&new_value) {
                continue;
            }
            seen.insert(new_value);
            queue.push_back(new_value);
        }
    }

    seen.into_iter()
        .sum()
}
