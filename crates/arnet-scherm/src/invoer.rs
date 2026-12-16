//! Eén stap met muis of toetsenbord, via `enigo`. Hulptoetsen worden altijd weer losgelaten.

use enigo::{Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};

use crate::Invoer;

fn fout(wat: &str, e: impl std::fmt::Display) -> String {
    format!("{wat} lukt niet: {e}")
}

pub fn doe(stap: &Invoer) -> Result<(), String> {
    if let Invoer::Plak(tekst) = stap {
        #[cfg(target_os = "windows")]
        return crate::klembord::plak(tekst);
        #[cfg(not(target_os = "windows"))]
        return Err(format!("Plakken kan op dit systeem nog niet ({} tekens); er is niets geplakt", tekst.chars().count()));
    }
    let mut e = Enigo::new(&Settings::default()).map_err(|e| fout("Muis en toetsenbord gebruiken", e))?;
    match stap {
        Invoer::Klik { x, y, rechts } => {
            e.move_mouse(*x, *y, Coordinate::Abs).map_err(|e| fout("De muis verplaatsen", e))?;
            e.button(if *rechts { Button::Right } else { Button::Left }, Direction::Click).map_err(|e| fout("Klikken", e))
        }
        Invoer::Typ(tekst) => e.text(tekst).map_err(|e| fout("Typen", e)),
        Invoer::Plak(_) => Ok(()), // hierboven al gedaan
        Invoer::Scroll(regels) => e.scroll(*regels, Axis::Vertical).map_err(|e| fout("Scrollen", e)),
        Invoer::Toets(combinatie) => {
            let delen: Vec<&str> = combinatie.split('+').collect();
            let (hulp, laatste) = delen.split_at(delen.len() - 1);
            let hulptoets = |h: &str| match h {
                // Op de Mac is de Command-toets wat Ctrl elders is (bewaren, kopiëren, plakken).
                #[cfg(target_os = "macos")]
                "ctrl" => Ok(Key::Meta),
                #[cfg(not(target_os = "macos"))]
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
    }
}
