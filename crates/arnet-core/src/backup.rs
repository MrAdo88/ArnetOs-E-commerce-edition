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
    let _settings_lock = crate::store::settings_write_lock(paths)?;
    recover_pending_log(paths)?;
    // Een consistente kopie van de database, ook terwijl de agents draaien.
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;
    let copy = work.path().join("arnet.db");
    conn.execute("VACUUM INTO ?1", [copy.to_string_lossy()]).map_err(|e| format!("Database kopiëren mislukt: {e}"))?;
    let snapshot = Connection::open(&copy).map_err(|e| e.to_string())?;
    use rusqlite::OptionalExtension;
    let settings: Option<String> = snapshot.query_row("SELECT payload FROM settings_state WHERE id=1", [], |r| r.get(0)).optional().map_err(crate::db::err)?;
    let settings = match settings {
        Some(raw) => Some(raw),
        None => match std::fs::read_to_string(paths.settings_file()) {
            Ok(raw) => Some(raw),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("Instellingen lezen mislukt: {e}")),
        },
    };
    let log = {
        let _log_lock = crate::store::log_write_lock(paths)?;
        // Bytes, not read_to_string: one invalid UTF-8 line (which read_log skips) must not
        // make every backup impossible. Valid lines stay byte-identical; only bad bytes become U+FFFD.
        match std::fs::read(paths.log_file()) {
            Ok(log) => Some(String::from_utf8_lossy(&log).into_owned()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("Actielogboek lezen mislukt: {e}")),
        }
    };
    let archive = Archive {
        created_at: now(),
        version: env!("CARGO_PKG_VERSION").into(),
        database: b64().encode(std::fs::read(&copy).map_err(|e| e.to_string())?),
        settings,
        log,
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
/// Restores private data only if an independently signed public-knowledge
/// checkpoint (when activated by a reviewed publisher build) still matches
/// the candidate backup. A mismatch is rejected BEFORE any live DB writes.
pub fn restore(conn: &mut Connection, paths: &Paths, password: &str, file: &Path) -> Result<String, String> {
    crate::brain_checkpoint::with_restore_checkpoint_lock(paths, || {
        restore_with_knowledge_guard(conn, paths, password, file, |candidate| {
            // The publisher and OS checkpoint trust lists are deliberately empty
            // in production until a future, separately reviewed release.
            if !crate::brain_checkpoint::trusted_checkpoint_configured() {
                return Ok(());
            }
            crate::brain_checkpoint::verify_local_against_trusted_checkpoint_while_locked(candidate)
                .map_err(|reason| format!(
                    concat!(
                        "Back-up niet teruggezet: de openbare kennisrevisies komen niet overeen ",
                        "met het beveiligde OS-controlepunt ({}). ",
                        "Je bestaande gegevens zijn niet overschreven. ",
                        "Gebruik een back-up met passende geverifieerde kennis, of werk de ",
                        "kennis eerst bij via een vertrouwde bron. ",
                        "De veiligheidscontrole kan niet worden overgeslagen."
                    ),
                    reason
                ))
        })
    })
}
/// This isolated guard seam lets regression tests simulate a signed
/// checkpoint mismatch without installing real credentials or test signing
/// keys into the production application. All normal callers use restore().
fn restore_with_knowledge_guard(
    conn: &mut Connection, paths: &Paths, password: &str, file: &Path,
    verify_knowledge: impl FnOnce(&Connection) -> Result<(), String>,
) -> Result<String, String> {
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
    // Critical restore gate: validate the candidate's public releases against
    // an independently signed OS credential + sidecar BEFORE touching live
    // settings, task data, logs, or the SQLite backup destination.
    // Fail closed for missing, expired, corrupt, revoked, older or mismatched
    // signed checkpoints; the restored DB is only a temporary candidate.
    verify_knowledge(&src)?;
    // De instellingen staan IN dezelfde SQLite-commit als de teruggezette gegevens.
    // Geen rename van een live WAL-bestand en geen tweede bestandscommit achteraf.
    let _settings_lock = crate::store::settings_write_lock(paths)?;
    if !emergency_active(paths) {
        return Err("De noodstop is intussen opgeheven; terugzetten afgebroken".into());
    }
    if !conn.is_autocommit() {
        return Err("Sluit de lopende databasetransactie voordat je een back-up terugzet".into());
    }
    // Ook een aanroeper die dezelfde Connection hergebruikt mag een verplichting
    // van een eerdere, al gecommitte herstelactie niet met een nieuwe kopie wissen.
    recover_pending_log(paths).map_err(|e| format!("Een eerdere herstelactie wacht nog op logboekpublicatie. Herstel eerst die opslagfout: {e}"))?;
    let settings = match restored_settings {
        Some(settings) => settings,
        None => crate::store::load_settings(paths)?,
    };
    crate::store::store_settings_in(&src, &settings)?;
    let detail = format!("{} (gemaakt {}). Vul je API-sleutels opnieuw in bij Instellingen.", file.display(), archive.created_at);
    queue_restore_log(&src, archive.log.as_deref(), &detail)?;
    // FULL is nodig voor een duurzame WAL-commit bij stroomuitval.
    conn.pragma_update(None, "synchronous", "FULL").map_err(crate::db::err)?;
    #[cfg(test)]
    crash_checkpoint("before");
    {
        let backup = rusqlite::backup::Backup::new(&src, conn).map_err(|e| format!("Terugzetten mislukt: {e}"))?;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            // Drop rolt onvoltooide kopieën terug; SQLite publiceert uitsluitend bij Done.
            match backup.step(256).map_err(|e| format!("Terugzetten mislukt: {e}"))? {
                rusqlite::backup::StepResult::Done => break,
                rusqlite::backup::StepResult::More if std::time::Instant::now() < deadline => {
                    #[cfg(test)]
                    crash_checkpoint("during");
                }
                _ => return Err("De database is in gebruik; terugzetten veilig afgebroken, probeer opnieuw".into()),
            }
        }
    }
    #[cfg(test)]
    crash_checkpoint("after");
    crate::http::set_proxy(&settings.proxy_url);
    // De nummers van gesprekken horen nu bij andere gegevens; ARNET maakt dit bestand zelf opnieuw.
    let _ = crate::fastpath::wis(paths);
    recover_pending_log(paths).map_err(|e| format!("Gegevens zijn teruggezet; logboekpublicatie wacht veilig in de database. Heropen ARNET na het herstellen van de opslagfout: {e}"))?;
    Ok(archive.created_at)
}

