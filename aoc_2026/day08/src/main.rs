// Advent of Code 2026, jour 8
// https://adventofcode.com/2026/day/8

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

fn parse_input(input: &str) -> HashMap<&str, &str> {
    let mut values = HashMap::new();
    for line in input.lines() {
        let Some((label, value)) = line.split_once(": ") else {
            continue;
        };
        let key = match label {
            "Seed" => "seed",
            "Password start" => "start",
            "Password length" => "length",
            _ => panic!("ligne inattendue : {line}"),
        };
        values.insert(key, value.trim());
    }
    values
}

fn apply_one_step(input: &str, n: usize) -> String {
    let reversed: String = input[n - 1..2 * n - 1].chars().rev().collect();
    format!("{input}{reversed}")
}

fn trouve_magic_number(bloc_number: u64, seed_len: u64) -> u64 {
    let n = bloc_number;
    let debut_bloc = seed_len + 1 + n * (n - 1) / 2;
    let derniere_copiee = 2 * n - 1;
    debut_bloc + derniere_copiee
}

fn part1(input: &str) -> Option<String> {
    let values = parse_input(input);
    debug!("{:?}", values);

    let start: usize = values["start"].parse().unwrap();
    let length: usize = values["length"].parse().unwrap();
    let end = start - 1 + length;

    let mut extended = values["seed"].to_string();
    let mut n = 1;
    while extended.len() < end {
        extended = apply_one_step(&extended, n);
        debug!("étape {n} : {extended}");
        n += 1;
    }

    Some(extended[start - 1..end].to_string())
}

fn letter_at(seed: &[char], mut position: u64) -> char {
    let seed_len = seed.len() as u64;
    while position > seed_len {
        let mut debut_bloc = seed_len + 1;
        let mut n = 1;
        while position >= debut_bloc + n {
            debut_bloc += n;
            n += 1;
        }
        let origine = trouve_magic_number(n, seed_len) - position;
        debug!("{position} -> {origine}");
        position = origine;
    }
    seed[(position - 1) as usize]
}

fn part2(input: &str) -> Option<String> {
    let values = parse_input(input);
    debug!("{:?}", values);

    let seed: Vec<char> = values["seed"].chars().collect();
    let start = values["start"].parse::<u64>().unwrap() + 100_000_000_000_000;
    let length = values["length"].parse::<u64>().unwrap();

    let mut password = String::new();
    for position in start..start + length {
        password.push(letter_at(&seed, position));
    }
    Some(password)
}
