//! Afhankelijkheden en licenties van een project (B182): welke pakketten een project gebruikt, of er een
//! lockbestand is, welke licentie het project zelf heeft, en (met internet) welke licentie de afhankelijkheden
//! hebben, met een waarschuwing bij streng copyleft of een onbekende licentie.
//!
//! - Lokaal (`code.afhankelijkheden`, alleen lezen): Cargo.toml, package.json, requirements*.txt, pyproject.toml,
//!   go.mod. Eenvoudige, vaste leesregels (geen pakketbeheerder uitvoeren).
//! - Licenties (`code.licenties`, web: lezen): crates.io, npm en PyPI, hooguit 25 pakketten per keer. Go wordt
//!   eerlijk "niet gecontroleerd" genoemd. Alleen lezen; geen sleutels; uitkomst is informatie, geen juridisch advies.

use crate::engineering::{is_secret_file, SKIP_DIRS};
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const CRATES_URL: &str = "https://crates.io";
pub const NPM_URL: &str = "https://registry.npmjs.org";
pub const PYPI_URL: &str = "https://pypi.org";
const MAX_LOOKUPS: usize = 25;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Dep {
    /// cargo, npm, python, go
    pub soort: String,
    pub naam: String,
    pub versie: String,
    /// gewoon, dev, build
    pub rol: String,
    pub bestand: String,
}

fn manifests(root: &Path, dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let rel = e.path().strip_prefix(root).map(Path::to_path_buf).unwrap_or_default();
        if ft.is_dir() {
            if depth < 3 && !SKIP_DIRS.contains(&name.as_str()) && !name.starts_with('.') {
                manifests(root, &e.path(), depth + 1, out);
            }
        } else if !is_secret_file(&rel)
            && (name == "Cargo.toml" || name == "package.json" || name == "pyproject.toml" || name == "go.mod" || (name.starts_with("requirements") && name.ends_with(".txt")))
        {
            out.push(e.path());
        }
    }
}

fn unquote(s: &str) -> String {
    s.trim().trim_matches(|c| c == '"' || c == '\'').to_string()
}

/// Cargo.toml: secties [dependencies], [dev-dependencies], [build-dependencies] (ook [target.….dependencies]).
fn parse_cargo(text: &str, file: &str, out: &mut Vec<Dep>) {
    let mut rol: Option<&str> = None;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            let sec = l.trim_matches(|c| c == '[' || c == ']');
            rol = if sec.ends_with("dev-dependencies") {
                Some("dev")
            } else if sec.ends_with("build-dependencies") {
                Some("build")
            } else if sec.ends_with("dependencies") && !sec.starts_with("workspace") {
                Some("gewoon")
            } else {
                None
            };
            continue;
        }
        let Some(r) = rol else { continue };
        let Some((name, rest)) = l.split_once('=') else { continue };
        let name = name.trim();
        if name.is_empty() || name.starts_with('#') || name.contains(' ') {
            continue;
        }
        let rest = rest.trim();
        let versie = if rest.starts_with('{') {
            rest.split("version").nth(1).and_then(|v| v.split_once('=')).map(|(_, v)| unquote(v.split([',', '}']).next().unwrap_or(""))).unwrap_or_else(|| if rest.contains("workspace") { "workspace".into() } else if rest.contains("path") { "lokaal pad".into() } else if rest.contains("git") { "git".into() } else { String::new() })
        } else {
            unquote(rest)
        };
        out.push(Dep { soort: "cargo".into(), naam: name.trim_matches('"').into(), versie, rol: r.into(), bestand: file.into() });
    }
}

fn parse_npm(text: &str, file: &str, out: &mut Vec<Dep>) {
    let Ok(v) = serde_json::from_str::<Value>(text) else { return };
    for (key, rol) in [("dependencies", "gewoon"), ("devDependencies", "dev"), ("peerDependencies", "gewoon"), ("optionalDependencies", "gewoon")] {
        for (name, ver) in v[key].as_object().into_iter().flatten() {
            out.push(Dep { soort: "npm".into(), naam: name.clone(), versie: ver.as_str().unwrap_or("").into(), rol: rol.into(), bestand: file.into() });
        }
    }
}

