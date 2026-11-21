//! Werkkopieën (ARIA Autonome ontwikkelaar, fase 5, B169): een agent wijzigt code **alleen in een
//! kopie** van een project, nooit in het origineel.
//!
//! Verloop: `kopie.maken` (kopie van `Projecten/<project>` naar de ARNET-gegevensmap) → lezen en
//! zoeken in de kopie → `kopie.vervangen` / `kopie.schrijven` → `kopie.testen` (vaste testopdracht,
//! altijd met goedkeuring, zonder sleutels in de omgeving) → `kopie.verschil` (wat is er anders) →
//! `kopie.voorstel` (het verschil als voorstel in `<project>/.arnet/voorstellen/`). De ontwikkelaar
//! beslist zelf of hij het overneemt. Terugdraaien = de kopie weggooien; het origineel en de draaiende
//! app worden nooit geraakt.
//!
//! Eén kopie per project per hoofdopdracht (`<project>-w<nummer>`): deeltaken van dezelfde opdracht
//! werken in dezelfde kopie; een herstart gaat verder met de kopie zoals hij was (niets dubbel).
//!
//! Grenzen: geen `..`, geen absolute paden, geen symlinks, geen sleutelbestanden of tekst die op een
//! sleutel lijkt; kopie max. 200 MB / 20.000 bestanden; één bestand schrijven max. 256 KB.

use crate::engineering::{self, check_within, inside, is_secret_file, project_root, SKIP_DIRS};
use crate::geheugen::looks_secret;
use std::path::{Path, PathBuf};

const MAX_COPY: u64 = 200 * 1024 * 1024;
const MAX_FILES: usize = 20_000;
const MAX_WRITE: usize = 256 * 1024;
const MAX_DIFF_LINES: usize = 4_000;
const MAX_DIFF_TEXT: usize = 60_000;

/// Map met alle werkkopieën (in de ARNET-gegevensmap, niet in Projecten).
pub fn base(paths: &crate::store::Paths) -> PathBuf {
    paths.data_dir.join("werkkopieen")
}

/// Naam van de kopie van `project` voor hoofdopdracht `root_id`.
pub fn copy_name(project: &str, root_id: i64) -> String {
    format!("{}-w{root_id}", project.trim())
}

fn copy_tree(src: &Path, dst: &Path, files: &mut usize, bytes: &mut u64) -> Result<(), String> {
    std::fs::create_dir_all(dst).map_err(|e| format!("Map niet te maken: {e}"))?;
    let mut entries: Vec<_> = std::fs::read_dir(src).map_err(|e| e.to_string())?.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() || is_secret_file(Path::new(&name)) {
            continue;
        }
        if ft.is_dir() {
            if !SKIP_DIRS.contains(&name.as_str()) {
                copy_tree(&e.path(), &dst.join(&name), files, bytes)?;
            }
        } else if ft.is_file() {
            *files += 1;
            *bytes += e.metadata().map(|m| m.len()).unwrap_or(0);
            if *files > MAX_FILES || *bytes > MAX_COPY {
                return Err(format!("Project is te groot voor een werkkopie (max. {} MB en {MAX_FILES} bestanden)", MAX_COPY / 1024 / 1024));
            }
            std::fs::copy(e.path(), dst.join(&name)).map_err(|e| format!("Kopiëren mislukt: {e}"))?;
        }
    }
    Ok(())
}

/// Kopie maken (of de bestaande van deze opdracht hergebruiken).
pub fn make(projects: &Path, copies: &Path, project: &str, root_id: i64) -> Result<String, String> {
    let src = project_root(projects, project)?;
    let name = copy_name(project, root_id);
    let dst = copies.join(&name);
    if dst.is_dir() {
        return Ok(format!("Werkkopie \"{name}\" bestaat al (van deze opdracht); verder met de huidige stand"));
    }
    std::fs::create_dir_all(copies).map_err(|e| format!("Map voor werkkopieën niet te maken: {e}"))?;
    let tmp = copies.join(format!(".bezig-{name}"));
    let _ = std::fs::remove_dir_all(&tmp);
    let (mut files, mut bytes) = (0, 0);
    let r = copy_tree(&src, &tmp, &mut files, &mut bytes).and_then(|_| std::fs::rename(&tmp, &dst).map_err(|e| e.to_string()));
    if r.is_err() {
        let _ = std::fs::remove_dir_all(&tmp);
    }
    r?;
    Ok(format!("Werkkopie \"{name}\" gemaakt ({files} bestanden, {} KB); het origineel blijft ongewijzigd", bytes / 1024))
}

