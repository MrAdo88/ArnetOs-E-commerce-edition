//! Back-up en terugzetten: één versleuteld bestand met de database, de instellingen en het
//! actielogboek. Beveiligd met een wachtwoord dat de gebruiker zelf kiest.
//!
//! - Versleuteling: Argon2id (wachtwoord → sleutel) + XChaCha20-Poly1305 (versleutelen én
//!   controleren dat er niets aan het bestand veranderd is).
//! - API-sleutels en wachtwoorden in de keyring gaan er bewust NIET in.
//! - Terugzetten kan alleen met de noodstop aan, zodat geen agent tussendoor iets doet.

use crate::store::{append_log, emergency_active, now, Paths};
use argon2::Argon2;
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use rand_core::{OsRng, RngCore};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::Path;

const MAGIC: &[u8; 10] = b"ARNETBAK1\n";
pub const EXTENSION: &str = "arnetbak";
pub const MIN_PASSWORD: usize = 10;

#[derive(Serialize, Deserialize)]
struct Archive {
    created_at: String,
    version: String,
    /// SQLite-database (binair), base64-gecodeerd.
    database: String,
    settings: Option<String>,
    log: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct BackupInfo {
    pub path: String,
    pub size_bytes: u64,
    pub created_at: String,
}

fn key(password: &str, salt: &[u8]) -> Result<[u8; 32], String> {
    let mut out = [0u8; 32];
    Argon2::default().hash_password_into(password.as_bytes(), salt, &mut out).map_err(|e| format!("Sleutel maken mislukt: {e}"))?;
    Ok(out)
}

fn b64() -> base64::engine::GeneralPurpose {
    base64::engine::general_purpose::STANDARD
}

/// Maakt een versleutelde back-up in `dest` (een bestaand bestand wordt niet overschreven).
pub fn create(conn: &Connection, paths: &Paths, password: &str, dest: &Path) -> Result<BackupInfo, String> {
    use base64::Engine;
    if password.chars().count() < MIN_PASSWORD {
        return Err(format!("Kies een wachtwoord van minstens {MIN_PASSWORD} tekens"));
    }
    if dest.exists() {
        return Err("Er staat al een bestand met deze naam — kies een andere naam".into());
    }
    // Een consistente kopie van de database, ook terwijl de agents draaien.
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let copy = work.path().join("arnet.db");
    conn.execute("VACUUM INTO ?1", [copy.to_string_lossy()]).map_err(|e| format!("Database kopiëren mislukt: {e}"))?;
    let archive = Archive {
        created_at: now(),
        version: env!("CARGO_PKG_VERSION").into(),
        database: b64().encode(std::fs::read(&copy).map_err(|e| e.to_string())?),
        settings: std::fs::read_to_string(paths.settings_file()).ok(),
        log: std::fs::read_to_string(paths.log_file()).ok(),
    };
    let plain = serde_json::to_vec(&archive).map_err(|e| e.to_string())?;

    let mut salt = [0u8; 16];
    let mut nonce = [0u8; 24];
    OsRng.fill_bytes(&mut salt);
    OsRng.fill_bytes(&mut nonce);
    let cipher = XChaCha20Poly1305::new(&key(password, &salt)?.into());
    let sealed = cipher.encrypt(XNonce::from_slice(&nonce), plain.as_slice()).map_err(|_| "Versleutelen mislukt")?;

    let mut out = Vec::with_capacity(MAGIC.len() + 40 + sealed.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&sealed);
    // Maak geen gedeeltelijk .arnetbak-bestand zichtbaar bij een crash of volle schijf.
    // persist_noclobber voorkomt bovendien overschrijven bij gelijktijdige opslag.
    use std::io::Write;
    let dir = dest.parent().ok_or("Ongeldig back-uppad")?;
    let mut staging = tempfile::NamedTempFile::new_in(dir).map_err(|e| format!("Back-up voorbereiden mislukt: {e}"))?;
    staging.write_all(&out).map_err(|e| format!("Back-up schrijven mislukt: {e}"))?;
    staging.as_file().sync_all().map_err(|e| format!("Back-up synchroniseren mislukt: {e}"))?;
    staging.persist_noclobber(dest).map_err(|e| format!("Back-up opslaan mislukt: {e}"))?;
    append_log(paths, "gebruiker", "Back-up gemaakt", &format!("{} (versleuteld, zonder API-sleutels)", dest.display()))?;
    Ok(BackupInfo { path: dest.to_string_lossy().into(), size_bytes: out.len() as u64, created_at: archive.created_at })
}

fn open(password: &str, file: &Path) -> Result<Archive, String> {
    let data = std::fs::read(file).map_err(|e| format!("Back-up lezen mislukt: {e}"))?;
    if data.len() < MAGIC.len() + 40 || &data[..MAGIC.len()] != MAGIC {
        return Err("Dit is geen ARNET-back-up".into());
    }
    let rest = &data[MAGIC.len()..];
    let (salt, rest) = rest.split_at(16);
    let (nonce, sealed) = rest.split_at(24);
    let cipher = XChaCha20Poly1305::new(&key(password, salt)?.into());
    let plain = cipher
        .decrypt(XNonce::from_slice(nonce), sealed)
        .map_err(|_| "Verkeerd wachtwoord, of het bestand is beschadigd".to_string())?;
    serde_json::from_slice(&plain).map_err(|_| "De back-up is onleesbaar".to_string())
}

/// Zet een back-up terug. Alleen met de noodstop aan. Het huidige actielogboek blijft bewaard
/// (het is het spoor van wat er gebeurd is); is er nog geen logboek, dan komt dat uit de back-up.
pub fn restore(conn: &mut Connection, paths: &Paths, password: &str, file: &Path) -> Result<String, String> {
    use base64::Engine;
    if !emergency_active(paths) {
        return Err("Zet eerst de noodstop aan, zodat geen agent iets doet tijdens het terugzetten".into());
    }
    let archive = open(password, file)?;
    // Preflight voordat de bestaande database ook maar één wijziging krijgt:
    // malformed/ongeldige instellingen en een kapotte migratie moeten veilig falen.
    let restored_settings = archive.settings.as_deref().map(|raw| {
        let s: crate::store::Settings = serde_json::from_str(raw)
            .map_err(|e| format!("Instellingen in de back-up zijn beschadigd: {e}"))?;
        s.validate().map_err(|e| format!("Instellingen in de back-up zijn ongeldig: {e}"))?;
        Ok::<_, String>(s)
    }).transpose()?;
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let db = work.path().join("arnet.db");
    std::fs::write(&db, b64().decode(&archive.database).map_err(|_| "De back-up is onleesbaar")?).map_err(|e| e.to_string())?;
    let src = Connection::open(&db).map_err(|e| format!("Database in de back-up is onleesbaar: {e}"))?;
    let ok: String = src.query_row("PRAGMA integrity_check", [], |r| r.get(0)).map_err(|e| e.to_string())?;
    if ok != "ok" {
        return Err("De database in de back-up is beschadigd".into());
    }
    // Voer alle forward-only migraties op de tijdelijke database uit. Een fout
    // mag de bestaande database niet halverwege een restore beschadigen.
    crate::db::migrate(&src).map_err(|e| format!("Database in de back-up kan niet worden bijgewerkt: {e}"))?;
    // Migraties kunnen een eerder geldige back-up alsnog ongeldig maken.
    // Controleer daarom opnieuw voordat de live database wordt aangeraakt.
    let migrated_ok: String = src.query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .map_err(|e| format!("Databasecontrole na migratie mislukt: {e}"))?;
    if migrated_ok != "ok" {
        return Err("De gemigreerde database in de back-up is beschadigd".into());
    }
    let foreign_key_errors: i64 = src.query_row(
        "SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| r.get(0)
    ).map_err(|e| format!("Referentiecontrole na migratie mislukt: {e}"))?;
    if foreign_key_errors != 0 {
        return Err("De gemigreerde database bevat ongeldige verwijzingen".into());
    }
    {
        let backup = rusqlite::backup::Backup::new(&src, conn).map_err(|e| format!("Terugzetten mislukt: {e}"))?;
        backup.run_to_completion(256, std::time::Duration::from_millis(5), None).map_err(|e| format!("Terugzetten mislukt: {e}"))?;
    }
    if let Some(settings) = &restored_settings {
        // Gebruik dezelfde unieke tijdelijke bestanden als normale instellingenopslag.
        // Dit voorkomt gedeeltelijk geschreven instellingen.json bestanden.
        crate::store::write_json(&paths.settings_file(), settings)?;
        crate::http::set_proxy(&settings.proxy_url);
    }
    let log_missing = std::fs::metadata(paths.log_file()).map(|m| m.len() == 0).unwrap_or(true);
    if let (true, Some(log)) = (log_missing, &archive.log) {
        std::fs::create_dir_all(&paths.data_dir).map_err(|e| e.to_string())?;
        std::fs::write(paths.log_file(), log).map_err(|e| e.to_string())?;
    }
    let detail = format!("{} (gemaakt {}). Vul je API-sleutels opnieuw in bij Instellingen.", file.display(), archive.created_at);
    append_log(paths, "gebruiker", "Back-up teruggezet", &detail)?;
    Ok(archive.created_at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{load_settings, read_log, save_settings, set_emergency_stop, Settings};

    fn setup() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p)
    }

