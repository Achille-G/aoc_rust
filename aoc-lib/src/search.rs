//! Parcours de graphes génériques : BFS, Dijkstra, composantes connexes.
//!
//! Un « nœud » peut être n'importe quel type `Clone + Eq + Hash` : une `Pos`,
//! un tuple `(Pos, Pos)` position + direction, un état complet...
//! On décrit le graphe par une closure qui renvoie les voisins d'un nœud.

use crate::hash::{FxHashMap, FxHashSet};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use std::hash::Hash;
use std::ops::Add;

/// BFS (graphe non pondéré) jusqu'au premier nœud qui vérifie `goal`.
/// Renvoie ce nœud et le nombre d'étapes.
///
/// ```ignore
/// bfs(start, |&p| grid.neighbors4(p).filter(|&q| grid[q] != b'#').collect::<Vec<_>>(), |&p| p == end)
/// ```
pub fn bfs<N, I>(
    start: N,
    mut neighbors: impl FnMut(&N) -> I,
    mut goal: impl FnMut(&N) -> bool,
) -> Option<(N, usize)>
where
    N: Clone + Eq + Hash,
    I: IntoIterator<Item = N>,
{
    let mut seen = FxHashSet::default();
    let mut queue = VecDeque::from([(start.clone(), 0)]);
    seen.insert(start);
    while let Some((node, d)) = queue.pop_front() {
        if goal(&node) {
            return Some((node, d));
        }
        for next in neighbors(&node) {
            if seen.insert(next.clone()) {
                queue.push_back((next, d + 1));
            }
        }
    }
    None
}

/// BFS complet : distance depuis `start` vers chaque nœud atteignable.
pub fn bfs_all<N, I>(start: N, mut neighbors: impl FnMut(&N) -> I) -> FxHashMap<N, usize>
where
    N: Clone + Eq + Hash,
    I: IntoIterator<Item = N>,
{
    let mut dist = FxHashMap::default();
    let mut queue = VecDeque::from([start.clone()]);
    dist.insert(start, 0);
    while let Some(node) = queue.pop_front() {
        let d = dist[&node];
        for next in neighbors(&node) {
            if !dist.contains_key(&next) {
                dist.insert(next.clone(), d + 1);
                queue.push_back(next);
            }
        }
    }
    dist
}

/// Dijkstra (coûts positifs) depuis un ou plusieurs départs jusqu'au premier
/// nœud qui vérifie `goal`. `neighbors` renvoie des paires `(voisin, coût)`.
///
/// ```ignore
/// // état = (position, direction) ; avancer coûte 1, tourner coûte 1000
/// dijkstra([(start, Pos::RIGHT)], |&(p, d)| [((p + d, d), 1), ((p, d.turn_left()), 1000), ((p, d.turn_right()), 1000)]
///     .into_iter().filter(|((q, _), _)| grid[*q] != b'#'), |&(p, _)| p == end)
/// ```
pub fn dijkstra<N, C, I>(
    starts: impl IntoIterator<Item = N>,
    neighbors: impl FnMut(&N) -> I,
    goal: impl FnMut(&N) -> bool,
) -> Option<(N, C)>
where
    N: Clone + Eq + Hash,
    C: Copy + Ord + Default + Add<Output = C>,
    I: IntoIterator<Item = (N, C)>,
{
    let mut found = None;
    dijkstra_impl(starts, neighbors, goal, &mut found);
    found
}

/// Dijkstra complet : coût minimal depuis les départs vers chaque nœud atteignable.
///
/// Astuce « toutes les cases sur un plus court chemin » : lance-le depuis le départ
/// puis depuis l'arrivée (graphe inversé) ; une case `n` est sur un chemin optimal si
/// `aller[n] + retour[n] == meilleur`.
pub fn dijkstra_all<N, C, I>(
    starts: impl IntoIterator<Item = N>,
    neighbors: impl FnMut(&N) -> I,
) -> FxHashMap<N, C>
where
    N: Clone + Eq + Hash,
    C: Copy + Ord + Default + Add<Output = C>,
    I: IntoIterator<Item = (N, C)>,
{
    dijkstra_impl(starts, neighbors, |_| false, &mut None)
}

