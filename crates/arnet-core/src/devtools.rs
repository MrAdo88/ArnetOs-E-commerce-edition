//! Developer Edition: overzicht van de werkplek (Fase 8, B32). Alleen lezen: welke ontwikkeltools er
//! staan (met versie), de projecten in ~/Projecten met hun git-stand en of de lokale databases draaien.
//! Er wordt niets gestart, gestopt of veranderd.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

/// Map met projecten (staat in de persoonlijke map van elke nieuwe gebruiker).
pub const PROJECTS_DIR: &str = "Projecten";
const MAX_PROJECTS: usize = 20;

/// (id, naam, programma, argumenten)
const TOOLS: [(&str, &str, &str, &[&str]); 9] = [
    ("git", "Git", "git", &["--version"]),
    ("codium", "VSCodium", "codium", &["--version"]),
    ("podman", "Podman", "podman", &["--version"]),
    ("node", "Node.js", "node", &["--version"]),
    ("python", "Python", "python3", &["--version"]),
    ("rust", "Rust", "rustc", &["--version"]),
    ("go", "Go", "go", &["version"]),
    ("java", "Java", "java", &["-version"]),
    ("psql", "PostgreSQL", "psql", &["--version"]),
];

/// (id, naam, systemd-dienst, standaardpoort)
const DATABASES: [(&str, &str, &str, u16); 3] = [
    ("postgresql", "PostgreSQL", "postgresql", 5432),
    ("mariadb", "MariaDB (MySQL)", "mariadb", 3306),
    ("redis", "Redis", "redis-server", 6379),
];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tool {
    pub id: String,
    pub name: String,
    /// None = niet geïnstalleerd
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Project {
    pub name: String,
    pub path: String,
    /// Huidige branch (None = geen git-project of losse commit)
    pub branch: Option<String>,
    /// Aantal gewijzigde of nieuwe bestanden (None = geen git-project)
    pub changes: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Database {
    pub id: String,
    pub name: String,
    pub installed: bool,
    pub active: bool,
    pub port: u16,
    /// Commando om hem te starten (de gebruiker voert dat zelf uit)
    pub start: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DevOverview {
    pub tools: Vec<Tool>,
    pub projects_dir: String,
    pub projects: Vec<Project>,
    pub databases: Vec<Database>,
}

/// Draait een programma met een tijdslimiet; geeft stdout+stderr terug, of None als het niet bestaat,
/// mislukt of te lang duurt.
pub(crate) fn run(program: &str, args: &[&str], dir: Option<&Path>, timeout: Duration) -> Option<String> {
    let mut cmd = crate::proces::stil(program);
    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    let mut child = cmd.spawn().ok()?;
    let end = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let out = child.wait_with_output().ok()?;
    if !out.status.success() {
        return None;
    }
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    Some(text)
}

/// Eerste versienummer in de uitvoer, bijv. "git version 2.47.3" → "2.47.3", "v20.19.2" → "20.19.2",
/// "go version go1.24.4 linux/amd64" → "1.24.4", "openjdk version \"21.0.8\"" → "21.0.8".
pub fn parse_version(output: &str) -> Option<String> {
    output.split(|c: char| c.is_whitespace() || c == '"' || c == ',').find_map(|word| {
        let w = word.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        let v: String = w.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
        let v = v.trim_end_matches('.');
        (v.contains('.') && v.starts_with(|c: char| c.is_ascii_digit())).then(|| v.to_string())
    })
}

pub fn tools() -> Vec<Tool> {
    TOOLS
        .iter()
        .map(|(id, name, program, args)| Tool {
            id: id.to_string(),
            name: name.to_string(),
            version: run(program, args, None, Duration::from_secs(5)).and_then(|o| parse_version(&o)),
        })
        .collect()
}

/// Branch uit .git/HEAD, zonder git te starten.
fn branch(repo: &Path) -> Option<String> {
    let head = std::fs::read_to_string(repo.join(".git/HEAD")).ok()?;
    head.trim().strip_prefix("ref: refs/heads/").map(str::to_string)
}

/// De projecten in `dir` (submappen), nieuwste eerst; van git-projecten ook branch en wijzigingen.
pub fn projects(dir: &Path) -> Vec<Project> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut dirs: Vec<(std::time::SystemTime, PathBuf)> = entries
        .flatten()
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .map(|e| (e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), e.path()))
        .collect();
    dirs.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    dirs.into_iter()
        .take(MAX_PROJECTS)
        .map(|(_, path)| {
            let is_git = path.join(".git").exists();
            let changes = is_git
                .then(|| run("git", &["status", "--porcelain"], Some(&path), Duration::from_secs(5)))
                .flatten()
                .map(|o| o.lines().filter(|l| !l.trim().is_empty()).count() as u32);
            Project {
                name: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
                path: path.to_string_lossy().into_owned(),
                branch: if is_git { branch(&path) } else { None },
                changes,
            }
        })
        .collect()
}

fn unit_installed(unit: &str) -> bool {
    ["/usr/lib/systemd/system", "/lib/systemd/system", "/etc/systemd/system"]
        .iter()
        .any(|d| Path::new(d).join(format!("{unit}.service")).exists())
}

pub fn databases() -> Vec<Database> {
    DATABASES
        .iter()
        .map(|(id, name, unit, port)| {
            let installed = unit_installed(unit);
            let active = installed
                && run("systemctl", &["is-active", "--quiet", unit], None, Duration::from_secs(3)).is_some();
            Database {
                id: id.to_string(),
                name: name.to_string(),
                installed,
                active,
                port: *port,
                start: format!("sudo systemctl start {unit}"),
            }
        })
        .collect()
}

pub fn projects_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(PROJECTS_DIR))
}

