//! macOS: welk venster voor staat, een vingerafdruk van het scherm en een beeld van het venster (B276).
//! Rechtstreeks via macOS zelf (CoreGraphics). macOS vraagt de gebruiker hiervoor twee toestemmingen, in
//! Systeeminstellingen → Privacy en beveiliging: **Toegankelijkheid** (muis en toetsenbord) en
//! **Schermopname** (beeld en venstertitels). Zonder die toestemmingen gebeurt er niets; dat is niet te omzeilen.
//!
//! Welk venster "voor staat": macOS geeft de vensters van voor naar achter. Het voorste gewone venster
//! (laag 0) telt. Staat er een wachtwoordvenster van het systeem open (SecurityAgent, coreautha), dan
//! telt dat, ook al ligt het in een andere laag: zo wordt daar nooit in getypt.

use std::ffi::c_void;
use std::hash::{Hash, Hasher};

use crate::{Beeld, Venster};

type Ref = *const c_void;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Punt {
    x: f64,
    y: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Rect {
    origin: Punt,
    size: Punt,
}

const OP_SCHERM: u32 = 1; // kCGWindowListOptionOnScreenOnly
const DIT_VENSTER: u32 = 1 << 3; // kCGWindowListOptionIncludingWindow
const ZONDER_BUREAUBLAD: u32 = 1 << 4; // kCGWindowListExcludeDesktopElements
const ZONDER_RAND: u32 = 1; // kCGWindowImageBoundsIgnoreFraming
const GEWONE_RESOLUTIE: u32 = 1 << 4; // kCGWindowImageNominalResolution: één beeldpunt per schermpunt
const UTF8: u32 = 0x0800_0100; // kCFStringEncodingUTF8
const GETAL_I32: isize = 3; // kCFNumberSInt32Type
const GETAL_F64: isize = 6; // kCFNumberFloat64Type

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(r: Ref);
    fn CFArrayGetCount(a: Ref) -> isize;
    fn CFArrayGetValueAtIndex(a: Ref, i: isize) -> Ref;
    fn CFDictionaryGetValue(d: Ref, key: Ref) -> Ref;
    fn CFStringGetLength(s: Ref) -> isize;
    fn CFStringGetCString(s: Ref, buf: *mut u8, len: isize, encoding: u32) -> u8;
    fn CFNumberGetValue(n: Ref, soort: isize, uit: *mut c_void) -> u8;
    fn CFDataGetLength(d: Ref) -> isize;
    fn CFDataGetBytePtr(d: Ref) -> *const u8;
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    static kCGWindowOwnerName: Ref;
    static kCGWindowName: Ref;
    static kCGWindowLayer: Ref;
    static kCGWindowBounds: Ref;
    static kCGWindowNumber: Ref;
    static kCGWindowAlpha: Ref;
    static CGRectNull: Rect;
    static CGRectInfinite: Rect;
    fn CGPreflightScreenCaptureAccess() -> bool;
    fn CGRequestScreenCaptureAccess() -> bool;
    fn CGWindowListCopyWindowInfo(optie: u32, venster: u32) -> Ref;
    fn CGWindowListCreateImage(rect: Rect, optie: u32, venster: u32, beeldoptie: u32) -> Ref;
    fn CGRectMakeWithDictionaryRepresentation(d: Ref, uit: *mut Rect) -> bool;
    fn CGImageGetWidth(i: Ref) -> usize;
    fn CGImageGetHeight(i: Ref) -> usize;
    fn CGImageGetBytesPerRow(i: Ref) -> usize;
    fn CGImageGetBitsPerPixel(i: Ref) -> usize;
    fn CGImageGetBitmapInfo(i: Ref) -> u32;
    fn CGImageGetDataProvider(i: Ref) -> Ref;
    fn CGDataProviderCopyData(p: Ref) -> Ref;
    fn CGImageRelease(i: Ref);
}

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    static kAXTrustedCheckOptionPrompt: Ref;
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(opties: Ref) -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFBooleanTrue: Ref;
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;
    fn CFDictionaryCreate(alloc: Ref, keys: *const Ref, values: *const Ref, n: isize, kc: *const c_void, vc: *const c_void) -> Ref;
}

