//! Arithmétique qui revient chaque année : PGCD/PPCM, restes chinois, aire de polygone.

use crate::grid::Pos;

pub fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

/// PPCM. Classique : plusieurs cycles indépendants, quand se synchronisent-ils ?
pub fn lcm(a: i64, b: i64) -> i64 {
    if a == 0 || b == 0 {
        0
    } else {
        (a / gcd(a, b) * b).abs()
    }
}

pub fn lcm_all(values: impl IntoIterator<Item = i64>) -> i64 {
    values.into_iter().fold(1, lcm)
}

/// Bézout : renvoie `(g, x, y)` tel que `a*x + b*y = g = pgcd(a, b)`.
pub fn ext_gcd(a: i64, b: i64) -> (i64, i64, i64) {
    if b == 0 {
        (a, 1, 0)
    } else {
        let (g, x, y) = ext_gcd(b, a.rem_euclid(b));
        (g, y, x - a.div_euclid(b) * y)
    }
}

/// Inverse de `a` modulo `m`, s'il existe.
pub fn mod_inv(a: i64, m: i64) -> Option<i64> {
    let (g, x, _) = ext_gcd(a.rem_euclid(m), m);
    (g == 1).then(|| x.rem_euclid(m))
}

/// `base^exp mod m` (exponentiation rapide).
pub fn mod_pow(base: i64, mut exp: u64, m: i64) -> i64 {
    let m = m as i128;
    let mut b = (base as i128).rem_euclid(m);
    let mut r = 1 % m;
    while exp > 0 {
        if exp & 1 == 1 {
            r = r * b % m;
        }
        b = b * b % m;
        exp >>= 1;
    }
    r as i64
}

/// Théorème des restes chinois : trouve `x` tel que `x ≡ r (mod m)` pour chaque
/// paire `(r, m)`. Renvoie `(x, M)` avec `M` le PPCM des modules, ou `None` si
/// le système est incohérent. Les modules n'ont pas besoin d'être premiers entre eux.
pub fn crt(pairs: &[(i64, i64)]) -> Option<(i64, i64)> {
    let (mut x, mut m) = (0i128, 1i128);
    for &(r, mi) in pairs {
        let (r, mi) = (r as i128, mi as i128);
        let (g, p, _) = ext_gcd(m as i64, mi as i64);
        let g = g as i128;
        if (r - x) % g != 0 {
            return None;
        }
        let step = mi / g;
        let k = ((r - x) / g % step * p as i128).rem_euclid(step);
        x += m * k;
        m *= step;
        x = x.rem_euclid(m);
    }
    Some((x as i64, m as i64))
}

/// Aire d'un polygone à partir de ses sommets dans l'ordre (formule du lacet).
pub fn polygon_area(vertices: &[Pos]) -> i64 {
    let n = vertices.len();
    let twice: i64 = (0..n)
        .map(|i| {
            let (a, b) = (vertices[i], vertices[(i + 1) % n]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    twice.abs() / 2
}

/// Longueur du contour (nombre de cases du bord) d'un polygone à côtés droits.
pub fn polygon_perimeter(vertices: &[Pos]) -> i64 {
    let n = vertices.len();
    (0..n)
        .map(|i| vertices[i].manhattan(vertices[(i + 1) % n]))
        .sum()
}

/// Théorème de Pick : nombre de points entiers strictement à l'intérieur.
/// Pour compter les cases d'une boucle tracée sur une grille *bord compris* :
/// `pick_interior(aire, perimetre) + perimetre`.
pub fn pick_interior(area: i64, boundary: i64) -> i64 {
    area - boundary / 2 + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic() {
        assert_eq!(gcd(12, 18), 6);
        assert_eq!(lcm_all([4, 6, 10]), 60);
        assert_eq!(mod_inv(3, 7), Some(5));
        assert_eq!(mod_pow(2, 10, 1000), 24);
    }

    #[test]
    fn chinese_remainder() {
        // AoC 2020 jour 13 (exemple) : 1068781
        let buses = [(7, 0), (13, 1), (59, 4), (31, 6), (19, 7)];
        let pairs: Vec<_> = buses
            .iter()
            .map(|&(id, off)| ((-off as i64).rem_euclid(id), id))
            .collect();
        assert_eq!(crt(&pairs).map(|r| r.0), Some(1068781));
        assert_eq!(crt(&[(1, 4), (2, 6)]), None);
    }

    #[test]
    fn polygon() {
        // carré de 0 à 2 : 9 cases au total, dont 8 sur le bord
        let sq = [
            Pos::new(0, 0),
            Pos::new(2, 0),
            Pos::new(2, 2),
            Pos::new(0, 2),
        ];
        let (a, b) = (polygon_area(&sq), polygon_perimeter(&sq));
        assert_eq!((a, b), (4, 8));
        assert_eq!(pick_interior(a, b) + b, 9);
    }
}
