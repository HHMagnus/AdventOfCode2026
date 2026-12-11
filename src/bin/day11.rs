use std::collections::HashSet;
use AdventOfCode2026::solve;

type Parsed = Vec<Instruction>;

#[derive(Debug, Clone, Copy)]
enum Operation {
    Add(i64),
    Sub(i64),
}

#[derive(Debug, Clone, Copy)]
enum If {
    Less(i64),
    More(i64),
}

type Instruction = (Operation, Option<If>);

fn main() {
    solve(11, parse, part1, part2);
}

fn parse(file : &str) -> Parsed {
    file.lines()
        .map(|line| {
            let mut split = line.split(" if ");
            let operation = split.next().unwrap();
            let operation = if operation.starts_with("acc = acc + ") {
                let num = operation.replace("acc = acc + ", "").parse().unwrap();
                Operation::Add(num)
            } else {
                let num = operation.replace("acc = ", "")
                    .replace(" - acc", "").parse().unwrap();
                Operation::Sub(num)
            };

            let if_ = split.next().map(|if_| {
                if if_.starts_with("acc < ") {
                    let num = if_.replace("acc < ", "").parse().unwrap();
                    If::Less(num)
                } else {
                    let num = if_.replace("acc > ", "").parse().unwrap();
                    If::More(num)
                }
            });

            (operation, if_)
        })
        .collect()
}

fn part1(parsed: Parsed) -> i64 {
    let mut num = 2026;
    for inst in parsed {
        if let Some(if_) = inst.1 {
            match if_ {
                If::Less(x) => {
                    if num >= x {
                        continue;
                    }
                }
                If::More(x) => {
                    if num <= x {
                        continue;
                    }
                }
            };
        }

        match inst.0 {
            Operation::Add(x) => num += x,
            Operation::Sub(x) => num = x - num,
        }
    }

    num
}

fn part2(parsed: Parsed) -> usize {
    let mut nums = HashSet::new();
    nums.insert(2026);
    for (i, inst) in parsed.iter().rev().enumerate() {
        println!("{:?}", inst);
        println!("{}/{} - {}", i, parsed.len(), nums.len());
        if let Some(if_) = inst.1 {
            nums = nums.into_iter()
                .flat_map(|num| {
                    let mut results = Vec::new();
                    if !is_effected(num, if_) {
                        results.push(num)
                    }
                    let reverted = revert(num, inst.0);
                    if is_effected(reverted, if_) {
                        results.push(reverted)
                    }
                    results
                }).collect()
        } else  {
            nums = nums.into_iter()
                .map(|num| revert(num, inst.0)).
                collect()
        }
    }

    nums.len()
}

fn revert(num: i64, operation: Operation) -> i64 {
    match operation {
        Operation::Add(x) => num - x,
        Operation::Sub(x) => x - num,
    }
}

fn is_effected(num: i64, if_: If) -> bool {
    match if_ {
        If::Less(x) => num < x,
        If::More(x) => num > x,
    }
}