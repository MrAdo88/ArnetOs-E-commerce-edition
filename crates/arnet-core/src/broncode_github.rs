//! De eigen ARNET-broncode lezen via GitHub (B381), als er op deze computer geen lokale broncodemap is
//! (de geïnstalleerde app bevat de broncode niet). **Alleen lezen**: overzicht, bestandenlijst, één bestand
//! en zoeken. Aanpassen blijft alleen in een lokale map (B245, `arnet_broncode.rs`).
//!
//! - De repository staat in de instellingen (`arnet_source_github`, standaard de openbare ARNET-repository)
//!   met een tak (`arnet_source_github_branch`, standaard `main`); leeg = niet via GitHub lezen.
//! - Zonder sleutel: openbare repository, 60 API-verzoeken per uur. Een eigen leessleutel
//!   (`arnet_broncode_github_token`, fine-grained, alleen Contents: Read-only op die ene repository) is
//!   optioneel en geeft een hogere limiet (of toegang tot een privé-repository).
//! - Zuinig met de limiet: de commit van de tak wordt 10 minuten onthouden, de bestandenlijst en gelezen
//!   bestanden per commit in de gegevensmap. Bestanden komen van `raw.githubusercontent.com` (telt niet mee
//!   voor de API-limiet). Zoeken gaat over die bestanden zelf: de zoek-API van GitHub vraagt altijd een sleutel.
//! - Eerlijk bij fouten: limiet bereikt, sleutel ongeldig of zonder leesrecht, niet gevonden of geen internet
//!   zijn verschillende meldingen; half gelukt zoeken zegt hoeveel bestanden niet gelezen zijn.

use crate::arnet_broncode::{SourceStatus, MAX_SEARCH_FILE};
use crate::engineering::{is_secret_file, MAX_FILE, SKIP_DIRS};
use crate::geheugen::looks_secret;
use crate::github::{check_path, check_repo, enc, enc_path};
use crate::store::{Paths, Settings};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const RAW_URL: &str = "https://raw.githubusercontent.com";
pub const DEFAULT_REPO: &str = "MrAdo88/ArnetOs-E-commerce-edition";
pub const SECRET: &str = "arnet_broncode_github_token";
const HEAD_TTL_SECS: i64 = 600;
const MAX_LIST: usize = 300;
/// Grootste bestand dat ARNET van GitHub haalt (een stuk lezen kan ook uit een groot bestand, zoals lokaal).
pub const MAX_RAW: u64 = 2 * 1024 * 1024;
/// Hooguit zoveel bestanden lezen voor één zoekopdracht (daarna staan ze in de cache).
const MAX_SEARCH_FILES: usize = 800;
const SEARCH_ROOTS: [&str; 4] = ["crates/arnet-core/src/", "apps/command-center/src/", "apps/command-center/src-tauri/src/", "runtime/src/"];

/// Welke repository en tak.
#[derive(Clone, Debug, PartialEq)]
pub struct Bron {
    pub owner: String,
    pub repo: String,
    pub branch: String,
}

impl Bron {
    pub fn name(&self) -> String {
        format!("{}/{}", self.owner, self.repo)
    }
}

/// Een tak zoals GitHub die toestaat; nooit `..` of rare tekens.
pub fn check_branch(branch: &str) -> Result<(), String> {
    let b = branch.trim();
    let ok = !b.is_empty()
        && b.len() <= 100
        && b.chars().all(|c| c.is_ascii_alphanumeric() || "._-/".contains(c))
        && !b.contains("..")
        && !b.starts_with(['/', '-', '.'])
        && !b.ends_with('/');
    if ok {
        Ok(())
    } else {
        Err("Ongeldige tak (alleen letters, cijfers, - . _ /; bijv. main)".into())
    }
}

/// De ingestelde repository, of niets als lezen via GitHub uit staat (leeg) of ongeldig is.
pub fn from_settings(settings: &Settings) -> Option<Bron> {
    let name = settings.arnet_source_github.trim();
    if name.is_empty() {
        return None;
    }
    let (owner, repo) = check_repo(name).ok()?;
    let branch = settings.arnet_source_github_branch.trim();
    let branch = if branch.is_empty() { "main" } else { branch };
    check_branch(branch).ok()?;
    Some(Bron { owner, repo, branch: branch.to_string() })
}

/// Waar het verzoek heen gaat, de cache en de (optionele) leessleutel.
pub struct Ctx {
    pub api: String,
    pub raw: String,
    pub cache: PathBuf,
    pub token: Option<String>,
}

impl Ctx {
    pub fn new(paths: &Paths, endpoints: &crate::ai::Endpoints) -> Self {
        Self {
            api: endpoints.github.clone(),
            raw: endpoints.github_raw.clone(),
            cache: paths.data_dir.join("arnet-broncode-github"),
            token: token(),
        }
    }
}

