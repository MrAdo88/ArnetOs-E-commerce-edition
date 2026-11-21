//! Git en GitHub schrijven, met goedkeuring (B181): een `arnet/…`-branch pushen, vooraf conflicten melden
//! en een pull request voorbereiden of (met sleutel) aanmaken.
//!
//! Grenzen:
//! - **Alleen branches die met `arnet/` beginnen** (gemaakt door `kopie.toepassen`); nooit `main` of een andere
//!   branch, nooit geforceerd, alleen naar remote `origin`.
//! - Pushen gebruikt de git-inlog die de gebruiker al heeft (credential helper); ARNET vraagt of bewaart geen
//!   wachtwoord en laat git niet om een wachtwoord vragen (`GIT_TERMINAL_PROMPT=0`). Hooks staan uit.
//! - Een pull request wordt altijd als **concept (draft)** gemaakt en nooit samengevoegd; zonder GitHub-sleutel
//!   krijgt de gebruiker een kant-en-klare link en tekst en maakt hij hem zelf.
//! - Conflicten controleren gebeurt met `git merge-tree` (alleen lezen): de werkmap blijft onaangeroerd.
//! - Nooit GitHub Actions starten.

use crate::engineering::project_root;
use crate::werkkopie::git;
use serde_json::json;
use std::path::Path;

/// `eigenaar/repo` uit een GitHub-adres (https of ssh).
pub fn parse_remote(url: &str) -> Option<(String, String)> {
    let u = url.trim().trim_end_matches('/').trim_end_matches(".git");
    let rest = u
        .strip_prefix("https://github.com/")
        .or_else(|| u.strip_prefix("http://github.com/"))
        .or_else(|| u.strip_prefix("git@github.com:"))
        .or_else(|| u.strip_prefix("ssh://git@github.com/"))?;
    let rest = rest.split('@').next_back()?; // https://user@github.com/… is al afgevangen; voor de zekerheid
    crate::github::check_repo(rest).ok()
}

fn check_branch(orig: &Path, hooks: &Path, branch: &str) -> Result<String, String> {
    let b = branch.trim();
    if !b.starts_with("arnet/") {
        return Err("Alleen branches die met arnet/ beginnen (gemaakt met kopie.toepassen); andere branches raakt ARNET niet".into());
    }
    git(orig, hooks, &["check-ref-format", "--branch", b])?;
    git(orig, hooks, &["rev-parse", "--verify", "--quiet", &format!("refs/heads/{b}")]).map_err(|_| format!("Branch {b} bestaat niet in dit project"))?;
    Ok(b.to_string())
}

fn git_root(projects: &Path, project: &str) -> Result<std::path::PathBuf, String> {
    let orig = project_root(projects, project)?;
    if !orig.join(".git").exists() {
        return Err(format!("\"{}\" is geen git-project", project.trim()));
    }
    Ok(orig)
}

/// Kan `branch` zonder conflicten in `doel` (standaard: de branch waar het project nu op staat)? Alleen lezen.
pub fn conflicts(projects: &Path, project: &str, branch: &str, target: &str) -> Result<String, String> {
    let orig = git_root(projects, project)?;
    let hooks = tempfile::tempdir().map_err(|e| e.to_string())?;
    let b = check_branch(&orig, hooks.path(), branch)?;
    let t = if target.trim().is_empty() { git(&orig, hooks.path(), &["rev-parse", "--abbrev-ref", "HEAD"])? } else { target.trim().to_string() };
    git(&orig, hooks.path(), &["rev-parse", "--verify", "--quiet", &t]).map_err(|_| format!("Doel {t} bestaat niet"))?;
    match git(&orig, hooks.path(), &["merge-tree", "--write-tree", "--name-only", "--no-messages", &t, &b]) {
        Ok(_) => Ok(format!("Geen conflicten: {b} kan zonder problemen in {t}. Er is niets samengevoegd.")),
        Err(e) if e.contains("mislukt") => {
            // Bij conflicten stopt merge-tree met code 1; de namen staan dan in de uitvoer. Opnieuw, maar dan de uitvoer lezen.
            let mut cmd = crate::proces::stil("git");
            cmd.args(["-c", &format!("core.hooksPath={}", hooks.path().display()), "merge-tree", "--write-tree", "--name-only", "--no-messages", &t, &b])
                .current_dir(&orig)
                .env("GIT_TERMINAL_PROMPT", "0");
            let out = crate::proces::output_binnen(&mut cmd, crate::werkkopie::GIT_TIMEOUT)?;
            if out.status.code() == Some(1) {
                let files: Vec<String> = String::from_utf8_lossy(&out.stdout).lines().skip(1).map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect();
                Ok(format!("CONFLICT: {b} botst met {t} in {} bestand(en): {}. Er is niets samengevoegd; los dit op in de werkkopie of laat de ontwikkelaar beslissen.", files.len(), files.join(", ")))
            } else {
                Err(format!("Conflicten controleren lukt niet (git 2.38 of nieuwer nodig): {e}"))
            }
        }
        Err(e) => Err(e),
    }
}