/// Heeft ARNET de twee toestemmingen van macOS? (muis en toetsenbord, schermopname)
pub fn toestemmingen() -> (bool, bool) {
    // SAFETY: beide functies hebben geen argumenten en lezen alleen de stand.
    unsafe { (AXIsProcessTrusted(), CGPreflightScreenCaptureAccess()) }
}

/// Kan dit hier? `Err` met in gewone taal wat de gebruiker moet doen.
pub fn beschikbaar() -> Result<(), String> {
    let (invoer, scherm) = toestemmingen();
    let mist: Vec<&str> = [(!invoer).then_some("Toegankelijkheid"), (!scherm).then_some("Schermopname")].into_iter().flatten().collect();
    if mist.is_empty() {
        return Ok(());
    }
    Err(format!(
        "macOS heeft ARNET nog geen toestemming gegeven voor: {}. Zet ARNET aan bij Systeeminstellingen → Privacy en beveiliging → {}, en start ARNET daarna opnieuw",
        mist.join(" en "),
        mist.join(" en ")
    ))
}

/// macOS de twee toestemmingsvragen laten tonen (alleen als de gebruiker zelf de bediening aanzet).
pub fn vraag_toestemming() {
    // SAFETY: het woordenboek heeft één geldige sleutel en waarde en wordt hier weer vrijgegeven.
    unsafe {
        let keys = [kAXTrustedCheckOptionPrompt];
        let values = [kCFBooleanTrue];
        let opties = CFDictionaryCreate(std::ptr::null(), keys.as_ptr(), values.as_ptr(), 1, &raw const kCFTypeDictionaryKeyCallBacks, &raw const kCFTypeDictionaryValueCallBacks);
        if !opties.is_null() {
            AXIsProcessTrustedWithOptions(opties);
            CFRelease(opties);
        }
        CGRequestScreenCaptureAccess();
    }
}

/// Tekst uit een CFString (leeg als er geen is).
unsafe fn tekst(s: Ref) -> String {
    if s.is_null() {
        return String::new();
    }
    let len = CFStringGetLength(s).max(0) as usize * 4 + 1;
    let mut buf = vec![0u8; len];
    if CFStringGetCString(s, buf.as_mut_ptr(), len as isize, UTF8) == 0 {
        return String::new();
    }
    let eind = buf.iter().position(|b| *b == 0).unwrap_or(0);
    String::from_utf8_lossy(&buf[..eind]).into_owned()
}

unsafe fn geheel(n: Ref) -> Option<i32> {
    let mut v = 0i32;
    (!n.is_null() && CFNumberGetValue(n, GETAL_I32, (&raw mut v).cast()) != 0).then_some(v)
}

unsafe fn breuk(n: Ref) -> Option<f64> {
    let mut v = 0f64;
    (!n.is_null() && CFNumberGetValue(n, GETAL_F64, (&raw mut v).cast()) != 0).then_some(v)
}

/// Een venster op het scherm zoals macOS het meldt.
#[derive(Clone, Debug, PartialEq)]
struct Gezien {
    id: u32,
    app: String,
    titel: String,
    laag: i32,
    plek: Rect,
}

