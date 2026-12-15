//! Tekst plakken via het klembord van Windows (B492). Wat er al op het klembord stond (tekst, afbeelding,
//! bestanden) wordt bewaard en daarna teruggezet. Kan dat niet, dan wordt er niets geplakt.

use std::time::Duration;

use windows_sys::Win32::Foundation::{GlobalFree, HANDLE};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, CountClipboardFormats, EmptyClipboard, EnumClipboardFormats, GetClipboardData, GetClipboardFormatNameW, GetClipboardSequenceNumber, OpenClipboard, RegisterClipboardFormatW,
    SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IsHungAppWindow};

use crate::{doe, Invoer};

const UNICODE_TEKST: u32 = 13;
/// Meer dan dit bewaren we niet; dan wordt er niet geplakt, zodat er niets van de gebruiker verloren gaat.
const MAX_BEWAREN: usize = 256 * 1024 * 1024;
/// Een programma haalt de tekst pas op als het de toets verwerkt. Te vroeg terugzetten zou de oude inhoud plakken.
const WACHT_OP_PLAKKEN: Duration = Duration::from_millis(1500);

/// Sluit het klembord altijd weer, ook bij een fout onderweg.
struct Open;

impl Open {
    fn nieuw() -> Result<Open, String> {
        for _ in 0..20 {
            // SAFETY: zonder venster openen mag; gesloten in `Drop`.
            if unsafe { OpenClipboard(std::ptr::null_mut()) } != 0 {
                return Ok(Open);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Err("Het klembord is bezet door een ander programma; er is niets geplakt".into())
    }

    fn zet(&self, formaat: u32, bytes: &[u8]) -> Result<(), String> {
        // SAFETY: het blok is precies zo groot als `bytes`; na een geslaagde SetClipboardData is het van Windows.
        unsafe {
            let blok = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1));
            if blok.is_null() {
                return Err("Te weinig geheugen voor het klembord".into());
            }
            let p = GlobalLock(blok);
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), p.cast::<u8>(), bytes.len());
                GlobalUnlock(blok);
                if !SetClipboardData(formaat, blok as HANDLE).is_null() {
                    return Ok(());
                }
            }
            GlobalFree(blok);
        }
        Err("Het klembord vullen lukt niet".into())
    }

    /// Niet in de klembordgeschiedenis van Windows en niet naar andere apparaten.
    fn niet_onthouden(&self) {
        let naam: Vec<u16> = "ExcludeClipboardContentFromMonitorProcessing\0".encode_utf16().collect();
        // SAFETY: de naam eindigt op nul.
        let f = unsafe { RegisterClipboardFormatW(naam.as_ptr()) };
        if f != 0 {
            let _ = self.zet(f, &[0]);
        }
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        // SAFETY: alleen aangemaakt als het openen lukte.
        unsafe { CloseClipboard() };
    }
}

/// Soorten die geen gewoon geheugenblok zijn (tekeningen, privé). Een afbeelding staat ook altijd als gewoon blok klaar.
fn geen_blok(f: u32) -> bool {
    matches!(f, 2 | 3 | 9 | 14 | 0x80..=0x8F | 0x200..=0x3FF)
}

/// Interne verwijzingen van het programma dat kopieerde: teruggezet zouden ze naar niets wijzen.
fn interne_verwijzing(f: u32) -> bool {
    let mut naam = [0u16; 64];
    // SAFETY: de buffer en zijn lengte horen bij elkaar.
    let n = unsafe { GetClipboardFormatNameW(f, naam.as_mut_ptr(), naam.len() as i32) };
    matches!(String::from_utf16_lossy(&naam[..n.max(0) as usize]).as_str(), "DataObject" | "Ole Private Data")
}

type Inhoud = Vec<(u32, Vec<u8>)>;

