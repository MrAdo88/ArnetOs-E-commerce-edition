//! Codekaart (ARIA Autonome ontwikkelaar, fase 4, B165): een overzicht per project van **definities**
//! (functies, typen, klassen …) en **afhankelijkheden** (imports), zodat een agent in een groot
//! project gericht zoekt in plaats van alles in de AI-opdracht te stoppen.
//!
//! - Talen: Rust, TypeScript/JavaScript, Python en Go, met eenvoudige regelpatronen (geen compiler):
//!   snel en zonder extra programma's, maar niet volmaakt (bijv. macro's en methoden binnen klassen
//!   in TS worden niet allemaal herkend). Dat staat eerlijk in de uitkomst.
//! - **Bijgewerkt bij elke vraag, alleen wat veranderde**: per bestand grootte en wijzigtijd; nieuwe,
//!   gewijzigde en verwijderde bestanden worden opnieuw gelezen, de rest komt uit de opgeslagen kaart
//!   (`<gegevensmap>/codekaart/*.json`).
//! - Zelfde grenzen als het projectgereedschap: geen sleutelbestanden, geen `node_modules`/`target`,
//!   geen symlinks, bestanden max. 512 KB; regels die op een sleutel lijken worden niet getoond.
//! - "Wie gebruikt X" zoekt het woord X in de code (hele woorden) en noemt de functie waarin het staat;
//!   dat is een benadering, geen volledige aanroepanalyse.

