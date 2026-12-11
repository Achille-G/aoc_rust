// Advent of Code 2026, jour 9
// https://adventofcode.com/2026/day/9

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;

enum Side {
    Open,
    Closed,
    Unknown,
}

impl Clone for Side {
    fn clone(&self) -> Side {
        *self
    }
}

impl Copy for Side {}

impl std::fmt::Debug for Side {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Side::Open => "Open",
            Side::Closed => "Closed",
            Side::Unknown => "Unknown",
        };
        write!(f, "{name}")
    }
}

impl PartialEq for Side {
    fn eq(&self, other: &Side) -> bool {
        matches!(
            (self, other),
            (Side::Open, Side::Open) | (Side::Closed, Side::Closed) | (Side::Unknown, Side::Unknown)
        )
    }
}

impl Eq for Side {}

fn parse_input(input: &str) -> Grid<u8> {
    Grid::parse(input)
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

fn side(grid: &Grid<u8>, pos: Pos, dir: usize) -> Side {
    let neighbor = pos + Pos::DIRS4[dir];
    match grid.get(neighbor) {
        None | Some(b'#') => Side::Closed,
        Some(b'.') => Side::Unknown,
        Some(&tile) => {
            let opposite = (dir + 2) % 4;
            if connections(tile).unwrap()[opposite] {
                Side::Open
            } else {
                Side::Closed
            }
        }
    }
}

fn forced_tile(grid: &Grid<u8>, pos: Pos) -> Option<u8> {
    let sides: [Side; 4] = [UP, RIGHT, DOWN, LEFT].map(|dir| side(grid, pos, dir));
    let open_count = sides.iter().filter(|&&s| s == Side::Open).count();
    let possible_count = sides.iter().filter(|&&s| s != Side::Closed).count();

    if open_count == 2 {
        Some(tile_from_connections(sides.map(|s| s == Side::Open)))
    } else if possible_count == 2 {
        Some(tile_from_connections(sides.map(|s| s != Side::Closed)))
    } else {
        None
    }
}

fn print_grid(grid: &Grid<u8>) {
    for row in grid.rows() {
        debug!("{}", String::from_utf8_lossy(row));
    }
    debug!("");
}

fn build_result(grid: &Grid<u8>) -> Grid<u8> {
    let mut result = grid.clone();
    let mut changed = true;
    while changed {
        changed = false;
        for pos in result.positions() {
            if result[pos] != b'.' {
                continue;
            }
            if let Some(tile) = forced_tile(&result, pos) {
                result[pos] = tile;
                changed = true;
            }
        }
    }
    result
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
    let mut total = 0;
    for (pos, &tile) in grid.iter() {
        let factor = 1 + pos.y as u64 + 1000 * pos.x as u64;
        total += base_time(tile) * factor;
    }
    total
}

fn part1(input: &str) -> Option<u64> {
    let grid = parse_input(input);
    debug!("Grille de départ :");
    print_grid(&grid);

    let result = build_result(&grid);
    debug!("Grille finale :");
    print_grid(&result);

    Some(count_time(&result))
}
struct Board {
    grid: Grid<u8>,
    links: Grid<[Option<bool>; 4]>,
    dsu: Dsu,
    yes_count: usize,
}

impl Board {
    fn new(grid: Grid<u8>) -> Board {
        let links = Grid::new(grid.width, grid.height, [None; 4]);
        let dsu = Dsu::new((grid.width * grid.height) as usize);
        let mut board = Board { grid, links, dsu, yes_count: 0 };

        for pos in board.grid.positions() {
            if board.grid[pos] == b'#' {
                continue;
            }
            for dir in [UP, RIGHT, DOWN, LEFT] {
                let neighbor = pos + Pos::DIRS4[dir];
                if matches!(board.grid.get(neighbor), None | Some(b'#')) {
                    board.set_link(pos, dir, false);
                }
            }
            if let Some(open) = connections(board.grid[pos]) {
                for dir in [UP, RIGHT, DOWN, LEFT] {
                    board.set_link(pos, dir, open[dir]);
                }
            }
        }
        board
    }

    fn index(&self, pos: Pos) -> usize {
        (pos.y * self.grid.width + pos.x) as usize
    }

    fn set_link(&mut self, pos: Pos, dir: usize, value: bool) -> bool {
        if self.links[pos][dir].is_some() {
            return false;
        }
        self.links[pos][dir] = Some(value);
        let neighbor = pos + Pos::DIRS4[dir];
        if self.grid.contains(neighbor) {
            self.links[neighbor][(dir + 2) % 4] = Some(value);
            if value {
                self.yes_count += 1;
                let (a, b) = (self.index(pos), self.index(neighbor));
                self.dsu.union(a, b);
            }
        }
        true
    }

    fn apply_cell_rules(&mut self) -> bool {
        let mut changed = false;
        for pos in self.grid.positions() {
            if self.grid[pos] == b'#' {
                continue;
            }
            let links = self.links[pos];
            let yes = links.iter().filter(|&&l| l == Some(true)).count();
            let no = links.iter().filter(|&&l| l == Some(false)).count();
            for dir in [UP, RIGHT, DOWN, LEFT] {
                if links[dir].is_none() {
                    if yes == 2 {
                        changed |= self.set_link(pos, dir, false);
                    } else if no == 2 {
                        changed |= self.set_link(pos, dir, true);
                    }
                }
            }
        }
        changed
    }

    fn apply_loop_rule(&mut self) -> bool {
        let mut changed = false;
        for pos in self.grid.positions() {
            if self.grid[pos] == b'#' {
                continue;
            }
            for dir in [RIGHT, DOWN] {
                if self.links[pos][dir].is_some() {
                    continue;
                }
                let neighbor = pos + Pos::DIRS4[dir];
                let (a, b) = (self.index(pos), self.index(neighbor));
                if self.dsu.same(a, b) {
                    changed |= self.set_link(pos, dir, false);
                }
            }
        }
        changed
    }

    fn solve(&mut self) {
        loop {
            if self.apply_cell_rules() {
                continue;
            }
            if !self.apply_loop_rule() {
                break;
            }
        }
    }

    fn to_grid(&self) -> Grid<u8> {
        let mut result = self.grid.clone();
        for pos in self.grid.positions() {
            if self.grid[pos] == b'#' {
                continue;
            }
            let links = self.links[pos];
            if links.iter().all(|l| l.is_some()) {
                result[pos] = tile_from_connections(links.map(|l| l == Some(true)));
            }
        }
        result
    }
}

fn part2(input: &str) -> Option<u64> {
    let grid = parse_input(input);
    debug!("Grille de départ :");
    print_grid(&grid);

    let part1_result = build_result(&grid);
    debug!("Grille après la partie 1 :");
    print_grid(&part1_result);

    let mut board = Board::new(part1_result);
    board.solve();
    let result = board.to_grid();
    debug!("Grille finale :");
    print_grid(&result);

    Some(count_time(&result))
}