fn bewaar(_open: &Open) -> Result<Inhoud, String> {
    let (mut uit, mut totaal, mut f): (Inhoud, usize, u32) = (Vec::new(), 0, 0);
    // SAFETY: het klembord is open; de blokken blijven van Windows en worden alleen gelezen.
    unsafe {
        loop {
            f = EnumClipboardFormats(f);
            if f == 0 {
                break;
            }
            if geen_blok(f) || interne_verwijzing(f) {
                continue;
            }
            let h = GetClipboardData(f);
            if h.is_null() {
                continue;
            }
            let grootte = GlobalSize(h);
            totaal += grootte;
            if totaal > MAX_BEWAREN {
                return Err("Op je klembord staat iets heel groots dat ARNET niet kan bewaren; er is niets geplakt. Maak het klembord leeg of kopieer iets kleiners".into());
            }
            let p = GlobalLock(h);
            if p.is_null() {
                continue;
            }
            uit.push((f, std::slice::from_raw_parts(p.cast::<u8>(), grootte).to_vec()));
            GlobalUnlock(h);
        }
        if uit.is_empty() && CountClipboardFormats() > 0 {
            return Err("Op je klembord staat iets dat ARNET niet kan bewaren; er is niets geplakt. Maak het klembord leeg en probeer opnieuw".into());
        }
    }
    Ok(uit)
}

fn vul(open: &Open, inhoud: &Inhoud) -> Result<(), String> {
    // SAFETY: het klembord is open.
    if unsafe { EmptyClipboard() } == 0 {
        return Err("Het klembord leegmaken lukt niet".into());
    }
    if inhoud.is_empty() {
        return Ok(());
    }
    // Alles proberen, ook als één soort niet lukt; de eerste fout wordt gemeld.
    let mut uitkomst = Ok(());
    for (f, b) in inhoud {
        uitkomst = uitkomst.and(open.zet(*f, b));
    }
    open.niet_onthouden();
    uitkomst
}

