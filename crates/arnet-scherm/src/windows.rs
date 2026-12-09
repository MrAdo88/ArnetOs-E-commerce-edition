//! Windows: welk venster voor staat, een vingerafdruk van het scherm en een beeld van het venster.
//! Rechtstreeks via Windows zelf (user32 en GDI). Een venster met beheerdersrechten of het beveiligde
//! scherm van Gebruikersaccountbeheer laat Windows een gewoon programma niet bedienen of bekijken; dat
//! is hier dus ook niet te omzeilen.

use std::hash::{Hash, Hasher};
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, CAPTUREBLT, DIB_RGB_COLORS, SRCCOPY,
};
use windows_sys::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetSystemMetrics, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SetForegroundWindow, ShowWindow, SM_CXVIRTUALSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SW_RESTORE,
};

use crate::{Beeld, Venster};

fn voor() -> Result<HWND, String> {
    // SAFETY: geen argumenten; geeft een vensterhandvat of null.
    let w = unsafe { GetForegroundWindow() };
    if w.is_null() {
        return Err("Er staat geen venster voor".into());
    }
    Ok(w)
}

/// De naam van het programma van dit venster (bestandsnaam zonder .exe), of leeg als Windows die niet geeft.
fn programma(w: HWND) -> String {
    let mut pid = 0u32;
    // SAFETY: `w` is een geldig handvat van zojuist; `pid` is een geldige plek om in te schrijven.
    unsafe { GetWindowThreadProcessId(w, &mut pid) };
    if pid == 0 {
        return String::new();
    }
    // SAFETY: alleen het recht om de naam op te vragen; het handvat wordt hieronder altijd gesloten.
    let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if h.is_null() {
        return String::new();
    }
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    // SAFETY: `buf` en `len` horen bij elkaar; Windows schrijft hooguit `len` tekens.
    let ok = unsafe { QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) };
    // SAFETY: `h` komt van OpenProcess hierboven en wordt precies één keer gesloten.
    unsafe { CloseHandle(h) };
    if ok == 0 {
        return String::new();
    }
    let pad = String::from_utf16_lossy(&buf[..len as usize]);
    std::path::Path::new(&pad).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

