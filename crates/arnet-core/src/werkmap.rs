//! Lokale sessies (B418): een ARIA-sessie die bij één map op deze computer hoort, zoals een sessie van een
//! codeerassistent in een projectmap. In die sessie kan ARIA de map bekijken, bestanden lezen en doorzoeken,
//! bestanden maken of aanpassen (alleen na jouw klik op Toepassen, met automatische back-up) en terminalopdrachten
//! voorstellen die in die map draaien (alleen na jouw klik op Uitvoeren).
//!
//! Geen tweede systeem (B208): lezen, zoeken en wijzigen gaan via dezelfde veilige code als de eigen ArnetOS-broncode
//! (`arnet_broncode`: geen `..`, geen symlinks naar buiten, geen sleutelbestanden, back-up vóór elke schrijfactie,
//! diff, noodstop, actielogboek), alleen met de werkmap als hoofdmap. Welke mappen mogen volgt de regels van
//! Computertoegang (`computer::check_root`): niet je hele persoonlijke map, geen systeemmappen, geen mappen met
//! sleutels of browsergegevens, niet de eigen mappen van ARNET.
//!
//! Een nieuwe werkmap maken gebeurt alleen op jouw verzoek in het scherm, onder Documenten/ARNET Werk/<naam>.

use std::path::{Path, PathBuf};

use rusqlite::{params, Connection};

use crate::arnet_broncode::{self, Doel, EditReport};
use crate::store::Paths;

/// De map waaronder nieuwe werkmappen komen: Documenten/ARNET Werk (of de persoonlijke map als er geen Documenten is).
pub fn basis() -> PathBuf {
    dirs::document_dir().or_else(dirs::home_dir).unwrap_or_else(|| PathBuf::from(".")).join("ARNET Werk")
}

