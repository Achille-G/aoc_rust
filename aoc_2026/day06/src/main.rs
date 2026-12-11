// Advent of Code 2026, jour 6
// https://adventofcode.com/2026/day/6

use aoc::prelude::*;

aoc::main!(part1, part2);

fn parse_input(input: &str) -> FxHashMap<u64, Vec<u64>> {
    let mut neighbors: FxHashMap<u64, Vec<u64>> = FxHashMap::default();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let (light, others) = line.split_once('-').unwrap();
        let light: u64 = light.trim().parse().unwrap();
        for other in others.split(',') {
            let other: u64 = other.trim().parse().unwrap();
            neighbors.entry(light).or_default().push(other);
            neighbors.entry(other).or_default().push(light);
        }
    }
    neighbors
}


fn build_grid(neighbors: &FxHashMap<u64, Vec<u64>>) -> Grid<u64> {
    let size = neighbors.len().isqrt() as i64;
    let mut grid = Grid::new(size, size, 0);
    let mut placed: FxHashSet<u64> = FxHashSet::default();

    let corner = *neighbors.keys().find(|l| neighbors[*l].len() == 2).unwrap();
    grid[Pos::new(0, 0)] = corner;
    placed.insert(corner);

    for x in 1..size {
        let left = grid[Pos::new(x - 1, 0)];
        let next = *neighbors[&left]
            .iter()
            .find(|l| neighbors[*l].len() <= 3 && !placed.contains(*l))
            .unwrap();
        grid[Pos::new(x, 0)] = next;
        placed.insert(next);
    }

    for y in 1..size {
        for x in 0..size {
            let above = grid[Pos::new(x, y - 1)];
            let next = *neighbors[&above].iter().find(|l| !placed.contains(*l)).unwrap();
            grid[Pos::new(x, y)] = next;
            placed.insert(next);
        }
    }
    grid
}

fn zoom(grid: &Grid<u64>, center: Pos, radius: i64) -> Grid<u64> {
    let x0 = (center.x - radius).max(0);
    let y0 = (center.y - radius).max(0);
    let x1 = (center.x + radius).min(grid.width - 1);
    let y1 = (center.y + radius).min(grid.height - 1);
    let mut part = Grid::new(x1 - x0 + 1, y1 - y0 + 1, 0);
    for p in part.positions() {
        part[p] = grid[Pos::new(x0 + p.x, y0 + p.y)];
    }
    part
}

fn part1(input: &str) -> Option<u64> {
    let grid = build_grid(&parse_input(input));
    let middle = grid.width / 2;
    debug!("{}", zoom(&grid, Pos::new(middle, middle), 5).render(|l| format!("{l:>4}")));
    Some(grid[Pos::new(middle, middle)])
}

fn orientations(grid: &Grid<u64>) -> Vec<Grid<u64>> {
    let mut result = Vec::new();
    for start in [grid.clone(), grid.flip()] {
        let mut current = start;
        for _ in 0..4 {
            let next = current.rotate_right();
            result.push(current);
            current = next;
        }
    }
    result
}


fn place(grid: &Grid<u64>, anchors: &[(u64, Pos)], target: u64) -> Option<Pos> {
    for oriented in orientations(grid) {
        let (first_id, first_pos) = anchors[0];
        let offset = first_pos - oriented.find(&first_id)?;
        let all_match = anchors
            .iter()
            .all(|&(id, pos)| oriented.find(&id) == Some(pos - offset));
        if all_match {
            return Some(oriented.find(&target)? + offset);
        }
    }
    None
}

fn part2(input: &str) -> Option<String> {
    let grid = build_grid(&parse_input(input));
    // L'exemple (3×3) utilise ses propres coordonnées et demande la lampe 7.
    let (anchors, target) = if grid.width == 3 {
        ([(1, Pos::new(11, 20)), (2, Pos::new(10, 22)), (3, Pos::new(12, 20))], 7)
    } else {
        ([(1, Pos::new(47, 30)), (2, Pos::new(29, 59)), (3, Pos::new(56, 35))], 2026)
    };
    let pos = place(&grid, &anchors, target)?;
    Some(format!("{},{}", pos.x, pos.y))
}