fn titel_van(w: HWND) -> String {
    let mut buf = [0u16; 512];
    // SAFETY: `buf` is groot genoeg voor de opgegeven lengte.
    let n = unsafe { GetWindowTextW(w, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

unsafe extern "system" fn verzamel(w: HWND, lijst: LPARAM) -> i32 {
    // SAFETY: `lijst` wijst naar de Vec in `naar_voren`, die blijft bestaan tot EnumWindows klaar is.
    unsafe {
        if IsWindowVisible(w) != 0 {
            (*(lijst as *mut Vec<HWND>)).push(w);
        }
    }
    1
}

/// Het bovenste zichtbare venster waarvoor `past` ja zegt naar voren halen. `true` alleen als het daarna echt voor
/// staat; `false` als er geen passend venster is of Windows het niet toestaat (er wordt dan niets omzeild).
pub fn naar_voren(past: &dyn Fn(&Venster) -> bool) -> Result<bool, String> {
    let mut vensters: Vec<HWND> = Vec::new();
    // SAFETY: `verzamel` gebruikt alleen deze Vec, en alleen tijdens deze aanroep.
    unsafe { EnumWindows(Some(verzamel), &mut vensters as *mut Vec<HWND> as LPARAM) };
    for w in vensters {
        let titel = titel_van(w);
        if titel.trim().is_empty() || !past(&Venster { app: programma(w), titel }) {
            continue;
        }
        // SAFETY: een handvat van zojuist; is het venster intussen weg, dan doen deze aanroepen niets.
        unsafe {
            if IsIconic(w) != 0 {
                ShowWindow(w, SW_RESTORE);
            }
            SetForegroundWindow(w);
        }
        for _ in 0..10 {
            if voor().is_ok_and(|v| v == w) {
                return Ok(true);
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        return Ok(false);
    }
    Ok(false)
}

pub fn venster_voor() -> Result<Venster, String> {
    let w = voor()?;
    let titel = titel_van(w);
    let app = programma(w);
    if app.is_empty() && titel.is_empty() {
        return Err("Van het venster dat voor staat is geen naam te lezen; er wordt niets bediend".into());
    }
    Ok(Venster { app, titel })
}

/// Het hele bureaublad (alle schermen samen): linksboven en grootte.
fn bureaublad() -> (i32, i32, i32, i32) {
    // SAFETY: opvragen van vaste systeemwaarden.
    unsafe { (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN), GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN)) }
}

/// Een stuk van het scherm als punten van 4 bytes (blauw, groen, rood, ongebruikt), van boven naar beneden.
fn pak(x: i32, y: i32, breedte: i32, hoogte: i32) -> Result<Vec<u8>, String> {
    if breedte <= 0 || hoogte <= 0 {
        return Err("Er is geen scherm om te lezen".into());
    }
    // SAFETY: elke stap controleert het vorige resultaat; alles wat is gemaakt wordt hieronder weer vrijgegeven.
    unsafe {
        let scherm = GetDC(null_mut());
        if scherm.is_null() {
            return Err("Het scherm lezen lukt niet".into());
        }
        let mem = CreateCompatibleDC(scherm);
        let bmp = CreateCompatibleBitmap(scherm, breedte, hoogte);
        let mut buf = vec![0u8; breedte as usize * hoogte as usize * 4];
        let mut gelukt = false;
        if !mem.is_null() && !bmp.is_null() {
            let oud = SelectObject(mem, bmp);
            let gekopieerd = BitBlt(mem, 0, 0, breedte, hoogte, scherm, x, y, SRCCOPY | CAPTUREBLT) != 0;
            SelectObject(mem, oud);
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = breedte;
            info.bmiHeader.biHeight = -hoogte; // negatief: bovenste rij eerst
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let rijen = GetDIBits(mem, bmp, 0, hoogte as u32, buf.as_mut_ptr().cast(), &mut info, DIB_RGB_COLORS);
            gelukt = gekopieerd && rijen == hoogte;
        }
        if !bmp.is_null() {
            DeleteObject(bmp);
        }
        if !mem.is_null() {
            DeleteDC(mem);
        }
        ReleaseDC(null_mut(), scherm);
        if !gelukt {
            return Err("Het scherm lezen lukt niet (Windows gaf geen beeld)".into());
        }
        Ok(buf)
    }
}

/// Een vingerafdruk van het hele bureaublad, om "veranderd" te kunnen vaststellen.
pub fn vingerafdruk() -> Result<u64, String> {
    let (x, y, b, h) = bureaublad();
    let punten = pak(x, y, b, h)?;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    punten.hash(&mut hasher);
    Ok(hasher.finish())
}

/// Alleen het stuk van het scherm waar het venster staat dat voor staat.
pub fn beeld() -> Result<Beeld, String> {
    let w = voor()?;
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: `w` is een geldig handvat; `r` is een geldige plek om in te schrijven.
    if unsafe { GetWindowRect(w, &mut r) } == 0 {
        return Err("Het venster meten lukt niet".into());
    }
    // Binnen het bureaublad blijven: een venster kan half buiten beeld staan.
    let (sx, sy, sb, sh) = bureaublad();
    let (x0, y0) = (r.left.max(sx), r.top.max(sy));
    let (x1, y1) = (r.right.min(sx + sb), r.bottom.min(sy + sh));
    if x1 <= x0 || y1 <= y0 {
        return Err("Het venster staat buiten het scherm; er is geen beeld gemaakt".into());
    }
    let (breedte, hoogte) = ((x1 - x0) as u32, (y1 - y0) as u32);
    let punten = pak(x0, y0, breedte as i32, hoogte as i32)?;
    let mut rgb = Vec::with_capacity(punten.len() / 4 * 3);
    for p in punten.chunks_exact(4) {
        rgb.extend_from_slice(&[p[2], p[1], p[0]]);
    }
    let mut png = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut png, breedte, hoogte);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().map_err(|e| format!("Het beeld opslaan lukt niet: {e}"))?;
        wr.write_image_data(&rgb).map_err(|e| format!("Het beeld opslaan lukt niet: {e}"))?;
    }
    Ok(Beeld { png, breedte, hoogte, x: x0, y: y0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{doe, Invoer};
    use std::time::Duration;

    /// Echte proef van B467 met een eigen leeg venster: geminimaliseerd venster naar voren halen, klikken en typen op
    /// de plek uit het beeld. `cargo test naar_voren_echt -- --ignored --nocapture`.
    #[test]
    #[ignore = "heeft een Windows-bureaublad nodig en opent een eigen proefvenster"]
    fn naar_voren_echt_haalt_het_venster_terug_en_de_klik_komt_op_de_goede_plek() {
        let uit = std::env::temp_dir().join(format!("arnet-proef-{}.txt", std::process::id()));
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; $f = New-Object Windows.Forms.Form; $f.Text = 'Proefvenster B467'; $f.Width = 700; $f.Height = 400; \
             $t = New-Object Windows.Forms.TextBox; $t.Left = 300; $t.Top = 150; $t.Width = 200; $b = New-Object Windows.Forms.Button; $b.Top = 10; $b.Text = 'x'; \
             $f.Controls.Add($b); $f.Controls.Add($t); $t.Add_TextChanged({{ [IO.File]::WriteAllText('{}', $t.Text) }}); $f.WindowState = 'Minimized'; [void]$f.ShowDialog()",
            uit.display()
        );
        let mut proef = std::process::Command::new("powershell").args(["-NoProfile", "-STA", "-Command", &script]).spawn().expect("proefvenster starten");
        let uitslag = std::panic::catch_unwind(|| {
            let past = |v: &Venster| v.titel == "Proefvenster B467";
            assert!(!naar_voren(&|v| v.titel == "bestaat niet B467").unwrap());
            let gelukt = (0..20).any(|_| {
                std::thread::sleep(Duration::from_millis(500));
                naar_voren(&past).unwrap()
            });
            println!("voor staat: {:?}", venster_voor());
            assert!(gelukt, "het proefvenster staat voor");
            std::thread::sleep(Duration::from_millis(600));
            let b = beeld().unwrap();
            println!("beeld {}x{} op {},{}", b.breedte, b.hoogte, b.x, b.y);
            // Het tekstvak staat iets rechts van het midden; de titelbalk is ongeveer 30 punten hoog.
            doe(&Invoer::Klik { x: b.x + b.breedte as i32 * 400 / 700, y: b.y + b.hoogte as i32 * 190 / 400, rechts: false }).unwrap();
            std::thread::sleep(Duration::from_millis(300));
            assert!(past(&venster_voor().unwrap()));
            doe(&Invoer::Typ("hallo van ARIA".into())).unwrap();
            std::thread::sleep(Duration::from_millis(800));
            assert_eq!(std::fs::read_to_string(&uit).unwrap_or_default(), "hallo van ARIA");
        });
        let _ = proef.kill();
        let _ = proef.wait();
        let _ = std::fs::remove_file(&uit);
        if let Err(e) = uitslag {
            std::panic::resume_unwind(e);
        }
    }

    /// Echte proef op een Windows-machine met een bureaublad: Kladblok openen, erin typen, en zien dat
    /// het juiste venster voor staat, het scherm verandert en het beeld klopt. Draait alleen op verzoek:
    /// `cargo test bediening_echt -- --ignored --nocapture`.
    #[test]
    #[ignore = "heeft een Windows-bureaublad nodig en opent Kladblok"]
    fn bediening_echt_typen_in_kladblok_verandert_het_scherm() {
        let mut kladblok = std::process::Command::new("notepad.exe").spawn().expect("Kladblok starten");
        let uitslag = std::panic::catch_unwind(|| {
            // Wachten tot Kladblok voor staat (hooguit 20 seconden).
            let mut v = None;
            for _ in 0..40 {
                std::thread::sleep(Duration::from_millis(500));
                if let Ok(nu) = venster_voor() {
                    println!("voor staat: {nu:?}");
                    if nu.app.to_lowercase().contains("notepad") || nu.titel.to_lowercase().contains("notepad") || nu.titel.to_lowercase().contains("kladblok") {
                        v = Some(nu);
                        break;
                    }
                }
            }
            let v = v.expect("Kladblok staat voor");
            assert!(!v.app.is_empty(), "de naam van het programma is te lezen: {v:?}");
            let voor = vingerafdruk().unwrap();
            assert_eq!(voor, vingerafdruk().unwrap(), "twee keer kijken zonder iets te doen geeft hetzelfde");
            doe(&Invoer::Typ("hallo van ARNET".into())).unwrap();
            doe(&Invoer::Toets("enter".into())).unwrap();
            doe(&Invoer::Toets("ctrl+a".into())).unwrap();
            std::thread::sleep(Duration::from_millis(1500));
            assert_ne!(vingerafdruk().unwrap(), voor, "het scherm is veranderd door het typen");
            // Een echt beeld van het venster: een leesbare PNG van de gemeten grootte, niet één egale kleur.
            let b = beeld().unwrap();
            println!("beeld: {}x{} op ({}, {}), {} bytes", b.breedte, b.hoogte, b.x, b.y, b.png.len());
            let mut lezer = png::Decoder::new(std::io::Cursor::new(&b.png)).read_info().unwrap();
            let mut punten = vec![0; lezer.output_buffer_size()];
            let info = lezer.next_frame(&mut punten).unwrap();
            assert_eq!((info.width, info.height), (b.breedte, b.hoogte));
            assert!(b.breedte > 100 && b.hoogte > 100);
            let eerste = punten[..3].to_vec();
            assert!(punten[..info.buffer_size()].chunks_exact(3).any(|p| p != eerste.as_slice()), "het beeld toont iets, niet één kleur");
            if let Ok(pad) = std::env::var("ARNET_BEELD_UIT") {
                std::fs::write(pad, &b.png).unwrap();
            }
            // Klikken midden in het venster laat Kladblok voor staan.
            doe(&Invoer::Klik { x: b.x + b.breedte as i32 / 2, y: b.y + b.hoogte as i32 / 2, rechts: false }).unwrap();
            std::thread::sleep(Duration::from_millis(500));
            let na = venster_voor().unwrap();
            assert_eq!(na.app.to_lowercase(), v.app.to_lowercase(), "na de klik staat hetzelfde programma voor: {na:?}");
        });
        let _ = kladblok.kill();
        let _ = kladblok.wait();
        if let Err(e) = uitslag {
            std::panic::resume_unwind(e);
        }
    }
}