/// Een `arnet/…`-branch naar `origin` pushen (na goedkeuring). Nooit geforceerd, nooit een andere branch.
pub fn push(projects: &Path, project: &str, branch: &str) -> Result<String, String> {
    let orig = git_root(projects, project)?;
    let hooks = tempfile::tempdir().map_err(|e| e.to_string())?;
    let b = check_branch(&orig, hooks.path(), branch)?;
    let remote = git(&orig, hooks.path(), &["remote", "get-url", "origin"]).map_err(|_| "Dit project heeft geen remote \"origin\"".to_string())?;
    let spec = format!("refs/heads/{b}:refs/heads/{b}");
    git(&orig, hooks.path(), &["push", "--no-verify", "--porcelain", "origin", &spec]).map_err(|e| {
        if e.contains("terminal prompts disabled") || e.contains("Authentication") || e.contains("could not read Username") {
            "Pushen lukt niet: git heeft geen inloggegevens voor deze remote. Log eerst zelf in (bijv. met GitHub Desktop of de git-credential manager); ARNET vraagt of bewaart geen wachtwoord".to_string()
        } else if e.contains("rejected") || e.contains("non-fast-forward") {
            format!("Pushen geweigerd door de remote (bijv. de branch bestaat daar al met andere inhoud); ARNET forceert niets. {e}")
        } else {
            format!("Pushen mislukt: {e}")
        }
    })?;
    let shown = parse_remote(&remote).map(|(o, r)| format!("{o}/{r}")).unwrap_or_else(|| "origin".into());
    Ok(format!("Branch {b} gepusht naar {shown}. Er is niets samengevoegd en er is geen pull request gemaakt."))
}

