// Advent of Code 2022, jour 2
// https://adventofcode.com/2022/day/2

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

fn part1(_input: &str) -> Option<u64> {
    let round = _input.split("\n").map(|line| {
        let mut chars = line.chars();
        let opponent = chars.next().unwrap();
        let me = chars.nth(1).unwrap();
        let score = match (opponent, me) {
            ('A', 'X') => 3 + 1,
            ('A', 'Y') => 6 + 2,
            ('A', 'Z') => 0 + 3,
            ('B', 'X') => 0 + 1,
            ('B', 'Y') => 3 + 2,
            ('B', 'Z') => 6 + 3,
            ('C', 'X') => 6 + 1,
            ('C', 'Y') => 0 + 2,
            ('C', 'Z') => 3 + 3,
            _ => unreachable!(),
        };
        score
    });
    Some(round.sum())
}

fn part2(_input: &str) -> Option<u64> {
    let round = _input.split("\n").map(|line| {
        let mut chars = line.chars();
        let opponent = chars.next().unwrap();
        let me = chars.nth(1).unwrap();
        let score = match (opponent, me) {
            ('A', 'X') => 0 + 3,
            ('A', 'Y') => 3 + 1,
            ('A', 'Z') => 6 + 2,
            ('B', 'X') => 0 + 1,
            ('B', 'Y') => 3 + 2,
            ('B', 'Z') => 6 + 3,
            ('C', 'X') => 0 + 2,
            ('C', 'Y') => 3 + 3,
            ('C', 'Z') => 6 + 1,
            _ => unreachable!(),
        };
        score
    });
    Some(round.sum())
}

