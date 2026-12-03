//! Petits utilitaires qui reviennent dans presque tous les puzzles.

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
