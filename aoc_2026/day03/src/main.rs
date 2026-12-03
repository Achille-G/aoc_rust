// Advent of Code 2026, jour 3
// https://adventofcode.com/2026/day/3

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

fn part1(_input: &str) -> Option<u64> {
    let grid = Grid::<u8>::parse(_input);
    debug!("Grid: {}x{}", grid.width, grid.height);
    debug!("{}", grid);
    let is_tree = |p: Pos| grid.get(p) == Some(&b'#');

    let mut count = 0;
    for top_left in grid.find_all(&b'#') {
        for size in 1..grid.width {
            let top_right = top_left + Pos::new(size, 0);
            let bottom_left = top_left + Pos::new(0, size);
            let bottom_right = top_left + Pos::new(size, size);
            if is_tree(top_right) && is_tree(bottom_left) && is_tree(bottom_right) {
                count += 1;
            }
        }
    }
    Some(count)
}

fn part2(_input: &str) -> Option<u64> {
    let grid = Grid::<u8>::parse(_input);
    let is_tree = |p: Pos| grid.get(p) == Some(&b'#');
    let mut count = 0;
    debug!("initial grid: \n{}", grid);
    debug!("------------------");
    for top_left in grid.find_all(&b'#') {
        debug!("top_left: {} ", top_left);
        for top_right in grid.find_all(&b'#') {
            debug!("top_right: {} ", top_right);
            // On saute seulement le cas où c'est le même arbre : un côté peut être
            // horizontal ou vertical (carré non tourné).
            if top_right != top_left {
                let movment_vector_tl_tr = top_right - top_left;
                let movment_vector_tr_br: Pos =
                    Pos::new(-movment_vector_tl_tr.y, movment_vector_tl_tr.x);
                let movment_vector_br_bl: Pos =
                    Pos::new(-movment_vector_tl_tr.x, -movment_vector_tl_tr.y);

                debug!("movment_vector_tl_tr: {} ", movment_vector_tl_tr);
                debug!("movment_vector_tr_br: {} ", movment_vector_tr_br);
                debug!("movment_vector_br_bl: {} ", movment_vector_br_bl);

                let bottom_right = top_right + movment_vector_tr_br;
                debug!("bottom_right: {} ", bottom_right);

                let bottom_left = bottom_right + movment_vector_br_bl;
                debug!("bottom_left: {} ", bottom_left);
                if is_tree(bottom_left) && is_tree(bottom_right) {
                    count += 1;
                    // let mut result_grid = Grid::<u8>::new(grid.width, grid.height, b'.');
                    // result_grid[top_left] = b'#';
                    // result_grid[top_right] = b'#';
                    // result_grid[bottom_left] = b'#';
                    // result_grid[bottom_right] = b'#';
                    // debug!("Found square: \n{}", result_grid);
                }
            }
            debug!("------------------");
        }
    }
    // Chaque carré est trouvé 4 fois (une fois par côté)
    Some(count / 4)
}