use crate::engineering::{is_secret_file, project_root, SKIP_DIRS};
use crate::geheugen::looks_secret;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const MAX_FILE: u64 = 512 * 1024;
const MAX_FILES: usize = 20_000;
const MAX_RESULTS: usize = 50;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sym {
    pub name: String,
    pub kind: String,
    pub line: usize,
    pub sig: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FileRec {
    pub size: u64,
    pub mtime: String,
    pub lang: String,
    pub symbols: Vec<Sym>,
    pub imports: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Index {
    pub files: BTreeMap<String, FileRec>,
    pub built: String,
}

#[derive(Debug, Default, PartialEq)]
pub struct Refresh {
    pub nieuw: usize,
    pub gewijzigd: usize,
    pub verwijderd: usize,
    pub ongewijzigd: usize,
}

impl Refresh {
    fn text(&self) -> String {
        format!("kaart bijgewerkt: {} nieuw, {} gewijzigd, {} verwijderd, {} ongewijzigd", self.nieuw, self.gewijzigd, self.verwijderd, self.ongewijzigd)
    }
}

fn re(p: &str) -> Regex {
    Regex::new(p).expect("vast patroon")
}

static RS_DEF: LazyLock<Regex> = LazyLock::new(|| re(r#"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:default\s+)?(?:async\s+)?(?:unsafe\s+)?(?:const\s+)?(?:extern\s+"[^"]*"\s+)?(fn|struct|enum|trait|mod|type|const|static|union)\s+([A-Za-z_][A-Za-z0-9_]*)"#));
static RS_IMPL: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*(?:unsafe\s+)?impl(?:<[^>]*>)?\s+(?:([A-Za-z_][\w:]*)(?:<[^>]*>)?\s+for\s+)?([A-Za-z_]\w*)"));
static RS_USE: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+([^;]+);"));
static RS_MOD: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_]\w*)\s*;"));
static TS_DEF: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*(?:export\s+)?(?:default\s+)?(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?(function\*?|class|interface|type|enum)\s+([A-Za-z_$][\w$]*)"));
static TS_ARROW: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*(?:export\s+)?(?:const|let|var)\s+([A-Za-z_$][\w$]*)\s*(?::[^=]+)?=\s*(?:async\s+)?(?:function\b|\([^)]*\)\s*(?::[^=]+)?=>|[A-Za-z_$][\w$]*\s*=>)"));
static TS_IMPORT: LazyLock<Regex> = LazyLock::new(|| re(r#"(?:from\s+|import\s+|require\(\s*)['"]([^'"]+)['"]"#));
static PY_DEF: LazyLock<Regex> = LazyLock::new(|| re(r"^(\s*)(?:async\s+)?(def|class)\s+([A-Za-z_]\w*)"));
static PY_IMPORT: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*(?:from\s+([\w.]+)\s+import|import\s+([\w.]+))"));
static GO_FUNC: LazyLock<Regex> = LazyLock::new(|| re(r"^func\s+(?:\([^)]*\)\s*)?([A-Za-z_]\w*)"));
static GO_TYPE: LazyLock<Regex> = LazyLock::new(|| re(r"^type\s+([A-Za-z_]\w*)\s+(struct|interface|func|\w+)"));
static GO_IMPORT: LazyLock<Regex> = LazyLock::new(|| re(r#"^\s*(?:import\s+)?(?:\w+\s+)?"([^"]+)"\s*$"#));

fn lang_of(path: &str) -> Option<&'static str> {
    let ext = path.rsplit('.').next()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "rs" => "rust",
        "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" => "ts",
        "py" => "python",
        "go" => "go",
        _ => return None,
    })
}

fn sig(line: &str) -> String {
    let l = line.trim().trim_end_matches('{').trim();
    if looks_secret(l) {
        return "(niet getoond)".into();
    }
    l.chars().take(160).collect()
}

/// Definities en imports van één bestand.
pub fn parse(lang: &str, text: &str) -> (Vec<Sym>, Vec<String>) {
    let mut syms = Vec::new();
    let mut imports = Vec::new();
    let mut in_block_comment = false;
    for (n, line) in text.lines().enumerate() {
        let t = line.trim_start();
        if in_block_comment {
            if t.contains("*/") {
                in_block_comment = false;
            }
            continue;
        }
        if t.starts_with("/*") && !t.contains("*/") {
            in_block_comment = true;
            continue;
        }
        if t.starts_with("//") || (lang == "python" && t.starts_with('#')) {
            continue;
        }
        let mut push = |name: &str, kind: &str| syms.push(Sym { name: name.to_string(), kind: kind.to_string(), line: n + 1, sig: sig(line) });
        match lang {
            "rust" => {
                if let Some(c) = RS_DEF.captures(line) {
                    push(&c[2], &c[1]);
                } else if let Some(c) = RS_IMPL.captures(line) {
                    push(&c[2], "impl");
                }
                if let Some(c) = RS_USE.captures(line) {
                    imports.push(c[1].split_whitespace().collect::<String>());
                }
                if let Some(c) = RS_MOD.captures(line) {
                    imports.push(format!("mod {}", &c[1]));
                }
            }
            "ts" => {
                if let Some(c) = TS_DEF.captures(line) {
                    push(&c[2], c[1].trim_end_matches('*'));
                } else if let Some(c) = TS_ARROW.captures(line) {
                    push(&c[1], "function");
                }
                for c in TS_IMPORT.captures_iter(line) {
                    imports.push(c[1].to_string());
                }
            }
            "python" => {
                if let Some(c) = PY_DEF.captures(line) {
                    let kind = if !c[1].is_empty() && &c[2] == "def" { "method" } else { &c[2] };
                    push(&c[3], kind);
                }
                if let Some(c) = PY_IMPORT.captures(line) {
                    imports.push(c.get(1).or(c.get(2)).map(|m| m.as_str().to_string()).unwrap_or_default());
                }
            }
            "go" => {
                if let Some(c) = GO_FUNC.captures(line) {
                    push(&c[1], "func");
                } else if let Some(c) = GO_TYPE.captures(line) {
                    push(&c[1], &c[2]);
                }
                if let Some(c) = GO_IMPORT.captures(line) {
                    imports.push(c[1].to_string());
                }
            }
            _ => {}
        }
    }
    (syms, imports)
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        if out.len() >= MAX_FILES {
            return;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let rel = e.path().strip_prefix(root).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
        if ft.is_dir() {
            if !SKIP_DIRS.contains(&name.as_str()) {
                walk(root, &e.path(), out);
            }
        } else if lang_of(&rel).is_some() && !is_secret_file(Path::new(&rel)) {
            out.push((rel, e.path()));
        }
    }
}

fn stamp(meta: &std::fs::Metadata) -> String {
    meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_nanos().to_string()).unwrap_or_default()
}

/// De kaart van `root` bijwerken (alleen wat veranderde) en opslaan in `cache`.
pub fn refresh(root: &Path, cache: &Path) -> Result<(Index, Refresh), String> {
    let mut idx: Index = std::fs::read_to_string(cache).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let mut found = Vec::new();
    walk(root, root, &mut found);
    let mut r = Refresh::default();
    let mut seen = BTreeSet::new();
    for (rel, path) in found {
        let Ok(meta) = std::fs::metadata(&path) else { continue };
        if meta.len() > MAX_FILE {
            continue;
        }
        seen.insert(rel.clone());
        let mtime = stamp(&meta);
        if idx.files.get(&rel).is_some_and(|f| f.size == meta.len() && f.mtime == mtime) {
            r.ongewijzigd += 1;
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let lang = lang_of(&rel).unwrap_or("");
        let (symbols, imports) = parse(lang, &text);
        if idx.files.insert(rel, FileRec { size: meta.len(), mtime, lang: lang.into(), symbols, imports }).is_some() {
            r.gewijzigd += 1;
        } else {
            r.nieuw += 1;
        }
    }
    let before = idx.files.len();
    idx.files.retain(|k, _| seen.contains(k));
    r.verwijderd = before - idx.files.len();
    if r.nieuw + r.gewijzigd + r.verwijderd > 0 || !cache.exists() {
        idx.built = crate::store::now();
        if let Some(dir) = cache.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("Map voor de codekaart niet te maken: {e}"))?;
        }
        std::fs::write(cache, serde_json::to_string(&idx).map_err(|e| e.to_string())?).map_err(|e| format!("Codekaart niet opgeslagen: {e}"))?;
    }
    Ok((idx, r))
}

/// Waar staat de definitie van `name`? Eerst exacte namen, dan namen die het bevatten.
pub fn find(idx: &Index, name: &str) -> Vec<(String, Sym)> {
    let n = name.trim();
    let lower = n.to_lowercase();
    let mut exact = Vec::new();
    let mut partial = Vec::new();
    for (file, rec) in &idx.files {
        for s in &rec.symbols {
            if s.name == n {
                exact.push((file.clone(), s.clone()));
            } else if s.name.to_lowercase().contains(&lower) {
                partial.push((file.clone(), s.clone()));
            }
        }
    }
    exact.extend(partial);
    exact.truncate(MAX_RESULTS);
    exact
}

/// De definitie waarbinnen regel `line` valt (de laatste definitie ervóór).
fn enclosing(rec: &FileRec, line: usize) -> Option<&Sym> {
    rec.symbols.iter().filter(|s| s.line <= line && s.kind != "mod").max_by_key(|s| s.line)
}

/// Waar wordt `name` gebruikt (hele woorden, niet de definitie zelf)? (bestand, regel, binnen welke definitie, regel tekst)
pub fn usages(root: &Path, idx: &Index, name: &str) -> Result<Vec<(String, usize, String, String)>, String> {
    let n = name.trim();
    if n.len() < 2 || !n.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$') {
        return Err("Geef de naam van één functie of type (letters, cijfers, _)".into());
    }
    let word = Regex::new(&format!(r"(^|[^\w$]){}([^\w$]|$)", regex::escape(n))).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for (file, rec) in &idx.files {
        let Ok(text) = std::fs::read_to_string(root.join(file)) else { continue };
        for (i, line) in text.lines().enumerate() {
            let ln = i + 1;
            if !word.is_match(line) || rec.symbols.iter().any(|s| s.line == ln && s.name == n) || looks_secret(line) {
                continue;
            }
            let t = line.trim_start();
            if t.starts_with("//") || t.starts_with('#') && rec.lang == "python" {
                continue;
            }
            let within = enclosing(rec, ln).map(|s| format!("{} {}", s.kind, s.name)).unwrap_or_else(|| "(bovenaan het bestand)".into());
            out.push((file.clone(), ln, within, line.trim().chars().take(160).collect()));
            if out.len() >= MAX_RESULTS {
                return Ok(out);
            }
        }
    }
    Ok(out)
}

