//! Runner commun à tous les jours.
//!
//! Dans `src/main.rs` d'un jour :
//!
//! ```ignore
//! aoc::main!(part1, part2);
//!
//! fn part1(input: &str) -> Option<u64> { ... }
//! fn part2(input: &str) -> Option<u64> { ... }
//! ```
//!
//! Arguments acceptés par le binaire d'un jour :
//! - `-e` / `--example` : utilise `example.txt` (`-e2` pour `example2.txt`, etc.)
//! - `-p N` / `--part N` : ne lance que la partie N
//! - `--raw` : n'affiche que la réponse (utilisé par `cargo aoc submit`)
//! - `<fichier>` : n'importe quel fichier (relatif au dossier du jour ou au dossier courant)

pub mod cycle;
pub mod dsu;
pub mod grid;
pub mod hash;
pub mod helpers;
pub mod linalg;
pub mod math;
pub mod search;

/// Tout ce qui sert souvent, en un import : `use aoc::prelude::*;`
pub mod prelude {
    pub use crate::cycle::{find_cycle, nth_state};
    pub use crate::debug;
    pub use crate::dsu::Dsu;
    pub use crate::grid::{Grid, Pos};
    pub use crate::hash::{FxHashMap, FxHashSet};
    pub use crate::helpers::{grid, ints, show, show_with};
    pub use crate::linalg::{gauss_jordan, solve_linear};
    pub use crate::math::*;
    pub use crate::search::{astar, bfs, bfs_all, components, dijkstra, dijkstra_all};
    pub use std::cmp::{Ordering, Reverse};
    pub use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
}

use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::process::exit;
use std::time::{Duration, Instant};

/// Génère la fonction `main` du jour.
#[macro_export]
macro_rules! main {
    ($part1:path, $part2:path) => {
        fn main() {
            $crate::run(env!("CARGO_MANIFEST_DIR"), $part1, $part2);
        }
    };
}

/// Comme `println!`, mais seulement en build debug (`cargo aoc run N -d`).
/// En release (le défaut, et `submit`), le code est retiré à la compilation :
/// aucun affichage et aucun coût. Écrit sur stderr pour ne pas gêner `--raw`.
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        if cfg!(debug_assertions) {
            eprintln!($($arg)*);
        }
    };
}

/// Lit un fichier et retire les retours à la ligne finaux.
pub fn load(path: &Path) -> std::io::Result<String> {
    let s = std::fs::read_to_string(path)?;
    Ok(s.trim_end_matches(['\n', '\r']).to_string())
}

pub fn example_file(n: u8) -> String {
    if n <= 1 {
        "example.txt".into()
    } else {
        format!("example{n}.txt")
    }
}

struct Args {
    file: PathBuf,
    part: Option<u8>,
    raw: bool,
}

fn usage(msg: &str) -> ! {
    eprintln!("erreur : {msg}");
    eprintln!("usage : [-e|-eN|--example] [-p|--part 1|2] [--raw] [fichier]");
    exit(64);
}

fn parse_args(day_dir: &Path) -> Args {
    let mut file = None;
    let mut part = None;
    let mut raw = false;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "-e" | "--example" => file = Some(day_dir.join(example_file(1))),
            "-p" | "--part" => {
                let p = it.next().unwrap_or_else(|| usage("--part attend 1 ou 2"));
                part = match p.as_str() {
                    "1" => Some(1),
                    "2" => Some(2),
                    _ => usage("--part attend 1 ou 2"),
                };
            }
            "--raw" => raw = true,
            s if s.starts_with("-e") && s[2..].parse::<u8>().is_ok() => {
                file = Some(day_dir.join(example_file(s[2..].parse().unwrap())));
            }
            s if s.starts_with('-') => usage(&format!("option inconnue {s}")),
            s => {
                let p = PathBuf::from(s);
                let in_day = day_dir.join(&p);
                file = Some(if p.is_relative() && in_day.exists() {
                    in_day
                } else {
                    p
                });
            }
        }
    }
    Args {
        file: file.unwrap_or_else(|| day_dir.join("input.txt")),
        part,
        raw,
    }
}

fn timed<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let r = f();
    (r, start.elapsed())
}

pub fn run<A: Display, B: Display>(
    day_dir: &str,
    part1: impl Fn(&str) -> Option<A>,
    part2: impl Fn(&str) -> Option<B>,
) {
    let dir = Path::new(day_dir);
    let args = parse_args(dir);

    let input = match load(&args.file) {
        Ok(s) if !s.is_empty() => s,
        Ok(_) => {
            eprintln!("{} est vide.", args.file.display());
            eprintln!("Colle le contenu dedans, ou lance `cargo aoc download <jour>`.");
            exit(1);
        }
        Err(e) => {
            eprintln!("impossible de lire {} : {e}", args.file.display());
            exit(1);
        }
    };

    if args.raw {
        let answer = match args.part.unwrap_or(1) {
            1 => part1(&input).map(|a| a.to_string()),
            _ => part2(&input).map(|a| a.to_string()),
        };
        match answer {
            Some(a) => println!("{a}"),
            None => {
                eprintln!("partie non résolue (la fonction renvoie None)");
                exit(2);
            }
        }
        return;
    }

    let label = |p: &Path| {
        p.file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let year = dir.parent().map(label).unwrap_or_default();
    println!("🎄 {}/{} · {}", year, label(dir), label(&args.file));

    if args.part != Some(2) {
        let (r, t) = timed(|| part1(&input).map(|a| a.to_string()));
        print_result(1, r, t);
    }
    if args.part != Some(1) {
        let (r, t) = timed(|| part2(&input).map(|a| a.to_string()));
        print_result(2, r, t);
    }
}

fn print_result(part: u8, answer: Option<String>, t: Duration) {
    match answer {
        Some(a) if a.contains('\n') => println!("Part {part} ({t:.2?}) :\n{a}"),
        Some(a) => println!("Part {part} : {a:<20} ({t:.2?})"),
        None => println!("Part {part} : (non résolu)"),
    }
}
