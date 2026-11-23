//! Echte muis en toetsenbord op Linux met X11 (B267). De regels staan in `arnet_core::bediening`; dit
//! bestand doet alleen wat die laag toestaat: kijken welk venster voor staat, een vingerafdruk van het
//! scherm nemen en één stap uitvoeren. Geen Wayland: daar mag een programma andere vensters niet bedienen
//! zonder aparte toestemming van het systeem, en dat is hier niet gebouwd.

use std::hash::{Hash, Hasher};

use arnet_core::bediening::{Bureaublad, Stap, Venster};
use enigo::{Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, ImageFormat, Window};

pub struct X11;

/// Kan dit hier? `Err` met de reden in gewone taal.
pub fn beschikbaar() -> Result<(), String> {
    if std::env::var("XDG_SESSION_TYPE").is_ok_and(|v| v.eq_ignore_ascii_case("wayland")) {
        return Err("Deze computer gebruikt Wayland; bediening met muis en toetsenbord werkt nu alleen met X11".into());
    }
    x11rb::connect(None).map(|_| ()).map_err(|_| "Er is geen scherm gevonden (geen X11-sessie)".into())
}

fn fout(wat: &str, e: impl std::fmt::Display) -> String {
    format!("{wat} lukt niet: {e}")
}

fn eigenschap(conn: &impl Connection, w: Window, naam: &[u8], soort: impl Into<u32>) -> Option<Vec<u8>> {
    let atom = conn.intern_atom(false, naam).ok()?.reply().ok()?.atom;
    let r = conn.get_property(false, w, atom, soort.into(), 0, 1024).ok()?.reply().ok()?;
    (!r.value.is_empty()).then_some(r.value)
}

fn tekst(conn: &impl Connection, w: Window, namen: &[&[u8]]) -> Option<String> {
    namen.iter().find_map(|n| eigenschap(conn, w, n, AtomEnum::ANY)).map(|v| String::from_utf8_lossy(&v).into_owned())
}

impl Bureaublad for X11 {
    fn venster_voor(&self) -> Result<Venster, String> {
        let (conn, nr) = x11rb::connect(None).map_err(|e| fout("Het scherm bereiken", e))?;
        let root = conn.setup().roots[nr].root;
        // Met een vensterbeheerder: het actieve venster. Zonder: het venster met de invoer, of onder de muis.
        let actief = eigenschap(&conn, root, b"_NET_ACTIVE_WINDOW", AtomEnum::WINDOW).filter(|v| v.len() >= 4).map(|v| u32::from_ne_bytes([v[0], v[1], v[2], v[3]])).filter(|w| *w > 1);
        let focus = || conn.get_input_focus().ok()?.reply().ok().map(|r| r.focus).filter(|w| *w > 1 && *w != root);
        let muis = || conn.query_pointer(root).ok()?.reply().ok().map(|r| r.child).filter(|w| *w > 1);
        let w = actief.or_else(focus).or_else(muis).ok_or("Er staat geen venster voor")?;
        let titel = tekst(&conn, w, &[b"_NET_WM_NAME", b"WM_NAME"]).unwrap_or_default();
        // WM_CLASS = "instantie\0Klasse\0": de klasse is de naam van het programma.
        let app = eigenschap(&conn, w, b"WM_CLASS", AtomEnum::STRING)
            .map(|v| v.split(|b| *b == 0).filter(|p| !p.is_empty()).map(|p| String::from_utf8_lossy(p).into_owned()).collect::<Vec<_>>())
            .and_then(|d| d.last().cloned())
            .unwrap_or_default();
        if app.is_empty() && titel.is_empty() {
            return Err("Van het venster dat voor staat is geen naam te lezen; er wordt niets bediend".into());
        }
        Ok(Venster { app, titel })
    }

    fn schermafdruk(&self) -> Result<u64, String> {
        let (conn, nr) = x11rb::connect(None).map_err(|e| fout("Het scherm bereiken", e))?;
        let s = &conn.setup().roots[nr];
        let img = conn.get_image(ImageFormat::Z_PIXMAP, s.root, 0, 0, s.width_in_pixels, s.height_in_pixels, !0).map_err(|e| fout("Het scherm lezen", e))?.reply().map_err(|e| fout("Het scherm lezen", e))?;
        let mut h = std::collections::hash_map::DefaultHasher::new();
        img.data.hash(&mut h);
        Ok(h.finish())
    }

