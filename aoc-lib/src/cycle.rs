//! Détection de cycle : le classique « et après 1 000 000 000 d'itérations ? ».

use crate::hash::FxHashMap;
use std::hash::Hash;

/// Applique `step` `n` fois à partir de `start`. Dès qu'un état déjà vu revient,
/// le cycle est utilisé pour sauter directement au résultat.
///
/// L'état doit contenir *tout* ce qui influence la suite (grille, index de la
/// prochaine instruction, etc.), sinon le cycle détecté est faux.
pub fn nth_state<S: Clone + Eq + Hash>(start: S, n: usize, mut step: impl FnMut(&S) -> S) -> S {
    let mut seen: FxHashMap<S, usize> = FxHashMap::default();
    let mut history: Vec<S> = Vec::new();
    let mut state = start;
    for i in 0..n {
        if let Some(&j) = seen.get(&state) {
            let len = i - j;
            return history[j + (n - j) % len].clone();
        }
        seen.insert(state.clone(), i);
        history.push(state.clone());
        state = step(&state);
    }
    state
}

/// Trouve le cycle d'une suite d'états : renvoie `(début, longueur)`, c'est-à-dire
/// que l'état `début` est le premier à revenir, toutes les `longueur` étapes.
pub fn find_cycle<S: Clone + Eq + Hash>(start: S, mut step: impl FnMut(&S) -> S) -> (usize, usize) {
    let mut seen: FxHashMap<S, usize> = FxHashMap::default();
    let mut state = start;
    for i in 0.. {
        if let Some(&j) = seen.get(&state) {
            return (j, i - j);
        }
        seen.insert(state.clone(), i);
        state = step(&state);
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles() {
        // 0 → 1 → 2 → 3 → 4 → 2 → ...  (prédécycle 2, cycle de 3)
        let step = |&s: &u32| if s == 4 { 2 } else { s + 1 };
        assert_eq!(find_cycle(0, step), (2, 3));
        let naive = (0..1000).fold(0, |s, _| step(&s));
        assert_eq!(nth_state(0, 1000, step), naive);
        assert_eq!(
            nth_state(0, 1_000_000_000, step),
            2 + (1_000_000_000 - 2) % 3
        );
    }
}