fn queue_restore_log(conn: &Connection, archive_log: Option<&str>, detail: &str) -> Result<(), String> {
    // Verplichtingen uit de bronback-up horen niet bij het huidige herstel op deze pc.
    conn.execute("DELETE FROM restore_log_pending", []).map_err(crate::db::err)?;
    let mut nonce = [0u8; 16];
    OsRng.try_fill_bytes(&mut nonce).map_err(|e| e.to_string())?;
    use base64::Engine;
    let id = b64().encode(nonce);
    let entry = serde_json::json!({
        "time": now(), "actor": "gebruiker", "action": "Back-up teruggezet", "detail": detail,
        // Interne sleutel: read_log leest de normale LogEntry-velden en negeert deze metadata.
        "restore_id": id,
    });
    conn.execute("INSERT INTO restore_log_pending(id, archive_log, entry_json) VALUES(?1, ?2, ?3)",
        rusqlite::params![id, archive_log, entry.to_string()]).map_err(crate::db::err)?;
    Ok(())
}

pub(crate) fn recover_pending_log(paths: &Paths) -> Result<(), String> {
    let _lock = crate::store::log_write_lock(paths)?;
    recover_pending_log_locked(paths)
}

/// Aanroepen met de gedeelde logboeklock vast; deze functie neemt geen andere app-lock.
pub(crate) fn recover_pending_log_locked(paths: &Paths) -> Result<(), String> {
    if !paths.db_file().try_exists().map_err(|e| e.to_string())? { return Ok(()); }
    // Geen db::open: dat zou migreren en deze recovery recursief starten.
    let conn = Connection::open_with_flags(paths.db_file(), rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE).map_err(crate::db::err)?;
    conn.busy_timeout(std::time::Duration::from_secs(5)).map_err(crate::db::err)?;
    conn.pragma_update(None, "synchronous", "FULL").map_err(crate::db::err)?;
    let exists: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='restore_log_pending')", [], |r| r.get(0)).map_err(crate::db::err)?;
    if !exists { return Ok(()); } // Een nog niet gemigreerde installatie.
    let pending: Vec<(String, Option<String>, String)> = {
        let mut stmt = conn.prepare("SELECT id, archive_log, entry_json FROM restore_log_pending ORDER BY rowid").map_err(crate::db::err)?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(crate::db::err)?;
        rows.collect::<Result<_, _>>().map_err(crate::db::err)?
    };
    for (id, archive_log, entry) in pending {
        let parsed: serde_json::Value = serde_json::from_str(&entry).map_err(|e| format!("Herstellogboek is beschadigd: {e}"))?;
        if parsed["restore_id"].as_str() != Some(id.as_str()) || serde_json::from_value::<crate::store::LogEntry>(parsed).is_err() {
            return Err("Herstellogboek bevat ongeldige herstelmetadata; verplichting blijft bewaard".into());
        }
        let mut current = match std::fs::read(paths.log_file()) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(format!("Actielogboek lezen voor herstel mislukt: {e}")),
        };
        let published = current.split(|b| *b == b'\n').any(|line| {
            serde_json::from_slice::<serde_json::Value>(line).ok()
                .is_some_and(|value| value["restore_id"].as_str() == Some(id.as_str()) && serde_json::from_value::<crate::store::LogEntry>(value).is_ok())
        });
        if !published {
            // Alleen een ontbrekend/leeg huidig logboek krijgt de historische inhoud.
            if current.is_empty() {
                if let Some(log) = archive_log { current.extend_from_slice(log.as_bytes()); }
            }
            if !current.is_empty() && !current.ends_with(b"\n") { current.push(b'\n'); }
            current.extend_from_slice(entry.as_bytes());
            current.push(b'\n');
            use std::io::Write;
            let mut staging = tempfile::NamedTempFile::new_in(&paths.data_dir).map_err(|e| e.to_string())?;
            staging.write_all(&current).map_err(|e| e.to_string())?;
            staging.as_file().sync_all().map_err(|e| e.to_string())?;
            #[cfg(test)]
            crash_checkpoint("log_before_publish");
            staging.persist(paths.log_file()).map_err(|e| e.to_string())?;
            #[cfg(test)]
            crash_checkpoint("log_after_publish");
        }
        // Ook bij deduplicatie opnieuw synchroniseren: een vorige poging kan juist
        // tussen persist en de mapsynchronisatie zijn afgebroken.
        #[cfg(unix)]
        std::fs::File::open(&paths.data_dir).and_then(|f| f.sync_all()).map_err(|e| format!("Logboekmap synchroniseren mislukt: {e}"))?;
        // Bij een crash na persist herkent de volgende poging restore_id en verdubbelt niets.
        conn.execute("DELETE FROM restore_log_pending WHERE id=?1", [&id]).map_err(crate::db::err)?;
    }
    Ok(())
}

