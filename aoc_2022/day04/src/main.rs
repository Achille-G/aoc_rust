// Advent of Code 2022, jour 4
// https://adventofcode.com/2022/day/4

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

fn part1(_input: &str) -> Option<u64> {
    let pair = _input
        .split("\n")
        .map(|line| {
            let (first, second) = line.split_once(",").unwrap();
            let (first_start, first_end) = first.split_once("-").unwrap();
            let (second_start, second_end) = second.split_once("-").unwrap();
            let first_start: u64 = first_start.parse().unwrap();
            let first_end: u64 = first_end.parse().unwrap();
            let second_start: u64 = second_start.parse().unwrap();
            let second_end: u64 = second_end.parse().unwrap();
            let biggest_range = std::cmp::max(first_end - first_start, second_end - second_start);
            if biggest_range == first_end - first_start {
                if first_start <= second_start && first_end >= second_end {
                    return 1;
                }
            } else {
                if second_start <= first_start && second_end >= first_end {
                    return 1;
                }
            }
            0
        })
        .sum();
    Some(pair)
}

fn part2(_input: &str) -> Option<u64> {
    let pair = _input
        .split("\n")
        .map(|line| {
            let (first, second) = line.split_once(",").unwrap();
            let (first_start, first_end) = first.split_once("-").unwrap();
            let (second_start, second_end) = second.split_once("-").unwrap();
            let first_start: u64 = first_start.parse().unwrap();
            let first_end: u64 = first_end.parse().unwrap();
            let second_start: u64 = second_start.parse().unwrap();
            let second_end: u64 = second_end.parse().unwrap();
            if first_start <= second_end && second_start <= first_end {
                return 1;
            }
            0
        })
        .sum();
    Some(pair)
}
