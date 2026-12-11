// Advent of Code 2026, jour 9 : version optimale
// https://adventofcode.com/2026/day/9
//
// Lancer : cargo run --release -p aoc2026_day09 --bin optimal [-- example.txt]
//
// Même raisonnement que main.rs (des liens Oui / Non / inconnus entre cases voisines),
// avec deux améliorations :
//
// 1. Une file de travail au lieu de repasser sur toute la grille.
//    Quand un lien change, seules ses deux cases peuvent apprendre quelque chose :
//    on les met dans la file, et on ne regarde qu'elles.
//
// 2. Les extrémités de chemins au lieu du Dsu et du balayage de tous les liens.
//    Les liens Oui forment des chemins (chaque case a au plus 2 Oui). Une petite boucle
//    ne peut se fermer qu'entre les deux bouts d'un même chemin : une case au milieu
//    d'un chemin a déjà ses 2 Oui, la règle des cases a donc déjà fermé ses autres liens.
//    On mémorise pour chaque bout l'autre bout de son chemin (`other_end`). Quand un lien
//    Oui relie deux chemins, on obtient le nouveau chemin en O(1), et le seul lien
//    à interdire est celui entre ses deux nouveaux bouts, s'ils sont voisins.
//
// Chaque lien change d'état au plus une fois, et chaque changement coûte O(1) :
// le tout est en O(nombre de cases).
//
// Partie 1 : même propagation, sans la règle des boucles. Un lien n'est fixé que par une
// case entièrement décidée, ce qui revient exactement à la règle de la partie 1.

#[allow(unused_imports)]
use aoc::prelude::*;
use std::collections::VecDeque;

aoc::main!(part1, part2);

// Directions dans l'ordre de Pos::DIRS4 : haut, droite, bas, gauche.
const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Link {
    Unknown,
    Yes,
    No,
}

fn connections(tile: u8) -> Option<[bool; 4]> {
    match tile {
        b'|' => Some([true, false, true, false]),
        b'-' => Some([false, true, false, true]),
        b'F' => Some([false, true, true, false]),
        b'7' => Some([false, false, true, true]),
        b'L' => Some([true, true, false, false]),
        b'J' => Some([true, false, false, true]),
        _ => None,
    }
}

fn tile_from_connections(open: [bool; 4]) -> u8 {
    match open {
        [true, false, true, false] => b'|',
        [false, true, false, true] => b'-',
        [false, true, true, false] => b'F',
        [false, false, true, true] => b'7',
        [true, true, false, false] => b'L',
        [true, false, false, true] => b'J',
        _ => panic!("pas exactement deux connexions : {open:?}"),
    }
}

fn base_time(tile: u8) -> u64 {
    match tile {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    }
}

fn count_time(grid: &Grid<u8>) -> u64 {
    grid.iter()
        .map(|(pos, &tile)| base_time(tile) * (1 + pos.y as u64 + 1000 * pos.x as u64))
        .sum()
}

struct Solver {
    grid: Grid<u8>,
    /// links[case][dir]
    links: Grid<[Link; 4]>,
    /// Pour un bout de chemin : l'autre bout. Une case sans lien Oui est son propre bout.
    other_end: Grid<Pos>,
    /// Cases à réexaminer, et marqueur « déjà dans la file » pour ne pas les ajouter deux fois.
    queue: VecDeque<Pos>,
    queued: Grid<bool>,
    yes_count: usize,
    track_count: usize,
    loop_rule: bool,
}

impl Solver {
    fn new(grid: Grid<u8>, loop_rule: bool) -> Solver {
        let (w, h) = (grid.width, grid.height);
        let mut other_end = Grid::new(w, h, Pos::ORIGIN);
        for pos in grid.positions() {
            other_end[pos] = pos;
        }
        let track_count = grid.cells.iter().filter(|&&c| c != b'#').count();
        let mut solver = Solver {
            links: Grid::new(w, h, [Link::Unknown; 4]),
            other_end,
            queue: VecDeque::new(),
            queued: Grid::new(w, h, false),
            yes_count: 0,
            track_count,
            loop_rule,
            grid,
        };

        for pos in solver.grid.positions() {
            if !solver.is_track(pos) {
                continue;
            }
            for dir in [UP, RIGHT, DOWN, LEFT] {
                if !solver.is_track(pos + Pos::DIRS4[dir]) {
                    solver.set_link(pos, dir, Link::No);
                }
            }
            if let Some(open) = connections(solver.grid[pos]) {
                for dir in [UP, RIGHT, DOWN, LEFT] {
                    solver.set_link(pos, dir, if open[dir] { Link::Yes } else { Link::No });
                }
            }
            solver.push(pos);
        }
        solver
    }

