use std::collections::HashMap;
use AdventOfCode2026::solve;

type Parsed = ((usize, usize), HashMap<(usize, usize), usize>);

fn main() {
    solve(6, parse, part1, part2);
}

fn parse(file: &str) -> Parsed {
    let input = file.lines()
        .map(|line| {
            let mut split = line.split("-");
            let x = split.next().unwrap().parse().unwrap();
            let ys = split.next().unwrap()
                .split(",")
                .map(|i| i.parse().unwrap())
                .collect();
            (x, ys)
        })
        .collect::<Vec<(usize, Vec<usize>)>>();

    let mut adj = HashMap::new();
    for (x, ys) in input {
        for y in ys {
            adj.entry(x).or_insert(vec![]).push(y);
            adj.entry(y).or_insert(vec![]).push(x);
        }
    }

    let (start, nexts) = adj.iter()
        .find(|&(_, v)| v.len() == 2)
        .unwrap();

    let right = nexts[0];
    let below = nexts[1];

    let mut matrix = HashMap::new();
    matrix.insert((0, 0), *start);
    matrix.insert((0, 1), right);
    matrix.insert((1, 0), below);

    let mut right = 2;
    let size_x;
    loop {
        let prev_2 = matrix[&(0, right - 2)];
        let prev = matrix[&(0, right - 1)];
        let next = *adj.get(&prev).unwrap()
            .iter()
            .find(|x| adj.get(x).unwrap().len() <= 3 && x != &&prev_2)
            .unwrap();
        matrix.insert((0, right), next);

        if adj.get(&next).unwrap().len() == 2 {
            size_x = right;
            break;
        }
        right += 1;
    }

    let mut down = 2;
    let size_y;
    loop {
        let prev_2 = matrix[&(down - 2, 0)];
        let prev = matrix[&(down - 1, 0)];
        let next = *adj.get(&prev).unwrap()
            .iter()
            .find(|x| adj.get(x).unwrap().len() <= 3 && x != &&prev_2)
            .unwrap();
        matrix.insert((down, 0), next);

        if adj.get(&next).unwrap().len() == 2 {
            size_y = down;
            break;
        }

        down += 1;
    }

    let mut next = (1, 1);
    loop {
        let above = *matrix.get(&(next.0, next.1 - 1)).unwrap();
        let left = *matrix.get(&(next.0 - 1, next.1)).unwrap();
        let above_left = *matrix.get(&(next.0 - 1, next.1 - 1)).unwrap();

        let above_adj = adj.get(&above).unwrap();
        let left_adj = adj.get(&left).unwrap();

        let next_adj = *above_adj.iter()
            .find(|x| left_adj.contains(x) && x != &&above_left)
            .unwrap();

        matrix.insert(next, next_adj);

        if adj.get(&next_adj).unwrap().len() == 2 {
            break;
        }

        next = if next.0 == size_x {
            (1, next.1 + 1)
        } else {
            (next.0 + 1, next.1)
        }
    }

    ((size_x, size_y), matrix)
}

fn part1(((size_x, size_y), matrix): Parsed) -> usize {
    *matrix.get(&(size_x/2, size_y/2)).unwrap()
}

fn part2((_, matrix): Parsed) -> String {
    let coord1 = matrix.iter()
        .find(|(_, x)| x == &&1)
        .unwrap()
        .0;
    println!("{:?}", coord1);
    let coord2 = matrix.iter()
        .find(|(_, x)| x == &&2)
        .unwrap()
        .0;
    println!("{:?}", coord2);
    let coord3 = matrix.iter()
        .find(|(_, x)| x == &&3)
        .unwrap()
        .0;
    println!("{:?}", coord3);
    let coord2026 = matrix.into_iter()
        .find(|(_, x)| x == &2026)
        .unwrap()
        .0;
    format!("{},{}", coord2026.0, coord2026.1);
    panic!("Not known yet");
}