/// De leessleutel uit de keyring, als die er is (optioneel).
pub fn token() -> Option<String> {
    if cfg!(test) {
        return None;
    }
    crate::secrets::get(SECRET).ok().flatten().filter(|t| !t.trim().is_empty())
}

/// Eerlijke melding per soort fout (CLAUDE.md: geen algemene "lukt niet").
fn fout(e: ureq::Error, bron: &Bron, with_token: bool) -> String {
    match e {
        ureq::Error::Status(code @ (403 | 429), r) if r.header("x-ratelimit-remaining") == Some("0") || code == 429 => {
            let reset = r.header("x-ratelimit-reset").and_then(|v| v.parse::<i64>().ok());
            let wait = reset.map(|t| ((t - chrono::Utc::now().timestamp()).max(0) + 59) / 60);
            let limiet = if with_token { "de limiet van je leessleutel" } else { "de limiet zonder sleutel (60 verzoeken per uur)" };
            let wanneer = wait.map(|m| format!("weer mogelijk over ongeveer {m} minuten")).unwrap_or_else(|| "probeer het later opnieuw".into());
            let tip = if with_token { "" } else { " Met een eigen leessleutel (Instellingen → AI & Agents → ARIA-acties) is de limiet veel hoger." };
            format!("GitHub: {limiet} is bereikt; {wanneer}. Wat ARNET al eerder las, blijft bewaard.{tip}")
        }
        ureq::Error::Status(401, _) if with_token => {
            "GitHub weigert de leessleutel voor de ARNET-broncode (ongeldig of verlopen). Maak een nieuwe of wis hem bij Instellingen → AI & Agents → ARIA-acties; een openbare repository werkt ook zonder sleutel.".into()
        }
        ureq::Error::Status(401, _) => format!("GitHub vraagt om een sleutel: {} is niet openbaar. Zet een leessleutel bij Instellingen → AI & Agents → ARIA-acties.", bron.name()),
        ureq::Error::Status(403, _) if with_token => {
            format!("GitHub: de leessleutel heeft geen leesrecht op {} (nodig: Repository permissions → Contents: Read-only).", bron.name())
        }
        ureq::Error::Status(403, _) => "GitHub: toegang geweigerd.".into(),
        ureq::Error::Status(404, _) => format!(
            "GitHub: {} (tak {}) niet gevonden. Bestaat de repository of tak niet, of is hij privé? Voor een privé-repository is een leessleutel nodig.",
            bron.name(),
            bron.branch
        ),
        other => crate::github::error(other),
    }
}

fn get_json(ctx: &Ctx, bron: &Bron, path: &str, query: &[(&str, &str)]) -> Result<Value, String> {
    let mut req = crate::github::request_with("GET", &ctx.api, path, ctx.token.as_deref());
    for (k, v) in query {
        req = req.query(k, v);
    }
    let resp = req.call().map_err(|e| fout(e, bron, ctx.token.is_some()))?;
    resp.into_json::<Value>().map_err(|_| "GitHub gaf een onverwacht antwoord".to_string())
}

fn repo_dir(ctx: &Ctx, bron: &Bron) -> PathBuf {
    ctx.cache.join(format!("{}__{}", bron.owner, bron.repo))
}

#[derive(Serialize, Deserialize)]
struct Head {
    branch: String,
    sha: String,
    at: i64,
}

/// De commit van de tak; 10 minuten onthouden om de limiet te sparen.
pub fn head_sha(ctx: &Ctx, bron: &Bron) -> Result<String, String> {
    let file = repo_dir(ctx, bron).join("head.json");
    let now = chrono::Utc::now().timestamp();
    if let Some(h) = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str::<Head>(&t).ok()) {
        if h.branch == bron.branch && (0..HEAD_TTL_SECS).contains(&(now - h.at)) && is_sha(&h.sha) {
            return Ok(h.sha);
        }
    }
    let v = get_json(ctx, bron, &format!("/repos/{}/{}/branches/{}", enc(&bron.owner), enc(&bron.repo), enc_path(&bron.branch)), &[])?;
    let sha = v["commit"]["sha"].as_str().unwrap_or("").to_string();
    if !is_sha(&sha) {
        return Err("GitHub gaf een onverwacht antwoord (geen commit bij deze tak)".into());
    }
    if std::fs::create_dir_all(repo_dir(ctx, bron)).is_ok() {
        let _ = std::fs::write(&file, serde_json::to_string(&Head { branch: bron.branch.clone(), sha: sha.clone(), at: now }).unwrap_or_default());
    }
    Ok(sha)
}

