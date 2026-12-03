// Advent of Code 2026, jour 1
// https://adventofcode.com/2026/day/1

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

fn found_three_most_common_number(input: &str) -> Option<Vec<u64>> {
    let mut counts = std::collections::HashMap::new();
    for line in input.lines() {
        let number: u64 = line.trim().parse().ok()?;
        *counts.entry(number).or_insert(0) += 1;
    }
    let counts_vec: Vec<_> = counts.into_iter().collect();
    let mut counts_vec_sorted = counts_vec.clone();
    counts_vec_sorted.sort_by(|a, b| b.1.cmp(&a.1));
    let top_three_value: Vec<u64> = counts_vec_sorted
        .iter()
        .take(3)
        .map(|(num, _count)| *num)
        .collect();
    Some(top_three_value)
}

fn found_tree_least_common_number(input: &str) -> Option<Vec<u64>> {
    let mut counts = std::collections::HashMap::new();
    for line in input.lines() {
        let number: u64 = line.trim().parse().ok()?;
        *counts.entry(number).or_insert(0) += 1;
    }
    let counts_vec: Vec<_> = counts.into_iter().collect();
    let mut counts_vec_sorted = counts_vec.clone();
    counts_vec_sorted.sort_by(|a, b| a.1.cmp(&b.1));
    let top_three_value: Vec<u64> = counts_vec_sorted
        .iter()
        .take(3)
        .map(|(num, _count)| *num)
        .collect();
    Some(top_three_value)
}

fn part1(_input: &str) -> Option<u64> {
    let input = _input.trim();
    let top_three = found_three_most_common_number(input)?;
    Some(top_three.iter().product())
}

fn part2(_input: &str) -> Option<u64> {
    let input = _input.trim();
    let bottom_three = found_tree_least_common_number(input)?;
    Some(bottom_three.iter().product())
}
