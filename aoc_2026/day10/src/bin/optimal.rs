// Advent of Code 2026, jour 10 : version optimale
// https://adventofcode.com/2026/day/10
//
// Lancer : cargo run --release -p aoc2026_day10 --bin optimal [-- example.txt]
//
// Partie 1 : chaque robot va dans un abri, les collisions ne coûtent rien (les robots sont
// interchangeables). C'est un problème d'affectation : BFS robot -> abris, puis
// programmation dynamique sur les sous-ensembles d'abris déjà pris (O(n · 2^n), n <= 20).
//
// Partie 2 : A* sur l'état « position de tous les robots », avec trois optimisations :
// 1. Les cases libres sont numérotées et les déplacements précalculés :
//    next[case][dir] donne la case d'arrivée (ou la même si un mur bloque).
// 2. Un état est compacté dans un seul u128 (quelques bits par robot) : hachage et
//    comparaison très rapides, aucune allocation par état.
// 3. File à seaux au lieu d'un tas : chaque instruction coûte 1 et l'estimation
//    (distance du robot le plus loin) varie d'au plus 1 par instruction, donc la priorité
//    ne fait que croître. buckets[p] contient les états de priorité p, sans tri.

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

const UNREACHABLE: u32 = u32::MAX;

/// Une région, réduite à un graphe : les cases libres sont numérotées de 0 à n-1.
struct Region {
    /// next[case][dir] : case atteinte en allant dans la direction `dir` (DIRS4).
    next: Vec<[u16; 4]>,
    is_shelter: Vec<bool>,
    robots: Vec<u16>,
    shelters: Vec<u16>,
}

impl Region {
    fn parse(block: &str) -> Region {
        let grid = Grid::parse(block);
        // Numérotation des cases libres.
        let mut id = Grid::new(grid.width, grid.height, u16::MAX);
        let mut cells = Vec::new();
        for (pos, &c) in grid.iter() {
            if c != b'#' {
                id[pos] = cells.len() as u16;
                cells.push(pos);
            }
        }
        let next = cells
            .iter()
            .map(|&pos| {
                Pos::DIRS4.map(|d| match grid.get(pos + d) {
                    Some(&c) if c != b'#' => id[pos + d],
                    _ => id[pos],
                })
            })
            .collect();
        let is_shelter = cells.iter().map(|&p| grid[p] == b'S').collect();
        let robots = grid.find_all(&b'@').map(|p| id[p]).collect();
        let shelters = grid.find_all(&b'S').map(|p| id[p]).collect();
        Region { next, is_shelter, robots, shelters }
    }

    /// Distances (en pas) depuis un ensemble de cases de départ vers toutes les cases.
    fn bfs(&self, starts: &[u16]) -> Vec<u32> {
        let mut dist = vec![UNREACHABLE; self.next.len()];
        let mut queue = VecDeque::new();
        for &s in starts {
            dist[s as usize] = 0;
            queue.push_back(s);
        }
        while let Some(c) = queue.pop_front() {
            for &n in &self.next[c as usize] {
                if dist[n as usize] == UNREACHABLE {
                    dist[n as usize] = dist[c as usize] + 1;
                    queue.push_back(n);
                }
            }
        }
        dist
    }
}

/// Plus petite somme de distances pour placer chaque robot dans son propre abri.
/// dp[masque] = meilleur coût quand les abris du masque sont pris par les premiers robots
/// (le robot suivant à placer est le numéro popcount(masque)).
fn min_assignment(region: &Region) -> u64 {
    let costs: Vec<Vec<u32>> = region
        .robots
        .iter()
        .map(|&r| {
            let dist = region.bfs(&[r]);
            region.shelters.iter().map(|&s| dist[s as usize]).collect()
        })
        .collect();
    let (n, m) = (costs.len(), region.shelters.len());
    let mut dp = vec![u64::MAX; 1 << m];
    dp[0] = 0;
    let mut best = u64::MAX;
    for mask in 0..1usize << m {
        if dp[mask] == u64::MAX {
            continue;
        }
        let robot = mask.count_ones() as usize;
        if robot == n {
            best = best.min(dp[mask]);
            continue;
        }
        for (shelter, &cost) in costs[robot].iter().enumerate() {
            if mask & (1 << shelter) == 0 && cost != UNREACHABLE {
                let next = mask | 1 << shelter;
                dp[next] = dp[next].min(dp[mask] + cost as u64);
            }
        }
    }
    best
}

/// Nombre minimum d'instructions diffusées pour que tous les robots soient à l'abri.
fn min_broadcast(region: &Region) -> u64 {
    let to_shelter = region.bfs(&region.shelters);
    let bits = (u16::BITS - (region.next.len() as u16).leading_zeros()) as usize;
    let n = region.robots.len();
    assert!(bits * n <= 128, "état trop grand pour un u128");
    let mask = (1u128 << bits) - 1;

    let encode = |robots: &[u16]| {
        robots.iter().fold(0u128, |acc, &r| (acc << bits) | r as u128)
    };
    let decode = |state: u128, out: &mut [u16]| {
        let mut s = state;
        for slot in out.iter_mut().rev() {
            *slot = (s & mask) as u16;
            s >>= bits;
        }
    };
    let estimate = |robots: &[u16]| {
        robots.iter().map(|&r| to_shelter[r as usize]).max().unwrap() as usize
    };

    let start = encode(&region.robots);
    let mut best: FxHashMap<u128, u32> = FxHashMap::default();
    best.insert(start, 0);
    let mut buckets: Vec<Vec<(u128, u32)>> = vec![Vec::new(); estimate(&region.robots) + 1];
    buckets[estimate(&region.robots)].push((start, 0));

    let mut robots = vec![0u16; n];
    let mut moved = vec![0u16; n];
    let mut priority = 0;
    while priority < buckets.len() {
        let Some((state, cost)) = buckets[priority].pop() else {
            priority += 1;
            continue;
        };
        if best[&state] < cost {
            continue; // entrée périmée
        }
        decode(state, &mut robots);
        if robots.iter().all(|&r| region.is_shelter[r as usize]) {
            return cost as u64;
        }
        for dir in 0..4 {
            for (m, &r) in moved.iter_mut().zip(&robots) {
                *m = region.next[r as usize][dir];
            }
            let next = encode(&moved);
            let next_cost = cost + 1;
            if best.get(&next).is_none_or(|&b| next_cost < b) {
                best.insert(next, next_cost);
                let p = next_cost as usize + estimate(&moved);
                if p >= buckets.len() {
                    buckets.resize(p + 1, Vec::new());
                }
                buckets[p].push((next, next_cost));
            }
        }
    }
    panic!("aucune suite d'instructions ne met tous les robots à l'abri");
}

fn parse_input(input: &str) -> Vec<Region> {
    input
        .split("\n\n")
        .filter(|block| !block.trim().is_empty())
        .map(Region::parse)
        .collect()
}

fn part1(input: &str) -> Option<u64> {
    Some(parse_input(input).iter().map(min_assignment).product())
}

fn part2(input: &str) -> Option<u64> {
    Some(parse_input(input).iter().map(min_broadcast).product())
}