fn is_sha(s: &str) -> bool {
    s.len() == 40 && s.chars().all(|c| c.is_ascii_hexdigit())
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Entry {
    pub path: String,
    pub size: u64,
}

#[derive(Serialize, Deserialize)]
struct Tree {
    entries: Vec<Entry>,
    truncated: bool,
}

/// Alle bestanden van deze commit (zonder sleutelbestanden en mappen als node_modules), per commit bewaard.
pub fn tree(ctx: &Ctx, bron: &Bron, sha: &str) -> Result<(Vec<Entry>, bool), String> {
    let dir = repo_dir(ctx, bron).join(sha);
    let file = dir.join("tree.json");
    if let Some(t) = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str::<Tree>(&t).ok()) {
        return Ok((t.entries, t.truncated));
    }
    let v = get_json(ctx, bron, &format!("/repos/{}/{}/git/trees/{sha}", enc(&bron.owner), enc(&bron.repo)), &[("recursive", "1")])?;
    let truncated = v["truncated"].as_bool().unwrap_or(false);
    let entries: Vec<Entry> = v["tree"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["type"].as_str() == Some("blob"))
        .filter_map(|e| {
            let p = e["path"].as_str()?.to_string();
            let skip = is_secret_file(Path::new(&p)) || p.split('/').any(|seg| SKIP_DIRS.contains(&seg)) || check_path(&p).is_err();
            (!skip).then(|| Entry { path: p, size: e["size"].as_u64().unwrap_or(u64::MAX) })
        })
        .collect();
    // Alleen de nieuwste commit van de ingestelde repository bewaren: oude commits en mappen van een
    // eerder ingestelde repository weg (er is steeds maar één bron tegelijk ingesteld).
    if let Ok(rd) = std::fs::read_dir(repo_dir(ctx, bron)) {
        for old in rd.flatten().filter(|e| e.path().is_dir() && e.file_name().to_str() != Some(sha)) {
            let _ = std::fs::remove_dir_all(old.path());
        }
    }
    let huidige = repo_dir(ctx, bron);
    if let Ok(rd) = std::fs::read_dir(&ctx.cache) {
        for old in rd.flatten().filter(|e| e.path().is_dir() && e.path() != huidige && e.file_name().to_string_lossy().contains("__")) {
            let _ = std::fs::remove_dir_all(old.path());
        }
    }
    if std::fs::create_dir_all(&dir).is_ok() {
        let _ = std::fs::write(&file, serde_json::to_string(&Tree { entries: entries.clone(), truncated }).unwrap_or_default());
    }
    Ok((entries, truncated))
}

/// Eén bestand van deze commit (ruw, van raw.githubusercontent.com), per commit bewaard.
fn raw_file(ctx: &Ctx, bron: &Bron, sha: &str, rel: &str) -> Result<String, String> {
    // Review B382: niet het pad zelf als bestandsnaam (op Windows en macOS zijn "Foo.rs" en "foo.rs" hetzelfde
    // bestand), maar een hash ervan; het pad is al gecontroleerd (`check_path`).
    let cached = repo_dir(ctx, bron).join(sha).join("files").join(cache_name(rel));
    if let Ok(t) = std::fs::read_to_string(&cached) {
        return Ok(t);
    }
    let url = format!("{}/{}/{}/{sha}/{}", ctx.raw.trim_end_matches('/'), enc(&bron.owner), enc(&bron.repo), enc_path(rel));
    let mut req = crate::http::agent(Duration::from_secs(20)).get(&url).set("User-Agent", "ARNET-Desktop");
    if let Some(t) = &ctx.token {
        req = req.set("Authorization", &format!("Bearer {}", t.trim()));
    }
    let resp = req.call().map_err(|e| match e {
        // Eén bestand niet gevonden is geen fout van de hele repository.
        ureq::Error::Status(404, _) => format!("GitHub: bestand {rel} niet gevonden (tak {})", bron.branch),
        other => fout(other, bron, ctx.token.is_some()),
    })?;
    let mut body = Vec::new();
    resp.into_reader()
        .take(MAX_RAW + 1)
        .read_to_end(&mut body)
        .map_err(|_| "GitHub: het bestand kwam niet volledig binnen (verbinding verbroken)".to_string())?;
    if body.len() as u64 > MAX_RAW {
        return Err(format!("Bestand is groter dan {} KB", MAX_RAW / 1024));
    }
    let text = String::from_utf8(body).map_err(|_| "Geen tekstbestand (of geen UTF-8)".to_string())?;
    if let Some(parent) = cached.parent() {
        if std::fs::create_dir_all(parent).is_ok() {
            let _ = std::fs::write(&cached, &text);
        }
    }
    Ok(text)
}

