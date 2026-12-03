//! Petits utilitaires qui reviennent dans presque tous les puzzles.

use std::fmt::Display;
use std::str::FromStr;

/// Extrait tous les entiers (signés) d'un texte, quel que soit le format.
///
/// `ints::<i64>("x=-3, y=12")` → `[-3, 12]`
pub fn ints<T: FromStr>(s: &str) -> Vec<T> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let neg = bytes[i] == b'-' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit);
        if bytes[i].is_ascii_digit() || neg {
            let start = i;
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let tok = &s[start..i];
            // Pour un type non signé, "-5" est lu comme 5.
            if let Some(v) = tok
                .parse()
                .ok()
                .or_else(|| tok.trim_start_matches('-').parse().ok())
            {
                out.push(v);
            }
        } else {
            i += 1;
        }
    }
    out
}

/// Transforme l'input en grille d'octets : `grid[ligne][colonne]`.
pub fn grid(s: &str) -> Vec<Vec<u8>> {
    s.lines().map(|l| l.as_bytes().to_vec()).collect()
}

/// Texte lisible d'une grille de caractères, une ligne par rangée.
/// Marche avec `Vec<Vec<u8>>` (ce que renvoie `grid`), `Vec<&str>`, `Vec<String>`...
///
/// ```ignore
/// debug!("{}", show(&g));
/// ```
pub fn show<R: AsRef<[u8]>>(rows: &[R]) -> String {
    let mut out = String::new();
    for row in rows {
        out += &String::from_utf8_lossy(row.as_ref());
        out.push('\n');
    }
    out
}

/// Texte lisible d'une grille `Vec<Vec<T>>` dont on veut voir les valeurs
/// (chiffres, distances, booléens...), chaque case transformée par `f`.
/// Les colonnes sont alignées si une case fait plus d'un caractère.
///
/// ```ignore
/// debug!("{}", show_with(&heights, |&h| h));
/// debug!("{}", show_with(&seen, |&b| if b { '#' } else { '.' }));
/// ```
pub fn show_with<T, D: Display>(rows: &[Vec<T>], f: impl Fn(&T) -> D) -> String {
    align(rows.iter().map(|row| row.iter().map(&f)))
}

/// Met en forme des rangées de valeurs : une ligne par rangée, colonnes alignées.
pub(crate) fn align<D: Display>(rows: impl Iterator<Item = impl Iterator<Item = D>>) -> String {
    let texts: Vec<Vec<String>> = rows.map(|r| r.map(|v| v.to_string()).collect()).collect();
    let width = texts
        .iter()
        .flatten()
        .map(|s| s.chars().count())
        .max()
        .unwrap_or(0);
    let separator = if width > 1 { " " } else { "" };
    let mut out = String::new();
    for row in &texts {
        let line: Vec<String> = row.iter().map(|s| format!("{s:>width$}")).collect();
        out += &line.join(separator);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints_signed_and_unsigned() {
        assert_eq!(ints::<i64>("x=-3, y=12 a-b 7"), vec![-3, 12, 7]);
        assert_eq!(ints::<u32>("1-2"), vec![1, 2]);
    }

    #[test]
    fn grid_rows() {
        assert_eq!(grid("ab\ncd"), vec![b"ab".to_vec(), b"cd".to_vec()]);
    }
}