    fn doe(&self, stap: &Stap) -> Result<(), String> {
        let mut e = Enigo::new(&Settings::default()).map_err(|e| fout("Muis en toetsenbord gebruiken", e))?;
        match stap {
            Stap::Klik { x, y, rechts } => {
                e.move_mouse(*x, *y, Coordinate::Abs).map_err(|e| fout("De muis verplaatsen", e))?;
                e.button(if *rechts { Button::Right } else { Button::Left }, Direction::Click).map_err(|e| fout("Klikken", e))
            }
            Stap::Typ { tekst } => e.text(tekst).map_err(|e| fout("Typen", e)),
            Stap::Scroll { regels } => e.scroll(*regels, Axis::Vertical).map_err(|e| fout("Scrollen", e)),
            Stap::Toets { combinatie } => {
                let delen: Vec<&str> = combinatie.split('+').collect();
                let (hulp, laatste) = delen.split_at(delen.len() - 1);
                let hulptoets = |h: &str| match h {
                    "ctrl" => Ok(Key::Control),
                    "shift" => Ok(Key::Shift),
                    anders => Err(format!("Onbekende hulptoets {anders}")),
                };
                let toets = match laatste[0] {
                    "enter" => Key::Return,
                    "tab" => Key::Tab,
                    "escape" => Key::Escape,
                    "backspace" => Key::Backspace,
                    "delete" => Key::Delete,
                    "spatie" => Key::Space,
                    "omhoog" => Key::UpArrow,
                    "omlaag" => Key::DownArrow,
                    "links" => Key::LeftArrow,
                    "rechts" => Key::RightArrow,
                    "home" => Key::Home,
                    "end" => Key::End,
                    "pageup" => Key::PageUp,
                    "pagedown" => Key::PageDown,
                    c if c.chars().count() == 1 => Key::Unicode(c.chars().next().unwrap_or(' ')),
                    anders => return Err(format!("Onbekende toets {anders}")),
                };
                let hulp: Vec<Key> = hulp.iter().map(|h| hulptoets(h)).collect::<Result<_, _>>()?;
                for h in &hulp {
                    e.key(*h, Direction::Press).map_err(|e| fout("Een toets indrukken", e))?;
                }
                let r = e.key(toets, Direction::Click).map_err(|e| fout("Een toets indrukken", e));
                // Hulptoetsen altijd weer loslaten, ook als de toets zelf mislukte.
                for h in hulp.iter().rev() {
                    let _ = e.key(*h, Direction::Release);
                }
                r
            }
            Stap::Wacht { .. } => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Echte proef op een (virtueel) scherm met een open xterm. Draait alleen op verzoek:
    /// `Xvfb :97 & DISPLAY=:97 xterm & DISPLAY=:97 cargo test bediening_echt -- --ignored`.
    #[test]
    #[ignore = "heeft een X11-scherm met een open xterm nodig"]
    fn bediening_echt_klikken_en_typen_in_xterm_verandert_het_scherm() {
        beschikbaar().expect("X11-scherm");
        let desk = X11;
        let voor = desk.schermafdruk().unwrap();
        desk.doe(&Stap::Klik { x: 200, y: 150, rechts: false }).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(300));
        let v = desk.venster_voor().unwrap();
        assert!(v.app.to_lowercase().contains("xterm") || v.titel.to_lowercase().contains("xterm"), "{v:?}");
        desk.doe(&Stap::Typ { tekst: "hallo van ARNET".into() }).unwrap();
        desk.doe(&Stap::Toets { combinatie: "ctrl+a".into() }).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(500));
        assert_ne!(desk.schermafdruk().unwrap(), voor, "het scherm is veranderd door het typen");
        // Twee keer kijken zonder iets te doen geeft dezelfde vingerafdruk.
        let a = desk.schermafdruk().unwrap();
        assert_eq!(a, desk.schermafdruk().unwrap());
    }
}
