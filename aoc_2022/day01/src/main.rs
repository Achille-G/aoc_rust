// Advent of Code 2022, jour 1
// https://adventofcode.com/2022/day/1

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

fn part1(_input: &str) -> Option<u64> {
    let blocks = _input.split("\n\n").map(|block| {
        block
            .lines()
            .map(|line| line.parse::<u64>().unwrap())
            .sum::<u64>()
    });
    Some(blocks.max().unwrap())
}

fn part2(_input: &str) -> Option<u64> {
    let blocks = _input.split("\n\n").map(|block| {
        block
            .lines()
            .map(|line| line.parse::<u64>().unwrap())
            .sum::<u64>()
    });
    let let_top_3 = blocks.clone().collect::<Vec<u64>>();
    let mut top_3 = let_top_3.clone();
    top_3.sort_unstable_by(|a, b| b.cmp(a));
    Some(top_3.iter().take(3).sum())
}

