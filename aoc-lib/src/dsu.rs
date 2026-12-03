//! Union-Find (Disjoint Set Union) : regrouper des éléments au fil de l'eau
//! (« relie les boîtes les plus proches jusqu'à n'avoir qu'un seul circuit »).
//! Les éléments sont des indices `0..n` : numérote tes objets avant.

#[derive(Clone, Debug)]
pub struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
    groups: usize,
}

impl Dsu {
    pub fn new(n: usize) -> Self {
        Dsu {
            parent: (0..n).collect(),
            size: vec![1; n],
            groups: n,
        }
    }

    /// Représentant du groupe de `x`.
    pub fn find(&mut self, x: usize) -> usize {
        let mut root = x;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        let mut cur = x;
        while self.parent[cur] != root {
            let next = self.parent[cur];
            self.parent[cur] = root;
            cur = next;
        }
        root
    }

    /// Fusionne les groupes de `a` et `b`. Renvoie `false` s'ils étaient déjà ensemble.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut a, mut b) = (self.find(a), self.find(b));
        if a == b {
            return false;
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        self.size[a] += self.size[b];
        self.groups -= 1;
        true
    }

    pub fn same(&mut self, a: usize, b: usize) -> bool {
        self.find(a) == self.find(b)
    }

    /// Taille du groupe contenant `x`.
    pub fn size_of(&mut self, x: usize) -> usize {
        let r = self.find(x);
        self.size[r]
    }

    /// Nombre de groupes distincts.
    pub fn groups(&self) -> usize {
        self.groups
    }

    /// Tailles de tous les groupes.
    pub fn group_sizes(&mut self) -> Vec<usize> {
        let roots: Vec<usize> = (0..self.parent.len())
            .filter(|&i| self.find(i) == i)
            .collect();
        roots.into_iter().map(|i| self.size[i]).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unions() {
        let mut d = Dsu::new(5);
        assert!(d.union(0, 1));
        assert!(d.union(3, 4));
        assert!(!d.union(1, 0));
        assert!(d.same(3, 4) && !d.same(0, 3));
        assert_eq!(d.groups(), 3);
        assert_eq!(d.size_of(1), 2);
        let mut sizes = d.group_sizes();
        sizes.sort();
        assert_eq!(sizes, vec![1, 2, 2]);
    }
}
