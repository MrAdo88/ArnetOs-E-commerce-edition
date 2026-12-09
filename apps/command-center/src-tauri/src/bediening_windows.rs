//! Echte muis en toetsenbord op Windows (B275). De regels staan in `arnet_core::bediening`; het werk
//! zelf (welk venster voor staat, een beeld van het scherm, een klik of toets) doet `arnet_scherm`.

use arnet_core::bediening::{Beeld, Bureaublad, Stap, Venster};

pub struct Windows;

impl Bureaublad for Windows {
    fn venster_voor(&self) -> Result<Venster, String> {
        arnet_scherm::windows::venster_voor().map(|v| Venster { app: v.app, titel: v.titel })
    }

    fn naar_voren(&self, past: &dyn Fn(&Venster) -> bool) -> Result<bool, String> {
        arnet_scherm::windows::naar_voren(&|v| past(&Venster { app: v.app.clone(), titel: v.titel.clone() }))
    }

    fn beeld(&self) -> Result<Beeld, String> {
        arnet_scherm::windows::beeld().map(|b| Beeld { png: b.png, breedte: b.breedte, hoogte: b.hoogte, x: b.x, y: b.y })
    }

    fn schermafdruk(&self) -> Result<u64, String> {
        arnet_scherm::windows::vingerafdruk()
    }

    fn doe(&self, stap: &Stap) -> Result<(), String> {
        match crate::bediening_invoer::invoer(stap) {
            Some(i) => arnet_scherm::doe(&i),
            None => Ok(()),
        }
    }
}
