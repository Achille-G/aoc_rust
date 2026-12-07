// Advent of Code 2026, jour 4
// https://adventofcode.com/2026/day/4

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

fn pattern_fits(barcode: &Vec<char>, size: usize) -> bool {
    for start in 0..size {
        let mut color_for_this_slot = '?';
        let mut position = start;
        while position < barcode.len() {
            let color = barcode[position];
            if color != '?' {
                if color_for_this_slot == '?' {
                    color_for_this_slot = color;
                } else if color_for_this_slot != color {
                    return false;
                }
            }
            position += size;
        }
    }
    true
}

fn fewest_instructions(barcode: &Vec<char>) -> usize {
    for size in 1..barcode.len() {
        if pattern_fits(barcode, size) {
            return size;
        }
    }
    barcode.len()
}

fn part1(input: &str) -> Option<u64> {
    let mut total_instructions = 0;
    for line in input.lines() {
        let barcode: Vec<char> = line.chars().collect();
        let instructions = fewest_instructions(&barcode);
        debug!("{} -> {}", line, instructions);
        total_instructions += instructions as u64;
    }
    Some(total_instructions)
}

fn part2(input: &str) -> Option<u64> {
    let barcode: Vec<char> = input.lines().collect::<String>().chars().collect();
    debug!("longueur du code-barres : {}", barcode.len());
    Some(fewest_instructions(&barcode) as u64)
}