pub fn overview() -> DevOverview {
    let dir = projects_dir().unwrap_or_else(|| PathBuf::from(PROJECTS_DIR));
    DevOverview {
        tools: tools(),
        projects_dir: dir.to_string_lossy().into_owned(),
        projects: projects(&dir),
        databases: databases(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_versions_of_common_tools() {
        assert_eq!(parse_version("git version 2.47.3\n").as_deref(), Some("2.47.3"));
        assert_eq!(parse_version("v20.19.2\n").as_deref(), Some("20.19.2"));
        assert_eq!(parse_version("Python 3.13.5").as_deref(), Some("3.13.5"));
        assert_eq!(parse_version("rustc 1.85.0 (4d91de4e4 2025-02-17) (built from a source tarball)").as_deref(), Some("1.85.0"));
        assert_eq!(parse_version("go version go1.24.4 linux/amd64").as_deref(), Some("1.24.4"));
        assert_eq!(parse_version("openjdk version \"21.0.8\" 2025-07-15\nOpenJDK Runtime").as_deref(), Some("21.0.8"));
        assert_eq!(parse_version("podman version 5.4.2").as_deref(), Some("5.4.2"));
        assert_eq!(parse_version("1.140.06880\nabc123\nx64").as_deref(), Some("1.140.06880"));
        assert_eq!(parse_version("psql (PostgreSQL) 17.6 (Debian 17.6-0+deb13u1)").as_deref(), Some("17.6"));
        assert_eq!(parse_version("geen versie hier"), None);
    }

    #[test]
    fn missing_program_has_no_version() {
        assert_eq!(run("bestaat-echt-niet-arnet", &[], None, Duration::from_secs(1)), None);
        assert_eq!(tools().len(), TOOLS.len());
    }

    #[test]
    fn slow_program_is_stopped() {
        let start = Instant::now();
        assert_eq!(run("sleep", &["10"], None, Duration::from_millis(200)), None);
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn lists_projects_with_git_state() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("webshop-api");
        std::fs::create_dir(&repo).unwrap();
        let git = |args: &[&str]| {
            let ok = crate::proces::stil("git").args(args).current_dir(&repo).output().unwrap().status.success();
            assert!(ok, "git {args:?}");
        };
        git(&["init", "-q", "-b", "hoofd"]);
        std::fs::write(repo.join("a.txt"), "1").unwrap();
        std::fs::write(repo.join("b.txt"), "2").unwrap();
        std::fs::create_dir(dir.path().join("notities")).unwrap();
        std::fs::create_dir(dir.path().join(".verborgen")).unwrap();
        std::fs::write(dir.path().join("los-bestand.txt"), "x").unwrap();

        let mut list = projects(dir.path());
        list.sort_by(|a, b| a.name.cmp(&b.name));
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "notities");
        assert_eq!((list[0].branch.clone(), list[0].changes), (None, None));
        assert_eq!(list[1].name, "webshop-api");
        assert_eq!(list[1].branch.as_deref(), Some("hoofd"));
        assert_eq!(list[1].changes, Some(2));
    }

    #[test]
    fn missing_projects_dir_is_empty() {
        assert!(projects(Path::new("/bestaat/niet")).is_empty());
    }

    #[test]
    fn databases_have_a_start_command() {
        let dbs = databases();
        assert_eq!(dbs.len(), 3);
        for d in &dbs {
            assert!(d.start.starts_with("sudo systemctl start "));
            assert!(d.installed || !d.active);
        }
    }
}
