//! De stappen uit de kern (`arnet_core::bediening::Stap`) omzetten naar invoer voor `arnet_scherm` (B275).

use arnet_core::bediening::Stap;
use arnet_scherm::Invoer;

/// `None`: een stap zonder muis of toetsenbord (wachten doet de kern zelf).
pub fn invoer(stap: &Stap) -> Option<Invoer> {
    Some(match stap {
        Stap::Klik { x, y, rechts } => Invoer::Klik { x: *x, y: *y, rechts: *rechts },
        Stap::Typ { tekst } => Invoer::Typ(tekst.clone()),
        Stap::Plak { tekst } => Invoer::Plak(tekst.clone()),
        Stap::Toets { combinatie } => Invoer::Toets(combinatie.clone()),
        Stap::Scroll { regels } => Invoer::Scroll(*regels),
        Stap::Wacht { .. } => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elke_stap_wordt_precies_overgenomen_en_wachten_is_geen_invoer() {
        assert_eq!(invoer(&Stap::Klik { x: 3, y: 4, rechts: true }), Some(Invoer::Klik { x: 3, y: 4, rechts: true }));
        assert_eq!(invoer(&Stap::Typ { tekst: "hallo".into() }), Some(Invoer::Typ("hallo".into())));
        assert_eq!(invoer(&Stap::Plak { tekst: "a\n\nb".into() }), Some(Invoer::Plak("a\n\nb".into())));
        assert_eq!(invoer(&Stap::Toets { combinatie: "ctrl+s".into() }), Some(Invoer::Toets("ctrl+s".into())));
        assert_eq!(invoer(&Stap::Scroll { regels: -2 }), Some(Invoer::Scroll(-2)));
        assert_eq!(invoer(&Stap::Wacht { ms: 10 }), None);
    }
}
