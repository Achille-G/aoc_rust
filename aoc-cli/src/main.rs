//! `cargo aoc` : créer un jour, télécharger input/exemple, lancer, tester, soumettre.

use clap::{Args, Parser, Subcommand};
use std::error::Error;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{env, fs};

type R<T> = Result<T, Box<dyn Error>>;

const BASE_URL: &str = "https://adventofcode.com";
const DEFAULT_USER_AGENT: &str = "aoc-rust-workspace (cargo aoc)";

#[derive(Parser)]
#[command(name = "cargo aoc", about = "Outils Advent of Code en Rust")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Args, Clone, Copy)]
struct DayArgs {
    /// Jour (1 à 25)
    #[arg(value_parser = clap::value_parser!(u8).range(1..=25))]
    day: u8,
    /// Année (défaut : $AOC_YEAR, sinon la dernière édition)
    #[arg(short, long)]
    year: Option<u16>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Crée le dossier du jour depuis le template et télécharge input + exemple
    New {
        #[command(flatten)]
        d: DayArgs,
    },
    /// Télécharge l'input et extrait l'exemple de l'énoncé
    Download {
        #[command(flatten)]
        d: DayArgs,
        /// Écrase input.txt et example.txt s'ils existent déjà
        #[arg(short, long)]
        force: bool,
    },
    /// Compile et lance un jour (en release par défaut)
    Run {
        #[command(flatten)]
        d: DayArgs,
        /// Utilise example.txt (ou exampleN.txt avec `-e N`)
        #[arg(short, long, num_args = 0..=1, default_missing_value = "1")]
        example: Option<u8>,
        /// Ne lance qu'une partie
        #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=2))]
        part: Option<u8>,
        /// Fichier d'entrée personnalisé
        #[arg(short, long)]
        file: Option<PathBuf>,
        /// Compile en debug (plus rapide à compiler, détecte les overflows)
        #[arg(short, long)]
        debug: bool,
    },
    /// Soumet une réponse (calculée sur input.txt si elle n'est pas fournie)
    Submit {
        #[command(flatten)]
        d: DayArgs,
        /// Partie (1 ou 2)
        #[arg(value_parser = clap::value_parser!(u8).range(1..=2))]
        part: u8,
        /// Réponse à envoyer (sinon lance la solution)
        answer: Option<String>,
        /// Ne demande pas de confirmation
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Clone, Copy)]
struct Day {
    year: u16,
    day: u8,
}

impl From<DayArgs> for Day {
    fn from(a: DayArgs) -> Self {
        Day {
            year: a.year.unwrap_or_else(default_year),
            day: a.day,
        }
    }
}

impl Day {
    fn dir(self) -> PathBuf {
        root()
            .join(format!("aoc_{}", self.year))
            .join(format!("day{:02}", self.day))
    }
    fn package(self) -> String {
        format!("aoc{}_day{:02}", self.year, self.day)
    }
    fn url(self) -> String {
        format!("{BASE_URL}/{}/day/{}", self.year, self.day)
    }
    fn ensure_exists(self) -> R<()> {
        if self.dir().join("Cargo.toml").exists() {
            Ok(())
        } else {
            Err(format!(
                "{} n'existe pas, lance d'abord `cargo aoc new {} -y {}`",
                self.dir().display(),
                self.day,
                self.year
            )
            .into())
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let res = match cli.cmd {
        Cmd::New { d } => cmd_new(d.into()),
        Cmd::Download { d, force } => {
            let d: Day = d.into();
            d.ensure_exists().and_then(|_| cmd_download(d, force))
        }
        Cmd::Run {
            d,
            example,
            part,
            file,
            debug,
        } => cmd_run(d.into(), example, part, file, debug),
        Cmd::Submit {
            d,
            part,
            answer,
            yes,
        } => cmd_submit(d.into(), part, answer, yes),
    };
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("\x1b[31merreur :\x1b[0m {e}");
            ExitCode::FAILURE
        }
    }
}

