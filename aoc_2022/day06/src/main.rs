// Advent of Code 2022, jour 6
// https://adventofcode.com/2022/day/6

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

fn window(input: &str, size: usize) -> Option<u64> {
    let bytes = input.as_bytes();
    for i in 0..bytes.len() - size {
        let window = &bytes[i..i + size];
        if window
            .iter()
            .all(|&b| window.iter().filter(|&&x| x == b).count() == 1)
        {
            return Some((i + size) as u64);
        }
    }
    None
}

fn part1(_input: &str) -> Option<u64> {
    window(_input, 4)
}

fn part2(_input: &str) -> Option<u64> {
    window(_input, 14)
}