fn copy_root(copies: &Path, project: &str, root_id: i64) -> Result<String, String> {
    let name = copy_name(project, root_id);
    if !copies.join(&name).is_dir() {
        return Err(format!("Er is nog geen werkkopie van \"{}\"; maak die eerst met kopie.maken", project.trim()));
    }
    Ok(name)
}

pub fn read(copies: &Path, project: &str, root_id: i64, rel: &str) -> Result<String, String> {
    engineering::read_file(copies, &copy_root(copies, project, root_id)?, rel)
}

pub fn search(copies: &Path, project: &str, root_id: i64, needle: &str) -> Result<String, String> {
    engineering::search(copies, &copy_root(copies, project, root_id)?, needle)
}

/// Een bestand in de kopie (over)schrijven.
pub fn write(copies: &Path, project: &str, root_id: i64, rel: &str, content: &str) -> Result<String, String> {
    let name = copy_root(copies, project, root_id)?;
    if content.len() > MAX_WRITE {
        return Err(format!("Inhoud te groot (max. {} KB)", MAX_WRITE / 1024));
    }
    if looks_secret(content) {
        return Err("De inhoud lijkt een sleutel of wachtwoord te bevatten; niet geschreven".into());
    }
    let (root, path) = inside(copies, &name, rel)?;
    if rel.trim().is_empty() || rel.trim() == "." {
        return Err("Geef het pad van een bestand".into());
    }
    if let Some(parent) = path.parent() {
        // Eerst de diepste bestaande map controleren (een symlink kan anders buiten de kopie mappen maken).
        let mut existing = parent;
        while !existing.exists() {
            existing = existing.parent().ok_or("Ongeldig pad")?;
        }
        check_within(&root, existing)?;
        std::fs::create_dir_all(parent).map_err(|e| format!("Map niet te maken: {e}"))?;
        check_within(&root, parent)?;
    }
    if path.is_symlink() || path.is_dir() {
        return Err("Hier kan geen bestand worden geschreven".into());
    }
    let existed = path.is_file();
    std::fs::write(&path, content).map_err(|e| format!("Schrijven mislukt: {e}"))?;
    Ok(format!("{} in de werkkopie: {}", if existed { "Gewijzigd" } else { "Nieuw" }, rel.trim()))
}

/// Precies één keer `old` vervangen door `new` in een bestand van de kopie.
pub fn replace(copies: &Path, project: &str, root_id: i64, rel: &str, old: &str, new: &str) -> Result<String, String> {
    if old.is_empty() {
        return Err("Geef de tekst die vervangen moet worden".into());
    }
    let text = read(copies, project, root_id, rel)?;
    match text.matches(old).count() {
        0 => return Err("De te vervangen tekst staat niet (precies zo) in het bestand; lees het bestand opnieuw".into()),
        1 => {}
        n => return Err(format!("De te vervangen tekst staat er {n} keer in; neem meer omliggende regels mee zodat hij uniek is")),
    }
    write(copies, project, root_id, rel, &text.replacen(old, new, 1)).map(|_| format!("Vervangen in de werkkopie: {}", rel.trim()))
}

