//! Systèmes d'équations linéaires : pivot de Gauss (Gauss-Jordan) en `f64`.
//!
//! ```ignore
//! // x + y = 3 et x - y = 1
//! let a = vec![vec![1.0, 1.0], vec![1.0, -1.0]];
//! let values = solve_linear(&a, &[3.0, 1.0])?;   // [Some(2.0), Some(1.0)]
//! ```

/// Tolérance pour dire qu'un nombre à virgule vaut 0.
const EPS: f64 = 1e-9;

/// Pivot de Gauss-Jordan sur une matrice augmentée (les `unknowns` premières
/// colonnes sont les coefficients, les suivantes les seconds membres).
///
/// Pour chaque colonne, on prend comme pivot le plus grand nombre parmi les lignes
/// pas encore utilisées, on divise sa ligne pour que le pivot vaille 1, puis on
/// retire cette ligne de toutes les autres pour mettre des 0 dans la colonne.
///
/// Renvoie, pour chaque colonne, la ligne de son pivot, ou `None` si la colonne
/// n'en a pas (inconnue libre).
pub fn gauss_jordan(matrix: &mut [Vec<f64>], unknowns: usize) -> Vec<Option<usize>> {
    let mut pivot_row = vec![None; unknowns];
    let mut row = 0;
    for col in 0..unknowns {
        if row == matrix.len() {
            break;
        }
        // Le plus grand nombre de la colonne, pour limiter les erreurs d'arrondi.
        let best = (row..matrix.len())
            .max_by(|&a, &b| matrix[a][col].abs().total_cmp(&matrix[b][col].abs()))
            .unwrap();
        if matrix[best][col].abs() < EPS {
            continue;
        }
        matrix.swap(row, best);

        let pivot = matrix[row][col];
        for value in matrix[row].iter_mut() {
            *value /= pivot;
        }

        let pivot_line = matrix[row].clone();
        for (r, line) in matrix.iter_mut().enumerate() {
            let factor = line[col];
            // Sauter les lignes qui ont déjà 0 rend le calcul rapide sur les
            // systèmes creux (peu de coefficients par ligne).
            if r == row || factor.abs() < EPS {
                continue;
            }
            for (value, p) in line.iter_mut().zip(&pivot_line) {
                *value -= factor * p;
            }
        }

        pivot_row[col] = Some(row);
        row += 1;
    }
    pivot_row
}

/// Résout `a · x = b` : une ligne de `a` par équation, une colonne par inconnue.
///
/// - `None` si le système est impossible (équations contradictoires) ;
/// - sinon une valeur par inconnue : `Some(v)` si elle est fixée, `None` si elle
///   dépend d'inconnues libres (système avec moins d'équations utiles que d'inconnues).
pub fn solve_linear(a: &[Vec<f64>], b: &[f64]) -> Option<Vec<Option<f64>>> {
    let unknowns = a.first().map_or(0, |row| row.len());
    let mut matrix: Vec<Vec<f64>> = a
        .iter()
        .zip(b)
        .map(|(row, &rhs)| {
            let mut line = row.clone();
            line.push(rhs);
            line
        })
        .collect();
    let pivot_row = gauss_jordan(&mut matrix, unknowns);

    // Une ligne sans plus aucun coefficient mais avec un second membre non nul
    // dit « 0 = 5 » : le système est impossible.
    let impossible = matrix
        .iter()
        .any(|line| line[..unknowns].iter().all(|v| v.abs() < EPS) && line[unknowns].abs() > EPS);
    if impossible {
        return None;
    }

    let values = (0..unknowns)
        .map(|col| {
            let line = &matrix[pivot_row[col]?];
            let alone = (0..unknowns).all(|c| c == col || line[c].abs() < EPS);
            alone.then_some(line[unknowns])
        })
        .collect();
    Some(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique_solution() {
        // x + y = 3, x - y = 1  →  x = 2, y = 1
        let a = vec![vec![1.0, 1.0], vec![1.0, -1.0]];
        assert_eq!(
            solve_linear(&a, &[3.0, 1.0]),
            Some(vec![Some(2.0), Some(1.0)])
        );
    }

    #[test]
    fn partly_free() {
        // x = 4, y + z = 1 : x est fixé, y et z dépendent l'un de l'autre
        let a = vec![vec![1.0, 0.0, 0.0], vec![0.0, 1.0, 1.0]];
        assert_eq!(
            solve_linear(&a, &[4.0, 1.0]),
            Some(vec![Some(4.0), None, None])
        );
    }

    #[test]
    fn impossible() {
        // x + y = 1 et x + y = 2
        let a = vec![vec![1.0, 1.0], vec![1.0, 1.0]];
        assert_eq!(solve_linear(&a, &[1.0, 2.0]), None);
    }
}
