// Advent of Code 2026, jour 8 : version optimale
// https://adventofcode.com/2026/day/8
//
// Lancer : cargo run --release -p aoc2026_day08 --bin optimal [-- example.txt]
//
// Idée : chaque lettre ajoutée est la copie d'une lettre placée plus tôt dans la chaîne.
// Pour connaître la lettre en position p, on remonte de copie en copie jusqu'à la seed,
// sans jamais construire la chaîne.
//
// Notations (positions comptées à partir de 1, s = longueur de la seed) :
//   - le bloc n (ajouté à l'étape n) fait n lettres et commence en d(n) = s + 1 + n(n-1)/2 ;
//   - il copie à l'envers les positions n à 2n-1 ;
//   - la position p du bloc vient donc de d(n) + (2n - 1) - p (la « somme magique » moins p).
//
// Trouver le bloc de p sans boucle : on cherche le plus grand n tel que d(n) <= p,
// c'est-à-dire n(n-1)/2 <= m avec m = p - s - 1. En multipliant par 8 et en ajoutant 1 :
//   n(n-1)/2 <= m  <=>  (2n-1)² <= 8m + 1  <=>  2n - 1 <= isqrt(8m + 1)
// donc n = (isqrt(8m + 1) + 1) / 2, calcul exact sur les entiers (pas de flottants).
//
// Complexité : à chaque saut, p devient environ 2·√(2p), donc p perd la moitié de ses
// chiffres. Le nombre de sauts est en O(log log p) : 6 sauts suffisent depuis 10¹⁴.
// Au total : O(length · log log p) en temps, O(1) en mémoire (en plus de la seed).

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

/// Seed, position de départ (à partir de 1) et longueur du mot de passe.
fn parse_input(input: &str) -> (Vec<u8>, u64, u64) {
    let mut seed = Vec::new();
    let mut start = 0;
    let mut length = 0;
    for line in input.lines() {
        let Some((label, value)) = line.split_once(": ") else {
            continue;
        };
        let value = value.trim();
        match label {
            "Seed" => seed = value.as_bytes().to_vec(),
            "Password start" => start = value.parse().unwrap(),
            "Password length" => length = value.parse().unwrap(),
            _ => panic!("ligne inattendue : {line}"),
        }
    }
    (seed, start, length)
}

/// Lettre en `position` (à partir de 1) dans la chaîne étendue à l'infini.
fn letter_at(seed: &[u8], mut position: u64) -> u8 {
    let s = seed.len() as u64;
    while position > s {
        let m = position - s - 1;
        let n = ((8 * m + 1).isqrt() + 1) / 2;
        let debut_bloc = s + 1 + n * (n - 1) / 2;
        position = debut_bloc + 2 * n - 1 - position;
    }
    seed[(position - 1) as usize]
}

fn password(seed: &[u8], start: u64, length: u64) -> String {
    (start..start + length)
        .map(|p| letter_at(seed, p) as char)
        .collect()
}

fn part1(input: &str) -> Option<String> {
    let (seed, start, length) = parse_input(input);
    Some(password(&seed, start, length))
}

fn part2(input: &str) -> Option<String> {
    let (seed, start, length) = parse_input(input);
    Some(password(&seed, start + 100_000_000_000_000, length))
}
