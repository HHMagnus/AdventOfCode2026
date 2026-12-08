use AdventOfCode2026::solve;
use std::collections::{HashMap, HashSet};

type Parsed = Vec<Instruction>;

fn main() {
    solve(7, parse, part1, part2);
}

#[derive(Debug, Clone)]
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

fn part2(instructions: Parsed) -> String {
    let equations = instructions.iter().map(|inst| match inst {
        Instruction::At(a, pos) => (vec![(a, 1.0)], *pos),
        Instruction::Between(a, b, c) => (vec![(a, 2.0), (b, -1.0), (c, -1.0)], (0, 0)),
        Instruction::From(a, offset, b) => (vec![(a, 1.0), (b, -1.0)], *offset),
    }).collect::<Vec<_>>();

    let mut vars: HashMap<&str, usize> = HashMap::new();
    for (name, _) in equations.iter().flat_map(|(terms, _)| terms) {
        let len = vars.len();
        vars.entry(name.as_str()).or_insert(len);
    }

    // Columns: one per name, then the constant for x and for y
    let n = vars.len();
    let mut rows = equations.iter().map(|(terms, (x, y))| {
        let mut row = vec![0.0; n + 2];
        for (name, factor) in terms {
            row[vars[name.as_str()]] += factor;
        }
        row[n] = *x as f64;
        row[n + 1] = *y as f64;
        row
    }).collect::<Vec<_>>();

    let x = vars["X"];
    let pivot = gauss_jordan(&mut rows, n)[x].expect("Nothing pins X");
    let row = &rows[pivot];
    if (0..n).any(|col| col != x && row[col].abs() > 1e-6) {
        panic!("X still depends on other unknowns");
    }
    format!("{},{}", row[n].round(), row[n + 1].round())
}

fn gauss_jordan(rows: &mut Vec<Vec<f64>>, n: usize) -> Vec<Option<usize>> {
    let mut pivots = vec![None; n];
    let mut rank = 0;
    for col in 0..n {
        let Some(best) = (rank..rows.len())
            .max_by(|&a, &b| rows[a][col].abs().total_cmp(&rows[b][col].abs())) else { break };
        if rows[best][col].abs() < 1e-9 {
            continue;
        }
        rows.swap(rank, best);
        let pivot = rows[rank].clone();
        for (r, row) in rows.iter_mut().enumerate() {
            let factor = if r == rank { 1.0 - 1.0 / pivot[col] } else { row[col] / pivot[col] };
            if factor != 0.0 {
                for (value, p) in row.iter_mut().zip(pivot.iter()) {
                    *value -= factor * p;
                }
            }
        }
        pivots[col] = Some(rank);
        rank += 1;
    }
    pivots
}