// ---------------------------------------------------------------- chemins & config

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn cargo() -> Command {
    let mut c = Command::new(env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    c.arg("--color=always");
    c
}

/// $AOC_YEAR, sinon l'édition la plus récente (les puzzles sortent à minuit heure de New York).
fn default_year() -> u16 {
    if let Some(y) = env::var("AOC_YEAR")
        .ok()
        .and_then(|y| y.trim().parse().ok())
    {
        return y;
    }
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
        - 5 * 3600;
    let (y, m) = civil_from_days(secs.div_euclid(86_400));
    if m == 12 { y } else { y - 1 }
}

/// Convertit un nombre de jours depuis 1970-01-01 en (année, mois). Algorithme de H. Hinnant.
fn civil_from_days(days: i64) -> (u16, u8) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y as u16, m as u8)
}

/// Cookie de session : $AOC_SESSION, sinon le fichier `.aoc-session` à la racine.
fn session() -> Option<String> {
    env::var("AOC_SESSION")
        .ok()
        .or_else(|| fs::read_to_string(root().join(".aoc-session")).ok())
        .map(|s| s.trim().trim_start_matches("session=").to_string())
        .filter(|s| !s.is_empty() && s != "COLLE_TON_COOKIE_ICI")
}

fn require_session() -> R<String> {
    session().ok_or_else(|| {
        "aucun cookie de session. Mets la valeur du cookie `session` de adventofcode.com \
         dans le fichier .aoc-session (ou la variable AOC_SESSION)"
            .into()
    })
}

fn non_empty(p: &Path) -> bool {
    fs::metadata(p).is_ok_and(|m| m.len() > 0)
}

// ---------------------------------------------------------------- commandes

fn cmd_new(d: Day) -> R<()> {
    let dir = d.dir();
    if dir.join("Cargo.toml").exists() {
        println!("{} existe déjà, je ne touche pas au code.", dir.display());
    } else {
        fs::create_dir_all(dir.join("src"))?;
        fs::write(dir.join("Cargo.toml"), template_cargo(d))?;
        fs::write(dir.join("src/main.rs"), template_main(d))?;
        println!("✔ créé {}", dir.display());
    }
    register_member(d)?;
    for f in ["input.txt", "example.txt"] {
        if !dir.join(f).exists() {
            fs::write(dir.join(f), "")?;
        }
    }

    if session().is_some() {
        if let Err(e) = cmd_download(d, false) {
            eprintln!("\x1b[33mtéléchargement impossible :\x1b[0m {e}");
        }
    } else {
        println!(
            "ℹ pas de cookie de session (.aoc-session) : colle l'input et l'exemple à la main."
        );
    }

    println!();
    println!("  énoncé  : {}", d.url());
    println!("  code    : {}", dir.join("src/main.rs").display());
    println!("  exemple : cargo aoc run {} -e", d.day);
    println!("  input   : cargo aoc run {}", d.day);
    Ok(())
}

/// Ajoute le jour à `members` dans le Cargo.toml racine (cargo n'accepte pas
/// un glob qui ne correspond à aucun dossier, d'où une liste explicite).
fn register_member(d: Day) -> R<()> {
    let path = root().join("Cargo.toml");
    let manifest = fs::read_to_string(&path)?;
    let entry = format!("\"aoc_{}/day{:02}\"", d.year, d.day);
    let updated = add_member(&manifest, &entry)
        .ok_or("bloc `members = [ ... ]` introuvable dans le Cargo.toml racine")?;
    if updated != manifest {
        fs::write(&path, updated)?;
        println!("✔ ajouté {entry} aux membres du workspace");
    }
    Ok(())
}

fn add_member(manifest: &str, entry: &str) -> Option<String> {
    let start = manifest.find("members = [")?;
    let end = start + manifest[start..].find(']')?;
    if manifest[start..end].contains(entry) {
        return Some(manifest.to_string());
    }
    // Insère avant le `]`, en gardant le format une entrée par ligne.
    let insert_at = manifest[..end].rfind('\n').map_or(end, |i| i + 1);
    Some(format!(
        "{}    {entry},\n{}",
        &manifest[..insert_at],
        &manifest[insert_at..]
    ))
}