/// Pull request voorbereiden: met GitHub-sleutel als **concept** aanmaken (na goedkeuring), anders een link en tekst.
pub fn pull_request(api: &str, projects: &Path, project: &str, branch: &str, title: &str, body: &str, base: &str) -> Result<String, String> {
    let orig = git_root(projects, project)?;
    let hooks = tempfile::tempdir().map_err(|e| e.to_string())?;
    let b = check_branch(&orig, hooks.path(), branch)?;
    let title = title.trim();
    if title.is_empty() || title.chars().count() > 200 || crate::geheugen::looks_secret(title) || crate::geheugen::looks_secret(body) {
        return Err("Geef een korte titel (max. 200 tekens), zonder sleutels in titel of tekst".into());
    }
    let remote = git(&orig, hooks.path(), &["remote", "get-url", "origin"]).map_err(|_| "Dit project heeft geen remote \"origin\"".to_string())?;
    let (owner, repo) = parse_remote(&remote).ok_or("De remote \"origin\" is geen GitHub-repository")?;
    let base = if base.trim().is_empty() {
        git(&orig, hooks.path(), &["symbolic-ref", "--short", "refs/remotes/origin/HEAD"]).ok().and_then(|r| r.strip_prefix("origin/").map(str::to_string)).unwrap_or_else(|| "main".into())
    } else {
        base.trim().to_string()
    };
    let body = format!("{}\n\n_Voorbereid door ARNET; door de gebruiker goedgekeurd. Concept: niets is samengevoegd._", body.trim());
    if crate::github::token().is_none() {
        return Ok(format!(
            "Geen GitHub-sleutel ingesteld: maak de pull request zelf via https://github.com/{owner}/{repo}/compare/{base}...{b}?expand=1 (eerst pushen met git.pushen).\nTitel: {title}\nTekst:\n{body}"
        ));
    }
    let resp = crate::github::request("POST", api, &format!("/repos/{owner}/{repo}/pulls"))
        .send_json(json!({"title": title, "head": b, "base": base, "body": body, "draft": true}))
        .map_err(|e| match e {
            ureq::Error::Status(422, _) => "GitHub weigerde de pull request (bestaat de branch al op GitHub? eerst git.pushen; of er is al een pull request)".to_string(),
            other => crate::github::error(other),
        })?;
    let v: serde_json::Value = resp.into_json().map_err(|_| "GitHub gaf een onverwacht antwoord".to_string())?;
    Ok(format!("Concept-pull request #{} gemaakt: {} (niet samengevoegd)", v["number"].as_i64().unwrap_or(0), v["html_url"].as_str().unwrap_or("")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn g(dir: &Path, args: &[&str]) -> String {
        let hooks = tempfile::tempdir().unwrap();
        git(dir, hooks.path(), args).unwrap()
    }

    /// Project met een kale "remote", een arnet/-branch en een main.
    fn setup() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let remote = d.path().join("remote.git");
        std::fs::create_dir_all(&remote).unwrap();
        g(&remote, &["init", "--quiet", "--bare", "-b", "main"]);
        let projects = d.path().join("Projecten");
        let root = projects.join("winkel");
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("src/lib.rs"), "pub fn a() -> u32 { 1 }\n").unwrap();
        g(&root, &["init", "--quiet", "-b", "main"]);
        g(&root, &["add", "-A"]);
        g(&root, &["commit", "--quiet", "-m", "start"]);
        g(&root, &["remote", "add", "origin", &remote.to_string_lossy()]);
        g(&root, &["push", "--quiet", "origin", "main"]);
        g(&root, &["branch", "arnet/1-twee"]);
        let wt = d.path().join("wt");
        g(&root, &["worktree", "add", "--quiet", &wt.to_string_lossy(), "arnet/1-twee"]);
        std::fs::write(wt.join("src/lib.rs"), "pub fn a() -> u32 { 2 }\n").unwrap();
        g(&wt, &["commit", "--quiet", "-am", "twee"]);
        g(&root, &["worktree", "remove", "--force", &wt.to_string_lossy()]);
        (d, projects, remote)
    }

    #[test]
    fn remote_adressen_herkennen() {
        assert_eq!(parse_remote("https://github.com/a/b.git"), Some(("a".into(), "b".into())));
        assert_eq!(parse_remote("git@github.com:a/b.git"), Some(("a".into(), "b".into())));
        assert_eq!(parse_remote("ssh://git@github.com/a/b"), Some(("a".into(), "b".into())));
        assert_eq!(parse_remote("https://gitlab.com/a/b"), None);
        assert_eq!(parse_remote("/tmp/remote.git"), None);
    }

    #[test]
    fn pushen_alleen_arnet_branches_zonder_hooks_en_niet_geforceerd() {
        let (d, projects, remote) = setup();
        let root = projects.join("winkel");
        let marker = d.path().join("pre-push-gedraaid");
        std::fs::write(root.join(".git/hooks/pre-push"), format!("#!/bin/sh\ntouch {}\n", marker.display())).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(root.join(".git/hooks/pre-push"), std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        assert!(push(&projects, "winkel", "main").unwrap_err().contains("arnet/"));
        assert!(push(&projects, "winkel", "arnet/bestaat-niet").unwrap_err().contains("bestaat niet"));
        let out = push(&projects, "winkel", "arnet/1-twee").unwrap();
        assert!(out.contains("gepusht") && out.contains("niets samengevoegd"), "{out}");
        assert!(g(&remote, &["branch", "--list"]).contains("arnet/1-twee"));
        assert!(!marker.exists(), "pre-push-hook niet uitgevoerd");
        // Andere inhoud op de remote: geweigerd, niet geforceerd
        g(&root, &["branch", "-f", "arnet/1-twee", "main"]);
        g(&root, &["commit", "--quiet", "--allow-empty", "-m", "anders"]);
        g(&root, &["branch", "-f", "arnet/1-twee", "HEAD"]);
        let remote_before = g(&remote, &["rev-parse", "arnet/1-twee"]);
        let e = push(&projects, "winkel", "arnet/1-twee").unwrap_err();
        assert!(e.contains("geweigerd") || e.contains("mislukt"), "{e}");
        assert_eq!(g(&remote, &["rev-parse", "arnet/1-twee"]), remote_before, "remote ongewijzigd");
    }

    #[test]
    fn conflicten_vooraf_melden_zonder_werkmap_te_raken() {
        let (_d, projects, _remote) = setup();
        let root = projects.join("winkel");
        assert!(conflicts(&projects, "winkel", "arnet/1-twee", "").unwrap().starts_with("Geen conflicten"));
        // main wijzigt dezelfde regel anders
        std::fs::write(root.join("src/lib.rs"), "pub fn a() -> u32 { 3 }\n").unwrap();
        g(&root, &["commit", "--quiet", "-am", "drie"]);
        let out = conflicts(&projects, "winkel", "arnet/1-twee", "main").unwrap();
        assert!(out.starts_with("CONFLICT") && out.contains("src/lib.rs"), "{out}");
        assert_eq!(std::fs::read_to_string(root.join("src/lib.rs")).unwrap(), "pub fn a() -> u32 { 3 }\n", "werkmap ongewijzigd");
        assert_eq!(g(&root, &["rev-parse", "--abbrev-ref", "HEAD"]), "main");
        assert!(conflicts(&projects, "winkel", "main", "").is_err());
    }

    #[test]
    fn pull_request_als_concept_met_sleutel_anders_een_link() {
        let (_d, projects, _remote) = setup();
        let root = projects.join("winkel");
        g(&root, &["remote", "set-url", "origin", "https://github.com/a/winkel.git"]);
        // Zonder sleutel: link en tekst, geen verzoek
        let out = pull_request("http://127.0.0.1:9", &projects, "winkel", "arnet/1-twee", "Twee teruggeven", "Uitleg", "").unwrap();
        assert!(out.contains("https://github.com/a/winkel/compare/main...arnet/1-twee?expand=1") && out.contains("Titel: Twee teruggeven"), "{out}");
        // Met sleutel: concept-PR via de API
        crate::github::TEST_TOKEN.with(|t| *t.borrow_mut() = Some("test-sleutel".into()));
        let (url, seen) = crate::youtube::tests::server(vec![("201 Created", vec![], json!({"number": 7, "html_url": "https://github.com/a/winkel/pull/7"}).to_string())]);
        let out = pull_request(&url, &projects, "winkel", "arnet/1-twee", "Twee teruggeven", "Uitleg", "main").unwrap();
        crate::github::TEST_TOKEN.with(|t| *t.borrow_mut() = None);
        assert!(out.contains("Concept-pull request #7") && out.contains("niet samengevoegd"), "{out}");
        let s = seen.lock().unwrap();
        assert_eq!((s[0].0.as_str(), s[0].1.as_str()), ("POST", "/repos/a/winkel/pulls"));
        assert!(s[0].2.to_lowercase().contains("authorization: bearer test-sleutel"));
        assert!(s[0].2.contains("\"draft\":true") && s[0].2.contains("\"head\":\"arnet/1-twee\""), "{}", s[0].2);
        assert!(pull_request(&url, &projects, "winkel", "main", "x", "", "").is_err(), "alleen arnet/-branches");
    }
}
