// Advent of Code 2026, jour 2
// https://adventofcode.com/2026/day/2

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

fn distance_between(from: usize, to: usize) -> usize {
    (to as i64 - from as i64 - 1).rem_euclid(6) as usize + 1
}

fn part1(input: &str) -> Option<u64> {
    let mut travel_distance = 0;
    let waypoint_infinite_pattern = "roygbv";
    let mut current_index = 0;
    for waypoint in input.trim().chars() {
        let target_index = waypoint_infinite_pattern.find(waypoint)?;
        travel_distance += distance_between(current_index, target_index) as u64;
        current_index = target_index;
    }
    Some(travel_distance)
}

fn part2(input: &str) -> Option<u64> {
    let waypoint_infinite_pattern = "roygbv";
    let mut remaining = [0u64; 6];
    for waypoint in input.trim().chars() {
        remaining[waypoint_infinite_pattern.find(waypoint)?] += 1;
    }
    println!("remaining: {:?}", remaining);

    let mut travel_distance = 0;
    let mut current_index = 0;
    let total_instructions: u64 = remaining.iter().sum();
    for _ in 0..total_instructions {
        let mut best_color = 0;
        let mut best_distance = 0;
        for color in 0..6 {
            if remaining[color] == 0 {
                continue; // plus d'instruction de cette couleur
            }
            let distance = distance_between(current_index, color);
            if distance > best_distance {
                best_distance = distance;
                best_color = color;
            }
        }

        current_index = best_color;
        remaining[best_color] -= 1;
        travel_distance += best_distance as u64;
    }
    Some(travel_distance)
}