fn cmd_download(d: Day, force: bool) -> R<()> {
    let session = require_session()?;
    let dir = d.dir();

    let input = dir.join("input.txt");
    if !force && non_empty(&input) {
        println!("· input.txt déjà présent (--force pour le retélécharger)");
    } else {
        let body = http_get(&format!("{}/input", d.url()), &session)?;
        fs::write(&input, body)?;
        println!("✔ input.txt téléchargé");
    }

    let example = dir.join("example.txt");
    if !force && non_empty(&example) {
        println!("· example.txt déjà présent");
    } else {
        let html = http_get(&d.url(), &session)?;
        match extract_example(&html) {
            Some(ex) => {
                fs::write(&example, ex)?;
                println!("✔ example.txt extrait de l'énoncé (premier bloc de code, à vérifier)");
            }
            None => println!("⚠ pas d'exemple trouvé dans l'énoncé, colle-le dans example.txt"),
        }
    }
    Ok(())
}

fn cmd_run(
    d: Day,
    example: Option<u8>,
    part: Option<u8>,
    file: Option<PathBuf>,
    debug: bool,
) -> R<()> {
    d.ensure_exists()?;
    let mut cmd = cargo();
    cmd.arg("run")
        .arg("-q")
        .arg("--manifest-path")
        .arg(root().join("Cargo.toml"));
    cmd.args(["-p", &d.package()]);
    if !debug {
        cmd.arg("--release");
    }
    cmd.arg("--");
    if let Some(n) = example {
        cmd.arg(if n <= 1 {
            "-e".to_string()
        } else {
            format!("-e{n}")
        });
    }
    if let Some(p) = part {
        cmd.args(["-p", &p.to_string()]);
    }
    if let Some(f) = file {
        // Un chemin relatif au dossier courant est rendu absolu ; sinon le binaire
        // le cherchera dans le dossier du jour.
        cmd.arg(if f.exists() { f.canonicalize()? } else { f });
    }
    status(cmd)
}

fn cmd_submit(d: Day, part: u8, answer: Option<String>, yes: bool) -> R<()> {
    d.ensure_exists()?;
    let session = require_session()?;

    let answer = match answer {
        Some(a) => a,
        None => {
            println!("calcul de la partie {part} sur input.txt…");
            let out = cargo()
                .arg("run")
                .arg("-q")
                .arg("--release")
                .arg("--manifest-path")
                .arg(root().join("Cargo.toml"))
                .args(["-p", &d.package(), "--", "--raw", "-p", &part.to_string()])
                .stderr(Stdio::inherit())
                .output()?;
            if !out.status.success() {
                return Err("la solution n'a pas produit de réponse".into());
            }
            String::from_utf8(out.stdout)?.trim().to_string()
        }
    };
    if answer.is_empty() {
        return Err("réponse vide".into());
    }

    if !yes {
        print!(
            "Envoyer « {answer} » pour {} jour {} partie {part} ? [o/N] ",
            d.year, d.day
        );
        io::stdout().flush()?;
        let mut line = String::new();
        io::stdin().read_line(&mut line)?;
        if !matches!(
            line.trim().to_lowercase().as_str(),
            "o" | "oui" | "y" | "yes"
        ) {
            println!("annulé");
            return Ok(());
        }
    }

    let html = http_post_answer(&format!("{}/answer", d.url()), &session, part, &answer)?;
    let msg = extract_tag(&html, "article")
        .map(|a| decode_html(&strip_tags(&a)))
        .unwrap_or(html);
    let msg = msg.split_whitespace().collect::<Vec<_>>().join(" ");
    let color = if msg.contains("That's the right answer") {
        "32"
    } else if msg.contains("too recently")
        || msg.contains("don't seem to be solving the right level")
    {
        "33"
    } else {
        "31"
    };
    println!("\x1b[{color}m{msg}\x1b[0m");
    Ok(())
}