fn split_req(spec: &str) -> (String, String) {
    let s = spec.trim();
    let end = s.find(|c: char| "<>=!~;[ @".contains(c)).unwrap_or(s.len());
    (s[..end].trim().to_string(), s[end..].split(';').next().unwrap_or("").trim().to_string())
}

fn parse_requirements(text: &str, file: &str, out: &mut Vec<Dep>) {
    for line in text.lines() {
        let l = line.split('#').next().unwrap_or("").trim();
        if l.is_empty() || l.starts_with('-') {
            continue;
        }
        let (naam, versie) = split_req(l);
        if !naam.is_empty() {
            out.push(Dep { soort: "python".into(), naam, versie, rol: "gewoon".into(), bestand: file.into() });
        }
    }
}

/// pyproject.toml: `dependencies = [ … ]` onder [project] (ook over meerdere regels).
fn parse_pyproject(text: &str, file: &str, out: &mut Vec<Dep>) {
    let mut in_project = false;
    let mut collecting = false;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') && !collecting {
            in_project = l == "[project]";
            continue;
        }
        if in_project && !collecting && l.starts_with("dependencies") && l.contains('[') {
            collecting = true;
        }
        if collecting {
            let part = l.split_once('[').map_or(l, |(_, r)| r);
            for item in part.split(',') {
                let it = unquote(item.trim().trim_end_matches(']'));
                if !it.is_empty() {
                    let (naam, versie) = split_req(&it);
                    if !naam.is_empty() {
                        out.push(Dep { soort: "python".into(), naam, versie, rol: "gewoon".into(), bestand: file.into() });
                    }
                }
            }
            if l.contains(']') {
                collecting = false;
            }
        }
    }
}

fn parse_gomod(text: &str, file: &str, out: &mut Vec<Dep>) {
    let mut block = false;
    for line in text.lines() {
        let l = line.split("//").next().unwrap_or("").trim();
        if l.starts_with("require (") {
            block = true;
            continue;
        }
        if block && l == ")" {
            block = false;
            continue;
        }
        let spec = if block { Some(l) } else { l.strip_prefix("require ") };
        if let Some(spec) = spec {
            let mut parts = spec.split_whitespace();
            if let (Some(n), Some(v)) = (parts.next(), parts.next()) {
                out.push(Dep { soort: "go".into(), naam: n.into(), versie: v.into(), rol: if line.contains("// indirect") { "indirect".into() } else { "gewoon".into() }, bestand: file.into() });
            }
        }
    }
}

pub fn lijst(root: &Path) -> Vec<Dep> {
    let mut files = Vec::new();
    manifests(root, root, 0, &mut files);
    let mut out = Vec::new();
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        let rel = f.strip_prefix(root).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
        let name = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        match name.as_str() {
            "Cargo.toml" => parse_cargo(&text, &rel, &mut out),
            "package.json" => parse_npm(&text, &rel, &mut out),
            "pyproject.toml" => parse_pyproject(&text, &rel, &mut out),
            "go.mod" => parse_gomod(&text, &rel, &mut out),
            _ => parse_requirements(&text, &rel, &mut out),
        }
    }
    out
}

