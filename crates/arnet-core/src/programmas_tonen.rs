//! Fase 4, vaardigheid 1: 'Welke programma's zijn gekoppeld?' in de chat (alleen lezen).
//! Pure opmaak: de namen komen uit hetzelfde filter als `brain_core::feiten::bediening_feit`
//! (`volledige_toegang::app_mag` en `desktop_apps::nooit_bedienen`), zodat er geen tweede systeem ontstaat.

/// Maakt van de namen van toegestane programma's een korte, eerlijke chattekst.
pub fn programmas_tekst(namen: &[&str]) -> String {
    let mut lijst: Vec<&str> = namen.iter().map(|n| n.trim()).filter(|n| !n.is_empty()).collect();
    lijst.sort_by_key(|n| n.to_lowercase());
    lijst.dedup_by(|a, b| a.eq_ignore_ascii_case(*b));
    if lijst.is_empty() {
        return "Er staan nog geen programma's op de lijst die ARIA mag openen en bedienen. Je zet ze aan bij Instellingen → ARIA-acties.".to_string();
    }
    let mut t = if lijst.len() == 1 {
        "Dit programma mag ARIA openen en bedienen:\n".to_string()
    } else {
        format!("Deze {} programma's mag ARIA openen en bedienen:\n", lijst.len())
    };
    for n in &lijst {
        t.push_str("- ");
        t.push_str(n);
        t.push('\n');
    }
    t.push_str("Een programma toevoegen of weghalen doe je bij Instellingen → ARIA-acties.");
    t
}

#[cfg(test)]
mod tests {
    use super::programmas_tekst;

    #[test]
    fn lege_lijst_zegt_eerlijk_dat_er_niets_is() {
        let t = programmas_tekst(&[]);
        assert!(t.contains("nog geen programma's"));
        assert!(t.contains("Instellingen → ARIA-acties"));
        assert!(!t.contains("- "));
    }

    #[test]
    fn sorteert_en_haalt_dubbele_en_lege_namen_weg() {
        let t = programmas_tekst(&["VSCodium", "blender 5.3", "  ", "Antigravity", "vscodium"]);
        assert!(t.starts_with("Deze 3 programma's"));
        let a = t.find("- Antigravity").unwrap();
        let b = t.find("- blender 5.3").unwrap();
        let v = t.find("- VSCodium").unwrap();
        assert!(a < b && b < v);
        assert_eq!(t.matches("- ").count(), 3);
    }

    #[test]
    fn enkelvoud_bij_een_programma() {
        let t = programmas_tekst(&["Notepad++"]);
        assert!(t.starts_with("Dit programma mag ARIA"));
        assert!(t.contains("- Notepad++\n"));
    }
}
