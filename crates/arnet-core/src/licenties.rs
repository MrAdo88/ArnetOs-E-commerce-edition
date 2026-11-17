//! Licenties en vermeldingen van derden, ingebakken in het programma (AUIC fase 9, B144).
//!
//! De teksten komen tijdens het bouwen uit de repository (`include_str!`). Ze zitten daardoor in elke
//! installer (Windows, macOS, Linux) en in de runtime, zonder losse bestanden of paden per systeem.
//! Wijzigt een van deze bestanden, dan gaat de nieuwe tekst automatisch mee bij de volgende bouw.

use serde::Serialize;

/// Herkomst en wijzigingen van overgenomen code (OpenJarvis, Apache-2.0).
pub const NOTICES: &str = include_str!("../../../THIRD_PARTY_NOTICES.md");
/// Volledige Apache-2.0-licentietekst van OpenJarvis.
pub const OPENJARVIS_LICENSE: &str = include_str!("../../../licenses/OpenJarvis-LICENSE.txt");
/// Alle onderdelen van derden met hun licentie (`tools/licentie-inventaris.py`, B142).
pub const INVENTARIS: &str = include_str!("../../../docs/LICENTIE-INVENTARIS.md");

#[derive(Debug, Clone, Serialize)]
pub struct Licenties {
    pub notices: &'static str,
    pub openjarvis_license: &'static str,
    pub inventaris: &'static str,
    /// Aantal onderdelen in de inventaris (de regel "Totaal: **N** onderdelen"), als het te lezen is.
    pub onderdelen: Option<u32>,
}

pub fn alles() -> Licenties {
    Licenties { notices: NOTICES, openjarvis_license: OPENJARVIS_LICENSE, inventaris: INVENTARIS, onderdelen: totaal(INVENTARIS) }
}

fn totaal(md: &str) -> Option<u32> {
    let regel = md.lines().find(|l| l.starts_with("- Totaal:"))?;
    regel.split("**").nth(1)?.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vermeldingen_zitten_in_het_programma() {
        let l = alles();
        // Apache-2.0 §4: licentietekst en herkomst moeten meegaan met de verspreiding.
        assert!(l.openjarvis_license.contains("Apache License") && l.openjarvis_license.contains("Version 2.0"));
        assert!(l.notices.contains("OpenJarvis") && l.notices.contains("Apache License 2.0"));
        for module in ["injectie.rs", "modelkeuze.rs", "werkwijzen.rs"] {
            assert!(l.notices.contains(module), "{module} ontbreekt in THIRD_PARTY_NOTICES.md");
        }
        assert!(l.inventaris.contains("# Licentie-inventaris"));
        assert!(l.onderdelen.is_some_and(|n| n > 100));
    }

    #[test]
    fn totaal_lezen() {
        assert_eq!(totaal("x\n- Totaal: **577** onderdelen (572 Rust)\n"), Some(577));
        assert_eq!(totaal("geen totaal"), None);
    }
}