    #[test]
    fn backup_round_trip_needs_password_and_emergency_stop() {
        let (d, p) = setup();
        let conn = crate::db::open(&p).unwrap();
        crate::tasks::create(&conn, "finance", "Bewaar mij", "", false).unwrap();
        save_settings(&p, &Settings { company_name: "Arnet Test BV".into(), ..Settings::default() }).unwrap();
        let file = d.path().join("back-up.arnetbak");

        assert!(create(&conn, &p, "kort", &file).unwrap_err().contains("minstens 10"));
        let info = create(&conn, &p, "een lang wachtwoord", &file).unwrap();
        assert!(info.size_bytes > 100);
        let original = std::fs::read(&file).unwrap();
        assert!(create(&conn, &p, "een lang wachtwoord", &file).is_err(), "nooit overschrijven");
        let raw = std::fs::read(&file).unwrap();
        assert_eq!(raw, original, "een bestaande back-up mag nooit overschreven worden");
        assert!(!raw.windows(13).any(|w| w == b"Arnet Test BV"), "inhoud is versleuteld");

        // Andere pc: lege database en instellingen.
        let (_d2, p2) = setup();
        let mut conn2 = crate::db::open(&p2).unwrap();
        assert!(restore(&mut conn2, &p2, "een lang wachtwoord", &file).unwrap_err().contains("noodstop"));
        set_emergency_stop(&p2, true, "terugzetten").unwrap();
        assert!(restore(&mut conn2, &p2, "verkeerd wachtwoord!", &file).unwrap_err().contains("Verkeerd wachtwoord"));
        restore(&mut conn2, &p2, "een lang wachtwoord", &file).unwrap();
        assert_eq!(load_settings(&p2).unwrap().company_name, "Arnet Test BV");
        assert!(crate::tasks::list(&conn2, 10).unwrap().iter().any(|t| t.title == "Bewaar mij"));
        assert_eq!(read_log(&p2, 1).unwrap()[0].action, "Back-up teruggezet");
    }