/// Alle zichtbare vensters, van voor naar achter.
fn vensters() -> Result<Vec<Gezien>, String> {
    // SAFETY: de lijst is van ons (Copy) en wordt aan het eind vrijgegeven; elementen worden alleen gelezen zolang de lijst leeft.
    unsafe {
        let lijst = CGWindowListCopyWindowInfo(OP_SCHERM | ZONDER_BUREAUBLAD, 0);
        if lijst.is_null() {
            return Err("De vensters op het scherm lezen lukt niet".into());
        }
        let mut uit = Vec::new();
        for i in 0..CFArrayGetCount(lijst) {
            let d = CFArrayGetValueAtIndex(lijst, i);
            if d.is_null() {
                continue;
            }
            let mut plek = Rect::default();
            let grens = CFDictionaryGetValue(d, kCGWindowBounds);
            if grens.is_null() || !CGRectMakeWithDictionaryRepresentation(grens, &mut plek) {
                continue;
            }
            // Onzichtbare en piepkleine vensters (hulpvensters van het systeem) tellen niet.
            if breuk(CFDictionaryGetValue(d, kCGWindowAlpha)).unwrap_or(1.0) <= 0.0 || plek.size.x < 40.0 || plek.size.y < 40.0 {
                continue;
            }
            let Some(id) = geheel(CFDictionaryGetValue(d, kCGWindowNumber)) else { continue };
            uit.push(Gezien {
                id: id as u32,
                app: tekst(CFDictionaryGetValue(d, kCGWindowOwnerName)),
                titel: tekst(CFDictionaryGetValue(d, kCGWindowName)),
                laag: geheel(CFDictionaryGetValue(d, kCGWindowLayer)).unwrap_or(0),
                plek,
            });
        }
        CFRelease(lijst);
        Ok(uit)
    }
}

/// Programma's van macOS die om een wachtwoord of toestemming vragen.
const WACHTWOORDVENSTERS: [&str; 3] = ["securityagent", "coreautha", "coreservicesuiagent"];

/// Het venster dat telt als "voor": een wachtwoordvenster van het systeem als dat open staat, anders het
/// voorste gewone venster.
fn kies(lijst: &[Gezien]) -> Option<&Gezien> {
    lijst.iter().find(|v| WACHTWOORDVENSTERS.contains(&v.app.to_lowercase().as_str())).or_else(|| lijst.iter().find(|v| v.laag == 0))
}

fn voor() -> Result<Gezien, String> {
    let lijst = vensters()?;
    kies(&lijst).cloned().ok_or_else(|| "Er staat geen venster voor".to_string())
}

pub fn venster_voor() -> Result<Venster, String> {
    let v = voor()?;
    if v.app.is_empty() && v.titel.is_empty() {
        return Err("Van het venster dat voor staat is geen naam te lezen; er wordt niets bediend".into());
    }
    Ok(Venster { app: v.app, titel: v.titel })
}

/// De punten van een CGImage als rood, groen, blauw (3 bytes per punt), plus breedte en hoogte.
/// SAFETY: `beeld` is een geldige CGImage; ze wordt hier niet vrijgegeven.
unsafe fn rgb(beeld: Ref) -> Result<(Vec<u8>, u32, u32), String> {
    let (b, h, rij) = (CGImageGetWidth(beeld), CGImageGetHeight(beeld), CGImageGetBytesPerRow(beeld));
    if b == 0 || h == 0 {
        return Err("macOS gaf een leeg beeld".into());
    }
    if CGImageGetBitsPerPixel(beeld) != 32 || rij < b * 4 {
        return Err("macOS gaf een beeldsoort die ARNET niet kan omzetten; er is geen beeld gemaakt".into());
    }
    // Volgorde van de kleuren in het geheugen: hangt af van "alfa voor of achter" en de bytevolgorde.
    let info = CGImageGetBitmapInfo(beeld);
    let alfa_voor = matches!(info & 0x1F, 2 | 4 | 6);
    let klein = info & 0x7000 == 0x2000;
    let (r, g, bl) = match (alfa_voor, klein) {
        (true, true) => (2, 1, 0),   // B G R A
        (true, false) => (1, 2, 3),  // A R G B
        (false, true) => (3, 2, 1),  // A B G R
        (false, false) => (0, 1, 2), // R G B A
    };
    let data = CGDataProviderCopyData(CGImageGetDataProvider(beeld));
    if data.is_null() {
        return Err("Het beeld lezen lukt niet".into());
    }
    let len = CFDataGetLength(data).max(0) as usize;
    let bytes = std::slice::from_raw_parts(CFDataGetBytePtr(data), len);
    let mut uit = Vec::with_capacity(b * h * 3);
    let genoeg = len >= rij * (h - 1) + b * 4;
    if genoeg {
        for y in 0..h {
            for p in bytes[y * rij..y * rij + b * 4].chunks_exact(4) {
                uit.extend_from_slice(&[p[r], p[g], p[bl]]);
            }
        }
    }
    CFRelease(data);
    if !genoeg {
        return Err("Het beeld van macOS is onvolledig; er is geen beeld gemaakt".into());
    }
    Ok((uit, b as u32, h as u32))
}

