//! Positions, directions et grilles 2D.
//!
//! Convention : `x` = colonne (vers la droite), `y` = ligne (vers le bas),
//! comme dans l'input. `Pos::UP` vaut donc `(0, -1)`.

use std::fmt;
use std::ops::{Add, AddAssign, Index, IndexMut, Mul, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Pos {
    pub x: i64,
    pub y: i64,
}

impl Pos {
    pub const fn new(x: i64, y: i64) -> Self {
        Pos { x, y }
    }

    pub const ORIGIN: Pos = Pos::new(0, 0);
    pub const UP: Pos = Pos::new(0, -1);
    pub const DOWN: Pos = Pos::new(0, 1);
    pub const LEFT: Pos = Pos::new(-1, 0);
    pub const RIGHT: Pos = Pos::new(1, 0);

    /// Les 4 directions, dans le sens horaire en partant du haut.
    pub const DIRS4: [Pos; 4] = [Pos::UP, Pos::RIGHT, Pos::DOWN, Pos::LEFT];

    /// Les 8 directions (diagonales comprises), sens horaire en partant du haut.
    pub const DIRS8: [Pos; 8] = [
        Pos::new(0, -1),
        Pos::new(1, -1),
        Pos::new(1, 0),
        Pos::new(1, 1),
        Pos::new(0, 1),
        Pos::new(-1, 1),
        Pos::new(-1, 0),
        Pos::new(-1, -1),
    ];

    /// Rotation de 90° dans le sens horaire (UP → RIGHT).
    pub const fn turn_right(self) -> Pos {
        Pos::new(-self.y, self.x)
    }

    /// Rotation de 90° dans le sens antihoraire (UP → LEFT).
    pub const fn turn_left(self) -> Pos {
        Pos::new(self.y, -self.x)
    }

    pub const fn manhattan(self, other: Pos) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    pub fn neighbors4(self) -> impl Iterator<Item = Pos> {
        Pos::DIRS4.into_iter().map(move |d| self + d)
    }

    pub fn neighbors8(self) -> impl Iterator<Item = Pos> {
        Pos::DIRS8.into_iter().map(move |d| self + d)
    }

    /// Direction depuis un caractère : `^ v < >`, `U D L R` ou `N S W E`.
    pub fn from_dir_char(c: u8) -> Option<Pos> {
        match c {
            b'^' | b'U' | b'N' => Some(Pos::UP),
            b'v' | b'D' | b'S' => Some(Pos::DOWN),
            b'<' | b'L' | b'W' => Some(Pos::LEFT),
            b'>' | b'R' | b'E' => Some(Pos::RIGHT),
            _ => None,
        }
    }
}

impl fmt::Display for Pos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Add for Pos {
    type Output = Pos;
    fn add(self, o: Pos) -> Pos {
        Pos::new(self.x + o.x, self.y + o.y)
    }
}

impl Sub for Pos {
    type Output = Pos;
    fn sub(self, o: Pos) -> Pos {
        Pos::new(self.x - o.x, self.y - o.y)
    }
}

impl AddAssign for Pos {
    fn add_assign(&mut self, o: Pos) {
        *self = *self + o;
    }
}

impl SubAssign for Pos {
    fn sub_assign(&mut self, o: Pos) {
        *self = *self - o;
    }
}

impl Mul<i64> for Pos {
    type Output = Pos;
    fn mul(self, k: i64) -> Pos {
        Pos::new(self.x * k, self.y * k)
    }
}

impl Neg for Pos {
    type Output = Pos;
    fn neg(self) -> Pos {
        Pos::new(-self.x, -self.y)
    }
}

/// Grille rectangulaire stockée à plat (ligne par ligne).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    pub width: i64,
    pub height: i64,
    pub cells: Vec<T>,
}

impl Grid<u8> {
    /// Parse un input en grille de caractères (octets).
    pub fn parse(input: &str) -> Self {
        let lines: Vec<&[u8]> = input
            .lines()
            .map(|l| l.trim_end_matches('\r').as_bytes())
            .collect();
        let width = lines.first().map_or(0, |l| l.len());
        assert!(
            lines.iter().all(|l| l.len() == width),
            "toutes les lignes doivent avoir la même largeur"
        );
        Grid {
            width: width as i64,
            height: lines.len() as i64,
            cells: lines.concat(),
        }
    }
}

impl<T> Grid<T> {
    pub fn new(width: i64, height: i64, fill: T) -> Self
    where
        T: Clone,
    {
        Grid {
            width,
            height,
            cells: vec![fill; (width * height) as usize],
        }
    }

