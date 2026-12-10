use std::cmp::Reverse;
use AdventOfCode2026::solve;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

type Parsed = Vec<Vec<Vec<char>>>;

fn main() {
    solve(10, parse, part1, part2);
}

fn parse(file : &str) -> Parsed {
    file.split("\n\n")
        .map(|lines| lines.lines().map(|line| line.chars().collect()).collect())
        .collect()
}

fn part1(parsed: Parsed) -> usize {
    let mut part1 = 1;
    for matrix in parsed {
        let robots = find(&matrix, '@');
        let end = find(&matrix, 'S');

        let mut fewest_steps = 0;
        for robot in robots {
            fewest_steps += bfs(&matrix, &end, robot);
        }

        part1 *= fewest_steps;
    }

    part1
}

fn bfs(matrix: &Vec<Vec<char>>, end: &Vec<(usize, usize)>, robot: (usize, usize)) -> usize {
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    visited.insert(robot);
    queue.push_back((robot, 0));

    while let Some((robot, score)) = queue.pop_front() {
        if end.contains(&robot) {
            return score;
        }

        [
            (robot.0 + 1, robot.1),
            (robot.0 - 1, robot.1),
            (robot.0, robot.1 + 1),
            (robot.0, robot.1 - 1),
        ].into_iter()
            .filter(|xy| matrix[xy.1][xy.0] != '#')
            .for_each(|xy| {
                if !visited.contains(&xy) {
                    visited.insert(xy.clone());
                    queue.push_back((xy, score + 1));
                }
            })
    }

    panic!("No solution found")
}

fn find(matrix: &Vec<Vec<char>>, char: char) -> Vec<(usize, usize)> {
    matrix
        .iter().enumerate()
        .flat_map(|(y, row)| row.iter().enumerate()
            .filter_map(move |(x, c)| if *c == char { Some((x, y)) } else { None }))
        .collect::<Vec<_>>()
}

fn part2(parsed: Parsed) -> usize {
    let mut part2 = 1;
    for matrix in parsed {
        let robots = find(&matrix, '@');
        let end = find(&matrix, 'S');

        let mut queue = BinaryHeap::new();
        let mut visited = HashMap::new();
        visited.insert(robots.clone(), 0);
        let dist = robots.iter()
            .map(|robot| bfs(&matrix, &end, *robot))
            .max().unwrap();
        queue.push((Reverse(dist), 0, robots));

        while let Some((_, score, robots)) = queue.pop() {
            if robots.iter().all(|robot| end.contains(&robot)) {
                part2 *= score;
                break;
            }

            [
                |robot: (usize, usize)| (robot.0 + 1, robot.1),
                |robot: (usize, usize)| (robot.0 - 1, robot.1),
                |robot: (usize, usize)| (robot.0, robot.1 + 1),
                |robot: (usize, usize)| (robot.0, robot.1 - 1),
            ].into_iter()
                .map(|movement| robots.iter()
                    .map(|robot| {
                        let next = movement(*robot);
                        if matrix[next.1][next.0] == '#' {
                            *robot
                        } else {
                            next
                        }
                    }).collect::<Vec<_>>())
                .for_each(|robots| {
                    if visited.contains_key(&robots) && visited[&robots] <= score + 1  {
                        return
                    }
                    visited.insert(robots.clone(), score + 1);
                    let dist = robots.iter()
                        .map(|robot| bfs(&matrix, &end, *robot))
                        .max().unwrap();
                    queue.push((Reverse(dist + score + 1), score + 1, robots));
                });
        }
    }

    part2
}