/// Licentie van het project zelf: uit Cargo.toml/package.json, anders uit LICENSE/COPYING herkend.
pub fn project_licentie(root: &Path) -> String {
    let mut files: Vec<PathBuf> = ["LICENSE", "LICENSE.md", "LICENSE.txt", "COPYING", "LICENCE"].iter().map(|n| root.join(n)).collect();
    if let Ok(t) = std::fs::read_to_string(root.join("Cargo.toml")) {
        if let Some(l) = t.lines().find_map(|l| l.trim().strip_prefix("license").and_then(|r| r.trim_start().strip_prefix('=')).map(unquote)) {
            return l;
        }
        // `license-file = "…"`: dat bestand eerst bekijken.
        if let Some(f) = t.lines().find_map(|l| l.trim().strip_prefix("license-file").and_then(|r| r.trim_start().strip_prefix('=')).map(unquote)) {
            files.insert(0, root.join(f));
        }
    }
    if let Ok(v) = serde_json::from_str::<Value>(&std::fs::read_to_string(root.join("package.json")).unwrap_or_default()) {
        match v["license"].as_str() {
            Some("UNLICENSED") => return "eigen licentie (alle rechten voorbehouden)".into(),
            Some(l) => return l.into(),
            None => {}
        }
    }
    for path in files {
        let Ok(t) = std::fs::read_to_string(&path) else { continue };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let t = t.to_lowercase();
        return if t.contains("alle rechten voorbehouden") || (t.contains("all rights reserved") && !t.contains("permission is hereby granted")) {
            "eigen licentie (alle rechten voorbehouden)".into()
        } else if t.contains("gnu affero") {
            "AGPL-3.0".into()
        } else if t.contains("gnu lesser") {
            "LGPL".into()
        } else if t.contains("gnu general public license") {
            if t.contains("version 2") { "GPL-2.0".into() } else { "GPL-3.0".into() }
        } else if t.contains("apache license") {
            "Apache-2.0".into()
        } else if t.contains("mozilla public license") {
            "MPL-2.0".into()
        } else if t.contains("permission is hereby granted, free of charge") {
            "MIT".into()
        } else if t.contains("redistribution and use in source and binary forms") {
            "BSD".into()
        } else if t.contains("this is free and unencumbered software") {
            "Unlicense".into()
        } else {
            format!("onbekend (zie {name})")
        };
    }
    String::new()
}

const LOCKS: [&str; 7] = ["Cargo.lock", "package-lock.json", "yarn.lock", "pnpm-lock.yaml", "poetry.lock", "uv.lock", "go.sum"];

pub fn lijst_text(root: &Path) -> String {
    let deps = lijst(root);
    let lic = project_licentie(root);
    let locks: Vec<&str> = LOCKS.iter().copied().filter(|l| root.join(l).is_file()).collect();
    let mut per: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for d in &deps {
        *per.entry(d.soort.as_str()).or_default() += 1;
    }
    let mut out = format!(
        "Licentie van het project: {}\nAfhankelijkheden: {} ({})\nLockbestanden: {}\n",
        if lic.is_empty() { "geen gevonden".into() } else { lic },
        deps.len(),
        per.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "),
        if locks.is_empty() { "geen (versies liggen niet vast)".into() } else { locks.join(", ") }
    );
    for d in deps.iter().take(60) {
        out.push_str(&format!("- [{}] {} {} ({}; {})\n", d.soort, d.naam, if d.versie.is_empty() { "(geen versie)" } else { &d.versie }, d.rol, d.bestand));
    }
    if deps.len() > 60 {
        out.push_str(&format!("(… nog {} meer)\n", deps.len() - 60));
    }
    out
}

/// Waar de pakketregisters staan (in tests één nagebootste server met /crates, /npm en /pypi).
pub struct Registers {
    pub crates: String,
    pub npm: String,
    pub pypi: String,
}

impl Registers {
    pub fn echt() -> Self {
        Self { crates: CRATES_URL.into(), npm: NPM_URL.into(), pypi: PYPI_URL.into() }
    }
}

fn get_json(url: &str) -> Result<Value, String> {
    crate::http::agent(Duration::from_secs(15))
        .get(url)
        .set("User-Agent", "ARNET-Desktop/1.0 (licentiecontrole)")
        .set("Accept", "application/json")
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(404, _) => "niet gevonden".to_string(),
            ureq::Error::Status(429, _) => "te veel verzoeken".to_string(),
            ureq::Error::Status(c, _) => format!("foutcode {c}"),
            _ => "niet bereikbaar".to_string(),
        })?
        .into_json()
        .map_err(|_| "onverwacht antwoord".to_string())
}

fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~@".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Licentie van één pakket bij het register (of de reden waarom niet).
fn licence_of(reg: &Registers, d: &Dep) -> Result<String, String> {
    match d.soort.as_str() {
        "cargo" => {
            let v = get_json(&format!("{}/api/v1/crates/{}", reg.crates.trim_end_matches('/'), enc(&d.naam)))?;
            Ok(v["versions"][0]["license"].as_str().unwrap_or("").to_string())
        }
        "npm" => {
            let v = get_json(&format!("{}/{}/latest", reg.npm.trim_end_matches('/'), enc(&d.naam).replace("%2F", "/")))?;
            Ok(v["license"].as_str().map(str::to_string).or_else(|| v["license"]["type"].as_str().map(str::to_string)).unwrap_or_default())
        }
        "python" => {
            let v = get_json(&format!("{}/pypi/{}/json", reg.pypi.trim_end_matches('/'), enc(&d.naam)))?;
            let info = &v["info"];
            let spdx = info["license_expression"].as_str().unwrap_or("").trim().to_string();
            if !spdx.is_empty() {
                return Ok(spdx);
            }
            let lic = info["license"].as_str().unwrap_or("").trim();
            if !lic.is_empty() && lic.len() <= 40 {
                return Ok(lic.to_string());
            }
            Ok(info["classifiers"].as_array().into_iter().flatten().filter_map(|c| c.as_str()).find_map(|c| c.strip_prefix("License :: OSI Approved :: ")).unwrap_or("").to_string())
        }
        _ => Err("niet gecontroleerd (alleen crates.io, npm en PyPI)".into()),
    }
}

/// Soort van een licentie-uitdrukking (ook "MIT OR Apache-2.0": de ruimste optie telt).
fn kind(expr: &str) -> &'static str {
    let e = expr.replace(['(', ')'], " ");
    let opts: Vec<&str> = e.split(" OR ").flat_map(|p| p.split('/')).map(str::trim).collect();
    let kinds: Vec<&str> = opts
        .iter()
        .map(|o| {
            let o = o.split(" AND ").next().unwrap_or(o).trim();
            let norm = match o {
                "MIT License" => "MIT",
                "Apache Software License" | "Apache 2.0" | "Apache License 2.0" => "Apache-2.0",
                "BSD License" | "BSD" => "BSD-3-Clause",
                x if x.starts_with("GPL-3") || x.contains("GNU General Public License v3") => "GPL-3.0",
                x if x.starts_with("GPL-2") || x.contains("GNU General Public License v2") => "GPL-2.0",
                x if x.starts_with("AGPL") => "AGPL-3.0",
                x if x.starts_with("LGPL") || x.contains("Lesser General Public") => "LGPL-3.0",
                x => x,
            };
            crate::github::licence_kind(norm).0
        })
        .collect();
    for k in ["ruim", "beperkt copyleft", "streng copyleft", "onbekend"] {
        if kinds.contains(&k) {
            return k;
        }
    }
    "geen"
}

