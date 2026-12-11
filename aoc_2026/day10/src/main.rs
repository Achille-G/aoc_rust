// Advent of Code 2026, jour 10
// https://adventofcode.com/2026/day/10

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);


struct Region {
    grid: Grid<u8>,
    robots: Vec<Pos>,
    shelters: Vec<Pos>,
}

impl Region {
    fn parse(block: &str) -> Region {
        let mut grid = Grid::parse(block);
        let robots: Vec<Pos> = grid.find_all(&b'@').collect();
        let shelters: Vec<Pos> = grid.find_all(&b'S').collect();
        for &robot in &robots {
            grid[robot] = b'.';
        }
        Region { grid, robots, shelters }
    }

    fn distances(&self) -> Vec<Vec<u64>> {
        self.robots
            .iter()
            .map(|&robot| {
                let dist = bfs_all(robot, |&p| {
                    self.grid
                        .neighbors4(p)
                        .filter(|&q| self.grid[q] != b'#')
                        .collect::<Vec<_>>()
                });
                self.shelters
                    .iter()
                    .map(|shelter| dist.get(shelter).map_or(UNREACHABLE, |&d| d as u64))
                    .collect()
            })
            .collect()
    }
}

const UNREACHABLE: u64 = u64::MAX;

fn best_assignment(distances: &[Vec<u64>], robot: usize, taken: &mut Vec<bool>) -> u64 {
    if robot == distances.len() {
        return 0;
    }
    let mut best = u64::MAX;
    for shelter in 0..taken.len() {
        let distance = distances[robot][shelter];
        if taken[shelter] || distance == UNREACHABLE {
            continue;
        }
        taken[shelter] = true;
        let rest = best_assignment(distances, robot + 1, taken);
        taken[shelter] = false;
        best = best.min(distance.saturating_add(rest));
    }
    best
}

fn parse_input(input: &str) -> Vec<Region> {
    input
        .split("\n\n")
        .filter(|block| !block.trim().is_empty())
        .map(Region::parse)
        .collect()
}

fn part1(input: &str) -> Option<u64> {
    let regions = parse_input(input);
    let mut product = 1;
    for (i, region) in regions.iter().enumerate() {
        let distances = region.distances();
        debug!("région {i} : {} robots, distances {:?}", region.robots.len(), distances);

        let mut taken = vec![false; region.shelters.len()];
        let best = best_assignment(&distances, 0, &mut taken);
        debug!("région {i} : minimum {best}");
        product *= best;
    }
    Some(product)
}

fn broadcast(region: &Region, robots: &[Pos], dir: Pos) -> Vec<Pos> {
    robots
        .iter()
        .map(|&robot| {
            let next = robot + dir;
            if region.grid[next] == b'#' { robot } else { next }
        })
        .collect()
}

fn min_broadcast(region: &Region) -> u64 {
    let mut to_shelter : FxHashMap<Pos,usize> = FxHashMap::default();
    for &shelter in &region.shelters {
        let dist = bfs_all(shelter, |&p : &Pos| {
            region.grid.neighbors4(p).filter(|&q| region.grid[q] != b'#').collect::<Vec<_>>()
        });
        for (pos,d) in dist {
            let best = to_shelter.entry(pos).or_insert(d);
            *best = (*best).min(d);
        }
    }

    let (_,steps) = astar(
        [region.robots.clone()],
        |robots:&Vec<Pos>| Pos::DIRS4.map(|dir| (broadcast(region, robots, dir),1)),
        |robots:&Vec<Pos>| robots.iter().map(|r| to_shelter[r] as u64).max().unwrap(),
        |robots:&Vec<Pos>| robots.iter().all(|&r| region.grid[r] == b'S')
    ).expect("pas de suite pour mettre les robot à l'abri");
    steps
}

fn part2(input: &str) -> Option<u64> {
    let regions = parse_input(input);
    let mut product = 1;
    for (i, region) in regions.iter().enumerate() {
        let best = min_broadcast(region);
        debug!("région {i} : {} robots, minimum {best}", region.robots.len());
        product *= best;
    }
    Some(product)
}