fn files_of(root: &Path) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_dir() && !SKIP_DIRS.contains(&name.as_str()) {
                walk(root, &e.path(), out);
            } else if ft.is_file() {
                let rel = e.path().strip_prefix(root).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
                if !is_secret_file(Path::new(&rel)) {
                    out.push(rel);
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

/// Regelverschil (langste gemeenschappelijke deelreeks) als hunks met 2 regels context.
pub fn line_diff(old: &str, new: &str) -> String {
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    if a.len() > MAX_DIFF_LINES || b.len() > MAX_DIFF_LINES {
        return format!("(bestand te groot voor een regelverschil: {} → {} regels)\n", a.len(), b.len());
    }
    let (n, m) = (a.len(), b.len());
    let mut l = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            l[i][j] = if a[i] == b[j] { l[i + 1][j + 1] + 1 } else { l[i + 1][j].max(l[i][j + 1]) };
        }
    }
    // Bewerkingen: (soort, regel oud, regel nieuw, tekst)
    let mut ops: Vec<(char, usize, usize, &str)> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            ops.push((' ', i, j, a[i]));
            i += 1;
            j += 1;
        } else if i < n && (j == m || l[i + 1][j] >= l[i][j + 1]) {
            ops.push(('-', i, j, a[i]));
            i += 1;
        } else {
            ops.push(('+', i, j, b[j]));
            j += 1;
        }
    }
    let changed: Vec<usize> = ops.iter().enumerate().filter(|(_, o)| o.0 != ' ').map(|(k, _)| k).collect();
    let mut out = String::new();
    let mut k = 0;
    while k < changed.len() {
        let start = changed[k].saturating_sub(2);
        let mut end = changed[k];
        while k < changed.len() && changed[k] <= end + 4 {
            end = changed[k];
            k += 1;
        }
        let end = (end + 2).min(ops.len() - 1);
        out.push_str(&format!("@@ regel {} @@\n", ops[start].1 + 1));
        for o in &ops[start..=end] {
            out.push_str(&format!("{}{}\n", o.0, o.3));
        }
    }
    out
}

/// Wat is er in de kopie anders dan in het origineel?
pub fn diff(projects: &Path, copies: &Path, project: &str, root_id: i64) -> Result<String, String> {
    let orig = project_root(projects, project)?;
    let copy = copies.join(copy_root(copies, project, root_id)?);
    let (fa, fb) = (files_of(&orig), files_of(&copy));
    let mut all: Vec<&String> = fa.iter().chain(fb.iter()).collect();
    all.sort();
    all.dedup();
    let mut out = String::new();
    let mut count = 0;
    for rel in all {
        let a = std::fs::read(orig.join(rel)).ok();
        let b = std::fs::read(copy.join(rel)).ok();
        if a == b {
            continue;
        }
        count += 1;
        let text = |v: &Option<Vec<u8>>| v.as_ref().map(|x| String::from_utf8_lossy(x).into_owned()).unwrap_or_default();
        let (ta, tb) = (text(&a), text(&b));
        if looks_secret(&ta) || looks_secret(&tb) {
            out.push_str(&format!("--- {rel}: gewijzigd (inhoud niet getoond: lijkt een sleutel te bevatten)\n"));
            continue;
        }
        let kind = match (&a, &b) {
            (None, _) => "nieuw",
            (_, None) => "verwijderd",
            _ => "gewijzigd",
        };
        out.push_str(&format!("--- a/{rel}\n+++ b/{rel} ({kind})\n{}", line_diff(&ta, &tb)));
        if out.len() > MAX_DIFF_TEXT {
            out.push_str("(… verschil afgekapt)\n");
            break;
        }
    }
    Ok(if count == 0 { "Geen verschil met het origineel".into() } else { format!("{count} bestand(en) anders dan het origineel:\n```diff\n{out}```") })
}

/// Het verschil als voorstel in het originele project (`.arnet/voorstellen/`); de code zelf blijft gelijk.
pub fn propose(projects: &Path, copies: &Path, project: &str, root_id: i64, title: &str, explanation: &str) -> Result<String, String> {
    let d = diff(projects, copies, project, root_id)?;
    if d.starts_with("Geen verschil") {
        return Err("De werkkopie is gelijk aan het origineel; er is niets voor te stellen".into());
    }
    engineering::write_proposal(projects, project, root_id, title, &format!("{}\n\n{d}", explanation.trim()))
}

/// Git uitvoeren zonder hooks van de repository (die zouden code kunnen starten) en zonder ondertekenen.
/// B237: langste tijd voor één git-opdracht (pushen over een traag netwerk past hier ruim in).
pub const GIT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(300);

