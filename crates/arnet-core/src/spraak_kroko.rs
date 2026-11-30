//! Meeschrijven met Kroko-ASR NL (B375, spraakplan fase 4b).
//!
//! Optioneel, standaard uit: na een klik in Voice Studio downloadt ARNET het streamingmodel Kroko-ASR NL Community
//! van Banafo (CC-BY-SA, 156 MB, vaste versie, SHA-256) en pakt het uit tot encoder/decoder/joiner/tokens. Tijdens
//! het praten stuurt de interface elke ±0,4 s het nieuwe stuk opname; het hulpprogramma `arnet-kroko` (zelfde opzet
//! als arnet-parakeet: C-bibliotheek van Sherpa-ONNX, stdin/stdout, geen netwerk) geeft de tussentekst terug. Die
//! is alleen voor op het scherm: de eindtekst blijft van Parakeet of Whisper, met eigen woorden, nacorrectie,
//! spraakdetectie en spookfilter. Valt Kroko uit, dan gaat het gesprek gewoon verder zonder tussentekst.

use crate::spraak_parakeet::{Helper, Key};
use crate::store::{append_log, Paths};
use base64::Engine;
use std::path::PathBuf;
use std::time::Duration;

pub const KROKO_ID: &str = "kroko";
pub const KROKO_LABEL: &str = "Meeschrijven: Kroko-ASR NL (156 MB, Banafo, CC-BY-SA, lokaal)";
/// Langste stuk opname per keer (de interface stuurt ±0,4 s; meer is een fout of een vastgelopen interface).
pub const MAX_PUSH_SECONDS: usize = 30;
const KROKO_FILE: &str = "Kroko-NL-Community-64-L-Streaming-001.data";
const KROKO_URL: &str = "https://huggingface.co/Banafo/Kroko-ASR/resolve/d45212aeb212dd66083dd22710c9954f40ff8cc1/Kroko-NL-Community-64-L-Streaming-001.data";
pub const KROKO_SIZE: u64 = 155_839_361;
pub const KROKO_SHA256: &str = "df37f612613d3e18ee339df8a24c196f0990e5889d725ea8160acc8f65504182";
/// Naamsvermelding (CC-BY-SA), zoals de app hem toont. De modelkaart noemt "CC-BY-SA" zonder versienummer.
pub const KROKO_CREDIT: &str = "Kroko-ASR NL Community-model © Banafo, licentie CC-BY-SA (huggingface.co/Banafo/Kroko-ASR)";
const PARTS: [&str; 4] = ["encoder.onnx", "decoder.onnx", "joiner.onnx", "tokens.txt"];

/// Het hulpprogramma voor meeschrijven (apart van Parakeet: beide kunnen tegelijk geladen zijn).
pub static KROKO: Helper = Helper::new();
static REAPER: std::sync::Once = std::sync::Once::new();
/// Per stukje: het model rekent ±0,05 × de duur; ruim genomen.
const PUSH_TIMEOUT: Duration = Duration::from_secs(10);

pub fn kroko_dir(paths: &Paths) -> PathBuf {
    crate::spraak_sherpa::models_root(paths).join("kroko-nl-64")
}

pub fn kroko_installed(paths: &Paths) -> bool {
    let d = kroko_dir(paths);
    PARTS.iter().all(|p| std::fs::metadata(d.join(p)).is_ok_and(|m| m.is_file() && m.len() > 0))
}

pub fn kroko_status(paths: &Paths) -> crate::subtitles::ModelStatus {
    let part = paths.data_dir.join("sherpa-download").join("kroko").join(KROKO_FILE).with_extension("bin.part");
    let engine = if crate::spraak_sherpa::engine_installed(paths) { 0 } else { crate::spraak_sherpa::sherpa_build().map_or(0, |b| b.size) };
    crate::subtitles::ModelStatus {
        id: KROKO_ID.into(),
        label: KROKO_LABEL.into(),
        size: KROKO_SIZE + engine,
        installed: kroko_installed(paths),
        downloading: std::fs::metadata(part).ok().map(|f| f.len()),
    }
}

/// Het .data-bestand van Banafo: stukken van [lengte (4 bytes, little-endian)][inhoud]: kop (JSON), encoder,
/// decoder, joiner, tokens. Zelfde als `kroko_uitpakken` in tools/spraaktest/meet.py. Geeft stukken van `data`
/// terug (geen kopie van 155 MB).
pub fn unpack(data: &[u8]) -> Result<Vec<&[u8]>, String> {
    let mut parts = Vec::new();
    let mut pos = 0usize;
    while pos < data.len() {
        let len = data.get(pos..pos + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).ok_or("Kroko-bestand is afgekapt")?;
        let body = data.get(pos + 4..pos + 4 + len).ok_or("Kroko-bestand is afgekapt")?;
        parts.push(body);
        pos += 4 + len;
    }
    if parts.len() != 5 || !parts[0].starts_with(b"{") || !parts[4].starts_with(b"<blk>") {
        return Err("Het Kroko-bestand heeft een onverwacht formaat".into());
    }
    Ok(parts)
}

