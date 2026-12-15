//! Scherm, muis en toetsenbord per besturingssysteem (B275). Dit onderdeel kent **geen regels**: wat
//! mag, wanneer er gestopt wordt en wat de gebruiker moet goedkeuren staat in `arnet_core::bediening`.
//! Het staat los van de kern, zodat het klein blijft en op een echte Windows-machine apart te testen is.
//!
//! - `doe`: één stap met muis of toetsenbord (Linux/X11, Windows, macOS).
//! - `windows`: welk venster voor staat, een vingerafdruk van het scherm en een beeld van het venster.
//! - `macos`: hetzelfde voor de Mac; vraagt twee toestemmingen van macOS (Toegankelijkheid, Schermopname).
//!   Linux staat (nog) in de app zelf (`bediening_linux.rs`).

/// Eén stap met muis of toetsenbord.
#[derive(Clone, Debug, PartialEq)]
pub enum Invoer {
    Klik { x: i32, y: i32, rechts: bool },
    Typ(String),
    /// Tekst in één keer plakken via het klembord, dat daarna wordt teruggezet (B492; nu alleen Windows).
    Plak(String),
    /// Toetscombinatie in kleine letters met +, bijvoorbeeld "ctrl+s" of "enter".
    Toets(String),
    Scroll(i32),
}

/// Het venster dat voor staat.
#[derive(Clone, Debug, PartialEq)]
pub struct Venster {
    pub app: String,
    pub titel: String,
}

/// Een beeld (PNG) van een venster, met de plek van de linkerbovenhoek op het scherm.
#[derive(Clone, Debug, PartialEq)]
pub struct Beeld {
    pub png: Vec<u8>,
    pub breedte: u32,
    pub hoogte: u32,
    pub x: i32,
    pub y: i32,
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod invoer;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub use invoer::doe;

#[cfg(target_os = "windows")]
mod klembord;
#[cfg(target_os = "windows")]
pub use klembord::neem_tekst as klembord_nemen;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "windows")]
pub mod windows;
