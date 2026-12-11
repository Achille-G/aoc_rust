// Advent of Code 2026, jour 7
// https://adventofcode.com/2026/day/7

use aoc::prelude::*;

aoc::main!(part1, part2);

enum Instruction {
    At(Pos),
    From(Pos, String),
    Between(String, String),
}

fn parse_pos(text: &str) -> Pos {
    let (x, y) = text.split_once(',').unwrap();
    Pos::new(x.parse().unwrap(), y.parse().unwrap())
}

fn parse_input(input: &str) -> Vec<(String, Instruction)> {
    let mut instructions = Vec::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let (name, rest) = line.split_once(" is ").unwrap();
        let instruction = if let Some(pos) = rest.strip_prefix("at ") {
            Instruction::At(parse_pos(pos))
        } else if let Some(others) = rest.strip_prefix("between ") {
            let (a, b) = others.split_once(" and ").unwrap();
            Instruction::Between(a.to_string(), b.to_string())
        } else {
            let (offset, origin) = rest.split_once(" from ").unwrap();
            Instruction::From(parse_pos(offset), origin.to_string())
        };
        instructions.push((name.to_string(), instruction));
    }
    instructions
}

fn locate(instructions: &[(String, Instruction)], target: &str) -> Option<Pos> {
    let mut positions: HashMap<&str, Pos> = HashMap::new();
    loop {
        if let Some(&pos) = positions.get(target) {
            return Some(pos);
        }
        let mut learned = false;
        for (name, instruction) in instructions {
            if positions.contains_key(name.as_str()) {
                continue;
            }
            let found = match instruction {
                Instruction::At(pos) => Some(*pos),
                Instruction::From(offset, origin) => {
                    positions.get(origin.as_str()).map(|&o| o + *offset)
                }
                Instruction::Between(a, b) => {
                    match (positions.get(a.as_str()), positions.get(b.as_str())) {
                        (Some(&pa), Some(&pb)) => {
                            Some(Pos::new((pa.x + pb.x) / 2, (pa.y + pb.y) / 2))
                        }
                        _ => None,
                    }
                }
            };
            if let Some(pos) = found {
                positions.insert(name, pos);
                learned = true;
            }
        }
        if !learned {
            return None;
        }
    }
}

fn part1(input: &str) -> Option<String> {
    let instructions = parse_input(input);
    let shovel = locate(&instructions, "SHOVEL")?;
    Some(format!("{},{}", shovel.x, shovel.y))
}

struct Equations<'a> {
    matrix: Vec<Vec<f64>>,
    rhs_x: Vec<f64>,
    rhs_y: Vec<f64>,
    columns: HashMap<&'a str, usize>,
}

fn build_equations(instructions: &[(String, Instruction)]) -> Equations<'_> {
    let mut columns: HashMap<&str, usize> = HashMap::new();
    for (name, instruction) in instructions {
        let mut names = vec![name.as_str()];
        match instruction {
            Instruction::At(_) => {}
            Instruction::From(_, origin) => names.push(origin),
            Instruction::Between(a, b) => names.extend([a.as_str(), b.as_str()]),
        }
        for n in names {
            let next = columns.len();
            columns.entry(n).or_insert(next);
        }
    }

    let mut equations = Equations {
        matrix: Vec::new(),
        rhs_x: Vec::new(),
        rhs_y: Vec::new(),
        columns,
    };
    let columns = &equations.columns;
    for (name, instruction) in instructions {
        let mut row = vec![0.0; columns.len()];
        row[columns[name.as_str()]] = 1.0;
        let rhs = match instruction {
            Instruction::At(pos) => *pos,
            Instruction::From(offset, origin) => {
                row[columns[origin.as_str()]] -= 1.0;
                *offset
            }
            Instruction::Between(a, b) => {
                row[columns[name.as_str()]] = 2.0;
                row[columns[a.as_str()]] -= 1.0;
                row[columns[b.as_str()]] -= 1.0;
                Pos::ORIGIN
            }
        };
        equations.matrix.push(row);
        equations.rhs_x.push(rhs.x as f64);
        equations.rhs_y.push(rhs.y as f64);
    }
    equations
}

fn solve(instructions: &[(String, Instruction)], target: &str) -> Option<Pos> {
    let equations = build_equations(instructions);
    let col = *equations.columns.get(target)?;
    let x = solve_linear(&equations.matrix, &equations.rhs_x)?[col]?;
    let y = solve_linear(&equations.matrix, &equations.rhs_y)?[col]?;
    Some(Pos::new(x.round() as i64, y.round() as i64))
}

fn part2(input: &str) -> Option<String> {
    let instructions = parse_input(input);
    let x = solve(&instructions, "X")?;
    Some(format!("{},{}", x.x, x.y))
}