    pub fn contains(&self, p: Pos) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.width && p.y < self.height
    }

    fn idx(&self, p: Pos) -> usize {
        (p.y * self.width + p.x) as usize
    }

    /// `None` si la position est hors de la grille.
    pub fn get(&self, p: Pos) -> Option<&T> {
        self.contains(p).then(|| &self.cells[self.idx(p)])
    }

    pub fn get_mut(&mut self, p: Pos) -> Option<&mut T> {
        if self.contains(p) {
            let i = self.idx(p);
            Some(&mut self.cells[i])
        } else {
            None
        }
    }

    /// Toutes les positions, ligne par ligne.
    pub fn positions(&self) -> impl Iterator<Item = Pos> + use<T> {
        let (w, h) = (self.width, self.height);
        (0..h).flat_map(move |y| (0..w).map(move |x| Pos::new(x, y)))
    }

    /// `(position, valeur)` pour chaque case.
    pub fn iter(&self) -> impl Iterator<Item = (Pos, &T)> {
        self.positions().zip(self.cells.iter())
    }

    /// Première position contenant `value` (ex. le `S` de départ).
    pub fn find(&self, value: &T) -> Option<Pos>
    where
        T: PartialEq,
    {
        self.iter().find(|(_, v)| *v == value).map(|(p, _)| p)
    }

    /// Toutes les positions contenant `value`.
    pub fn find_all<'a>(&'a self, value: &'a T) -> impl Iterator<Item = Pos> + 'a
    where
        T: PartialEq,
    {
        self.iter()
            .filter(move |(_, v)| *v == value)
            .map(|(p, _)| p)
    }

    /// Voisins orthogonaux qui sont dans la grille.
    pub fn neighbors4(&self, p: Pos) -> impl Iterator<Item = Pos> + '_ {
        p.neighbors4().filter(|&q| self.contains(q))
    }

    /// Voisins (diagonales comprises) qui sont dans la grille.
    pub fn neighbors8(&self, p: Pos) -> impl Iterator<Item = Pos> + '_ {
        p.neighbors8().filter(|&q| self.contains(q))
    }

    pub fn rows(&self) -> impl Iterator<Item = &[T]> {
        self.cells.chunks(self.width.max(1) as usize)
    }

    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            cells: self.cells.iter().map(f).collect(),
        }
    }

    /// Échange lignes et colonnes.
    pub fn transpose(&self) -> Grid<T>
    where
        T: Clone,
    {
        let mut cells = Vec::with_capacity(self.cells.len());
        for x in 0..self.width {
            for y in 0..self.height {
                cells.push(self[Pos::new(x, y)].clone());
            }
        }
        Grid {
            width: self.height,
            height: self.width,
            cells,
        }
    }

    /// Rotation de 90° dans le sens horaire.
    pub fn rotate_right(&self) -> Grid<T>
    where
        T: Clone,
    {
        let mut cells = Vec::with_capacity(self.cells.len());
        for x in 0..self.width {
            for y in (0..self.height).rev() {
                cells.push(self[Pos::new(x, y)].clone());
            }
        }
        Grid {
            width: self.height,
            height: self.width,
            cells,
        }
    }

    /// Miroir gauche-droite : la première colonne devient la dernière.
    /// Avec `rotate_right`, donne les 8 orientations possibles d'une grille.
    pub fn flip(&self) -> Grid<T>
    where
        T: Clone,
    {
        let mut cells = Vec::with_capacity(self.cells.len());
        for y in 0..self.height {
            for x in (0..self.width).rev() {
                cells.push(self[Pos::new(x, y)].clone());
            }
        }
        Grid {
            width: self.width,
            height: self.height,
            cells,
        }
    }

    /// Texte de la grille, une ligne par rangée, chaque case transformée par `f`.
    /// Si une case fait plus d'un caractère (des nombres par exemple), les colonnes
    /// sont alignées et séparées par un espace.
    ///
    /// ```ignore
    /// debug!("{}", visited.render(|&v| if v { '#' } else { '.' }));
    /// debug!("{}", distances.render(|&d| d));
    /// ```
    pub fn render<D: fmt::Display>(&self, f: impl Fn(&T) -> D) -> String {
        crate::helpers::align(
            self.cells
                .chunks(self.width.max(1) as usize)
                .map(|row| row.iter().map(&f)),
        )
    }
}

impl<T> Index<Pos> for Grid<T> {
    type Output = T;
    fn index(&self, p: Pos) -> &T {
        assert!(
            self.contains(p),
            "{p} hors de la grille {}x{}",
            self.width,
            self.height
        );
        &self.cells[self.idx(p)]
    }
}

impl<T> IndexMut<Pos> for Grid<T> {
    fn index_mut(&mut self, p: Pos) -> &mut T {
        assert!(
            self.contains(p),
            "{p} hors de la grille {}x{}",
            self.width,
            self.height
        );
        let i = self.idx(p);
        &mut self.cells[i]
    }
}

impl fmt::Display for Grid<u8> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.rows() {
            writeln!(f, "{}", String::from_utf8_lossy(row))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns() {
        assert_eq!(Pos::UP.turn_right(), Pos::RIGHT);
        assert_eq!(Pos::UP.turn_left(), Pos::LEFT);
        assert_eq!(Pos::RIGHT.turn_right(), Pos::DOWN);
    }

    #[test]
    fn grid_basics() {
        let g = Grid::parse("ab\ncd\nef");
        assert_eq!((g.width, g.height), (2, 3));
        assert_eq!(g[Pos::new(1, 2)], b'f');
        assert_eq!(g.get(Pos::new(2, 0)), None);
        assert_eq!(g.find(&b'd'), Some(Pos::new(1, 1)));
        assert_eq!(g.neighbors4(Pos::ORIGIN).count(), 2);
        assert_eq!(g.rotate_right().to_string(), "eca\nfdb\n");
        assert_eq!(g.transpose().to_string(), "ace\nbdf\n");
        assert_eq!(g.flip().to_string(), "ba\ndc\nfe\n");
    }
}