/// Bestandsnaam in de cache voor een pad: hoofdletterveilig en zonder mappen.
fn cache_name(rel: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(rel.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// Vermelding boven elke uitkomst: dat het informatie is (geen opdracht), waar het vandaan komt en dat het alleen lezen is.
pub fn label(bron: &Bron, sha: &str) -> String {
    format!("{}\nVia GitHub (alleen lezen): {}, tak {}, commit {}", crate::github::UNTRUSTED, bron.name(), bron.branch, &sha[..7.min(sha.len())])
}

/// Staat een bestand niet in de lijst, dan eerlijk zeggen of die lijst wel volledig was.
fn niet_in_lijst(rel: &str, bron: &Bron, truncated: bool) -> String {
    if truncated {
        format!("Bestand {rel} staat niet in de bestandenlijst van GitHub, maar die lijst is onvolledig (GitHub kapte hem af); het kan dus wel bestaan")
    } else {
        format!("Bestand {rel} staat niet in de ArnetOS-broncode op GitHub (tak {})", bron.branch)
    }
}

fn version(ctx: &Ctx, bron: &Bron, sha: &str) -> String {
    raw_file(ctx, bron, sha, "apps/command-center/package.json")
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["version"].as_str().map(str::to_string))
        .unwrap_or_else(|| "onbekend".into())
}

/// Bestanden direct in `dir` met deze extensie (zoals `count_files` lokaal).
fn count(entries: &[Entry], dir: &str, ext: &str) -> usize {
    entries
        .iter()
        .filter(|e| e.path.strip_prefix(dir).is_some_and(|rest| !rest.contains('/') && rest.ends_with(&format!(".{ext}"))))
        .count()
}

pub fn status(ctx: &Ctx, bron: &Bron) -> SourceStatus {
    let result = head_sha(ctx, bron).and_then(|sha| tree(ctx, bron, &sha).map(|t| (sha, t.0)));
    match result {
        Ok((sha, entries)) => {
            let version = version(ctx, bron, &sha);
            let core_modules = count(&entries, "crates/arnet-core/src/", "rs");
            let ui_pages = count(&entries, "apps/command-center/src/pages/", "tsx");
            let summary = format!(
                "ArnetOS broncode gelezen via GitHub, alleen lezen (v{version}, branch: {}, commit {})\nRepository: https://github.com/{}\nRust-kern: {core_modules} modules in crates/arnet-core/src\nInterface: {ui_pages} pagina's in apps/command-center/src/pages\nAanpassen en tests draaien kan alleen met een lokale broncodemap (Instellingen → AI & Agents → ARIA-acties → ArnetOS-broncodemap).",
                bron.branch,
                &sha[..7],
                bron.name()
            );
            SourceStatus {
                found: true,
                root: format!("https://github.com/{}/tree/{}", bron.name(), bron.branch),
                version,
                branch: bron.branch.clone(),
                core_modules,
                ui_pages,
                dirty_files: 0,
                summary,
                error: String::new(),
            }
        }
        Err(e) => SourceStatus {
            found: false,
            root: String::new(),
            version: String::new(),
            branch: bron.branch.clone(),
            core_modules: 0,
            ui_pages: 0,
            dirty_files: 0,
            summary: format!("Geen lokale ArnetOS-broncodemap, en lezen via GitHub lukte niet: {e}"),
            error: e,
        },
    }
}

pub fn list_files(ctx: &Ctx, bron: &Bron, sub: &str) -> Result<String, String> {
    let sub = if sub.trim() == "." { String::new() } else { check_path(sub)? };
    let sha = head_sha(ctx, bron)?;
    let (entries, truncated) = tree(ctx, bron, &sha)?;
    let prefix = if sub.is_empty() { String::new() } else { format!("{}/", sub.trim_end_matches('/')) };
    let files: Vec<&str> = entries.iter().map(|e| e.path.as_str()).filter(|p| p.starts_with(&prefix)).collect();
    if files.is_empty() {
        return Err("Dit is geen map binnen de ArnetOS-broncode".into());
    }
    let more = if files.len() > MAX_LIST || truncated {
        format!("\n(… meer dan {MAX_LIST} bestanden; geef een submap op zoals crates/arnet-core/src)")
    } else {
        String::new()
    };
    Ok(format!("{}\n{}{more}", label(bron, &sha), files.iter().take(MAX_LIST).copied().collect::<Vec<_>>().join("\n")))
}

pub fn read_file(ctx: &Ctx, bron: &Bron, rel: &str) -> Result<String, String> {
    let rel = check_path(rel)?;
    if rel.is_empty() {
        return Err("Geef een bestandspad binnen de ArnetOS-broncode (bijv. crates/arnet-core/src/assistent.rs)".into());
    }
    let sha = head_sha(ctx, bron)?;
    let (entries, truncated) = tree(ctx, bron, &sha)?;
    let Some(entry) = entries.iter().find(|e| e.path == rel) else {
        return Err(niet_in_lijst(&rel, bron, truncated));
    };
    if entry.size > MAX_FILE {
        return Err(format!("Bestand is groter dan {} KB; gebruik zoeken om het juiste deel te vinden", MAX_FILE / 1024));
    }
    let text = raw_file(ctx, bron, &sha, &rel)?;
    if looks_secret(&text) {
        return Err("Dit bestand lijkt een sleutel of wachtwoord te bevatten en wordt niet getoond".into());
    }
    Ok(format!("{}\n{text}", label(bron, &sha)))
}

/// Een stuk van een bestand (regels `van`-`tot`), ook uit een groot bestand.
pub fn read_range(ctx: &Ctx, bron: &Bron, rel: &str, van: usize, tot: usize) -> Result<String, String> {
    let rel = check_path(rel)?;
    if rel.is_empty() {
        return Err("Geef een bestandspad binnen de ArnetOS-broncode".into());
    }
    let sha = head_sha(ctx, bron)?;
    let (entries, truncated) = tree(ctx, bron, &sha)?;
    let Some(entry) = entries.iter().find(|e| e.path == rel) else {
        return Err(niet_in_lijst(&rel, bron, truncated));
    };
    if entry.size > MAX_RAW {
        return Err(format!("Bestand is groter dan {} MB", MAX_RAW / 1024 / 1024));
    }
    let text = raw_file(ctx, bron, &sha, &rel)?;
    Ok(format!("{}\n{}", label(bron, &sha), crate::arnet_broncode::fragment(&rel, &text, van, tot)))
}

/// Zoeken over de bestanden zelf (zoals lokaal), in de mappen van de kern, de interface, Tauri en de runtime.
pub fn search(ctx: &Ctx, bron: &Bron, needle: &str) -> Result<String, String> {
    let words = crate::arnet_broncode::zoekwoorden(needle)?;
    let sha = head_sha(ctx, bron)?;
    let (entries, truncated) = tree(ctx, bron, &sha)?;
    let mut files: Vec<&Entry> = entries.iter().filter(|e| SEARCH_ROOTS.iter().any(|r| e.path.starts_with(r))).collect();
    if files.is_empty() {
        files = entries.iter().collect();
    }
    let te_groot = files.iter().filter(|e| e.size > MAX_SEARCH_FILE).count();
    files.retain(|e| e.size <= MAX_SEARCH_FILE);
    let overgeslagen = files.len().saturating_sub(MAX_SEARCH_FILES);
    files.truncate(MAX_SEARCH_FILES);
    let texts = fetch_all(ctx, bron, &sha, &files);
    let mut failed = 0usize;
    let mut first_error = String::new();
    let mut ok = Vec::new();
    for (entry, text) in files.iter().zip(texts) {
        match text {
            Ok(t) => ok.push((entry.path.clone(), t)),
            Err(e) => {
                failed += 1;
                if first_error.is_empty() {
                    first_error = e;
                }
            }
        }
    }
    if failed > 0 && ok.is_empty() {
        return Err(first_error);
    }
    let mut out = format!("{}\n{}", label(bron, &sha), crate::arnet_broncode::rank_hits(ok.into_iter(), needle, &words));
    // Eerlijk: wat niet doorzocht is.
    if failed > 0 {
        out.push_str(&format!("\n(Let op: {failed} bestand(en) konden niet worden gelezen en zijn niet doorzocht: {first_error})"));
    }
    if te_groot > 0 {
        out.push_str(&format!("\n({te_groot} bestand(en) groter dan {} KB zijn niet doorzocht)", MAX_SEARCH_FILE / 1024));
    }
    if overgeslagen > 0 {
        out.push_str(&format!("\n({overgeslagen} bestand(en) niet doorzocht: hooguit {MAX_SEARCH_FILES} per zoekopdracht)"));
    }
    if truncated {
        out.push_str("\n(Let op: de bestandenlijst van GitHub is onvolledig; niet alle bestanden zijn doorzocht)");
    }
    Ok(out)
}

/// Bestanden ophalen (uit de cache of van GitHub). Stopt bij een limiet- of sleutelfout: verder proberen
/// heeft dan geen zin en kost alleen verzoeken.
fn fetch_all(ctx: &Ctx, bron: &Bron, sha: &str, files: &[&Entry]) -> Vec<Result<String, String>> {
    let workers = if cfg!(test) { 1 } else { 6 };
    let stop = std::sync::atomic::AtomicBool::new(false);
    let stop_error = std::sync::Mutex::new(String::new());
    let mut out: Vec<Option<Result<String, String>>> = (0..files.len()).map(|_| None).collect();
    let size = files.len().div_ceil(workers).max(1);
    std::thread::scope(|s| {
        let handles: Vec<_> = files
            .chunks(size)
            .enumerate()
            .map(|(i, chunk)| {
                let stop = &stop;
                let stop_error = &stop_error;
                s.spawn(move || {
                    let mut res = Vec::new();
                    for e in chunk {
                        if stop.load(std::sync::atomic::Ordering::Relaxed) {
                            res.push(Err(stop_error.lock().map(|g| g.clone()).unwrap_or_default()));
                            continue;
                        }
                        let r = raw_file(ctx, bron, sha, &e.path);
                        if let Err(msg) = &r {
                            // Alleen bij limiet, sleutel of geen internet stoppen; één ontbrekend bestand (404) niet.
                            if ["limiet", "weigert de leessleutel", "vraagt om een sleutel", "geen leesrecht", "toegang geweigerd", "niet bereikbaar"].iter().any(|w| msg.contains(w)) {
                                if let Ok(mut g) = stop_error.lock() {
                                    if g.is_empty() {
                                        *g = msg.clone();
                                    }
                                }
                                stop.store(true, std::sync::atomic::Ordering::Relaxed);
                            }
                        }
                        res.push(r);
                    }
                    (i, res)
                })
            })
            .collect();
        for h in handles {
            if let Ok((i, res)) = h.join() {
                for (j, r) in res.into_iter().enumerate() {
                    out[i * size + j] = Some(r);
                }
            }
        }
    });
    out.into_iter().map(|r| r.unwrap_or_else(|| Err("niet gelezen".into()))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::youtube::tests::server;

    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

    fn bron() -> Bron {
        Bron { owner: "MrAdo88".into(), repo: "ArnetOs-E-commerce-edition".into(), branch: "main".into() }
    }

    fn ctx(url: &str, dir: &Path, token: Option<&str>) -> Ctx {
        Ctx { api: url.into(), raw: format!("{url}/raw"), cache: dir.to_path_buf(), token: token.map(str::to_string) }
    }

    fn branch() -> String {
        serde_json::json!({"name": "main", "commit": {"sha": SHA}}).to_string()
    }

    fn tree_json() -> String {
        serde_json::json!({"truncated": false, "tree": [
            {"path": "crates", "type": "tree"},
            {"path": "crates/arnet-core/src/runtime.rs", "type": "blob", "size": 60},
            {"path": "crates/arnet-core/src/groot.rs", "type": "blob", "size": 900_000},
            {"path": "apps/command-center/package.json", "type": "blob", "size": 30},
            {"path": "apps/command-center/src/pages/Home.tsx", "type": "blob", "size": 20},
            {"path": "apps/command-center/src/App.tsx", "type": "blob", "size": 40},
            {"path": ".env", "type": "blob", "size": 10},
            {"path": "node_modules/x/index.js", "type": "blob", "size": 10}
        ]})
        .to_string()
    }

    #[test]
    fn instellingen_en_tak_worden_gecontroleerd() {
        assert_eq!(from_settings(&Settings::default()), Some(bron()), "standaard aan");
        let uit = Settings { arnet_source_github: String::new(), ..Settings::default() };
        assert_eq!(from_settings(&uit), None, "leeg = uit");
        for bad in ["", "../x", "-x", "a..b", "a b", "a/", ".x"] {
            assert!(check_branch(bad).is_err(), "{bad}");
        }
        assert!(check_branch("release/desktop-v0.24").is_ok());
        let v = Settings { arnet_source_github: "a/b/c".into(), ..Settings::default() };
        assert!(v.validate().unwrap_err().contains("GitHub"));
    }

    #[test]
    fn cache_van_een_eerder_ingestelde_repository_wordt_opgeruimd() {
        let d = tempfile::tempdir().unwrap();
        let oud = d.path().join("Iemand__oude-repo").join("abc");
        std::fs::create_dir_all(&oud).unwrap();
        std::fs::write(oud.join("tree.json"), "{}").unwrap();
        let ander = d.path().join("los-bestand-of-map");
        std::fs::create_dir_all(&ander).unwrap();
        let (url, _seen) = server(vec![("200 OK", vec![], tree_json())]);
        let c = ctx(&url, d.path(), None);
        tree(&c, &bron(), SHA).unwrap();
        assert!(!d.path().join("Iemand__oude-repo").exists(), "oude repository opgeruimd");
        assert!(d.path().join("MrAdo88__ArnetOs-E-commerce-edition").join(SHA).join("tree.json").exists(), "huidige blijft");
        assert!(ander.exists(), "alleen repository-mappen (eigenaar__naam) worden weggehaald");
    }

    #[test]
    fn overzicht_zoeken_en_lezen_zonder_sleutel_met_cache() {
        let d = tempfile::tempdir().unwrap();
        let (url, seen) = server(vec![
            ("200 OK", vec![], branch()),
            ("200 OK", vec![], tree_json()),
            ("200 OK", vec![], r#"{"version": "0.24.54"}"#.into()),
            // zoeken: runtime.rs, package.json valt buiten de zoekmappen, Home.tsx, App.tsx
            ("200 OK", vec![], "fn stap() {\n    guard::noodstop_check()?;\n}\n".into()),
            ("200 OK", vec![], "export const Home = 1;\n".into()),
            ("200 OK", vec![], "// Noodstop-knop\n".into()),
        ]);
        let c = ctx(&url, d.path(), None);
        let st = status(&c, &bron());
        assert!(st.found, "{st:?}");
        assert!(st.summary.contains("via GitHub, alleen lezen") && st.summary.contains("v0.24.54") && st.summary.contains("commit 0123456"), "{}", st.summary);
        assert_eq!((st.core_modules, st.ui_pages), (2, 1));
        let out = search(&c, &bron(), "noodstop").unwrap();
        assert!(out.starts_with(&format!("{}\nVia GitHub (alleen lezen): MrAdo88/ArnetOs-E-commerce-edition, tak main, commit 0123456", crate::github::UNTRUSTED)), "{out}");
        assert!(out.contains("crates/arnet-core/src/runtime.rs:2: guard::noodstop_check()?;") && out.contains("apps/command-center/src/App.tsx:1: // Noodstop-knop"), "{out}");
        assert!(out.contains("1 bestand(en) groter dan 256 KB zijn niet doorzocht"), "eerlijk over wat niet doorzocht is: {out}");
        // Tweede keer: alles uit de cache, geen enkel verzoek meer.
        let again = search(&c, &bron(), "Home").unwrap();
        assert!(again.contains("apps/command-center/src/pages/Home.tsx:1"), "{again}");
        let body = read_file(&c, &bron(), "crates/arnet-core/src/runtime.rs").unwrap();
        assert!(body.contains("noodstop_check") && body.starts_with(crate::github::UNTRUSTED) && body.contains("Via GitHub (alleen lezen)"));
        let s = seen.lock().unwrap();
        assert_eq!(s.len(), 6, "{:?}", s.iter().map(|x| &x.1).collect::<Vec<_>>());
        assert_eq!(s[0].1, "/repos/MrAdo88/ArnetOs-E-commerce-edition/branches/main");
        assert_eq!(s[1].1, format!("/repos/MrAdo88/ArnetOs-E-commerce-edition/git/trees/{SHA}?recursive=1"));
        assert_eq!(s[3].1, format!("/raw/MrAdo88/ArnetOs-E-commerce-edition/{SHA}/crates/arnet-core/src/runtime.rs"));
        assert!(s.iter().all(|x| x.0 == "GET"), "nooit schrijven");
        assert!(s.iter().all(|x| !x.2.to_lowercase().contains("authorization")), "zonder sleutel geen sleutel meegestuurd");
        drop(s);
        // Lijst zonder sleutelbestanden en node_modules; te groot bestand niet lezen; pad naar buiten geweigerd.
        let list = list_files(&c, &bron(), "").unwrap();
        assert!(!list.contains(".env") && !list.contains("node_modules") && list.contains("runtime.rs"), "{list}");
        assert!(read_file(&c, &bron(), "crates/arnet-core/src/groot.rs").unwrap_err().contains("groter dan 64 KB"));
        assert!(read_file(&c, &bron(), "../../etc/passwd").is_err());
        assert!(read_file(&c, &bron(), "bestaat/niet.rs").unwrap_err().contains("staat niet in"));
        let stuk = read_range(&c, &bron(), "crates/arnet-core/src/runtime.rs", 2, 2).unwrap();
        assert!(stuk.contains("runtime.rs, regels 2-2 van 3:\n2:     guard::noodstop_check()?;") && stuk.contains("lees verder vanaf regel 3"), "{stuk}");
    }

    #[test]
    fn sleutel_alleen_naar_github_en_eerlijke_fouten() {
        let d = tempfile::tempdir().unwrap();
        let reset = (chrono::Utc::now().timestamp() + 600).to_string();
        let (url, seen) = server(vec![
            ("401 Unauthorized", vec![], "{}".into()),
            ("403 Forbidden", vec![], "{}".into()),
            ("404 Not Found", vec![], "{}".into()),
            ("403 Forbidden", vec![("x-ratelimit-remaining", "0".into()), ("x-ratelimit-reset", reset.clone())], "{}".into()),
            ("429 Too Many Requests", vec![], "{}".into()),
        ]);
        let met = ctx(&url, d.path(), Some("plaatshouder"));
        let e = status(&met, &bron());
        assert!(!e.found && e.error.contains("weigert de leessleutel"), "{e:?}");
        assert!(search(&met, &bron(), "x1").unwrap_err().contains("geen leesrecht op MrAdo88/ArnetOs-E-commerce-edition (nodig: Repository permissions → Contents: Read-only)"));
        let zonder = ctx(&url, d.path(), None);
        assert!(list_files(&zonder, &bron(), "").unwrap_err().contains("niet gevonden"), "404");
        let e = read_file(&zonder, &bron(), "a.rs").unwrap_err();
        assert!(e.contains("limiet zonder sleutel (60 verzoeken per uur)") && e.contains("over ongeveer 10 minuten") && e.contains("leessleutel"), "{e}");
        let e = head_sha(&met, &bron()).unwrap_err();
        assert!(e.contains("limiet van je leessleutel"), "{e}");
        let s = seen.lock().unwrap();
        assert!(s[0].2.contains("Bearer plaatshouder"), "met sleutel: in de header");
        assert!(!s[2].2.to_lowercase().contains("authorization"));
        drop(s);
        // Geen internet: eigen melding.
        let dood = ctx("http://127.0.0.1:9", d.path(), None);
        assert!(head_sha(&dood, &bron()).unwrap_err().contains("niet bereikbaar"));
        // Minder dan 2 tekens: geen verzoek.
        assert!(search(&dood, &bron(), "x").unwrap_err().contains("minstens 2"));
    }

    #[test]
    fn half_gelukt_zoeken_zegt_wat_niet_is_doorzocht() {
        let d = tempfile::tempdir().unwrap();
        let reset = (chrono::Utc::now().timestamp() + 120).to_string();
        let (url, _) = server(vec![
            ("200 OK", vec![], branch()),
            ("200 OK", vec![], tree_json()),
            ("200 OK", vec![], "noodstop hier\n".into()),
            ("429 Too Many Requests", vec![("x-ratelimit-reset", reset)], "{}".into()),
        ]);
        let c = ctx(&url, d.path(), None);
        let out = search(&c, &bron(), "noodstop").unwrap();
        assert!(out.contains("runtime.rs:1: noodstop hier"), "{out}");
        assert!(out.contains("2 bestand(en) konden niet worden gelezen") && out.contains("limiet"), "{out}");
    }

    #[test]
    fn review_paden_cache_onvolledige_lijst_en_404_stopt_niet() {
        // Een stationsnaam (Windows) of iets anders dan gewone padstukken: geweigerd, zonder verzoek.
        for bad in ["C:/Windows/x.rs", "a/C:x", "c:", "a/b:c.rs"] {
            assert!(check_path(bad).is_err(), "{bad}");
        }
        // Cachenaam: hoofdletterveilig, geen mappen.
        assert_ne!(cache_name("Foo.rs"), cache_name("foo.rs"));
        assert!(!cache_name("a/b.rs").contains('/') && cache_name("a/b.rs").len() == 64);
        let d = tempfile::tempdir().unwrap();
        let tree = serde_json::json!({"truncated": true, "tree": [
            {"path": "crates/arnet-core/src/a.rs", "type": "blob", "size": 10},
            {"path": "crates/arnet-core/src/b.rs", "type": "blob", "size": 10}
        ]})
        .to_string();
        let (url, _) = server(vec![
            ("200 OK", vec![], branch()),
            ("200 OK", vec![], tree),
            ("404 Not Found", vec![], "{}".into()),
            ("200 OK", vec![], "fn noodstop() {}\n".into()),
        ]);
        let c = ctx(&url, d.path(), None);
        // Eén bestand weg (404): de rest wordt nog doorzocht, en eerlijk gemeld.
        let out = search(&c, &bron(), "noodstop").unwrap();
        assert!(out.contains("b.rs:1: fn noodstop() {}") && out.contains("1 bestand(en) konden niet worden gelezen") && out.contains("bestand crates/arnet-core/src/a.rs niet gevonden"), "{out}");
        assert!(out.contains("bestandenlijst van GitHub is onvolledig"), "{out}");
        // Onvolledige lijst: niet "staat niet in de broncode".
        let e = read_file(&c, &bron(), "crates/arnet-core/src/ontbreekt.rs").unwrap_err();
        assert!(e.contains("onvolledig") && !e.contains("staat niet in de ArnetOS-broncode"), "{e}");
    }
}
