// Advent of Code 2022, jour 5
// https://adventofcode.com/2022/day/5

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

fn parse_input(input: &str) -> (Vec<Vec<char>>, Vec<(usize, usize, usize)>) {
    let mut parts = input.split("\n\n");
    let stacks = parts.next().unwrap();
    let moves = parts.next().unwrap();

    let mut stacks_vec: Vec<Vec<char>> = vec![];
    for line in stacks.lines().rev() {
        for (i, c) in line.chars().enumerate() {
            if c.is_ascii_uppercase() {
                let stack_index = i / 4;
                if stacks_vec.len() <= stack_index {
                    stacks_vec.resize(stack_index + 1, vec![]);
                }
                stacks_vec[stack_index].push(c);
            }
        }
    }

    let moves_vec: Vec<(usize, usize, usize)> = moves
        .lines()
        .map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            (
                parts[1].parse::<usize>().unwrap(),
                parts[3].parse::<usize>().unwrap(),
                parts[5].parse::<usize>().unwrap(),
            )
        })
        .collect();

    (stacks_vec, moves_vec)
}

fn apply_moves(stacks: &mut Vec<Vec<char>>, moves: &Vec<(usize, usize, usize)>) {
    for (count, from, to) in moves {
        for _ in 0..*count {
            if let Some(c) = stacks[*from - 1].pop() {
                stacks[*to - 1].push(c);
            }
        }
    }
}

fn concatenate_top_crates(stacks: &Vec<Vec<char>>) -> String {
    stacks
        .iter()
        .map(|stack| stack.last().unwrap_or(&' '))
        .collect()
}

fn apply_moves_part2(stacks: &mut Vec<Vec<char>>, moves: &Vec<(usize, usize, usize)>) {
    for (count,from,to) in moves {

        let from_stack = &mut stacks[*from - 1];
        // println!("Before move: from_stack: {:?}", from_stack);
        let moved_crates: Vec<char> = from_stack.drain((from_stack.len() - *count)..).collect();
        // println!("Moved crates: {:?}", moved_crates);
        stacks[*to - 1].extend(moved_crates);
        // println!("After move: to_stack: {:?}", stacks[*to - 1]);
    }
}

fn part1(_input: &str) -> Option<String> {
    let (mut stacks, moves) = parse_input(_input);
    // println!("Stacks: {:?}", stacks);
    // println!("Moves: {:?}", moves);
    apply_moves(&mut stacks, &moves);
    // println!("Stacks after moves: {:?}", stacks);
    Some(concatenate_top_crates(&stacks))
}

fn part2(_input: &str) -> Option<String> {
    let (mut stacks, moves) = parse_input(_input);
    // println!("Stacks: {:?}", stacks);
    // println!("Moves: {:?}", moves);
    apply_moves_part2(&mut stacks, &moves);
    // println!("Stacks after moves: {:?}", stacks);
    Some(concatenate_top_crates(&stacks))
}