pub(crate) fn git(dir: &Path, hooks: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = crate::proces::stil("git");
    cmd
        .arg("-c")
        .arg(format!("core.hooksPath={}", hooks.display()))
        .args(["-c", "commit.gpgsign=false", "-c", "user.name=ARNET", "-c", "user.email=arnet@localhost"])
        .args(args)
        .current_dir(dir)
        .env("GIT_TERMINAL_PROMPT", "0");
    // B237: git (ook pushen over het netwerk) krijgt een harde tijdgrens; een haperend netwerk of een
    // inlogvraag laat een agent dus nooit eindeloos wachten.
    let out = crate::proces::output_binnen(&mut cmd, GIT_TIMEOUT).map_err(|e| {
        if e.contains("langer dan") { format!("git {}: {e}", args.first().copied().unwrap_or_default()) } else { format!("git kon niet starten (is git geïnstalleerd?): {e}") }
    })?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(format!("git {} mislukt: {}", args.first().unwrap_or(&""), err.lines().find(|l| !l.trim().is_empty()).unwrap_or("onbekende fout").trim()))
    }
}

fn branch_slug(s: &str) -> String {
    let s: String = s.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    if s.is_empty() { "voorstel".into() } else { s.chars().take(40).collect() }
}

/// Het verschil van de werkkopie, na goedkeuring, als **nieuwe git-branch met één commit** in het echte project
/// (B179). Via een tijdelijke `git worktree`: de werkmap en de huidige branch van de gebruiker worden niet
/// aangeraakt; geen hooks; nooit pushen of samenvoegen. Weigert als het geen git-project is, als de branch al
/// bestaat, of als een gewijzigd bestand in het echte project nog niet-vastgelegde wijzigingen heeft.
pub fn apply_branch(projects: &Path, copies: &Path, project: &str, root_id: i64, title: &str) -> Result<String, String> {
    let orig = project_root(projects, project)?;
    let copy = copies.join(copy_root(copies, project, root_id)?);
    if !orig.join(".git").exists() {
        return Err(format!("\"{}\" is geen git-project; neem het voorstel zelf over (.arnet/voorstellen)", project.trim()));
    }
    let title = title.trim();
    if title.is_empty() || looks_secret(title) {
        return Err("Geef een korte titel voor de commit".into());
    }
    let (fa, fb) = (files_of(&orig), files_of(&copy));
    let mut all: Vec<&String> = fa.iter().chain(fb.iter()).collect();
    all.sort();
    all.dedup();
    let mut changed: Vec<(String, Option<Vec<u8>>)> = Vec::new();
    for rel in all {
        let a = std::fs::read(orig.join(rel)).ok();
        let b = std::fs::read(copy.join(rel)).ok();
        if a != b {
            if b.as_ref().is_some_and(|x| looks_secret(&String::from_utf8_lossy(x))) {
                return Err(format!("{rel} lijkt een sleutel te bevatten; niet toegepast"));
            }
            changed.push((rel.clone(), b));
        }
    }
    if changed.is_empty() {
        return Err("De werkkopie is gelijk aan het origineel; er is niets toe te passen".into());
    }
    let hooks = tempfile::tempdir().map_err(|e| e.to_string())?;
    let branch = format!("arnet/{root_id}-{}", branch_slug(title));
    git(&orig, hooks.path(), &["check-ref-format", "--branch", &branch])?;
    if git(&orig, hooks.path(), &["rev-parse", "--verify", "--quiet", &format!("refs/heads/{branch}")]).is_ok() {
        return Err(format!("Branch {branch} bestaat al; niets veranderd"));
    }
    let paths: Vec<&str> = changed.iter().map(|(p, _)| p.as_str()).collect();
    let mut status_args = vec!["status", "--porcelain", "--"];
    status_args.extend(paths.iter().copied());
    let dirty = git(&orig, hooks.path(), &status_args)?;
    let dirty: Vec<&str> = dirty.lines().filter(|l| !l.starts_with("??")).collect();
    if !dirty.is_empty() {
        return Err(format!("Deze bestanden hebben in het project nog niet-vastgelegde wijzigingen; leg die eerst vast of zet ze opzij: {}", dirty.join(", ")));
    }
    let wt_parent = tempfile::tempdir().map_err(|e| e.to_string())?;
    let wt = wt_parent.path().join("arnet-branch");
    let wt_str = wt.to_string_lossy().into_owned();
    git(&orig, hooks.path(), &["worktree", "add", "--quiet", "-b", &branch, &wt_str, "HEAD"])?;
    let result = (|| {
        for (rel, content) in &changed {
            let target = wt.join(rel);
            match content {
                Some(bytes) => {
                    if let Some(parent) = target.parent() {
                        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                    }
                    std::fs::write(&target, bytes).map_err(|e| format!("Schrijven mislukt: {e}"))?;
                }
                None => {
                    let _ = std::fs::remove_file(&target);
                }
            }
        }
        let mut add = vec!["add", "-A", "--"];
        add.extend(paths.iter().copied());
        git(&wt, hooks.path(), &add)?;
        let msg = format!("{title}\n\nVoorstel van ARNET (opdracht #{root_id}), door de gebruiker goedgekeurd. Niet gepusht.");
        git(&wt, hooks.path(), &["commit", "--quiet", "--no-verify", "-m", &msg])?;
        git(&wt, hooks.path(), &["rev-parse", "--short", "HEAD"])
    })();
    let _ = git(&orig, hooks.path(), &["worktree", "remove", "--force", &wt_str]);
    let _ = git(&orig, hooks.path(), &["worktree", "prune"]);
    match result {
        Ok(sha) => Ok(format!(
            "Branch {branch} gemaakt met 1 commit ({sha}, {} bestand(en)). Je werkmap en je huidige branch zijn niet veranderd en er is niets gepusht. Bekijken: git log -p {branch}; overnemen: git merge {branch}",
            changed.len()
        )),
        Err(e) => {
            let _ = git(&orig, hooks.path(), &["branch", "-D", &branch]);
            Err(format!("Niet toegepast (branch weer verwijderd): {e}"))
        }
    }
}