fn dijkstra_impl<N, C, I>(
    starts: impl IntoIterator<Item = N>,
    mut neighbors: impl FnMut(&N) -> I,
    mut goal: impl FnMut(&N) -> bool,
    found: &mut Option<(N, C)>,
) -> FxHashMap<N, C>
where
    N: Clone + Eq + Hash,
    C: Copy + Ord + Default + Add<Output = C>,
    I: IntoIterator<Item = (N, C)>,
{
    // Les nœuds sont rangés dans `nodes` : le tas ne manipule que des indices,
    // ce qui évite d'exiger `Ord` sur le type des nœuds.
    let mut dist: FxHashMap<N, C> = FxHashMap::default();
    let mut nodes: Vec<N> = Vec::new();
    let mut heap = BinaryHeap::new();
    for s in starts {
        dist.insert(s.clone(), C::default());
        heap.push(Reverse((C::default(), nodes.len())));
        nodes.push(s);
    }
    while let Some(Reverse((d, i))) = heap.pop() {
        let node = nodes[i].clone();
        if dist.get(&node).is_some_and(|&best| d > best) {
            continue; // entrée périmée
        }
        if goal(&node) {
            *found = Some((node, d));
            return dist;
        }
        for (next, cost) in neighbors(&node) {
            let nd = d + cost;
            if dist.get(&next).is_none_or(|&best| nd < best) {
                dist.insert(next.clone(), nd);
                heap.push(Reverse((nd, nodes.len())));
                nodes.push(next);
            }
        }
    }
    dist
}

/// Découpe un ensemble de nœuds en composantes connexes (zones, régions...).
pub fn components<N, I>(
    nodes: impl IntoIterator<Item = N>,
    mut neighbors: impl FnMut(&N) -> I,
) -> Vec<Vec<N>>
where
    N: Clone + Eq + Hash,
    I: IntoIterator<Item = N>,
{
    let mut seen = FxHashSet::default();
    let mut out = Vec::new();
    for start in nodes {
        if !seen.insert(start.clone()) {
            continue;
        }
        let mut comp = vec![start.clone()];
        let mut stack = vec![start];
        while let Some(n) = stack.pop() {
            for next in neighbors(&n) {
                if seen.insert(next.clone()) {
                    comp.push(next.clone());
                    stack.push(next);
                }
            }
        }
        out.push(comp);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{Grid, Pos};

    const MAZE: &str = "S.#\n.##\n..E";

    #[test]
    fn bfs_maze() {
        let g = Grid::parse(MAZE);
        let (s, e) = (g.find(&b'S').unwrap(), g.find(&b'E').unwrap());
        let open = |p: &Pos| {
            g.neighbors4(*p)
                .filter(|&q| g[q] != b'#')
                .collect::<Vec<_>>()
        };
        assert_eq!(bfs(s, open, |&p| p == e), Some((e, 4)));
        assert_eq!(bfs_all(s, open)[&e], 4);
    }

    #[test]
    fn dijkstra_weighted() {
        // a -1-> b -1-> c, et a -5-> c
        let edges = |n: &char| match n {
            'a' => vec![('b', 1u32), ('c', 5)],
            'b' => vec![('c', 1)],
            _ => vec![],
        };
        assert_eq!(dijkstra(['a'], edges, |&n| n == 'c'), Some(('c', 2)));
        assert_eq!(dijkstra_all(['a'], edges)[&'c'], 2);
    }

    #[test]
    fn regions() {
        let g = Grid::parse("aab\nbbb");
        let comps = components(g.positions(), |&p| {
            g.neighbors4(p)
                .filter(|&q| g[q] == g[p])
                .collect::<Vec<_>>()
        });
        assert_eq!(comps.len(), 2);
    }
}