/// Welke bestanden van het project noemt dit bestand in zijn imports? (beste benadering per taal)
pub fn depends_on(idx: &Index, file: &str) -> Vec<String> {
    let Some(rec) = idx.files.get(file) else { return Vec::new() };
    let dir = file.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    let join = |base: &str, rel: &str| -> String {
        let mut parts: Vec<&str> = if base.is_empty() { Vec::new() } else { base.split('/').collect() };
        for p in rel.split('/') {
            match p {
                "." | "" => {}
                ".." => {
                    parts.pop();
                }
                x => parts.push(x),
            }
        }
        parts.join("/")
    };
    let exists = |p: &str| idx.files.contains_key(p);
    let mut out = BTreeSet::new();
    for imp in &rec.imports {
        let candidates: Vec<String> = match rec.lang.as_str() {
            "ts" if imp.starts_with('.') => {
                let b = join(dir, imp);
                ["", ".ts", ".tsx", ".js", ".jsx", "/index.ts", "/index.tsx", "/index.js"].iter().map(|e| format!("{b}{e}")).collect()
            }
            "rust" => {
                // Crate-wortel: de map `src` boven dit bestand.
                let src = file.find("src/").map(|i| &file[..i + 3]).unwrap_or(dir);
                if let Some(m) = imp.strip_prefix("mod ") {
                    let here = if file.ends_with("mod.rs") || file.ends_with("lib.rs") || file.ends_with("main.rs") { dir.to_string() } else { file.trim_end_matches(".rs").to_string() };
                    vec![join(&here, &format!("{m}.rs")), join(&here, &format!("{m}/mod.rs"))]
                } else if let Some(rest) = imp.strip_prefix("crate::").or_else(|| imp.strip_prefix("super::")) {
                    let first = rest.split("::").next().unwrap_or("").trim_matches(|c| c == '{' || c == '}');
                    first.split(',').map(|x| x.trim()).filter(|x| !x.is_empty()).flat_map(|m| [join(src, &format!("{m}.rs")), join(src, &format!("{m}/mod.rs"))]).collect()
                } else {
                    Vec::new()
                }
            }
            "python" => {
                let p = imp.trim_start_matches('.').replace('.', "/");
                vec![format!("{p}.py"), format!("{p}/__init__.py"), join(dir, &format!("{p}.py"))]
            }
            _ => Vec::new(),
        };
        if let Some(c) = candidates.into_iter().find(|c| exists(c) && c != file) {
            out.insert(c);
        }
    }
    out.into_iter().collect()
}