/// Een vingerafdruk van alles wat op het scherm staat, om "veranderd" te kunnen vaststellen.
pub fn vingerafdruk() -> Result<u64, String> {
    // SAFETY: het beeld is van ons (Create) en wordt altijd vrijgegeven.
    unsafe {
        let beeld = CGWindowListCreateImage(CGRectInfinite, OP_SCHERM, 0, GEWONE_RESOLUTIE);
        if beeld.is_null() {
            return Err("Het scherm lezen lukt niet (heeft ARNET toestemming voor Schermopname?)".into());
        }
        let punten = rgb(beeld);
        CGImageRelease(beeld);
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        punten?.0.hash(&mut hasher);
        Ok(hasher.finish())
    }
}

/// Alleen het venster dat voor staat.
pub fn beeld() -> Result<Beeld, String> {
    let v = voor()?;
    // SAFETY: het beeld is van ons (Create) en wordt altijd vrijgegeven.
    let (punten, breedte, hoogte) = unsafe {
        let beeld = CGWindowListCreateImage(CGRectNull, DIT_VENSTER, v.id, ZONDER_RAND | GEWONE_RESOLUTIE);
        if beeld.is_null() {
            return Err("Een beeld van het venster maken lukt niet (heeft ARNET toestemming voor Schermopname?)".into());
        }
        let punten = rgb(beeld);
        CGImageRelease(beeld);
        punten?
    };
    let mut png = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut png, breedte, hoogte);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().map_err(|e| format!("Het beeld opslaan lukt niet: {e}"))?;
        wr.write_image_data(&punten).map_err(|e| format!("Het beeld opslaan lukt niet: {e}"))?;
    }
    Ok(Beeld { png, breedte, hoogte, x: v.plek.origin.x.round() as i32, y: v.plek.origin.y.round() as i32 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{doe, Invoer};
    use std::time::Duration;

    fn v(app: &str, laag: i32) -> Gezien {
        Gezien { id: 1, app: app.into(), titel: String::new(), laag, plek: Rect::default() }
    }

    #[test]
    fn een_wachtwoordvenster_van_het_systeem_telt_altijd_als_voor() {
        let gewoon = [v("Dock", 20), v("TextEdit", 0), v("Finder", 0)];
        assert_eq!(kies(&gewoon).unwrap().app, "TextEdit");
        let met = [v("Dock", 20), v("TextEdit", 0), v("SecurityAgent", 1000)];
        assert_eq!(kies(&met).unwrap().app, "SecurityAgent");
        assert!(kies(&[v("Dock", 20)]).is_none());
    }

    /// Echte proef op een Mac met een bureaublad: Teksteditor openen, erin typen, en zien dat het juiste
    /// venster voor staat, het scherm verandert en het beeld klopt. Draait alleen op verzoek:
    /// `cargo test bediening_echt -- --ignored --nocapture`.
    #[test]
    #[ignore = "heeft een Mac-bureaublad met toestemmingen nodig en opent Teksteditor"]
    fn bediening_echt_typen_in_teksteditor_verandert_het_scherm() {
        let (invoer, scherm) = toestemmingen();
        println!("toestemming muis en toetsenbord: {invoer}; schermopname: {scherm}");
        let bestand = std::env::temp_dir().join("arnet-proef.txt");
        std::fs::write(&bestand, "").unwrap();
        assert!(std::process::Command::new("open").args(["-a", "TextEdit"]).arg(&bestand).status().unwrap().success(), "Teksteditor starten");
        let uitslag = std::panic::catch_unwind(|| {
            let mut gevonden = None;
            for _ in 0..40 {
                std::thread::sleep(Duration::from_millis(500));
                if let Ok(nu) = venster_voor() {
                    println!("voor staat: {nu:?}");
                    if nu.app.to_lowercase().contains("textedit") || nu.app.to_lowercase().contains("teksteditor") {
                        gevonden = Some(nu);
                        break;
                    }
                }
            }
            let venster = gevonden.expect("Teksteditor staat voor");
            // Het beeld van het venster: een leesbare PNG van de gemeten grootte.
            let b = beeld().unwrap();
            println!("beeld: {}x{} op ({}, {}), {} bytes", b.breedte, b.hoogte, b.x, b.y, b.png.len());
            if let Ok(pad) = std::env::var("ARNET_BEELD_UIT") {
                std::fs::write(pad, &b.png).unwrap();
            }
            let punten_van = |png: &[u8]| {
                let mut lezer = png::Decoder::new(std::io::Cursor::new(png)).read_info().unwrap();
                let mut punten = vec![0; lezer.output_buffer_size()];
                let info = lezer.next_frame(&mut punten).unwrap();
                punten.truncate(info.buffer_size());
                (punten, info.width, info.height)
            };
            let (voor, breedte, hoogte) = punten_van(&b.png);
            assert_eq!((breedte, hoogte), (b.breedte, b.hoogte));
            assert!(b.breedte > 100 && b.hoogte > 100);
            let eerste = voor[..3].to_vec();
            assert!(voor.chunks_exact(3).any(|p| p != eerste.as_slice()), "het beeld toont iets, niet één kleur");
            vingerafdruk().expect("een vingerafdruk van het scherm");
            beschikbaar().expect("de toestemmingen van macOS");
            // Klikken midden in het venster en typen. Een knipperende cursor verandert maar een paar punten;
            // getypte en geselecteerde tekst verandert er honderden. Zo is te zien dat het typen echt aankwam.
            doe(&Invoer::Klik { x: b.x + b.breedte as i32 / 2, y: b.y + b.hoogte as i32 / 2, rechts: false }).unwrap();
            std::thread::sleep(Duration::from_millis(500));
            doe(&Invoer::Typ("hallo van ARNET".into())).unwrap();
            doe(&Invoer::Toets("enter".into())).unwrap();
            doe(&Invoer::Toets("ctrl+a".into())).unwrap();
            std::thread::sleep(Duration::from_millis(1500));
            let na = venster_voor().unwrap();
            assert_eq!(na.app, venster.app, "na het typen staat hetzelfde programma voor: {na:?}");
            let b2 = beeld().unwrap();
            if let Ok(pad) = std::env::var("ARNET_BEELD_UIT") {
                std::fs::write(pad, &b2.png).unwrap();
            }
            let (daarna, breedte2, hoogte2) = punten_van(&b2.png);
            assert_eq!((breedte2, hoogte2), (breedte, hoogte), "het venster is even groot gebleven");
            let anders = voor.chunks_exact(3).zip(daarna.chunks_exact(3)).filter(|(x, y)| x != y).count();
            println!("veranderde punten in het venster na het typen: {anders}");
            assert!(anders > 300, "het typen is in het venster te zien ({anders} punten veranderd)");
        });
        let _ = std::process::Command::new("pkill").args(["-x", "TextEdit"]).status();
        if let Err(e) = uitslag {
            std::panic::resume_unwind(e);
        }
    }
}