    #[test]
    fn ongeldige_instellingen_in_backup_veranderen_bestaande_data_niet() {
        let (source_dir, source) = setup();
        let source_conn = crate::db::open(&source).unwrap();
        crate::tasks::create(&source_conn, "finance", "Back-uptaak", "", false).unwrap();
        std::fs::create_dir_all(&source.config_dir).unwrap();
        std::fs::write(source.settings_file(), "{ongeldige json").unwrap();
        let file = source_dir.path().join("ongeldig.arnetbak");
        create(&source_conn, &source, "een lang wachtwoord", &file).unwrap();

        let (_target_dir, target) = setup();
        let mut destination = crate::db::open(&target).unwrap();
        let own = crate::tasks::create(&destination, "finance", "Bestaande taak", "", false).unwrap();
        save_settings(&target, &Settings { company_name: "Bestaande winkel".into(), ..Settings::default() }).unwrap();
        set_emergency_stop(&target, true, "testrestore").unwrap();
        assert!(restore(&mut destination, &target, "een lang wachtwoord", &file)
            .unwrap_err().contains("Instellingen in de back-up zijn beschadigd"));
        assert_eq!(crate::tasks::get(&destination, own.id).unwrap().title, "Bestaande taak");
        assert_eq!(load_settings(&target).unwrap().company_name, "Bestaande winkel");
    }

    #[test]
    fn tampered_or_foreign_files_are_refused() {
        let (d, p) = setup();
        let conn = crate::db::open(&p).unwrap();
        let file = d.path().join("b.arnetbak");
        create(&conn, &p, "een lang wachtwoord", &file).unwrap();
        let mut raw = std::fs::read(&file).unwrap();
        let last = raw.len() - 1;
        raw[last] ^= 1;
        let bad = d.path().join("kapot.arnetbak");
        std::fs::write(&bad, &raw).unwrap();
        set_emergency_stop(&p, true, "test").unwrap();
        let mut conn = conn;
        assert!(restore(&mut conn, &p, "een lang wachtwoord", &bad).unwrap_err().contains("beschadigd"));
        let other = d.path().join("foto.jpg");
        std::fs::write(&other, b"geen back-up, maar een foto").unwrap();
        assert_eq!(restore(&mut conn, &p, "een lang wachtwoord", &other).unwrap_err(), "Dit is geen ARNET-back-up");
    }
}