fn cache_for(cache_dir: &Path, key: &str) -> PathBuf {
    let safe: String = key.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
    cache_dir.join(format!("{safe}.json"))
}

/// Welke map bedoelt de agent: het project in Projecten, of de werkkopie van deze opdracht?
pub struct Bron<'a> {
    pub projects: &'a Path,
    pub copies: &'a Path,
    pub cache_dir: &'a Path,
    pub root_id: i64,
}

impl Bron<'_> {
    fn open(&self, project: &str, kopie: bool) -> Result<(PathBuf, Index, Refresh), String> {
        let (root, key) = if kopie {
            let name = crate::werkkopie::copy_name(project, self.root_id);
            (project_root(self.copies, &name).map_err(|_| format!("Er is nog geen werkkopie van \"{}\"", project.trim()))?, format!("k-{name}"))
        } else {
            (project_root(self.projects, project)?, format!("p-{}", project.trim()))
        };
        let (idx, r) = refresh(&root, &cache_for(self.cache_dir, &key))?;
        Ok((root, idx, r))
    }

    pub fn find_text(&self, project: &str, kopie: bool, name: &str) -> Result<String, String> {
        if name.trim().chars().count() < 2 {
            return Err("Zoek op minstens 2 tekens".into());
        }
        let (_, idx, r) = self.open(project, kopie)?;
        let hits = find(&idx, name);
        if hits.is_empty() {
            return Ok(format!("Geen definitie gevonden voor \"{}\" ({})", name.trim(), r.text()));
        }
        Ok(format!("{} definitie(s) ({}):\n{}", hits.len(), r.text(), hits.iter().map(|(f, s)| format!("- {f}:{} {} {} — {}", s.line, s.kind, s.name, s.sig)).collect::<Vec<_>>().join("\n")))
    }

    pub fn usages_text(&self, project: &str, kopie: bool, name: &str) -> Result<String, String> {
        let (root, idx, r) = self.open(project, kopie)?;
        let u = usages(&root, &idx, name)?;
        if u.is_empty() {
            return Ok(format!("\"{}\" wordt nergens anders gebruikt ({})", name.trim(), r.text()));
        }
        Ok(format!(
            "{}\"{}\" gebruikt op {} plek(ken) (woordzoektocht, geen volledige aanroepanalyse; {}):\n{}",
            if u.len() >= MAX_RESULTS { "(eerste 50) " } else { "" },
            name.trim(),
            u.len(),
            r.text(),
            u.iter().map(|(f, l, w, t)| format!("- {f}:{l} in {w}: {t}")).collect::<Vec<_>>().join("\n")
        ))
    }

    pub fn file_text(&self, project: &str, kopie: bool, file: &str) -> Result<String, String> {
        let (_, idx, r) = self.open(project, kopie)?;
        let file = file.trim().trim_start_matches("./");
        let rec = idx.files.get(file).ok_or_else(|| format!("{file} staat niet in de codekaart (geen ondersteunde taal, te groot, of bestaat niet)"))?;
        let deps = depends_on(&idx, file);
        let users: Vec<&String> = idx.files.keys().filter(|f| depends_on(&idx, f).iter().any(|d| d == file)).collect();
        Ok(format!(
            "{file} ({}, {}):\nDefinities:\n{}\nHangt af van: {}\nGebruikt door: {}",
            rec.lang,
            r.text(),
            if rec.symbols.is_empty() { "(geen)".into() } else { rec.symbols.iter().map(|s| format!("- {}:{} {} {}", file, s.line, s.kind, s.name)).collect::<Vec<_>>().join("\n") },
            if deps.is_empty() { "(geen bestanden uit dit project)".into() } else { deps.join(", ") },
            if users.is_empty() { "(geen)".into() } else { users.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ") }
        ))
    }

    pub fn overview_text(&self, project: &str, kopie: bool) -> Result<String, String> {
        let (_, idx, r) = self.open(project, kopie)?;
        let mut langs: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        let mut names: BTreeMap<(&str, &str), BTreeSet<&str>> = BTreeMap::new();
        for (f, rec) in &idx.files {
            let e = langs.entry(&rec.lang).or_default();
            e.0 += 1;
            e.1 += rec.symbols.len();
            for s in &rec.symbols {
                if matches!(s.kind.as_str(), "fn" | "function" | "def" | "func") && s.name != "main" && s.name != "new" && s.name != "default" && !s.name.starts_with("test") {
                    names.entry((s.kind.as_str(), s.name.as_str())).or_default().insert(f.as_str());
                }
            }
        }
        let mut biggest: Vec<(&String, usize)> = idx.files.iter().map(|(f, r)| (f, r.symbols.len())).collect();
        biggest.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        let dups: Vec<String> = names.iter().filter(|(_, fs)| fs.len() > 1).take(20).map(|((_, n), fs)| format!("- {n}: {}", fs.iter().copied().collect::<Vec<_>>().join(", "))).collect();
        Ok(format!(
            "Codekaart ({}):\nTalen: {}\nGrootste bestanden (definities): {}\nZelfde functienaam in meerdere bestanden (mogelijk dubbel werk):\n{}",
            r.text(),
            langs.iter().map(|(l, (f, s))| format!("{l} {f} bestanden / {s} definities")).collect::<Vec<_>>().join("; "),
            biggest.iter().take(8).map(|(f, n)| format!("{f} ({n})")).collect::<Vec<_>>().join(", "),
            if dups.is_empty() { "(geen)".into() } else { dups.join("\n") }
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join("Projecten");
        let root = base.join("winkel");
        for dir in ["src/prijs", "web/lib", "node_modules/x", "py/app"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        std::fs::write(root.join("src/lib.rs"), "pub mod prijs;\nmod btw;\nuse crate::btw::tarief;\n\npub struct Winkel { naam: String }\n\nimpl Winkel {\n    pub fn totaal(&self) -> u32 { prijs::bereken(2) + tarief() }\n}\n").unwrap();
        std::fs::write(root.join("src/prijs/mod.rs"), "/// Prijs\npub fn bereken(n: u32) -> u32 {\n    n * 10\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn test_bereken() { assert_eq!(super::bereken(1), 10); }\n}\n").unwrap();
        std::fs::write(root.join("src/btw.rs"), "pub(crate) const fn tarief() -> u32 { 21 }\npub fn bereken(x: u32) -> u32 { x }\n").unwrap();
        std::fs::write(root.join("web/lib/api.ts"), "import { fmt } from \"./fmt\";\nexport interface Product { naam: string }\nexport const laden = async (id: number) => fmt(id);\nexport function opslaan(p: Product) { return laden(1); }\n").unwrap();
        std::fs::write(root.join("web/lib/fmt.ts"), "export function fmt(n: number): string { return String(n); }\n").unwrap();
        std::fs::write(root.join("web/App.tsx"), "import { laden } from './lib/api';\nexport default function App() { laden(2); return null; }\n").unwrap();
        std::fs::write(root.join("py/app/main.py"), "from app.util import hulp\n\nclass Kassa:\n    def tel(self):\n        return hulp()\n").unwrap();
        std::fs::write(root.join("py/app/util.py"), "def hulp():\n    return 1\n").unwrap();
        std::fs::write(root.join("node_modules/x/index.js"), "function verborgen() {}\n").unwrap();
        std::fs::write(root.join(".env.ts"), "export const geheim = 1\n").unwrap();
        (d, base, root)
    }

    #[test]
    fn talen_herkennen() {
        let (s, i) = parse("rust", "pub(crate) const fn a() {}\npub async fn b() {}\nimpl<T> Trait for Ding<T> {}\npub enum E { A }\nconst MAX: u32 = 1;\n// fn commentaar() {}\nuse crate::{x, y};\n");
        let got: Vec<(String, String)> = s.iter().map(|s| (s.kind.clone(), s.name.clone())).collect();
        assert_eq!(got, [("fn", "a"), ("fn", "b"), ("impl", "Ding"), ("enum", "E"), ("const", "MAX")].map(|(a, b)| (a.to_string(), b.to_string())));
        assert_eq!(i, vec!["crate::{x,y}".to_string()]);
        let (s, _) = parse("ts", "export default class A {}\nexport type T = string;\nconst f = (x: number): number => x;\nexport const g = function () {};\nconst niet = 5;\n");
        assert_eq!(s.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["A", "T", "f", "g"]);
        let (s, i) = parse("python", "import os\nclass K:\n    def m(self): pass\nasync def f(): pass\n# def niet(): pass\n");
        assert_eq!(s.iter().map(|s| (s.kind.as_str(), s.name.as_str())).collect::<Vec<_>>(), [("class", "K"), ("method", "m"), ("def", "f")]);
        assert_eq!(i, vec!["os".to_string()]);
        let (s, i) = parse("go", "import \"fmt\"\nfunc (s *Srv) Start() {}\ntype Srv struct {}\n");
        assert_eq!(s.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Start", "Srv"]);
        assert_eq!(i, vec!["fmt".to_string()]);
        let (s, _) = parse("rust", "const API_KEY: &str = \"sk-abcdefghijklmnop\";\n");
        assert_eq!(s[0].sig, "(niet getoond)");
    }

    #[test]
    fn kaart_zoeken_gebruik_en_afhankelijkheden() {
        let (d, base, _) = project();
        let cache = d.path().join("cache");
        let b = Bron { projects: &base, copies: &d.path().join("k"), cache_dir: &cache, root_id: 1 };
        let out = b.find_text("winkel", false, "bereken").unwrap();
        assert!(out.contains("src/prijs/mod.rs:2 fn bereken") && out.contains("src/btw.rs:2 fn bereken"), "{out}");
        assert!(out.contains("8 nieuw"), "{out}");
        assert!(!out.contains("node_modules") && !out.contains(".env"));
        let u = b.usages_text("winkel", false, "laden").unwrap();
        assert!(u.contains("web/lib/api.ts:4 in function opslaan") && u.contains("web/App.tsx:2 in function App"), "{u}");
        assert!(!u.contains("api.ts:3"), "definitie zelf telt niet: {u}");
        assert!(u.contains("8 ongewijzigd"), "tweede keer niets opnieuw gelezen: {u}");
        let f = b.file_text("winkel", false, "web/lib/api.ts").unwrap();
        assert!(f.contains("Hangt af van: web/lib/fmt.ts") && f.contains("Gebruikt door: web/App.tsx"), "{f}");
        let f = b.file_text("winkel", false, "src/lib.rs").unwrap();
        assert!(f.contains("Hangt af van: src/btw.rs, src/prijs/mod.rs"), "{f}");
        let f = b.file_text("winkel", false, "py/app/main.py").unwrap();
        assert!(f.contains("class Kassa") && f.contains("method tel"), "{f}");
        let o = b.overview_text("winkel", false).unwrap();
        assert!(o.contains("rust 3 bestanden") && o.contains("- bereken: src/btw.rs, src/prijs/mod.rs"), "{o}");
        assert!(b.usages_text("winkel", false, "a.b").is_err());
        assert!(b.find_text("../x", false, "ab").is_err());
        assert!(b.find_text("winkel", true, "ab").unwrap_err().contains("geen werkkopie"));
    }

    #[test]
    fn alleen_veranderde_bestanden_opnieuw() {
        let (d, base, root) = project();
        let cache = d.path().join("cache/p-winkel.json");
        let (_, r) = refresh(&root, &cache).unwrap();
        assert_eq!((r.nieuw, r.gewijzigd, r.verwijderd), (8, 0, 0));
        std::fs::write(root.join("src/btw.rs"), "pub fn tarief() -> u32 { 9 }\npub fn hoog() -> u32 { 21 }\n").unwrap();
        std::fs::remove_file(root.join("web/lib/fmt.ts")).unwrap();
        std::fs::write(root.join("src/nieuw.rs"), "pub fn extra() {}\n").unwrap();
        let (idx, r) = refresh(&root, &cache).unwrap();
        assert_eq!(r, Refresh { nieuw: 1, gewijzigd: 1, verwijderd: 1, ongewijzigd: 6 });
        assert!(find(&idx, "hoog").iter().any(|(f, _)| f == "src/btw.rs"));
        assert!(find(&idx, "fmt").is_empty());
        let _ = base;
    }

    /// Echt: de codekaart van ARNET zelf (deze crate) maken, bijwerken en bevragen.
    #[test]
    fn eigen_broncode_van_arnet() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let d = tempfile::tempdir().unwrap();
        let cache = d.path().join("arnet.json");
        let t = std::time::Instant::now();
        let (idx, r) = refresh(root, &cache).unwrap();
        let first = t.elapsed();
        assert!(r.nieuw > 100, "{r:?}");
        let t = std::time::Instant::now();
        let (_, r2) = refresh(root, &cache).unwrap();
        assert_eq!(r2.nieuw + r2.gewijzigd, 0);
        assert!(t.elapsed() <= first * 2 + std::time::Duration::from_millis(200));
        eprintln!("ARNET-kern: {} bestanden, {} definities; eerste keer {:?}, bijwerken {:?}", idx.files.len(), idx.files.values().map(|f| f.symbols.len()).sum::<usize>(), first, t.elapsed());
        let hits = find(&idx, "run_checks_at");
        assert!(hits.iter().any(|(f, s)| f == "src/engineering.rs" && s.kind == "fn"), "{hits:?}");
        let u = usages(root, &idx, "run_checks_at").unwrap();
        assert!(u.iter().any(|(f, _, w, _)| f == "src/werkkopie.rs" && w == "fn test"), "{u:?}");
        assert!(depends_on(&idx, "src/werkkopie.rs").contains(&"src/engineering.rs".to_string()));
    }
}
