// Advent of Code 2022, jour 7
// https://adventofcode.com/2022/day/7

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

struct File {
    name: String,
    size: u64,
}

struct Directory {
    name: String,
    files: Vec<File>,
    directories: Vec<usize>,
    parent: Option<usize>,
    size: Option<u64>,
}

impl Directory {
    fn new(name: &str, parent: Option<usize>) -> Self {
        Self {
            name: name.to_string(),
            files: Vec::new(),
            directories: Vec::new(),
            parent,
            size: None,
        }
    }
}

struct FileSystem {
    directories: Vec<Directory>,
    current: usize,
}

impl FileSystem {
    fn new() -> Self {
        Self {
            directories: vec![Directory::new("/", None)],
            current: 0,
        }
    }

    fn add_directory(&mut self, name: &str) -> usize {
        for &id in &self.directories[self.current].directories {
            if self.directories[id].name == name {
                return id;
            }
        }

        let id = self.directories.len();
        self.directories.push(Directory::new(name, Some(self.current)));
        self.directories[self.current].directories.push(id);

        id
    }

    fn add_file(&mut self, name: &str, size: u64) {
        let files = &mut self.directories[self.current].files;

        if !files.iter().any(|file| file.name == name) {
            files.push(File {
                name: name.to_string(),
                size,
            });
        }
    }

    fn cd(&mut self, name: &str) {
        match name {
            "/" => {
                self.current = 0;
            }

            ".." => {
                if let Some(parent) =
                    self.directories[self.current].parent
                {
                    self.current = parent;
                }
            }

            name => {
                self.current = self.add_directory(name);
            }
        }
    }

    fn compute_size(&mut self, id: usize) -> u64 {
        if let Some(size) = self.directories[id].size {
            return size;
        }

        let mut size: u64 = self.directories[id]
            .files
            .iter()
            .map(|file| file.size)
            .sum();

        for i in 0..self.directories[id].directories.len() {
            let child_id = self.directories[id].directories[i];

            size += self.compute_size(child_id);
        }

        self.directories[id].size = Some(size);

        size
    }

    fn parse(&mut self, input: &str) {
        for line in input.lines() {
            if let Some(name) = line.strip_prefix("$ cd ") {
                self.cd(name);
            } else if let Some(name) = line.strip_prefix("dir ") {
                self.add_directory(name);
            } else if let Some((size_str, name)) = line.split_once(' ') {
                if let Ok(size) = size_str.parse::<u64>() {
                    self.add_file(name, size);
                }
            }
        }
    }
}

fn part1(_input: &str) -> Option<u64> {
    let mut fs = FileSystem::new();

    fs.parse(_input);

    fs.compute_size(0);

    let total: u64 = fs.directories
        .iter()
        .filter_map(|dir| dir.size)
        .filter(|&size| size <= 100_000)
        .sum();

    Some(total)
}


fn part2(_input: &str) -> Option<u64> {
    let total_disk_space = 70_000_000;
    let required_space = 30_000_000;
    let mut fs = FileSystem::new();

    fs.parse(_input);

    fs.compute_size(0);
    let used_space = fs.directories[0].size.unwrap_or(0);
    let unused_space = total_disk_space - used_space;
    let candidates: Vec<u64> = fs.directories
        .iter()
        .filter_map(|dir| dir.size)
        .filter(|&size| unused_space + size >= required_space)
        .collect();
    Some(*candidates.iter().min()?)
}

