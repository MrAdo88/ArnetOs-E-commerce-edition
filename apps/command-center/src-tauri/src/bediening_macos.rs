//! Echte muis en toetsenbord op de Mac (B278). De regels staan in `arnet_core::bediening`; het werk zelf
//! doet `arnet_scherm`. macOS vraagt de gebruiker twee toestemmingen (Toegankelijkheid en Schermopname);
//! zonder die toestemmingen geeft elke stap een eerlijke melding en gebeurt er niets.

use arnet_core::bediening::{Beeld, Bureaublad, Stap, Venster};

pub struct Mac;

impl Bureaublad for Mac {
    fn venster_voor(&self) -> Result<Venster, String> {
        arnet_scherm::macos::beschikbaar()?;
        arnet_scherm::macos::venster_voor().map(|v| Venster { app: v.app, titel: v.titel })
    }

    fn beeld(&self) -> Result<Beeld, String> {
        arnet_scherm::macos::beschikbaar()?;
        arnet_scherm::macos::beeld().map(|b| Beeld { png: b.png, breedte: b.breedte, hoogte: b.hoogte, x: b.x, y: b.y })
    }

    fn schermafdruk(&self) -> Result<u64, String> {
        arnet_scherm::macos::beschikbaar()?;
        arnet_scherm::macos::vingerafdruk()
    }

    fn doe(&self, stap: &Stap) -> Result<(), String> {
        arnet_scherm::macos::beschikbaar()?;
        match crate::bediening_invoer::invoer(stap) {
            Some(i) => arnet_scherm::doe(&i),
            None => Ok(()),
        }
    }
}
