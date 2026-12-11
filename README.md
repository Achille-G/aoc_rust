# Advent of Code en Rust

Workspace Cargo avec une crate par jour. Seul le jour que tu lances est compilé.

```
.
├── .cargo/config.toml     # alias `cargo aoc` + année par défaut (AOC_YEAR)
├── Cargo.toml             # workspace (les jours sont ajoutés par `cargo aoc new`)
├── aoc-cli/               # l'outil `cargo aoc`
├── aoc-lib/               # crate `aoc` : runner, chrono, helpers
└── aoc_2022/
    └── day01/
        ├── Cargo.toml     # dépendances propres au jour
        ├── src/main.rs    # part1 / part2
        ├── example.txt    # extrait automatiquement de l'énoncé
        └── input.txt      # ton input (ignoré par git)
```

## Mise en place (une fois)

1. Connecte-toi sur https://adventofcode.com, ouvre les outils dev du navigateur,
   onglet *Application / Stockage* → *Cookies*, et copie la valeur du cookie `session`.
2. Colle-la dans un fichier `.aoc-session` à la racine (ignoré par git),
   ou exporte `AOC_SESSION=...`.
3. Choisis l'année dans `.cargo/config.toml` (`AOC_YEAR`), ou passe `-y 2026` à chaque commande.
4. Optionnel : AoC demande que les outils automatisés s'identifient. Mets un contact dans
   `AOC_USER_AGENT` (ex. `export AOC_USER_AGENT="github.com/toi/aoc par toi@exemple.com"`).

## Utilisation

```sh
cargo aoc new 5              # crée aoc_<année>/day05, télécharge input + exemple
cargo aoc run 5 -e           # lance sur example.txt
cargo aoc run 5 -e 2         # lance sur example2.txt
cargo aoc run 5              # lance sur input.txt (release)
cargo aoc run 5 -p 2         # seulement la partie 2
cargo aoc run 5 -d           # build debug (détecte les overflows)
cargo aoc run 5 -f autre.txt # n'importe quel fichier
cargo aoc submit 5 1         # calcule la partie 1 sur input.txt et la soumet (avec confirmation)
cargo aoc submit 5 2 1234    # soumet une réponse précise
cargo aoc download 5 --force # retélécharge input + exemple
cargo aoc new 1 -y 2023      # autre année
```

Les commandes marchent depuis n'importe quel sous-dossier du projet.
Sans `cargo aoc`, c'est du Cargo classique : `cargo run --release -p aoc2022_day05 -- -e`.

## Écrire une solution

```rust
aoc::main!(part1, part2);

fn part1(input: &str) -> Option<u64> {
    Some(input.lines().count() as u64)
}

fn part2(_input: &str) -> Option<u64> {
    None // affiché « (non résolu) »
}
```

- Le type de retour est libre tant qu'il implémente `Display` (`Option<i64>`, `Option<String>`, ...).
  Pour une réponse comme `12,22`, renvoie `Some(format!("{},{}", p.x, p.y))` dans un `Option<String>`.
- L'input est lu sans les retours à la ligne finaux.
- Pour une crate externe (itertools, regex, ...), ajoute-la dans le `Cargo.toml` du jour.
- Pour afficher un état intermédiaire, utilise `debug!(...)` (même syntaxe que `println!`) :
  il écrit sur stderr avec `cargo aoc run N -d` et disparaît complètement en release.

### Une deuxième version dans le même jour

Pour garder ta solution et une version plus rapide à côté, ajoute `src/bin/optimal.rs`
(avec son propre `aoc::main!`) et indique le binaire principal dans le `Cargo.toml` du jour :

```toml
[package]
name = "aoc2026_day10"
default-run = "aoc2026_day10"   # `cargo aoc run 10` lance toujours main.rs
```

```sh
cargo run --release -p aoc2026_day10 --bin optimal                 # sur input.txt
cargo run --release -p aoc2026_day10 --bin optimal -- example.txt   # sur un autre fichier
```

## Helpers (`use aoc::prelude::*;`, déjà dans le template)

| Besoin | Outil |
|---|---|
| Extraire les nombres d'un texte | `ints::<i64>(s)` |
| Grille brute `Vec<Vec<u8>>` | `grid(input)` (`g[ligne][colonne]`) |
| Grille de caractères | `Grid::parse(input)`, `g[pos]`, `g.get(pos)` (None hors bords), `g.find(&b'S')`, `g.find_all(&b'#')`, `g.neighbors4(p)`, `g.positions()`, `g.iter()` (position, valeur), `g.rows()`, `rotate_right`, `flip`, `transpose`, `println!("{g}")` |
| Grille d'autre chose (nombres, booléens...) | `Grid::new(largeur, hauteur, valeur)`, `g.map(\|c\| ...)`, `g.contains(p)`, `g.get_mut(p)` |
| Afficher une grille lisible | `g.render(\|v\| ...)` (colonnes alignées), `show(&lignes)`, `show_with(&lignes, \|v\| ...)`, à passer à `debug!` |
| Positions / directions | `Pos::new(x, y)`, `Pos::UP`, `DIRS4`, `DIRS8`, `turn_left/right`, `manhattan`, `Pos::from_dir_char(b'^')`, `+ - * k` |
| Plus court chemin sans poids | `bfs(start, voisins, but)`, `bfs_all(start, voisins)` |
| Plus court chemin pondéré | `dijkstra(départs, voisins_avec_coût, but)`, `dijkstra_all` |
| Plus court chemin guidé par une estimation | `astar(départs, voisins_avec_coût, estimation, but)` |
| Zones / régions | `components(noeuds, voisins)` |
| Regrouper au fil de l'eau | `Dsu::new(n)`, `union`, `find`, `same`, `size_of`, `groups`, `group_sizes` |
| « Après 1 milliard d'itérations » | `nth_state(état, n, step)`, `find_cycle` |
| Cycles qui se synchronisent | `gcd`, `lcm`, `lcm_all` |
| Congruences | `crt(&[(reste, module)])`, `mod_inv`, `mod_pow`, `ext_gcd` |
| Système d'équations linéaires | `solve_linear(&a, &b)` (Some(v) par inconnue fixée, None si libre), `gauss_jordan` |
| Aire d'une boucle tracée | `polygon_area`, `polygon_perimeter`, `pick_interior` |
| HashMap rapide | `FxHashMap::default()`, `FxHashSet::default()` |

Les nœuds des parcours peuvent être de n'importe quel type hashable : une `Pos`,
un `(Pos, Pos)` position + direction, un état complet... Exemple :

```rust
let g = Grid::parse(input);
let (start, end) = (g.find(&b'S')?, g.find(&b'E')?);
let (_, steps) = bfs(
    start,
    |&p| g.neighbors4(p).filter(|&q| g[q] != b'#').collect::<Vec<_>>(),
    |&p| p == end,
)?;
```

## Notes

- L'exemple extrait est le premier bloc de code de l'énoncé : vérifie-le, c'est parfois
  un autre bloc. Si la partie 2 a un exemple différent, mets-le dans `example2.txt`
  et lance `cargo aoc run N -e 2`.
- L'input n'est téléchargé qu'une fois (pas de requêtes répétées vers le site).
- Ne publie pas tes `input.txt` : AoC le demande explicitement, d'où le `.gitignore`.