fn status(mut cmd: Command) -> R<()> {
    let st = cmd.status()?;
    if st.success() {
        Ok(())
    } else {
        Err(format!("la commande a échoué ({st})").into())
    }
}

// ---------------------------------------------------------------- HTTP

fn user_agent() -> String {
    env::var("AOC_USER_AGENT").unwrap_or_else(|_| DEFAULT_USER_AGENT.into())
}

fn http_error(url: &str, e: ureq::Error) -> Box<dyn Error> {
    match e {
        ureq::Error::Status(code, resp) => {
            let body = resp.into_string().unwrap_or_default();
            let hint = match code {
                400 | 500 => " (cookie de session invalide ou expiré ?)",
                404 => " (puzzle pas encore disponible ?)",
                _ => "",
            };
            format!("HTTP {code} sur {url}{hint}\n{}", body.trim()).into()
        }
        e => e.into(),
    }
}

fn http_get(url: &str, session: &str) -> R<String> {
    ureq::get(url)
        .set("Cookie", &format!("session={session}"))
        .set("User-Agent", &user_agent())
        .call()
        .map_err(|e| http_error(url, e))?
        .into_string()
        .map_err(Into::into)
}

fn http_post_answer(url: &str, session: &str, part: u8, answer: &str) -> R<String> {
    ureq::post(url)
        .set("Cookie", &format!("session={session}"))
        .set("User-Agent", &user_agent())
        .send_form(&[("level", &part.to_string()), ("answer", answer)])
        .map_err(|e| http_error(url, e))?
        .into_string()
        .map_err(Into::into)
}

// ---------------------------------------------------------------- HTML

fn extract_tag(html: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let start = html.find(&open)?;
    let start = start + html[start..].find('>')? + 1;
    let end = start + html[start..].find(&format!("</{tag}>"))?;
    Some(html[start..end].to_string())
}

/// Premier bloc `<pre><code>` de l'énoncé : c'est presque toujours l'exemple.
fn extract_example(html: &str) -> Option<String> {
    let start = html.find("<pre><code>")? + "<pre><code>".len();
    let end = start + html[start..].find("</code></pre>")?;
    Some(decode_html(&strip_tags(&html[start..end])))
}

fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

fn decode_html(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

// ---------------------------------------------------------------- templates

fn template_cargo(d: Day) -> String {
    format!(
        r#"[package]
name = "{}"
version = "0.1.0"
edition.workspace = true

[dependencies]
aoc.workspace = true
# Ajoute ici les crates utiles pour ce jour, ex. : itertools = "0.14"
"#,
        d.package()
    )
}

fn template_main(d: Day) -> String {
    format!(
        r#"// Advent of Code {year}, jour {day}
// {url}

#[allow(unused_imports)]
use aoc::prelude::*;

aoc::main!(part1, part2);

fn part1(_input: &str) -> Option<u64> {{
    None
}}

fn part2(_input: &str) -> Option<u64> {{
    None
}}

"#,
        year = d.year,
        day = d.day,
        url = d.url()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_extraction() {
        let html = "<p>x</p><pre><code>1 &lt; 2\n<em>a</em> &amp; b\n</code></pre><pre><code>no</code></pre>";
        assert_eq!(extract_example(html).unwrap(), "1 < 2\na & b\n");
    }

    #[test]
    fn members() {
        let m = "members = [\n    \"aoc-cli\",\n]\nx = 1\n";
        let once = add_member(m, "\"aoc_2022/day01\"").unwrap();
        assert_eq!(
            once,
            "members = [\n    \"aoc-cli\",\n    \"aoc_2022/day01\",\n]\nx = 1\n"
        );
        assert_eq!(add_member(&once, "\"aoc_2022/day01\"").unwrap(), once);
    }

    #[test]
    fn dates() {
        assert_eq!(civil_from_days(0), (1970, 1));
        assert_eq!(civil_from_days(20_788), (2026, 12)); // 2026-12-01
        assert_eq!(civil_from_days(20_787), (2026, 11));
    }
}