/// Kroko NL downloaden (na een klik), controleren met SHA-256 en uitpakken (installeert zo nodig Sherpa-ONNX).
pub fn install_kroko(paths: &Paths) -> Result<(), String> {
    // Zonder het meeschrijfprogramma heeft 156 MB downloaden geen zin (B375-review).
    if kroko_bin(paths).is_none() {
        return Err("het meeschrijfprogramma (arnet-kroko) zit niet in deze versie; de download heeft dan geen zin".into());
    }
    crate::spraak_sherpa::install_engine(paths)?;
    if kroko_installed(paths) {
        return Ok(());
    }
    let work = paths.data_dir.join("sherpa-download").join("kroko");
    if work.join(KROKO_FILE).with_extension("bin.part").exists() {
        return Err("Kroko NL wordt al gedownload".into());
    }
    append_log(paths, "gebruiker", "Meeschrijfmodel Kroko-ASR NL downloaden", &format!("{KROKO_FILE} ({} MB, CC-BY-SA, Banafo)", KROKO_SIZE / 1_000_000))?;
    let _ = std::fs::remove_dir_all(&work);
    let file = work.join(KROKO_FILE);
    crate::subtitles::download_checked(KROKO_URL, &file, KROKO_SIZE, KROKO_SHA256)?;
    let data = std::fs::read(&file).map_err(|e| e.to_string())?;
    let parts = unpack(&data)?;
    let fresh = work.join("uitgepakt");
    std::fs::create_dir_all(&fresh).map_err(|e| e.to_string())?;
    for (name, body) in PARTS.iter().zip(parts[1..].iter()) {
        std::fs::write(fresh.join(name), body).map_err(|e| e.to_string())?;
    }
    std::fs::write(fresh.join("LICENTIE.txt"), KROKO_CREDIT).map_err(|e| e.to_string())?;
    let dest = kroko_dir(paths);
    let _ = std::fs::remove_dir_all(&dest);
    std::fs::create_dir_all(crate::spraak_sherpa::models_root(paths)).map_err(|e| e.to_string())?;
    std::fs::rename(&fresh, &dest).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&work);
    append_log(paths, "gebruiker", "Meeschrijfmodel Kroko-ASR NL geïnstalleerd", "controlesom klopt (CC-BY-SA, Banafo)")
}

/// Het meegeleverde hulpprogramma (naast whisper) of in de Sherpa-ONNX-map.
pub fn kroko_bin(paths: &Paths) -> Option<PathBuf> {
    let name = format!("arnet-kroko{}", std::env::consts::EXE_SUFFIX);
    [crate::subtitles::whisper_dir().join(&name), crate::spraak_sherpa::sherpa_bin_dir(paths).join(&name)].into_iter().find(|p| p.is_file())
}

fn key(paths: &Paths) -> Result<Key, String> {
    if !kroko_installed(paths) {
        return Err("Kroko NL is niet gedownload".into());
    }
    let bin = kroko_bin(paths).ok_or("het meeschrijfprogramma (arnet-kroko) zit niet in deze versie")?;
    let lib = crate::spraak_parakeet::c_api_lib(paths).ok_or("de Sherpa-ONNX-bibliotheek ontbreekt")?;
    let d = kroko_dir(paths);
    // Twee rekenkernen: meeschrijven mag de eindherkenning en de rest van de app niet ophouden.
    let mut args = vec![lib];
    args.extend(PARTS.iter().map(|p| d.join(p)));
    args.push(PathBuf::from("2"));
    Ok(Key { bin, args })
}

fn ask(paths: &Paths, line: &str) -> Result<String, String> {
    let key = key(paths)?;
    REAPER.call_once(|| {
        std::thread::spawn(|| loop {
            std::thread::sleep(Duration::from_secs(30));
            KROKO.stop_if_idle(crate::spraak_parakeet::IDLE);
        });
    });
    let configure = |cmd: &mut std::process::Command| crate::spraak_sherpa::configure_lib_env(cmd, paths);
    KROKO.request(&key, &configure, line, PUSH_TIMEOUT)
}

/// Alleen als het programma al draait (stuk opname, einde, stop): nooit opnieuw laden.
fn ask_running(paths: &Paths, line: &str) -> Result<String, String> {
    KROKO.request_running(&key(paths)?, line, PUSH_TIMEOUT)
}

fn text_of(reply: &str) -> Result<String, String> {
    match reply.strip_prefix("TEKST") {
        Some(t) if t.is_empty() || t.starts_with('\t') => Ok(t.trim_start_matches('\t').trim().to_string()),
        _ => {
            KROKO.stop();
            Err(format!("onverwacht antwoord: {reply}"))
        }
    }
}