pub fn licenties_text(reg: &Registers, root: &Path) -> Result<String, String> {
    let deps: Vec<Dep> = lijst(root).into_iter().filter(|d| d.rol != "dev" && d.rol != "indirect").collect();
    if deps.is_empty() {
        return Ok("Geen (gewone) afhankelijkheden gevonden".into());
    }
    let own = project_licentie(root);
    let own_kind = if own.is_empty() { "geen" } else { kind(&own) };
    let mut rows = Vec::new();
    let mut waarschuwingen = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for d in deps.iter().filter(|d| seen.insert((d.soort.clone(), d.naam.clone()))).take(MAX_LOOKUPS) {
        match licence_of(reg, d) {
            Ok(l) => {
                let k = if l.is_empty() { "geen" } else { kind(&l) };
                rows.push(format!("- [{}] {}: {} ({k})", d.soort, d.naam, if l.is_empty() { "geen licentie opgegeven" } else { &l }));
                if k == "streng copyleft" && own_kind != "streng copyleft" {
                    waarschuwingen.push(format!("{} is streng copyleft ({l}): dan moet jouw software (bij verspreiden) ook onder die licentie", d.naam));
                }
                if k == "geen" || k == "onbekend" {
                    waarschuwingen.push(format!("{}: licentie {} — zelf nagaan", d.naam, if l.is_empty() { "niet opgegeven" } else { "niet herkend" }));
                }
            }
            Err(e) => rows.push(format!("- [{}] {}: {e}", d.soort, d.naam)),
        }
    }
    let more = deps.len().saturating_sub(MAX_LOOKUPS);
    Ok(format!(
        "Licentie van het project: {}\nLicenties van afhankelijkheden (bron: crates.io, npm, PyPI; max. {MAX_LOOKUPS}{}):\n{}\n{}\nInformatie, geen juridisch advies; licenties van indirecte afhankelijkheden zijn niet gecontroleerd.",
        if own.is_empty() { "geen gevonden".into() } else { format!("{own} ({own_kind})") },
        if more > 0 { format!(", nog {more} niet gecontroleerd") } else { String::new() },
        rows.join("\n"),
        if waarschuwingen.is_empty() { "Geen waarschuwingen.".to_string() } else { format!("LET OP:\n- {}", waarschuwingen.join("\n- ")) }
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> (tempfile::TempDir, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("app");
        std::fs::create_dir_all(root.join("web")).unwrap();
        std::fs::create_dir_all(root.join("node_modules/x")).unwrap();
        std::fs::write(root.join("Cargo.toml"), "[package]\nname = \"app\"\nlicense = \"MIT\"\n\n[dependencies]\nserde = { version = \"1\", features = [\"derive\"] }\nregex = \"1.10\"\nkern = { path = \"../kern\" }\n\n[dev-dependencies]\ntempfile = \"3\"\n\n[target.'cfg(unix)'.dependencies]\nlibc = \"0.2\"\n").unwrap();
        std::fs::write(root.join("Cargo.lock"), "").unwrap();
        std::fs::write(root.join("web/package.json"), r#"{"dependencies": {"react": "^18.3.1", "@scope/kit": "1.0.0"}, "devDependencies": {"vitest": "^2"}}"#).unwrap();
        std::fs::write(root.join("requirements.txt"), "requests>=2.31  # http\n-r andere.txt\nnumpy==1.26 ; python_version>'3.8'\n").unwrap();
        std::fs::write(root.join("pyproject.toml"), "[project]\nname = \"x\"\ndependencies = [\n  \"httpx>=0.27\",\n  \"rich\",\n]\n").unwrap();
        std::fs::write(root.join("go.mod"), "module x\n\nrequire (\n\tgithub.com/a/b v1.2.3\n\tgithub.com/c/d v0.1.0 // indirect\n)\n").unwrap();
        std::fs::write(root.join("node_modules/x/package.json"), r#"{"dependencies": {"verborgen": "1"}}"#).unwrap();
        (d, root)
    }

    #[test]
    fn manifests_lezen() {
        let (_d, root) = project();
        let deps = lijst(&root);
        let find = |n: &str| deps.iter().find(|d| d.naam == n).cloned().unwrap_or_else(|| panic!("{n} ontbreekt: {deps:?}"));
        assert_eq!((find("serde").versie.as_str(), find("serde").rol.as_str()), ("1", "gewoon"));
        assert_eq!(find("kern").versie, "lokaal pad");
        assert_eq!(find("tempfile").rol, "dev");
        assert_eq!(find("libc").rol, "gewoon");
        assert_eq!((find("@scope/kit").soort.as_str(), find("vitest").rol.as_str()), ("npm", "dev"));
        assert_eq!(find("requests").versie, ">=2.31");
        assert_eq!(find("numpy").versie, "==1.26");
        assert!(deps.iter().any(|d| d.naam == "httpx") && deps.iter().any(|d| d.naam == "rich"));
        assert_eq!(find("github.com/c/d").rol, "indirect");
        assert!(!deps.iter().any(|d| d.naam == "verborgen"), "node_modules overgeslagen");
        let t = lijst_text(&root);
        assert!(t.contains("Licentie van het project: MIT") && t.contains("Lockbestanden: Cargo.lock"), "{t}");
    }

    #[test]
    fn licentie_van_het_project_herkennen() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(project_licentie(d.path()), "");
        std::fs::write(d.path().join("LICENSE"), "GNU AFFERO GENERAL PUBLIC LICENSE\nVersion 3").unwrap();
        assert_eq!(project_licentie(d.path()), "AGPL-3.0");
        std::fs::write(d.path().join("LICENSE"), "Permission is hereby granted, free of charge, to any person").unwrap();
        assert_eq!(project_licentie(d.path()), "MIT");
        // Eigen licentie via license-file (zoals ARNET zelf)
        std::fs::write(d.path().join("EIGEN.txt"), "Alle rechten voorbehouden.").unwrap();
        std::fs::write(d.path().join("Cargo.toml"), "[package]\nlicense-file = \"EIGEN.txt\"\n").unwrap();
        assert_eq!(project_licentie(d.path()), "eigen licentie (alle rechten voorbehouden)");
        // De echte ARNET-kern
        assert_eq!(project_licentie(Path::new(env!("CARGO_MANIFEST_DIR"))), "eigen licentie (alle rechten voorbehouden)");
        assert_eq!(kind("MIT OR Apache-2.0"), "ruim");
        assert_eq!(kind("GPL-3.0-only"), "streng copyleft");
        assert_eq!(kind("Apache Software License"), "ruim");
    }

    #[test]
    fn licenties_opzoeken_met_waarschuwingen() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("app");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("Cargo.toml"), "[package]\nlicense = \"MIT\"\n[dependencies]\nserde = \"1\"\ngpl-ding = \"1\"\n").unwrap();
        std::fs::write(root.join("requirements.txt"), "requests\nonbekend-pakket\n").unwrap();
        std::fs::write(root.join("go.mod"), "require github.com/a/b v1.0.0\n").unwrap();
        let (url, seen) = crate::youtube::tests::server(vec![
            ("200 OK", vec![], serde_json::json!({"versions": [{"license": "MIT OR Apache-2.0"}]}).to_string()),
            ("200 OK", vec![], serde_json::json!({"versions": [{"license": "GPL-3.0-only"}]}).to_string()),
            ("200 OK", vec![], serde_json::json!({"info": {"license_expression": "Apache-2.0"}}).to_string()),
            ("404 Not Found", vec![], "{}".to_string()),
        ]);
        let reg = Registers { crates: format!("{url}/crates"), npm: format!("{url}/npm"), pypi: format!("{url}/pypi") };
        let out = licenties_text(&reg, &root).unwrap();
        assert!(out.contains("Licentie van het project: MIT (ruim)"), "{out}");
        assert!(out.contains("[cargo] serde: MIT OR Apache-2.0 (ruim)") && out.contains("[python] requests: Apache-2.0 (ruim)"), "{out}");
        assert!(out.contains("LET OP") && out.contains("gpl-ding is streng copyleft"), "{out}");
        assert!(out.contains("[python] onbekend-pakket: niet gevonden"));
        assert!(out.contains("[go] github.com/a/b: niet gecontroleerd"), "{out}");
        let s = seen.lock().unwrap();
        assert_eq!(s[0].1, "/crates/api/v1/crates/serde");
        assert_eq!(s[2].1, "/pypi/pypi/requests/json");
        assert!(s[0].2.to_lowercase().contains("user-agent: arnet-desktop/1.0"));
    }

    /// Echt (niet in CI): afhankelijkheden en licenties van de ARNET-kern zelf, via het echte crates.io.
    /// Draaien met `cargo test --lib afhankelijkheden::tests::echt -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn echt_eigen_kern() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        println!("{}", lijst_text(root).lines().take(4).collect::<Vec<_>>().join("\n"));
        let out = licenties_text(&Registers::echt(), root).unwrap();
        println!("{out}");
        assert!(out.contains("[cargo] serde:"));
    }
}
