// Advent of Code 2026, jour 1 : version optimisée (correctif), sans hypothèse sur l'input
// https://adventofcode.com/2026/day/1

use aoc::prelude::*;

aoc::main!(part1, part2);

/// Liste des (nombre d'apparitions, ID) pour chaque ID présent.
fn counts(input: &str) -> Vec<(u32, u64)> {
    let mut count: FxHashMap<u64, u32> = FxHashMap::default();
    for id in input.split_ascii_whitespace() {
        *count.entry(id.parse().unwrap()).or_default() += 1;
    }
    count.into_iter().map(|(id, n)| (n, id)).collect()
}

/// Produit des 3 ID placés en tête selon `key` (la plus petite clé d'abord).
fn product_of_first_three<K: Ord>(input: &str, key: impl FnMut(&(u32, u64)) -> K) -> Option<u64> {
    let mut c = counts(input);
    if c.len() < 3 {
        return None;
    }
    // Place les 3 premiers selon `key` en tête, sans trier le reste.
    c.select_nth_unstable_by_key(2, key);
    Some(c[..3].iter().map(|&(_, id)| id).product())
}

fn part1(input: &str) -> Option<u64> {
    product_of_first_three(input, |&(n, _)| Reverse(n)) // plus fréquents
}

fn part2(input: &str) -> Option<u64> {
    product_of_first_three(input, |&(n, _)| n) // moins fréquents
}
