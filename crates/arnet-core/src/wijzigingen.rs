//! Seintje bij een wijziging in de database (B166).
//!
//! Het neurale web op het dashboard moet meteen oplichten als een agent, tool of goedkeuring iets
//! in de database zet, ook als dat in een ander proces gebeurt (`arnet-agentd` als systemd-dienst).
//! SQLite houdt daarvoor `PRAGMA data_version` bij: dat getal verandert zodra een *andere* verbinding
//! een wijziging vastlegt. Opvragen kost bijna niets (geen tabel wordt gelezen), dus een eigen
//! verbinding die het een paar keer per seconde opvraagt is veel lichter dan alle lijsten opnieuw
//! ophalen. Deze verbinding schrijft zelf nooit en draait geen migraties.

use std::time::Duration;

use rusqlite::{Connection, OpenFlags};

use crate::store::Paths;

/// Kijkt of de database sinds de vorige keer door iemand anders is gewijzigd.
pub struct Wachter {
    conn: Connection,
    laatst: i64,
}

impl Wachter {
    /// Eigen, alleen-lezen verbinding met de database van deze workspace.
    pub fn open(paths: &Paths) -> Result<Self, String> {
        let conn = Connection::open_with_flags(paths.db_file(), OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX)
            .map_err(|e| format!("Wijzigingswachter kan de database niet openen: {e}"))?;
        conn.busy_timeout(Duration::from_secs(2)).map_err(|e| e.to_string())?;
        Self::met(conn)
    }

    /// Met een bestaande verbinding (tests).
    pub fn met(conn: Connection) -> Result<Self, String> {
        let laatst = versie(&conn)?;
        Ok(Self { conn, laatst })
    }

    /// `true` als een andere verbinding sinds de vorige vraag iets heeft vastgelegd.
    pub fn gewijzigd(&mut self) -> Result<bool, String> {
        let nu = versie(&self.conn)?;
        let anders = nu != self.laatst;
        self.laatst = nu;
        Ok(anders)
    }
}

fn versie(conn: &Connection) -> Result<i64, String> {
    conn.query_row("PRAGMA data_version", [], |r| r.get(0)).map_err(|e| format!("Wijzigingswachter: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    fn paden() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p)
    }

    #[test]
    fn ziet_wijziging_van_een_andere_verbinding_en_meldt_die_een_keer() {
        let (_d, p) = paden();
        let schrijver = db::open(&p).unwrap();
        let mut w = Wachter::open(&p).unwrap();
        assert!(!w.gewijzigd().unwrap(), "zonder wijziging geen seintje");
        schrijver.execute_batch("CREATE TABLE wachter_proef (x INTEGER); INSERT INTO wachter_proef VALUES (1);").unwrap();
        assert!(w.gewijzigd().unwrap(), "een vastgelegde wijziging geeft een seintje");
        assert!(!w.gewijzigd().unwrap(), "dezelfde wijziging telt maar één keer");
    }

    #[test]
    fn ziet_ook_een_tweede_proces_achtige_verbinding_en_alleen_lezen() {
        let (_d, p) = paden();
        drop(db::open(&p).unwrap());
        let mut w = Wachter::open(&p).unwrap();
        // Een losse verbinding zoals arnet-agentd die heeft.
        let ander = db::open(&p).unwrap();
        ander.execute_batch("CREATE TABLE IF NOT EXISTS wachter_proef (x INTEGER); INSERT INTO wachter_proef VALUES (1);").unwrap();
        assert!(w.gewijzigd().unwrap());
        // De wachter mag zelf nooit schrijven.
        assert!(w.conn.execute("INSERT INTO wachter_proef VALUES (2)", []).is_err());
    }

    #[test]
    fn zonder_database_een_nette_fout() {
        let (_d, p) = paden();
        let fout = Wachter::open(&p).err().unwrap();
        assert!(fout.contains("Wijzigingswachter"), "{fout}");
    }
}