/// Windows verwacht regels met CR+LF en een nul aan het eind.
fn als_klembordtekst(tekst: &str) -> Vec<u8> {
    tekst.replace("\r\n", "\n").replace('\n', "\r\n").encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

/// B509: de tekst van het klembord nemen en het klembord daarna leegmaken (een gekopieerde sleutel blijft er niet staan).
pub fn neem_tekst() -> Result<String, String> {
    let open = Open::nieuw()?;
    // SAFETY: het klembord is open; het blok blijft van Windows en wordt alleen gelezen tot de eerste nul.
    let tekst = unsafe {
        let h = GetClipboardData(UNICODE_TEKST);
        if h.is_null() {
            return Err("Er staat geen tekst op het klembord; klik eerst op de kopieerknop op de website".into());
        }
        let p = GlobalLock(h).cast::<u16>();
        if p.is_null() {
            return Err("Het klembord lezen lukt niet".into());
        }
        let max = GlobalSize(h) / 2;
        let lengte = (0..max).find(|&i| *p.add(i) == 0).unwrap_or(max);
        let t = String::from_utf16_lossy(std::slice::from_raw_parts(p, lengte));
        GlobalUnlock(h);
        t
    };
    vul(&open, &Vec::new())?;
    Ok(tekst)
}

/// Plakt `tekst` in het venster dat voor staat en zet daarna het klembord terug.
pub fn plak(tekst: &str) -> Result<(), String> {
    // SAFETY: alleen opvragen.
    if unsafe { IsHungAppWindow(GetForegroundWindow()) } != 0 {
        return Err("Het programma reageert niet; er is niets geplakt".into());
    }
    let (oud, nummer) = {
        let open = Open::nieuw()?;
        let oud = bewaar(&open)?;
        if let Err(e) = vul(&open, &vec![(UNICODE_TEKST, als_klembordtekst(tekst))]) {
            let _ = vul(&open, &oud);
            return Err(format!("{e}; er is niets geplakt"));
        }
        drop(open);
        // SAFETY: alleen opvragen.
        (oud, unsafe { GetClipboardSequenceNumber() })
    };
    let geplakt = doe(&Invoer::Toets("ctrl+v".into()));
    std::thread::sleep(WACHT_OP_PLAKKEN);
    let terug = (|| {
        let open = Open::nieuw()?;
        // Heeft de gebruiker intussen zelf iets gekopieerd, dan blijft dat staan.
        // SAFETY: alleen opvragen.
        if unsafe { GetClipboardSequenceNumber() } != nummer {
            return Ok(());
        }
        vul(&open, &oud)
    })();
    geplakt?;
    terug.map_err(|e: String| format!("De tekst is geplakt, maar je oude klembord terugzetten lukte niet: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows::{beeld, naar_voren, venster_voor};

    #[test]
    fn tekst_krijgt_windows_regels_en_een_nul() {
        let b = als_klembordtekst("a\nb\r\nc");
        let t: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        assert_eq!(String::from_utf16(&t).unwrap(), "a\r\nb\r\nc\0");
    }

    /// Echte proef met een eigen venster: een lange tekst met witregels komt precies over en het klembord is daarna
    /// zoals het was (tekst én een eigen soort). Het echte klembord van de gebruiker wordt aan het eind teruggezet.
    /// `cargo test plak_echt -- --ignored --nocapture`.
    #[test]
    #[ignore = "heeft een Windows-bureaublad nodig en opent een eigen proefvenster"]
    fn plak_echt_hele_tekst_en_klembord_terug() {
        let uit = std::env::temp_dir().join(format!("arnet-plakproef-{}.txt", std::process::id()));
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; $f = New-Object Windows.Forms.Form; $f.Text = 'Plakproef B492'; $f.Width = 700; $f.Height = 400; \
             $t = New-Object Windows.Forms.TextBox; $t.Multiline = $true; $t.MaxLength = 0; $t.Dock = 'Fill'; $f.Controls.Add($t); \
             $t.Add_TextChanged({{ [IO.File]::WriteAllText('{}', $t.Text) }}); $f.WindowState = 'Minimized'; [void]$f.ShowDialog()",
            uit.display()
        );
        let echt = bewaar(&Open::nieuw().unwrap()).expect("het klembord van de gebruiker is te bewaren");
        let mut proef = std::process::Command::new("powershell").args(["-NoProfile", "-STA", "-Command", &script]).spawn().expect("proefvenster starten");
        let uitslag = std::panic::catch_unwind(|| {
            let past = |v: &crate::Venster| v.titel == "Plakproef B492";
            let gelukt = (0..20).any(|_| {
                std::thread::sleep(Duration::from_millis(500));
                naar_voren(&past).unwrap()
            });
            assert!(gelukt, "het proefvenster staat voor; nu: {:?}", venster_voor());
            std::thread::sleep(Duration::from_millis(600));
            let b = beeld().unwrap();
            doe(&Invoer::Klik { x: b.x + b.breedte as i32 / 2, y: b.y + b.hoogte as i32 / 2, rechts: false }).unwrap();
            std::thread::sleep(Duration::from_millis(300));
            let naam: Vec<u16> = "ArnetProef\0".encode_utf16().collect();
            // SAFETY: de naam eindigt op nul.
            let eigen = unsafe { RegisterClipboardFormatW(naam.as_ptr()) };
            let eerst: Inhoud = vec![(UNICODE_TEKST, als_klembordtekst("van de gebruiker")), (eigen, vec![7, 0, 9, 200])];
            vul(&Open::nieuw().unwrap(), &eerst).unwrap();

            let tekst = (1..=120).map(|i| format!("Regel {i}: één é, € en 🙂 @naam /opdracht")).collect::<Vec<_>>().join("\n\n");
            assert!(past(&venster_voor().unwrap()), "het proefvenster staat nog voor");
            plak(&tekst).unwrap();
            assert_eq!(std::fs::read_to_string(&uit).unwrap_or_default().replace("\r\n", "\n"), tekst);
            println!("geplakt: {} tekens", tekst.chars().count());

            let na = bewaar(&Open::nieuw().unwrap()).unwrap();
            for (f, b) in &eerst {
                let terug = &na.iter().find(|(x, _)| x == f).expect("soort staat er weer").1;
                assert!(terug.starts_with(b), "soort {f} is teruggezet");
            }
        });
        let terug = vul(&Open::nieuw().unwrap(), &echt);
        let _ = proef.kill();
        let _ = proef.wait();
        let _ = std::fs::remove_file(&uit);
        if let Err(e) = uitslag {
            std::panic::resume_unwind(e);
        }
        terug.unwrap();
    }
}
