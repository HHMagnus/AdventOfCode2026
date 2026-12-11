use std::collections::HashSet;
use std::ops::Range;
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

fn part2(parsed: Parsed) -> i64 {
    let mut ranges: Vec<Range<i64>> = Vec::new();
    ranges.push(2026..2027);
    for inst in parsed.iter().rev() {
        if let Some(if_) = inst.1 {
            ranges = ranges.into_iter()
                .flat_map(|range| {
                    let mut results = Vec::new();
                    let if_rev = exec_if_rev(range.clone(), if_);
                    if !if_rev.is_empty() {
                        results.push(if_rev);
                    }
                    let reverted = revert(range, inst.0);
                    let if_real = exec_if(reverted, if_);
                    if !if_real.is_empty() {
                        results.push(if_real);
                    }
                    results
                }).collect()
        } else  {
            ranges = ranges.into_iter()
                .map(|range| revert(range, inst.0))
                .collect()
        }
        ranges.sort_by_key(|range| range.start);
        ranges.dedup_by(|x, y| {
            if x.start <= y.end {
                y.end = y.end.max(x.end);
                true
            } else {
                false
            }
        });
    }

    ranges.into_iter()
        .map(|range| range.end - range.start)
        .sum()
}

fn revert(range: Range<i64>, operation: Operation) -> Range<i64> {
    let (start, end) = (range.start, range.end);
    match operation {
        Operation::Add(x) => start - x..end - x,
        Operation::Sub(x) => x - (end - 1)..x - start + 1,
    }
}

fn exec_if(range: Range<i64>, if_: If) -> Range<i64> {
    let (start, end) = (range.start, range.end);
    match if_ {
        If::Less(x) => start..end.min(x),
        If::More(x) => start.max(x + 1)..end,
    }
}

fn exec_if_rev(range: Range<i64>, if_: If) -> Range<i64> {
    let (start, end) = (range.start, range.end);
    match if_ {
        If::Less(x) => start.max(x)..end,
        If::More(x) => start..end.min(x + 1),
    }
}