    fn is_track(&self, pos: Pos) -> bool {
        matches!(self.grid.get(pos), Some(&c) if c != b'#')
    }

    /// Ajoute une piste à la file (jamais un obstacle ni une case hors de la grille).
    fn push(&mut self, pos: Pos) {
        if self.is_track(pos) && !self.queued[pos] {
            self.queued[pos] = true;
            self.queue.push_back(pos);
        }
    }

    /// Fixe un lien des deux côtés, met ses deux cases dans la file,
    /// et applique la règle des boucles si c'est un Oui.
    fn set_link(&mut self, pos: Pos, dir: usize, value: Link) {
        let current = self.links[pos][dir];
        if current != Link::Unknown {
            assert!(current == value, "contradiction en {pos}");
            return;
        }
        let neighbor = pos + Pos::DIRS4[dir];
        self.links[pos][dir] = value;
        self.push(pos);
        if self.grid.contains(neighbor) {
            self.links[neighbor][(dir + 2) % 4] = value;
            self.push(neighbor);
        }
        if value == Link::Yes {
            self.yes_count += 1;
            self.join_paths(pos, neighbor);
        }
    }

    /// `a` et `b` sont deux bouts de chemins qu'un nouveau lien Oui vient de relier.
    fn join_paths(&mut self, a: Pos, b: Pos) {
        let end_a = self.other_end[a];
        let end_b = self.other_end[b];
        if end_a == b {
            // Le lien a fermé une boucle : c'était forcément le dernier.
            assert!(self.yes_count == self.track_count, "petite boucle fermée");
            return;
        }
        // Le nouveau chemin va de end_a à end_b.
        self.other_end[end_a] = end_b;
        self.other_end[end_b] = end_a;

        // Relier ses deux bouts fermerait une petite boucle (sauf pour le dernier lien).
        if self.loop_rule && self.yes_count + 1 < self.track_count {
            // Le lien doit encore être inconnu : si le chemin ne fait que 2 cases,
            // ses deux bouts sont reliés par le lien Oui qu'on vient de poser.
            if let Some(dir) = (0..4).find(|&d| end_a + Pos::DIRS4[d] == end_b) {
                if self.links[end_a][dir] == Link::Unknown {
                    self.set_link(end_a, dir, Link::No);
                }
            }
        }
    }

    /// Règle des cases : exactement 2 liens Oui par piste.
    fn apply_cell_rule(&mut self, pos: Pos) {
        let links = self.links[pos];
        let yes = links.iter().filter(|&&l| l == Link::Yes).count();
        let no = links.iter().filter(|&&l| l == Link::No).count();
        let fill = match (yes, no) {
            (2, _) => Link::No,
            (_, 2) => Link::Yes,
            _ => return,
        };
        for dir in [UP, RIGHT, DOWN, LEFT] {
            if links[dir] == Link::Unknown {
                self.set_link(pos, dir, fill);
            }
        }
    }

    fn solve(mut self) -> Grid<u8> {
        while let Some(pos) = self.queue.pop_front() {
            self.queued[pos] = false;
            self.apply_cell_rule(pos);
        }

        let mut result = self.grid.clone();
        for pos in self.grid.positions() {
            let links = self.links[pos];
            if self.is_track(pos) && !links.contains(&Link::Unknown) {
                result[pos] = tile_from_connections(links.map(|l| l == Link::Yes));
            }
        }
        result
    }
}

fn part1(input: &str) -> Option<u64> {
    let result = Solver::new(Grid::parse(input), false).solve();
    Some(count_time(&result))
}

fn part2(input: &str) -> Option<u64> {
    let result = Solver::new(Grid::parse(input), true).solve();
    debug!("{result}");
    Some(count_time(&result))
}
