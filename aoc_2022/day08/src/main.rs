// Advent of Code 2022, jour 8
// https://adventofcode.com/2022/day/8

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

fn part1(_input: &str) -> Option<u64> {
    let grid = _input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| c.to_digit(10).unwrap() as u8)
                .collect::<Vec<u8>>()
        })
        .collect::<Vec<Vec<u8>>>();

    let mut visibility_grid = Grid::new(grid.len() as i64, grid[0].len() as i64, 'X');

    let mut visible_trees: u64 = 0;
    visible_trees += grid.len() as u64 * 2 + (grid[0].len() as u64 - 2) * 2;

    //'V' for visifibility, 'X' for not visible
    for i in 0..grid.len() {
        visibility_grid[Pos::new(i as i64, 0)] = 'V';
        visibility_grid[Pos::new(i as i64, grid[0].len() as i64 - 1)] = 'V';
    }
    for j in 0..grid[0].len() {
        visibility_grid[Pos::new(0, j as i64)] = 'V';
        visibility_grid[Pos::new(grid.len() as i64 - 1, j as i64)] = 'V';
    }

    for i in 1..grid.len() - 1 {
        for j in 1..grid[0].len() - 1 {
            let tree = grid[i][j];
            // check left visibility
            let mut visible_left = true;
            for k in 0..j {
                if grid[i][k] >= tree {
                    visible_left = false;
                    break;
                }
            }

            // check right visibility
            let mut visible_right = true;
            for k in j + 1..grid[0].len() {
                if grid[i][k] >= tree {
                    visible_right = false;
                    break;
                }
            }
            //check top visibility
            let mut visible_top = true;
            for k in 0..i {
                if grid[k][j] >= tree {
                    visible_top = false;
                    break;
                }
            }
            //check bottom visibility
            let mut visible_bottom = true;
            for k in i + 1..grid.len() {
                if grid[k][j] >= tree {
                    visible_bottom = false;
                    break;
                }
            }
            if visible_left || visible_right || visible_top || visible_bottom {
                visible_trees += 1;
                visibility_grid[Pos::new(i as i64, j as i64)] = 'V';
            }
        }
    }

    debug!("visibility_grid:\n{}", visibility_grid.render(|&c| c));

    Some(visible_trees)
}

fn scenic_score(grid: &Vec<Vec<u8>>, i: usize, j: usize) -> u64 {
    let tree = grid[i][j];

    let mut left_score = 0;
    for x in (0..j).rev() {
        left_score += 1;
        if grid[i][x] >= tree {
            break;
        }
    }
    let mut right_score = 0;
    for x in j + 1..grid[0].len() {
        right_score += 1;
        if grid[i][x] >= tree {
            break;
        }
    }
    let mut top_score = 0;
    for x in (0..i).rev() {
        top_score += 1;
        if grid[x][j] >= tree {
            break;
        }
    }
    let mut bottom_score = 0;
    for x in i + 1..grid.len() {
        bottom_score += 1;
        if grid[x][j] >= tree {
            break;
        }
    }
    let score = left_score * right_score * top_score * bottom_score;
    score
}

fn part2(_input: &str) -> Option<u64> {
    let grid = _input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| c.to_digit(10).unwrap() as u8)
                .collect::<Vec<u8>>()
        })
        .collect::<Vec<Vec<u8>>>();

    let mut best_score = 0;
    for i in 0..grid.len() {
        for j in 0..grid[0].len() {
            let score = scenic_score(&grid, i, j);
            if score > best_score {
                best_score = score;
            }
        }
    }
    Some(best_score)
}
