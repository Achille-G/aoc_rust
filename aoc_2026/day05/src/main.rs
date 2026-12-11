// Advent of Code 2026, jour 5
// https://adventofcode.com/2026/day/5

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

fn all_three_presses<'a>(buttons: &Vec<&'a str>) -> Vec<Vec<&'a str>> {
    let mut combinations = Vec::new();
    for &first in buttons {
        for &second in buttons {
            for &third in buttons {
                combinations.push(vec![first, second, third]);
            }
        }
    }
    combinations
}

fn append(value: u64, number: &str) -> u64 {
    if value == 0 {
        number.parse().unwrap()
    } else {
        format!("{}{}", value, number).parse().unwrap()
    }
}

fn multiply(value: u64, number: &str) -> u64 {
    value * number.parse::<u64>().unwrap()
}

fn divide(value: u64, number: &str) -> u64 {
    value / number.parse::<u64>().unwrap()
}

fn replace(value: u64, from: &str, to: &str) -> u64 {
    value.to_string().replace(from, to).parse().unwrap()
}

fn octal(value: u64) -> u64 {
    format!("{:o}", value).parse().unwrap()
}

fn backspace(value: u64) -> u64 {
    value / 10
}

// Applique un bouton à la valeur affichée.
fn press(value: u64, button: &str) -> u64 {
    match button {
        "oct" => octal(value),
        "bksp" => backspace(value),
        _ if button.starts_with('*') => multiply(value, &button[1..]),
        _ if button.starts_with('/') => divide(value, &button[1..]),
        _ if button.contains("->") => {
            let (from, to) = button.split_once("->").unwrap();
            replace(value, from, to)
        }
        _ => append(value, button),
    }
}

// Partie 2 : l'écran n'affiche que 4 chiffres. Si le bouton ferait dépasser 9999,
// il ne fait rien et la valeur reste la même.
fn press_with_limit(value: u64, button: &str) -> u64 {
    let new_value = press(value, button);
    if new_value > 9999 { value } else { new_value }
}

// "[9] [*9] [/2]" -> ["9", "*9", "/2"]
fn parse_buttons(input: &str) -> Vec<&str> {
    input
        .split_whitespace()
        .map(|button| button.trim_start_matches('[').trim_end_matches(']'))
        .collect()
}

fn part1(input: &str) -> Option<u64> {
    let buttons = parse_buttons(input);

    let mut seen = FxHashSet::default();
    seen.insert(0); // aucun bouton pressé
    let mut sum = 0;

    for presses in all_three_presses(&buttons) {
        let mut value = 0;
        for button in presses {
            value = press(value, button);
            if seen.insert(value) {
                sum += value;
            }
        }
    }
    debug!("{} nombres différents", seen.len());
    Some(sum)
}

fn part2(input: &str) -> Option<u64> {
    let buttons = parse_buttons(input);

    let reachable = bfs_all(0, |&value| {
        buttons
            .iter()
            .map(|button| press_with_limit(value, button))
            .collect::<Vec<u64>>()
    });
    debug!("{} nombres atteignables", reachable.len());

    Some(reachable.keys().sum())
}
