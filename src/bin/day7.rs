use std::collections::{HashMap, HashSet};
use std::fmt::format;
use AdventOfCode2026::solve;

type Parsed = Vec<Instruction>;

fn main() {
    solve(7, parse, part1, part2);
}

#[derive(Clone)]
enum Instruction {
    At(String, (i32, i32)),
    Between(String, String, String),
    From(String, (i32, i32), String)
}

fn parse(file: &str) -> Parsed {
    file.lines()
        .map(|line| {
            if line.contains("is at") {
                let mut split = line.split(" is at ");
                let char = split.next().unwrap();
                let coord = split.next().unwrap()
                    .split(",")
                    .map(|coord| coord.parse::<i32>().unwrap())
                    .collect::<Vec<i32>>();
                Instruction::At(char.to_string(), (coord[0], coord[1]))
            } else if line.contains("is between") {
                let mut split = line.split(" is between ");
                let a = split.next().unwrap().to_string();
                let mut split = split.next().unwrap().split(" and ");
                let b = split.next().unwrap().to_string();
                let c = split.next().unwrap().to_string();
                Instruction::Between(a, b, c)
            } else if line.contains("is") {
                let mut split = line.split(" is ");
                let a = split.next().unwrap().to_string();
                let mut split = split.next().unwrap().split(" from ");
                let coords = split.next().unwrap().split(",")
                    .map(|x| x.parse::<i32>().unwrap())
                    .collect::<Vec<_>>();
                let b = split.next().unwrap().to_string();
                Instruction::From(a, (coords[0], coords[1]), b)
            } else {
                panic!("Unknown line: {}", line);
            }
        }).collect()
}

fn part1(instructions: Parsed) -> String {
    let mut coord_map = instructions.iter()
        .filter_map(|instruction| match instruction {
            Instruction::At(char, coord) => Some((char.as_str(), coord.clone())),
            _ => None,
        }).collect::<HashMap<_, _>>();

    while !coord_map.contains_key("SHOVEL") {
        for inst in instructions.iter() {
            match inst {
                Instruction::Between(s1, s2, s3) => {
                    if coord_map.contains_key(s2.as_str())
                        && coord_map.contains_key(s3.as_str())
                        && !coord_map.contains_key(s1.as_str()){
                        *coord_map.entry(s1.as_str())
                            .or_default() = between(&coord_map, s2, s3);
                    }
                }
                Instruction::From(s1, offset, s2) => {
                    if coord_map.contains_key(s2.as_str())
                        && !coord_map.contains_key(s1.as_str()){
                        *coord_map.entry(s1.as_str())
                            .or_default() = from(&coord_map, *offset, s2);
                    }
                }
                _ => {}
            }
        }
    }
    let &shovel = coord_map.get("SHOVEL").unwrap();
    format!("{},{}", shovel.0, shovel.1)
}

fn between(coord_map: &HashMap<&str, (i32, i32)>, s: &str, t: &str) -> (i32, i32) {
    let &(x1, y1) = coord_map.get(s).unwrap();
    let &(x2, y2) = coord_map.get(t).unwrap();
    ((x1 + x2) / 2, (y1 + y2) / 2)
}

fn from(coord_map: &HashMap<&str, (i32, i32)>, (offset_x, offset_y): (i32, i32), s: &str) -> (i32, i32) {
    let (x, y) = coord_map.get(s).unwrap();
    (x + offset_x, y + offset_y)
}

fn part2(instructions: Parsed) -> i32 {
    0
}