/// Een veilige mapnaam uit wat de gebruiker typte: letters, cijfers, spatie, `-` en `_`; hooguit 60 tekens.
pub fn mapnaam(naam: &str) -> Result<String, String> {
    let schoon: String = naam
        .trim()
        .chars()
        .map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') { c } else { '-' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let schoon = schoon.trim_matches(|c| c == '-' || c == ' ' || c == '_').chars().take(60).collect::<String>();
    let schoon = schoon.trim().to_string();
    if schoon.is_empty() {
        return Err("Geef de nieuwe map een naam (letters of cijfers)".into());
    }
    // Windows kent een paar namen die geen map mogen zijn.
    let gereserveerd = ["con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "lpt1", "lpt2", "lpt3"];
    if gereserveerd.contains(&schoon.to_lowercase().as_str()) {
        return Err("Deze naam kan Windows niet als map gebruiken; kies een andere".into());
    }
    Ok(schoon)
}

/// Maakt een nieuwe werkmap `basis/<naam>` (bestaat hij al, dan wordt die gebruikt) en controleert hem.
pub fn maak(paths: &Paths, naam: &str) -> Result<PathBuf, String> {
    maak_in(paths, &basis(), naam)
}

pub fn maak_in(paths: &Paths, basis: &Path, naam: &str) -> Result<PathBuf, String> {
    let naam = mapnaam(naam)?;
    let map = basis.join(&naam);
    std::fs::create_dir_all(&map).map_err(|e| format!("Kan de map niet maken: {e}"))?;
    kies(paths, &map.to_string_lossy())
}

/// Mag deze bestaande map een werkmap zijn? Zelfde regels als Computertoegang. Geeft het echte pad terug.
pub fn kies(paths: &Paths, raw: &str) -> Result<PathBuf, String> {
    let echt = crate::computer::check_root(paths, raw)?;
    // Geen hele schijf of te brede map: ook een map direct onder de schijf (C:\Users) niet.
    if echt.parent().and_then(Path::parent).is_none() {
        return Err("Kies een map voor één project, niet een hele schijf of een map daar vlak onder".into());
    }
    Ok(echt)
}

/// Koppelt een werkmap aan een sessie (of haalt hem weg met `None`).
pub fn koppel(conn: &Connection, conversation_id: i64, map: Option<&Path>) -> Result<(), String> {
    let waarde = map.map(arnet_broncode::toonpad).unwrap_or_default();
    let n = conn
        .execute("UPDATE conversations SET werkmap = ?1 WHERE id = ?2", params![waarde, conversation_id])
        .map_err(|e| e.to_string())?;
    if n == 0 {
        return Err("Deze sessie bestaat niet (meer)".into());
    }
    Ok(())
}

/// De werkmap van een sessie, als die er een heeft en de map nog bestaat.
pub fn van(conn: &Connection, conversation_id: i64) -> Option<PathBuf> {
    let map: String = conn.query_row("SELECT werkmap FROM conversations WHERE id = ?1", [conversation_id], |r| r.get(0)).ok()?;
    let p = PathBuf::from(map.trim());
    (!map.trim().is_empty() && p.is_dir()).then_some(p)
}

/// De werkmap van een sessie, of een duidelijke fout als die er niet (meer) is.
pub fn vereist(conn: &Connection, conversation_id: i64) -> Result<PathBuf, String> {
    let map: String = conn
        .query_row("SELECT werkmap FROM conversations WHERE id = ?1", [conversation_id], |r| r.get(0))
        .map_err(|_| "Deze sessie bestaat niet (meer)".to_string())?;
    if map.trim().is_empty() {
        return Err("Deze sessie heeft geen werkmap. Start een lokale sessie of kies een map voor deze sessie".into());
    }
    let p = PathBuf::from(map.trim());
    if !p.is_dir() {
        return Err(format!("De werkmap {} bestaat niet meer op deze computer", map.trim()));
    }
    Ok(p)
}

/// Meldingen van de broncodefuncties gaan over "de ArnetOS-broncode"; in een werkmap klopt dat niet.
fn in_werkmap(t: String) -> String {
    t.replace("binnen de ArnetOS-broncode", "in je werkmap")
        .replace("ArnetOS-broncodemap", "werkmap")
        .replace("Broncodemap", "Werkmap")
        .replace("; geef een submap op zoals crates/arnet-core/src", "; geef een submap op")
        .replace("gebruik arnet.zoeken om het juiste deel te vinden", "zoek eerst het juiste deel en lees dat stuk")
}

/// Bestanden in de werkmap (of een submap), zonder sleutelbestanden en mappen als `node_modules`/`target`/`.git`.
pub fn lijst(map: &Path, sub: &str) -> Result<String, String> {
    let lijst = arnet_broncode::list_files(map, sub).map_err(in_werkmap)?;
    Ok(if lijst.trim().is_empty() { "De werkmap is nog leeg.".to_string() } else { lijst })
}

/// Een stuk van een bestand in de werkmap (met regelnummers, hooguit `MAX_FRAGMENT` regels).
pub fn lees(map: &Path, rel: &str, van: usize, tot: usize) -> Result<String, String> {
    arnet_broncode::read_range(map, rel, van, tot).map_err(in_werkmap)
}

/// Zoeken op woorden in de bestanden van de werkmap.
pub fn zoek(map: &Path, tekst: &str) -> Result<String, String> {
    arnet_broncode::search(map, tekst).map_err(in_werkmap)
}

/// Een bestand in de werkmap maken (`oud` leeg) of aanpassen. Zonder `bevestigd` wordt niets geschreven: alleen de diff.
#[allow(clippy::too_many_arguments)]
pub fn wijzig(paths: &Paths, map: &Path, rel: &str, oud: Option<&str>, nieuw: &str, reden: &str, bevestigd: bool) -> EditReport {
    let mut rep = arnet_broncode::edit_file_in(paths, map, rel, oud, nieuw, reden, bevestigd, Doel::Werkmap);
    rep.error = in_werkmap(rep.error);
    rep.message = in_werkmap(rep.message);
    rep
}

/// Een wijziging in de werkmap terugzetten (alleen een back-up die bij déze werkmap hoort).
pub fn terugzetten(paths: &Paths, map: &Path, backup_id: &str) -> Result<String, String> {
    arnet_broncode::restore_backup_in(paths, map, backup_id, Doel::Werkmap)
}

/// Hooguit zoveel bestanden noemt ARIA's beschrijving van de werkmap.
const FEIT_BESTANDEN: usize = 40;

/// Wat ARIA over de werkmap van deze sessie weet (voor haar opdracht): welke map, de eerste bestanden en wat ze kan.
pub fn feit(map: &Path) -> String {
    let bestanden = arnet_broncode::list_files(map, "").unwrap_or_default();
    let regels: Vec<&str> = bestanden.lines().filter(|l| !l.starts_with('(')).collect();
    let inhoud = if regels.is_empty() {
        "de map is nog leeg".to_string()
    } else {
        let meer = if regels.len() > FEIT_BESTANDEN { format!(" (en nog {} meer)", regels.len() - FEIT_BESTANDEN) } else { String::new() };
        format!("bestanden: {}{meer}", regels.iter().take(FEIT_BESTANDEN).copied().collect::<Vec<_>>().join(", "))
    };
    format!(
        "LOKALE SESSIE: deze sessie werkt in de map {} ({inhoud}). Werk hier zoals een codeerassistent in een projectmap: \
bekijk de map (map_bekijken), zoek (map_zoeken) en lees eerst (map_lezen) voordat je iets voorstelt; maak of wijzig bestanden met \
map_wijzigen (bestand = pad binnen de map, oud = exacte bestaande tekst of leeg voor een nieuw bestand, nieuw, reden); dat is een \
VOORSTEL dat de gebruiker met Toepassen goedkeurt (met back-up). Een terminal_opdracht draait in deze map tenzij je een andere \
\"map\" geeft. Gebruik paden binnen de map, nooit `..`. Zeg nooit dat iets al veranderd of gedraaid is voordat je de uitkomst zag.",
        arnet_broncode::toonpad(map)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(dir: &Path) -> Paths {
        Paths { config_dir: dir.join("cfg"), data_dir: dir.join("data") }
    }

    fn tmp(naam: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("arnet-werkmap-{naam}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn b418_mapnaam_is_veilig() {
        assert_eq!(mapnaam("  Mijn webshop  ").unwrap(), "Mijn webshop");
        assert_eq!(mapnaam("../../etc").unwrap(), "etc");
        assert_eq!(mapnaam("a/b\\c:d").unwrap(), "a-b-c-d");
        assert!(mapnaam("  ").is_err());
        assert!(mapnaam("...").is_err());
        assert!(mapnaam("CON").is_err());
        assert_eq!(mapnaam(&"x".repeat(100)).unwrap().chars().count(), 60);
    }

    #[test]
    fn b418_maken_lezen_zoeken_en_wijzigen_alleen_na_bevestiging() {
        let d = tmp("werk");
        let p = paths(&d);
        let map = maak_in(&p, &d.join("ARNET Werk"), "Project A").unwrap();
        assert!(map.ends_with("Project A"));
        assert_eq!(lijst(&map, "").unwrap(), "De werkmap is nog leeg.");

        // Voorstel: er wordt niets geschreven.
        let r = wijzig(&p, &map, "src/hallo.py", None, "print('hallo')\n", "test", false);
        assert_eq!(r.permission, "bevestigen", "{}", r.message);
        assert!(r.message.contains("in je werkmap te maken") && !r.message.contains("opnieuw bouwen"), "{}", r.message);
        assert!(!map.join("src/hallo.py").exists());

        // Na bevestiging: geschreven, met back-up die de map onthoudt.
        let r = wijzig(&p, &map, "src/hallo.py", None, "print('hallo')\n", "test", true);
        assert_eq!(r.state, "klaar", "{}", r.message);
        assert_eq!(std::fs::read_to_string(map.join("src/hallo.py")).unwrap(), "print('hallo')\n");
        assert!(lijst(&map, "").unwrap().contains("src/hallo.py"));
        assert!(lees(&map, "src/hallo.py", 1, 10).unwrap().contains("1: print('hallo')"));
        assert!(zoek(&map, "hallo").unwrap().contains("src/hallo.py"));

        // Aanpassen en terugzetten in dezelfde map.
        let r2 = wijzig(&p, &map, "src/hallo.py", Some("hallo"), "dag", "test", true);
        assert_eq!(r2.state, "klaar", "{}", r2.message);
        assert!(terugzetten(&p, &map, &r2.backup_id).unwrap().contains("teruggezet"));
        assert_eq!(std::fs::read_to_string(map.join("src/hallo.py")).unwrap(), "print('hallo')\n");

        // Een back-up uit deze werkmap gaat niet terug in een andere map, en staat niet bij de ArnetOS-back-ups.
        let ander = maak_in(&p, &d.join("ARNET Werk"), "Project B").unwrap();
        assert!(terugzetten(&p, &ander, &r2.backup_id).is_err());
        assert!(arnet_broncode::restore_backup(&p, &map, &r2.backup_id).is_err());
        assert!(arnet_broncode::list_backups(&p).is_empty());

        // Nooit buiten de map, nooit sleutelbestanden.
        assert_ne!(wijzig(&p, &map, "../buiten.txt", None, "x", "test", true).state, "klaar");
        assert_ne!(wijzig(&p, &map, ".env", None, "A=1", "test", true).state, "klaar");
        assert!(lees(&map, "../buiten.txt", 1, 5).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn b418_geen_brede_of_eigen_mappen() {
        let d = tmp("regels");
        let p = paths(&d);
        std::fs::create_dir_all(&p.data_dir).unwrap();
        assert!(kies(&p, "relatief/pad").is_err());
        assert!(kies(&p, &p.data_dir.to_string_lossy()).is_err(), "de eigen mappen van ARNET niet");
        if let Some(home) = dirs::home_dir() {
            assert!(kies(&p, &home.to_string_lossy()).is_err(), "niet de hele persoonlijke map");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn b418_feit_noemt_map_en_bestanden() {
        let d = tmp("feit");
        std::fs::write(d.join("index.html"), "<h1>hoi</h1>").unwrap();
        let f = feit(&d);
        assert!(f.contains("LOKALE SESSIE") && f.contains("index.html") && f.contains("map_wijzigen"), "{f}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn b418_sessie_koppelen() {
        let d = tmp("koppel");
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE conversations (id INTEGER PRIMARY KEY, werkmap TEXT NOT NULL DEFAULT ''); INSERT INTO conversations (id) VALUES (1);").unwrap();
        assert!(van(&conn, 1).is_none());
        assert!(vereist(&conn, 1).is_err());
        koppel(&conn, 1, Some(&d)).unwrap();
        assert_eq!(van(&conn, 1).unwrap().canonicalize().unwrap(), d.canonicalize().unwrap());
        koppel(&conn, 1, None).unwrap();
        assert!(van(&conn, 1).is_none());
        assert!(koppel(&conn, 99, None).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
