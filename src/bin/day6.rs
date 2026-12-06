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

fn part2(((size_x, size_y), matrix): Parsed) -> String {
    let id1 = (47, 30);
    let id2 = (29, 59);
    let id3 = (56, 35);

    let diff12 = diff(id1, id2);
    let diff13 = diff(id1, id3);
    let diff23 = diff(id2, id3);

    let rotate90 = rotate((size_x/2, size_y/2), &matrix);
    let rotate180 = rotate((size_x/2, size_y/2), &rotate90);
    let rotate270 = rotate((size_x/2, size_y/2), &rotate180);

    let flipped = flip_x(size_x/2, &matrix);
    let flipped90 = rotate((size_x/2, size_y/2), &flipped);
    let flipped180 = rotate((size_x/2, size_y/2), &flipped90);
    let flipped270 = rotate((size_x/2, size_y/2), &flipped180);

    let correctly_orientated = [
        matrix,
        rotate90,
        rotate180,
        rotate270,
        flipped,
        flipped90,
        flipped180,
        flipped270
    ].into_iter().find(|matrix| [
        (1, 2, diff12),
        (1, 3, diff13),
        (2, 3, diff23)
    ].into_iter()
        .all(|(id1, id2, expected_diff)| matches(matrix, id1, id2, expected_diff)))
        .unwrap();

    let actual_id1 = correctly_orientated.iter().find(|(_, v)| v == &&1).unwrap().0;
    let offset_x = id1.0 - actual_id1.0;
    let offset_y = id1.1 - actual_id1.1;

    let coord2026 = correctly_orientated.iter().find(|(_, v)| v == &&2026).unwrap().0;
    format!("{},{}", coord2026.0 + offset_x, coord2026.1 + offset_y)
}

fn flip_x(flipped_at_x: usize, matrix: &HashMap<(usize, usize), usize>) -> HashMap<(usize, usize), usize> {
    matrix.into_iter()
        .map(|((x, y), v)| ((flipped_at_x * 2 - x, *y), *v))
        .collect()
}

fn rotate((center_x, center_y): (usize, usize), matrix: &HashMap<(usize, usize), usize>) -> HashMap<(usize, usize), usize> {
    matrix.into_iter()
        .map(|(&(x, y), v)| {
            let (dx, dy) = (x as i32 - center_x as i32, y as i32 - center_y as i32);
            let (x, y) = (center_x as i32 - dy, center_y as i32 + dx);
            ((x as usize, y as usize), *v)
        })
        .collect()
}

fn diff((x1, y1): (usize, usize), (x2, y2): (usize, usize)) -> (i32, i32) {
    (x2 as i32 - x1 as i32, y2 as i32 - y1 as i32)
}

fn matches(matrix: &HashMap<(usize, usize), usize>, id1: usize, id2: usize, expected_diff: (i32, i32)) -> bool {
    let &id1coord = matrix.iter().find(|(_, x)| x == &&id1).unwrap().0;
    let &id2coord = matrix.iter().find(|(_, x)| x == &&id2).unwrap().0;

    let actual_diff = diff(id1coord, id2coord);

    expected_diff == actual_diff
}