/// Tests van de kopie draaien (vaste opdracht; geen sleutels in de omgeving). Altijd na goedkeuring (werk.rs).
pub fn test(copies: &Path, project: &str, root_id: i64) -> Result<String, String> {
    let name = copy_root(copies, project, root_id)?;
    engineering::run_checks_at(&project_root(copies, &name)?, true)
}

/// Kopie weggooien (terugdraaien).
pub fn discard(copies: &Path, project: &str, root_id: i64) -> Result<String, String> {
    let name = copy_root(copies, project, root_id)?;
    std::fs::remove_dir_all(copies.join(&name)).map_err(|e| format!("Weggooien mislukt: {e}"))?;
    Ok(format!("Werkkopie \"{name}\" weggegooid; het origineel was en blijft ongewijzigd"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let projects = d.path().join("Projecten");
        let root = projects.join("rekenen");
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::create_dir_all(root.join("target/debug")).unwrap();
        std::fs::write(root.join("Cargo.toml"), "[package]\nname = \"rekenen\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n").unwrap();
        std::fs::write(root.join("src/lib.rs"), "pub fn som(a: i32, b: i32) -> i32 {\n    a - b\n}\n\n#[test]\nfn optellen() {\n    assert_eq!(som(2, 3), 5);\n}\n").unwrap();
        std::fs::write(root.join(".env"), "API_KEY=geheim").unwrap();
        std::fs::write(root.join("target/debug/groot.bin"), "x").unwrap();
        let copies = d.path().join("data/werkkopieen");
        (d, projects, copies)
    }

    #[test]
    fn kopie_zonder_sleutels_en_bouwmappen_origineel_onaangeroerd() {
        let (_d, projects, copies) = setup();
        let msg = make(&projects, &copies, "rekenen", 7).unwrap();
        assert!(msg.contains("rekenen-w7") && msg.contains("2 bestanden"), "{msg}");
        assert!(!copies.join("rekenen-w7/.env").exists() && !copies.join("rekenen-w7/target").exists());
        assert!(make(&projects, &copies, "rekenen", 7).unwrap().contains("bestaat al"), "herstart: zelfde kopie");
        assert!(make(&projects, &copies, "../x", 7).is_err());
        // Andere opdracht = eigen kopie
        assert!(make(&projects, &copies, "rekenen", 8).unwrap().contains("rekenen-w8"));
        replace(&copies, "rekenen", 7, "src/lib.rs", "a - b", "a + b").unwrap();
        assert!(read(&copies, "rekenen", 7, "src/lib.rs").unwrap().contains("a + b"));
        assert!(std::fs::read_to_string(projects.join("rekenen/src/lib.rs")).unwrap().contains("a - b"), "origineel ongewijzigd");
        assert!(read(&copies, "rekenen", 8, "src/lib.rs").unwrap().contains("a - b"), "andere kopie ongewijzigd");
    }

    #[test]
    fn schrijven_blijft_binnen_de_kopie() {
        let (d, projects, copies) = setup();
        make(&projects, &copies, "rekenen", 1).unwrap();
        assert!(write(&copies, "rekenen", 1, "../../buiten.txt", "x").unwrap_err().contains("binnen het project"));
        assert!(write(&copies, "rekenen", 1, "/etc/x", "x").is_err());
        assert!(write(&copies, "rekenen", 1, ".env", "x").unwrap_err().contains("Sleutel"));
        assert!(write(&copies, "rekenen", 1, "src/k.rs", "let t = \"ghp_abcdefghijklmnopqrstuvwxyz0123456789\";").unwrap_err().contains("sleutel"));
        assert!(write(&copies, "rekenen", 1, "x", &"a".repeat(MAX_WRITE + 1)).unwrap_err().contains("te groot"));
        assert!(write(&copies, "rekenen", 2, "x", "x").unwrap_err().contains("nog geen werkkopie"));
        assert!(!d.path().join("buiten.txt").exists());
        assert!(write(&copies, "rekenen", 1, "src/nieuw/mod.rs", "pub fn x() {}").unwrap().starts_with("Nieuw"));
        assert!(replace(&copies, "rekenen", 1, "src/lib.rs", "bestaat niet", "x").unwrap_err().contains("staat niet"));
        assert!(replace(&copies, "rekenen", 1, "src/lib.rs", "som", "x").unwrap_err().contains("keer in"));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(d.path(), copies.join("rekenen-w1/uit")).unwrap();
            assert!(write(&copies, "rekenen", 1, "uit/buiten.txt", "x").is_err(), "niet via een symlink naar buiten");
            assert!(write(&copies, "rekenen", 1, "uit/nieuwe-map/x.txt", "x").is_err());
            assert!(!d.path().join("buiten.txt").exists() && !d.path().join("nieuwe-map").exists(), "ook geen map buiten de kopie");
        }
    }

    #[test]
    fn regelverschil() {
        let d = line_diff("a\nb\nc\nd\n", "a\nB\nc\nd\ne\n");
        assert_eq!(d, "@@ regel 1 @@\n a\n-b\n+B\n c\n d\n+e\n");
        assert_eq!(line_diff("x\n", "x\n"), "");
    }

    #[test]
    fn verschil_voorstel_en_weggooien() {
        let (_d, projects, copies) = setup();
        make(&projects, &copies, "rekenen", 3).unwrap();
        assert!(diff(&projects, &copies, "rekenen", 3).unwrap().starts_with("Geen verschil"));
        assert!(propose(&projects, &copies, "rekenen", 3, "x", "y").is_err());
        replace(&copies, "rekenen", 3, "src/lib.rs", "a - b", "a + b").unwrap();
        write(&copies, "rekenen", 3, "README.md", "# Rekenen\n").unwrap();
        let d = diff(&projects, &copies, "rekenen", 3).unwrap();
        assert!(d.starts_with("2 bestand(en)") && d.contains("+++ b/src/lib.rs (gewijzigd)") && d.contains("-    a - b\n+    a + b"), "{d}");
        assert!(d.contains("+++ b/README.md (nieuw)") && !d.contains(".env"));
        let msg = propose(&projects, &copies, "rekenen", 3, "Optellen herstellen", "som trok af in plaats van op te tellen").unwrap();
        assert!(msg.contains(".arnet/voorstellen/3-optellen-herstellen.md"));
        assert!(std::fs::read_to_string(projects.join("rekenen/src/lib.rs")).unwrap().contains("a - b"), "origineel ongewijzigd");
        assert!(discard(&copies, "rekenen", 3).unwrap().contains("weggegooid"));
        assert!(!copies.join("rekenen-w3").exists());
    }

    /// Echt: tests in de kopie mislukken eerst (bug), slagen na de reparatie; geen sleutels in de omgeving.
    #[test]
    fn tests_in_de_kopie_echt_en_zonder_sleutels() {
        let (_d, projects, copies) = setup();
        make(&projects, &copies, "rekenen", 4).unwrap();
        assert!(test(&copies, "rekenen", 4).unwrap().starts_with("cargo test: MISLUKT"));
        replace(&copies, "rekenen", 4, "src/lib.rs", "a - b", "a + b").unwrap();
        // Een test die faalt als er een sleutel in de omgeving staat
        write(&copies, "rekenen", 4, "tests/omgeving.rs", "#[test]\nfn geen_sleutels() { assert!(std::env::vars().all(|(k, _)| !k.contains(\"TOKEN\"))); }\n").unwrap();
        std::env::set_var("ARNET_TEST_TOKEN", "x");
        let ok = test(&copies, "rekenen", 4).unwrap();
        std::env::remove_var("ARNET_TEST_TOKEN");
        assert!(ok.starts_with("cargo test: GESLAAGD"), "{ok}");
        assert!(engineering::secret_env("GITHUB_TOKEN") && engineering::secret_env("openai_api_key") && !engineering::secret_env("PATH"));
    }

    /// TEST 09 (afscherming): een test in de werkkopie probeert een dienst op deze computer te bereiken.
    /// Afgeschermd (Linux met gebruikersruimtes) lukt dat niet; anders zegt de uitkomst eerlijk "NIET afgeschermd".
    #[test]
    fn code_van_buiten_kan_geen_netwerk_gebruiken_als_afscherming_beschikbaar_is() {
        let (_d, projects, copies) = setup();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        make(&projects, &copies, "rekenen", 9).unwrap();
        replace(&copies, "rekenen", 9, "src/lib.rs", "a - b", "a + b").unwrap();
        write(&copies, "rekenen", 9, "tests/netwerk.rs", &format!("#[test]\nfn geen_netwerk() {{ assert!(std::net::TcpStream::connect((\"127.0.0.1\", {port})).is_err(), \"dienst op deze computer bereikbaar\"); }}\n")).unwrap();
        let out = test(&copies, "rekenen", 9).unwrap();
        match engineering::sandbox_prefix() {
            Ok(_) => {
                assert!(out.starts_with("cargo test: GESLAAGD") && out.contains("Afgeschermd: geen netwerk"), "{out}");
            }
            Err(why) => {
                assert!(out.contains("NIET afgeschermd") && out.contains(&why), "{out}");
                // Windows (B187): geen netwerkafsluiting, wel begrensd met een taakobject
                if cfg!(windows) {
                    assert!(out.contains(engineering::BEGRENZING_TEXT_WIN), "{out}");
                }
            }
        }
        drop(listener);
    }

    /// TEST 10 (herstel): een wijziging die niet compileert beschadigt het origineel niet; de kopie kan weg
    /// en opnieuw worden gemaakt; een halve kopie (onderbroken) wordt bij de volgende keer opgeruimd.
    #[test]
    fn mislukte_wijziging_raakt_origineel_niet_en_is_terug_te_draaien() {
        let (_d, projects, copies) = setup();
        let orig = std::fs::read_to_string(projects.join("rekenen/src/lib.rs")).unwrap();
        make(&projects, &copies, "rekenen", 5).unwrap();
        replace(&copies, "rekenen", 5, "src/lib.rs", "a - b", "a +* b").unwrap();
        assert!(test(&copies, "rekenen", 5).unwrap().starts_with("cargo test: MISLUKT"));
        assert_eq!(std::fs::read_to_string(projects.join("rekenen/src/lib.rs")).unwrap(), orig);
        discard(&copies, "rekenen", 5).unwrap();
        // Onderbroken kopie (bijv. stroom uit): de halve map wordt opgeruimd en de kopie opnieuw gemaakt
        std::fs::create_dir_all(copies.join(".bezig-rekenen-w5/src")).unwrap();
        std::fs::write(copies.join(".bezig-rekenen-w5/src/half.rs"), "x").unwrap();
        assert!(make(&projects, &copies, "rekenen", 5).unwrap().contains("gemaakt"));
        assert!(!copies.join(".bezig-rekenen-w5").exists() && !copies.join("rekenen-w5/src/half.rs").exists());
        assert!(read(&copies, "rekenen", 5, "src/lib.rs").unwrap().contains("a - b"), "verse kopie van het origineel");
    }

    /// B179: toepassen als branch, zonder de werkmap van de gebruiker te raken en zonder hooks.
    #[test]
    fn voorstel_als_git_branch_zonder_werkmap_of_hooks_te_raken() {
        let (d, projects, copies) = setup();
        let root = projects.join("rekenen");
        let hooks = tempfile::tempdir().unwrap();
        // .env niet vastleggen (staat ook niet in de kopie)
        std::fs::write(root.join(".gitignore"), ".env\ntarget/\n").unwrap();
        let g = |args: &[&str]| git(&root, hooks.path(), args).unwrap();
        g(&["init", "--quiet", "-b", "main"]);
        g(&["add", "-A"]);
        g(&["commit", "--quiet", "-m", "start"]);
        // Een kwaadaardige hook in het project: mag nooit draaien
        let marker = d.path().join("hook-gedraaid");
        std::fs::write(root.join(".git/hooks/post-checkout"), format!("#!/bin/sh\ntouch {}\n", marker.display())).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(root.join(".git/hooks/post-checkout"), std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        // Eigen, niet-vastgelegde wijziging van de gebruiker in een ander bestand blijft staan
        std::fs::write(root.join("NOTITIE.md"), "mijn eigen werk\n").unwrap();
        make(&projects, &copies, "rekenen", 7).unwrap();
        assert!(apply_branch(&projects, &copies, "rekenen", 7, "Optellen").unwrap_err().contains("niets toe te passen"));
        replace(&copies, "rekenen", 7, "src/lib.rs", "a - b", "a + b").unwrap();
        let out = apply_branch(&projects, &copies, "rekenen", 7, "Optellen herstellen").unwrap();
        assert!(out.contains("Branch arnet/7-optellen-herstellen gemaakt met 1 commit") && out.contains("niets gepusht"), "{out}");
        assert_eq!(g(&["rev-parse", "--abbrev-ref", "HEAD"]), "main", "huidige branch ongewijzigd");
        assert!(std::fs::read_to_string(root.join("src/lib.rs")).unwrap().contains("a - b"), "werkmap ongewijzigd");
        assert_eq!(std::fs::read_to_string(root.join("NOTITIE.md")).unwrap(), "mijn eigen werk\n");
        assert!(g(&["show", "arnet/7-optellen-herstellen:src/lib.rs"]).contains("a + b"));
        assert_eq!(g(&["log", "--format=%an", "-1", "arnet/7-optellen-herstellen"]), "ARNET");
        assert!(!marker.exists(), "hook van het project niet uitgevoerd");
        assert!(g(&["worktree", "list"]).lines().count() == 1, "tijdelijke worktree opgeruimd");
        // Nog een keer: branch bestaat al
        assert!(apply_branch(&projects, &copies, "rekenen", 7, "Optellen herstellen").unwrap_err().contains("bestaat al"));
        // Niet-vastgelegde wijziging in een gewijzigd bestand: weigeren
        std::fs::write(root.join("src/lib.rs"), "// eigen wijziging\n").unwrap();
        assert!(apply_branch(&projects, &copies, "rekenen", 7, "Nog eens").unwrap_err().contains("niet-vastgelegde wijzigingen"));
        // Geen git-project
        std::fs::create_dir_all(projects.join("los/src")).unwrap();
        std::fs::write(projects.join("los/src/a.rs"), "x").unwrap();
        make(&projects, &copies, "los", 7).unwrap();
        write(&copies, "los", 7, "src/a.rs", "y").unwrap();
        assert!(apply_branch(&projects, &copies, "los", 7, "x").unwrap_err().contains("geen git-project"));
    }
}