#[cfg(test)]
fn crash_checkpoint(stage: &str) {
    if std::env::var("ARNET_TEST_RESTORE_CRASH").as_deref() == Ok(stage) {
        // Geen destructors: simuleert een abrupt beëindigd proces tijdens herstel.
        std::process::exit(86);
    }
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
    fn crash_restore_worker() {
        let Ok(root) = std::env::var("ARNET_TEST_RESTORE_ROOT") else { return };
        let root = std::path::PathBuf::from(root);
        let paths = Paths { config_dir: root.join("c"), data_dir: root.join("d") };
        let mut conn = crate::db::open(&paths).unwrap();
        restore(&mut conn, &paths, "een lang wachtwoord", &root.join("source.arnetbak")).unwrap();
        panic!("Het proces had bij het crashpunt moeten stoppen");
    }

    #[test]
    fn abrupt_restore_preserves_database_and_settings_as_one_commit() {
        let (source_dir, source) = setup();
        let source_conn = crate::db::open(&source).unwrap();
        crate::tasks::create(&source_conn, "finance", "Nieuwe taak", "", false).unwrap();
        source_conn.execute_batch("CREATE TABLE crash_payload(value BLOB); INSERT INTO crash_payload VALUES(zeroblob(3000000));").unwrap();
        save_settings(&source, &Settings { company_name: "Nieuwe winkel".into(), ..Settings::default() }).unwrap();
        append_log(&source, "gebruiker", "Historische crashtestactie", "bron").unwrap();
        let file = source_dir.path().join("source.arnetbak");
        create(&source_conn, &source, "een lang wachtwoord", &file).unwrap();
        for stage in ["before", "during", "after", "log_before_publish", "log_after_publish"] {
          for existing_log in [true, false] {
            let (target_dir, target) = setup();
            let target_conn = crate::db::open(&target).unwrap();
            crate::tasks::create(&target_conn, "finance", "Oude taak", "", false).unwrap();
            save_settings(&target, &Settings { company_name: "Oude winkel".into(), ..Settings::default() }).unwrap();
            let stale = load_settings(&target).unwrap();
            set_emergency_stop(&target, true, "crashtest").unwrap();
            if !existing_log { std::fs::remove_file(target.log_file()).unwrap(); }
            drop(target_conn);
            std::fs::copy(&file, target_dir.path().join("source.arnetbak")).unwrap();
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "backup::tests::crash_restore_worker", "--nocapture"])
                .env("ARNET_TEST_RESTORE_ROOT", target_dir.path())
                .env("ARNET_TEST_RESTORE_CRASH", stage).status().unwrap();
            assert_eq!(status.code(), Some(86), "{stage}");
            let reopened = crate::db::open(&target).unwrap();
            let settings = load_settings(&target).unwrap();
            let tasks = crate::tasks::list(&reopened, 10).unwrap();
            let committed = !matches!(stage, "before" | "during");
            assert_eq!(settings.company_name, if committed { "Nieuwe winkel" } else { "Oude winkel" }, "{stage}");
            assert_eq!(tasks[0].title, if committed { "Nieuwe taak" } else { "Oude taak" }, "{stage}");
            let integrity: String = reopened.query_row("PRAGMA integrity_check", [], |r| r.get(0)).unwrap();
            assert_eq!(integrity, "ok");
            if committed {
                assert_ne!(settings.revision, stale.revision);
                assert!(save_settings(&target, &stale).unwrap_err().contains("intussen"));
                assert_eq!(read_log(&target, 100).unwrap().iter().filter(|e| e.action == "Back-up teruggezet").count(), 1, "{stage}");
                drop(reopened);
                let reopened = crate::db::open(&target).unwrap();
                assert_eq!(read_log(&target, 100).unwrap().iter().filter(|e| e.action == "Back-up teruggezet").count(), 1, "geen dubbele regel na tweede herstart: {stage}");
                let pending: i64 = reopened.query_row("SELECT COUNT(*) FROM restore_log_pending", [], |r| r.get(0)).unwrap();
                assert_eq!(pending, 0, "{stage}");
                assert_eq!(read_log(&target, 100).unwrap().iter().filter(|e| e.action == "Historische crashtestactie").count(), usize::from(!existing_log), "historische import maximaal een keer: {stage}");
            }
          }
        }
    }

    fn seal_test_archive(archive: &Archive, file: &Path) {
        let salt = [7u8; 16];
        let nonce = [9u8; 24];
        let cipher = XChaCha20Poly1305::new(&key("een lang wachtwoord", &salt).unwrap().into());
        let plain = serde_json::to_vec(archive).unwrap();
        let sealed = cipher.encrypt(XNonce::from_slice(&nonce), plain.as_slice()).unwrap();
        let mut bytes = Vec::from(MAGIC.as_slice());
        bytes.extend_from_slice(&salt);
        bytes.extend_from_slice(&nonce);
        bytes.extend_from_slice(&sealed);
        std::fs::write(file, bytes).unwrap();
    }

    #[test]
    fn checkpoint_mismatch_blocks_restore_before_live_database_or_settings_change() {
        let (src_dir, src_paths) = setup();
        let src = crate::db::open(&src_paths).unwrap();
        crate::tasks::create(&src, "finance", "Taak uit oudere back-up", "", false).unwrap();
        src.execute(
            "INSERT INTO brain_public_release_state
             (release_id, revision, state, manifest_sha256, verified_at)
             VALUES ('reviewed-public', 1, 'published', ?1, '2026-11-08')",
            ["a".repeat(64)],
        ).unwrap();
        let file = src_dir.path().join("older-public-knowledge.arnetbak");
        create(&src, &src_paths, "een lang wachtwoord", &file).unwrap();

        let (_dst_dir, paths) = setup();
        let mut dst = crate::db::open(&paths).unwrap();
        crate::tasks::create(&dst, "finance", "Taak die moet blijven", "", false).unwrap();
        save_settings(&paths, &Settings {
            company_name: "Bestaande winkel".into(), ..Settings::default()
        }).unwrap();
        set_emergency_stop(&paths, true, "veilige checkpoint test").unwrap();
        let settings_before = load_settings(&paths).unwrap();
        let tasks_before = crate::tasks::list(&dst, 10).unwrap();
        let log_before = std::fs::read(paths.log_file()).unwrap();

        let err = restore_with_knowledge_guard(
            &mut dst, &paths, "een lang wachtwoord", &file, |candidate| {
                let revision: i64 = candidate.query_row(
                    "SELECT revision FROM brain_public_release_state
                     WHERE release_id='reviewed-public'",
                    [], |r| r.get(0),
                ).map_err(|e| e.to_string())?;
                // Synthetic representation of an independently signed current
                // OS checkpoint at revision 4. An older restored DB must fail.
                if revision < 4 {
                    Err("KENNIS-CHECKPOINT MISLUKT: back-up is oudere revisie".into())
                } else {
                    Ok(())
                }
            },
        ).unwrap_err();
        assert!(err.contains("KENNIS-CHECKPOINT MISLUKT"), "{err}");
        assert_eq!(crate::tasks::list(&dst, 10).unwrap()[0].title, tasks_before[0].title);
        assert_eq!(load_settings(&paths).unwrap().company_name, settings_before.company_name);
        assert_eq!(std::fs::read(paths.log_file()).unwrap(), log_before);
        let restored_rows: i64 = dst.query_row(
            "SELECT COUNT(*) FROM brain_public_release_state
             WHERE release_id='reviewed-public'",
            [], |r| r.get(0),
        ).unwrap();
        assert_eq!(restored_rows, 0, "candidate ledger must not be restored on mismatch");
    }


    #[test]
    fn checkpoint_writer_is_blocked_during_verification_and_restore_commit() {
        let (source_dir, source_paths) = setup();
        let source = crate::db::open(&source_paths).unwrap();
        crate::tasks::create(&source, "finance", "Taak uit back-up", "", false).unwrap();
        let file = source_dir.path().join("checkpoint-locked.arnetbak");
        create(&source, &source_paths, "een lang wachtwoord", &file).unwrap();

        let (_target_dir, paths) = setup();
        let mut target = crate::db::open(&paths).unwrap();
        crate::tasks::create(&target, "finance", "Oude taak", "", false).unwrap();
        set_emergency_stop(&paths, true, "checkpoint-lock regressie").unwrap();
        let dir = paths.config_dir.clone();

        crate::brain_checkpoint::with_test_restore_checkpoint_lock(&dir, || {
            let competing_dir = dir.clone();
            restore_with_knowledge_guard(
                &mut target, &paths, "een lang wachtwoord", &file,
                move |_| {
                    let writer = std::thread::spawn(move || {
                        crate::brain_checkpoint::try_test_checkpoint_writer(&competing_dir)
                    });
                    assert!(writer.join().unwrap().is_err(),
                        "checkpoint writer must not advance after candidate verification");
                    Ok(())
                },
            )?;
            assert!(crate::brain_checkpoint::try_test_checkpoint_writer(&dir).is_err(),
                "checkpoint writer must remain blocked after the SQLite restore commit");
            Ok(())
        }).unwrap();

        assert!(crate::brain_checkpoint::try_test_checkpoint_writer(&dir).is_ok(),
            "checkpoint writer must resume after restore releases its lock");
        assert_eq!(crate::tasks::list(&target, 10).unwrap()[0].title, "Taak uit back-up");
    }

    #[test]
    fn unavailable_os_checkpoint_fails_closed_before_restore() {
        let (src_dir, src_paths) = setup();
        let src = crate::db::open(&src_paths).unwrap();
        let file = src_dir.path().join("recovery.arnetbak");
        create(&src, &src_paths, "een lang wachtwoord", &file).unwrap();

        let (_dst_dir, paths) = setup();
        let mut dst = crate::db::open(&paths).unwrap();
        crate::tasks::create(&dst, "finance", "Lokale taak behouden", "", false).unwrap();
        set_emergency_stop(&paths, true, "veiligheidstest").unwrap();
        let err = restore_with_knowledge_guard(
            &mut dst, &paths, "een lang wachtwoord", &file,
            |_| Err("OS-keyring is niet beschikbaar: controle geweigerd".into()),
        ).unwrap_err();
        assert!(err.contains("controle geweigerd"));
        assert_eq!(crate::tasks::list(&dst, 10).unwrap()[0].title, "Lokale taak behouden");
    }

    #[test]
    fn schema34_backup_restores_legacy_json_and_survives_reopen() {
        use base64::Engine;
        let (source_dir, source) = setup();
        let source_conn = crate::db::open(&source).unwrap();
        crate::tasks::create(&source_conn, "finance", "Oude back-uptaak", "", false).unwrap();
        // De oude bestandsindeling: schema 34, geen SQL-instellingen of hersteloutbox.
        // Synthetisch schema-34 bestand: ook tabellen die pas in latere versies
        // ontstonden moeten worden verwijderd. Alleen user_version verlagen
        // zou een onmogelijke oude database met nieuwere tabellen opleveren.
        source_conn.execute_batch("DROP TABLE autonomous_research_steps; DROP TABLE restore_log_pending; DROP TABLE settings_state; DROP TABLE brain_public_cache; DROP TABLE brain_public_release_state; DROP TABLE brain_public_release_evidence; PRAGMA user_version=34;").unwrap();
        let legacy_copy = source_dir.path().join("legacy.db");
        source_conn.execute("VACUUM INTO ?1", [legacy_copy.to_string_lossy()]).unwrap();
        let mut settings = serde_json::to_value(Settings { company_name: "Winkel uit schema 34".into(), ..Settings::default() }).unwrap();
        settings.as_object_mut().unwrap().remove("revision");
        let archive = Archive { created_at: "2026-10-31T10:00:00Z".into(), version: "1.0.0".into(),
            database: b64().encode(std::fs::read(legacy_copy).unwrap()), settings: Some(settings.to_string()),
            log: Some("{\"time\":\"2026-10-31T10:00:00Z\",\"actor\":\"gebruiker\",\"action\":\"Historische actie\",\"detail\":\"bron\"}\n".into()) };
        let file = source_dir.path().join("legacy-schema34.arnetbak");
        seal_test_archive(&archive, &file);
        let (_target_dir, target) = setup();
        let mut target_conn = crate::db::open(&target).unwrap();
        crate::tasks::create(&target_conn, "finance", "Taak voor herstel", "", false).unwrap();
        save_settings(&target, &Settings { company_name: "Nieuwere winkel voor herstel".into(), ..Settings::default() }).unwrap();
        set_emergency_stop(&target, true, "acceptatie oude back-up").unwrap();
        let history_before = std::fs::read(target.log_file()).unwrap();
        restore(&mut target_conn, &target, "een lang wachtwoord", &file).unwrap();
        drop(target_conn);
        let reopened = crate::db::open(&target).unwrap();
        let restored = load_settings(&target).unwrap();
        assert_eq!(restored.company_name, "Winkel uit schema 34");
        assert!(!restored.revision.is_empty());
        let tasks = crate::tasks::list(&reopened, 10).unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "Oude back-uptaak");
        let version: i64 = reopened.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
        assert_eq!(version, crate::db::LATEST);
        let research_steps: i64 = reopened.query_row("SELECT COUNT(*) FROM autonomous_research_steps", [], |r| r.get(0)).unwrap();
        assert_eq!(research_steps, 0, "de nieuwe onderzoekstabel moet na herstel leeg en bruikbaar zijn");
        assert!(std::fs::read(target.log_file()).unwrap().starts_with(&history_before));
        assert!(!read_log(&target, 100).unwrap().iter().any(|e| e.action == "Historische actie"), "bestaande geschiedenis wordt behouden");
        assert_eq!(read_log(&target, 100).unwrap().iter().filter(|e| e.action == "Back-up teruggezet").count(), 1);
    }

    #[test]
    fn failed_log_publication_is_recovered_once_on_reopen() {
        let (source_dir, source) = setup();
        let source_conn = crate::db::open(&source).unwrap();
        crate::tasks::create(&source_conn, "finance", "Teruggezette taak", "", false).unwrap();
        save_settings(&source, &Settings { company_name: "Teruggezette winkel".into(), ..Settings::default() }).unwrap();
        append_log(&source, "gebruiker", "Historische actie", "bron").unwrap();
        let file = source_dir.path().join("logrecovery.arnetbak");
        create(&source_conn, &source, "een lang wachtwoord", &file).unwrap();
        let (_target_dir, target) = setup();
        let mut destination = crate::db::open(&target).unwrap();
        set_emergency_stop(&target, true, "logboekfout").unwrap();
        std::fs::remove_file(target.log_file()).unwrap();
        std::fs::create_dir(target.log_file()).unwrap();
        let error = restore(&mut destination, &target, "een lang wachtwoord", &file).unwrap_err();
        assert!(error.contains("Gegevens zijn teruggezet"));
        assert_eq!(load_settings(&target).unwrap().company_name, "Teruggezette winkel");
        let pending: i64 = destination.query_row("SELECT COUNT(*) FROM restore_log_pending", [], |r| r.get(0)).unwrap();
        assert_eq!(pending, 1);
        let pending_id: String = destination.query_row("SELECT id FROM restore_log_pending", [], |r| r.get(0)).unwrap();
        let first_revision = load_settings(&target).unwrap().revision;
        let retry = restore(&mut destination, &target, "een lang wachtwoord", &file).unwrap_err();
        assert!(retry.contains("eerdere herstelactie"));
        let retained_id: String = destination.query_row("SELECT id FROM restore_log_pending", [], |r| r.get(0)).unwrap();
        assert_eq!(retained_id, pending_id, "hergebruik van een Connection wist geen bestaande herstelverplichting");
        assert_eq!(load_settings(&target).unwrap().revision, first_revision, "de nieuwe kopie is niet gepubliceerd");
        drop(destination);
        std::fs::remove_dir(target.log_file()).unwrap();
        let reopened = crate::db::open(&target).unwrap();
        assert_eq!(crate::tasks::list(&reopened, 10).unwrap()[0].title, "Teruggezette taak");
        let entries = read_log(&target, 100).unwrap();
        assert!(entries.iter().any(|e| e.action == "Historische actie"));
        assert_eq!(entries.iter().filter(|e| e.action == "Back-up teruggezet").count(), 1);
        drop(reopened);
        crate::db::open(&target).unwrap();
        assert_eq!(read_log(&target, 100).unwrap().iter().filter(|e| e.action == "Back-up teruggezet").count(), 1);
    }

    #[test]
    fn later_log_append_recovers_restore_event_before_recording_new_activity() {
        let (_dir, paths) = setup();
        let conn = crate::db::open(&paths).unwrap();
        queue_restore_log(&conn, None, "herstelvoorbeeld").unwrap();
        append_log(&paths, "gebruiker", "Nieuwe activiteit", "na herstel").unwrap();
        let entries = read_log(&paths, 100).unwrap();
        assert_eq!(entries[0].action, "Nieuwe activiteit");
        assert_eq!(entries[1].action, "Back-up teruggezet");
        assert_eq!(entries.iter().filter(|e| e.action == "Back-up teruggezet").count(), 1);
        let pending: i64 = conn.query_row("SELECT COUNT(*) FROM restore_log_pending", [], |r| r.get(0)).unwrap();
        assert_eq!(pending, 0);
    }

    #[test]
    fn corrupt_recovery_metadata_is_not_silently_discarded() {
        let (_dir, paths) = setup();
        let conn = crate::db::open(&paths).unwrap();
        queue_restore_log(&conn, None, "herstelvoorbeeld").unwrap();
        conn.execute("UPDATE restore_log_pending SET entry_json='{}'", []).unwrap();
        assert!(read_log(&paths, 10).unwrap_err().contains("ongeldige herstelmetadata"));
        let pending: i64 = conn.query_row("SELECT COUNT(*) FROM restore_log_pending", [], |r| r.get(0)).unwrap();
        assert_eq!(pending, 1, "corrupte verplichting blijft zichtbaar voor reparatie");
    }

    #[test]
    fn failed_restore_with_busy_writer_keeps_both_old_values() {
        let (source_dir, source) = setup();
        let source_conn = crate::db::open(&source).unwrap();
        save_settings(&source, &Settings { company_name: "Nieuw".into(), ..Settings::default() }).unwrap();
        let file = source_dir.path().join("busy.arnetbak");
        create(&source_conn, &source, "een lang wachtwoord", &file).unwrap();
        let (_target_dir, target) = setup();
        let mut target_conn = crate::db::open(&target).unwrap();
        save_settings(&target, &Settings { company_name: "Oud".into(), ..Settings::default() }).unwrap();
        crate::tasks::create(&target_conn, "finance", "Bewaren", "", false).unwrap();
        set_emergency_stop(&target, true, "test").unwrap();
        let writer = crate::db::open(&target).unwrap();
        writer.execute_batch("BEGIN IMMEDIATE").unwrap();
        assert!(restore(&mut target_conn, &target, "een lang wachtwoord", &file).is_err());
        writer.execute_batch("ROLLBACK").unwrap();
        assert_eq!(load_settings(&target).unwrap().company_name, "Oud");
        assert_eq!(crate::tasks::list(&target_conn, 10).unwrap()[0].title, "Bewaren");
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

    #[test]
    fn corrupt_log_line_does_not_block_backup_or_hide_history() {
        // read_log tolerates one invalid UTF-8 line; a backup must not be impossible because of it.
        let (dir, source) = setup();
        let conn = crate::db::open(&source).unwrap();
        append_log(&source, "gebruiker", "Voor de beschadiging", "ok").unwrap();
        {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().append(true).open(source.log_file()).unwrap();
            f.write_all(b"\xff\xfe kapotte regel\n").unwrap();
        }
        append_log(&source, "gebruiker", "Na de beschadiging", "ok").unwrap();
        let file = dir.path().join("met-kapotte-regel.arnetbak");
        create(&conn, &source, "een lang wachtwoord", &file).unwrap();

        let (_target_dir, target) = setup();
        let mut target_conn = crate::db::open(&target).unwrap();
        set_emergency_stop(&target, true, "test").unwrap();
        if target.log_file().exists() { std::fs::remove_file(target.log_file()).unwrap(); }
        restore(&mut target_conn, &target, "een lang wachtwoord", &file).unwrap();
        let actions: Vec<String> = read_log(&target, 50).unwrap().into_iter().map(|e| e.action).collect();
        assert!(actions.iter().any(|a| a == "Voor de beschadiging"), "{actions:?}");
        assert!(actions.iter().any(|a| a == "Na de beschadiging"), "{actions:?}");
    }
}