/// Nieuwe opname beginnen.
pub fn begin(paths: &Paths) -> Result<(), String> {
    match ask(paths, "BEGIN")? {
        r if r == "OK" => Ok(()),
        r => {
            KROKO.stop();
            Err(format!("onverwacht antwoord: {r}"))
        }
    }
}

/// Een nieuw stuk opname (16 kHz mono WAV); geeft de tussentekst tot nu toe.
pub fn push(paths: &Paths, wav: &[u8]) -> Result<String, String> {
    let samples = crate::spraak_sherpa::wav_samples_16k(wav)?;
    if samples.len() > MAX_PUSH_SECONDS * 16_000 {
        return Err(format!("stuk opname te lang (meer dan {MAX_PUSH_SECONDS} s)"));
    }
    let mut bytes = Vec::with_capacity(samples.len() * 2);
    for s in samples {
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    text_of(&ask_running(paths, &format!("AUDIO\t{b64}"))?)
}

/// Opname klaar: de laatste tussentekst (alleen voor het scherm).
pub fn end(paths: &Paths) -> Result<String, String> {
    text_of(&ask_running(paths, "EINDE")?)
}

/// Opname weggooien zonder nog te rekenen (bij loslaten: de eindtekst komt van Parakeet of Whisper).
pub fn stop(paths: &Paths) -> Result<(), String> {
    match ask_running(paths, "STOP")? {
        r if r == "OK" => Ok(()),
        r => {
            KROKO.stop();
            Err(format!("onverwacht antwoord: {r}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p)
    }

    fn data(parts: &[&[u8]]) -> Vec<u8> {
        let mut v = Vec::new();
        for p in parts {
            v.extend_from_slice(&(p.len() as u32).to_le_bytes());
            v.extend_from_slice(p);
        }
        v
    }

    #[test]
    fn kroko_bestand_uitpakken_of_eerlijk_weigeren() {
        let ok = data(&[b"{\"type\": \"zipformer2\"}", b"enc", b"dec", b"join", b"<blk> 0\n"]);
        let parts = unpack(&ok).unwrap();
        assert_eq!(parts[1], b"enc".as_slice());
        assert_eq!(parts[4], b"<blk> 0\n".as_slice());
        assert!(unpack(&ok[..ok.len() - 2]).unwrap_err().contains("afgekapt"));
        assert!(unpack(&data(&[b"x", b"y"])).unwrap_err().contains("onverwacht"));
        assert_eq!(KROKO_SHA256.len(), 64);
        assert!(KROKO_URL.contains("d45212aeb212dd66083dd22710c9954f40ff8cc1"));
    }

    #[test]
    fn zonder_model_of_programma_een_eerlijke_fout() {
        let (_d, p) = paths();
        assert!(!kroko_installed(&p));
        assert!(begin(&p).unwrap_err().contains("niet gedownload"));
        if kroko_bin(&p).is_none() {
            // Zonder programma geen download (er wordt niets opgehaald).
            assert!(install_kroko(&p).unwrap_err().contains("arnet-kroko"));
            assert!(!p.data_dir.join("sherpa-download").exists());
        }
        let st = kroko_status(&p);
        assert!(!st.installed && st.size >= KROKO_SIZE);
    }

    /// Nagebootst arnet-kroko met hetzelfde protocol; "kapot" antwoordt FOUT op audio.
    #[cfg(unix)]
    fn fake(p: &Paths, works: bool) {
        use std::os::unix::fs::PermissionsExt;
        let d = kroko_dir(p);
        std::fs::create_dir_all(&d).unwrap();
        for f in PARTS {
            std::fs::write(d.join(f), "x").unwrap();
        }
        let lib = crate::spraak_sherpa::sherpa_lib_dir(p);
        std::fs::create_dir_all(&lib).unwrap();
        std::fs::write(lib.join(crate::spraak_parakeet::c_api_name()), "x").unwrap();
        let bin_dir = crate::spraak_sherpa::sherpa_bin_dir(p);
        std::fs::create_dir_all(&bin_dir).unwrap();
        // Zelfde volgorde-regels als arnet-kroko.c: na EINDE of STOP eerst weer BEGIN.
        let audio = if works { "n=$((n+1)); printf 'TEKST\\tstuk %s\\n' $n" } else { "printf 'FOUT\\tkapot\\n'" };
        let body = format!(
            "n=0; open=0; echo x >> '{starts}'; echo KLAAR\nwhile IFS= read -r l; do case \"$l\" in\n BEGIN) n=0; open=1; echo OK;;\n STOP) open=0; echo OK;;\n AUDIO*) if [ $open = 1 ]; then {audio}; else printf 'FOUT\\teerst BEGIN\\n'; fi;;\n EINDE) if [ $open = 1 ]; then open=0; printf 'TEKST\\tklaar na %s\\n' $n; else printf 'FOUT\\teerst BEGIN\\n'; fi;;\n *) printf 'FOUT\\tonbekend\\n';;\n esac; done",
            starts = p.data_dir.join("starts.txt").display()
        );
        let bin = bin_dir.join("arnet-kroko");
        std::fs::write(&bin, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn meeschrijven_tegen_nagebootst_programma_en_opruimen() {
        let (_d, p) = paths();
        fake(&p, true);
        let wav = crate::spraak_sherpa::wav_16k(&[0; 3_200]);
        let starts = || std::fs::read_to_string(p.data_dir.join("starts.txt")).map(|s| s.lines().count()).unwrap_or(0);
        // Zonder lopend programma: een stuk opname of stoppen start niets (geen nutteloze laadronde).
        assert!(push(&p, &wav).unwrap_err().contains("draait niet"));
        assert!(stop(&p).unwrap_err().contains("draait niet"));
        assert_eq!(starts(), 0);
        begin(&p).unwrap();
        assert_eq!(push(&p, &wav).unwrap(), "stuk 1");
        assert_eq!(push(&p, &wav).unwrap(), "stuk 2");
        assert_eq!(end(&p).unwrap(), "klaar na 2");
        // Nieuwe opname: opnieuw van voren af aan, zelfde (geladen) programma; bij loslaten goedkoop stoppen.
        begin(&p).unwrap();
        assert_eq!(push(&p, &wav).unwrap(), "stuk 1");
        stop(&p).unwrap();
        assert_eq!(starts(), 1);
        // Na het stoppen weigert het programma een los stuk opname ("eerst BEGIN"), zonder vast te lopen.
        assert!(push(&p, &wav).unwrap_err().contains("eerst BEGIN"));
        // Te lang stuk: meteen een fout, er gaat niets naar het programma.
        begin(&p).unwrap();
        let lang = crate::spraak_sherpa::wav_16k(&vec![0; (MAX_PUSH_SECONDS + 1) * 16_000]);
        assert!(push(&p, &lang).unwrap_err().contains("te lang"));
        assert!(KROKO.running());
        KROKO.stop();
        assert!(!KROKO.running());
        // Programma faalt op audio: eerlijke fout, en het programma is gestopt (dan geen meeschrijven).
        let (_d2, p2) = paths();
        fake(&p2, false);
        begin(&p2).unwrap();
        assert!(push(&p2, &wav).unwrap_err().contains("kapot"));
        assert!(!KROKO.running());
    }

    /// Echte run (handmatig): ARNET_KROKO_BIN (gebouwd uit tools/arnet-parakeet), ARNET_KROKO_LIB
    /// (libsherpa-onnx-c-api v2.0.3), ARNET_KROKO_MODEL (uitgepakt Kroko NL) en ARNET_KROKO_WAV (16 kHz mono).
    #[test]
    #[ignore]
    fn echte_arnet_kroko() {
        let var = |k: &str| PathBuf::from(std::env::var_os(k).unwrap_or_else(|| panic!("{k} ontbreekt")));
        let lib = var("ARNET_KROKO_LIB");
        let m = var("ARNET_KROKO_MODEL");
        let mut args = vec![lib.clone()];
        args.extend(PARTS.iter().map(|p| m.join(p)));
        args.push(PathBuf::from("2"));
        let key = Key { bin: var("ARNET_KROKO_BIN"), args };
        let env = |c: &mut std::process::Command| {
            c.env("LD_LIBRARY_PATH", lib.parent().unwrap());
        };
        let h = Helper::new();
        let t = std::time::Instant::now();
        assert_eq!(h.request(&key, &env, "BEGIN", PUSH_TIMEOUT).unwrap(), "OK");
        eprintln!("starten + laden: {:?}", t.elapsed());
        let samples = crate::spraak_sherpa::wav_samples_16k(&std::fs::read(var("ARNET_KROKO_WAV")).unwrap()).unwrap();
        for chunk in samples.chunks(6_400) {
            let bytes: Vec<u8> = chunk.iter().flat_map(|s| s.to_le_bytes()).collect();
            let t = std::time::Instant::now();
            let r = h.request(&key, &env, &format!("AUDIO\t{}", base64::engine::general_purpose::STANDARD.encode(bytes)), PUSH_TIMEOUT).unwrap();
            eprintln!("stuk 0,4 s: {:?} → {r}", t.elapsed());
        }
        let last = h.request(&key, &env, "EINDE", PUSH_TIMEOUT).unwrap();
        eprintln!("einde → {last}");
        assert!(last.starts_with("TEKST\t") && last.len() > 10);
        h.stop();
    }
}
