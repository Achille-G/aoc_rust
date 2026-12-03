// Advent of Code 2022, jour 3
// https://adventofcode.com/2022/day/3

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

fn found_item_in_both_compartments(rucksack: &str) -> Option<char> {
    let (compartment1, compartment2) = rucksack.split_at(rucksack.len() / 2);
    for item in compartment1.chars() {
        if compartment2.contains(item) {
            return Some(item);
        }
    }
    None
}

fn found_item_in_all_rucksacks(rucksacks: &[&str]) -> Option<char> {
    let first = rucksacks[0];
    for item in first.chars() {
        if rucksacks.iter().all(|r| r.contains(item)) {
            return Some(item);
        }
    }
    None
}

fn part1(_input: &str) -> Option<u64> {
    let total = _input
        .split("\n")
        .filter_map(found_item_in_both_compartments)
        .map(|item| match item {
            'a'..='z' => (item as u64) - ('a' as u64) + 1,
            'A'..='Z' => (item as u64) - ('A' as u64) + 27,
            _ => 0,
        })
        .sum();
    Some(total)
}

fn part2(_input: &str) -> Option<u64> {
    let rucksacks: Vec<&str> = _input.split("\n").collect();
    let total = rucksacks
        .chunks(3)
        .filter_map(found_item_in_all_rucksacks)
        .map(|item| match item {
            'a'..='z' => (item as u64) - ('a' as u64) + 1,
            'A'..='Z' => (item as u64) - ('A' as u64) + 27,
            _ => 0,
        })
        .sum();
    Some(total)
}
