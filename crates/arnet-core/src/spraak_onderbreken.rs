//! Onderbreken met je stem op spraakdetectie (B377, spraakplan fase 5).
//!
//! Terwijl ARIA praat stuurt de interface elke ±0,1 s het nieuwe stuk microfoongeluid; het hulpprogramma
//! `arnet-vad` (zelfde opzet als arnet-parakeet en arnet-kroko: C-bibliotheek van Sherpa-ONNX, stdin/stdout, geen
//! netwerk) houdt Silero VAD geladen en zegt of er nu iemand praat. Gemeten in B376: met echo-onderdrukking ervoor
//! nooit te vroeg en nooit gemist, binnen ±0,45 s; zónder echo-onderdrukking hoort de detectie ARIA's eigen echo als
//! spraak. Daarom gebruikt de interface dit alleen als de webweergave meldt dat de echo-onderdrukking aan staat, en
//! blijft de niveaudetector (`bargeIn.ts`) er altijd naast als terugval. Er wordt niets bewaard.

use crate::spraak_parakeet::{Helper, Key};
use crate::store::Paths;
use base64::Engine;
use std::path::PathBuf;
use std::time::Duration;

/// Langste stuk per keer (de interface stuurt ±0,1 s; meer is een fout).
pub const MAX_PUSH_SECONDS: usize = 5;
/// Het hulpprogramma voor onderbreken (apart van Parakeet en Kroko: alle drie kunnen tegelijk geladen zijn).
pub static VAD_LIVE: Helper = Helper::new();
static REAPER: std::sync::Once = std::sync::Once::new();
/// Per stukje rekent de detectie minder dan 1 ms (gemeten: gem. 0,3 ms); ruim genomen.
const PUSH_TIMEOUT: Duration = Duration::from_secs(3);

pub fn vad_live_bin(paths: &Paths) -> Option<PathBuf> {
    let name = format!("arnet-vad{}", std::env::consts::EXE_SUFFIX);
    [crate::subtitles::whisper_dir().join(&name), crate::spraak_sherpa::sherpa_bin_dir(paths).join(&name)].into_iter().find(|p| p.is_file())
}

/// Kan onderbreken op spraakdetectie hier: hulpprogramma, spraakdetectie en Sherpa-bibliotheek zijn er, en het
/// starten is niet eerder mislukt (dan probeert de kern het niet opnieuw, dus is het eerlijker "niet beschikbaar").
pub fn available(paths: &Paths) -> bool {
    key(paths).is_ok_and(|k| VAD_LIVE.start_failed(&k).is_none())
}

fn key(paths: &Paths) -> Result<Key, String> {
    if !crate::spraak_sherpa::vad_installed(paths) {
        return Err("Spraakdetectie is niet geïnstalleerd".into());
    }
    let bin = vad_live_bin(paths).ok_or("het onderbreekprogramma (arnet-vad) zit niet in deze versie")?;
    let lib = crate::spraak_parakeet::c_api_lib(paths).ok_or("de Sherpa-ONNX-bibliotheek ontbreekt")?;
    Ok(Key { bin, args: vec![lib, crate::spraak_sherpa::vad_model(paths)] })
}

fn expect_ok(reply: String) -> Result<(), String> {
    if reply == "OK" {
        return Ok(());
    }
    VAD_LIVE.stop();
    Err(format!("onverwacht antwoord: {reply}"))
}

/// ARIA begint te praten: detectie (zo nodig starten en laden, ±0,05 s) en opnieuw beginnen.
pub fn begin(paths: &Paths) -> Result<(), String> {
    let key = key(paths)?;
    REAPER.call_once(|| {
        std::thread::spawn(|| loop {
            std::thread::sleep(Duration::from_secs(30));
            VAD_LIVE.stop_if_idle(crate::spraak_parakeet::IDLE);
        });
    });
    let configure = |cmd: &mut std::process::Command| crate::spraak_sherpa::configure_lib_env(cmd, paths);
    expect_ok(VAD_LIVE.request(&key, &configure, "BEGIN", PUSH_TIMEOUT)?)
}

/// Een nieuw stuk microfoongeluid (16 kHz mono WAV): `true` = er praat nu iemand. Start het programma nooit
/// opnieuw (zonder BEGIN heeft een los stuk geen zin).
pub fn push(paths: &Paths, wav: &[u8]) -> Result<bool, String> {
    let samples = crate::spraak_sherpa::wav_samples_16k(wav)?;
    if samples.len() > MAX_PUSH_SECONDS * 16_000 {
        return Err(format!("stuk geluid te lang (meer dan {MAX_PUSH_SECONDS} s)"));
    }
    let mut bytes = Vec::with_capacity(samples.len() * 2);
    for s in samples {
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    match VAD_LIVE.request_running(&key(paths)?, &format!("AUDIO\t{b64}"), PUSH_TIMEOUT)?.as_str() {
        "SPRAAK" => Ok(true),
        "STIL" => Ok(false),
        r => {
            // FOUT of iets onverwachts: nooit als "spraak" (of "stil") doorgeven.
            VAD_LIVE.stop();
            Err(r.strip_prefix("FOUT\t").map_or_else(|| format!("onverwacht antwoord: {r}"), str::to_string))
        }
    }
}

/// ARIA is klaar met praten (of onderbroken): detectie vrijgeven; het programma blijft geladen.
pub fn stop(paths: &Paths) -> Result<(), String> {
    expect_ok(VAD_LIVE.request_running(&key(paths)?, "STOP", PUSH_TIMEOUT)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p)
    }

    /// De tests delen het ene hulpprogramma (`VAD_LIVE`): na elkaar.
    #[cfg(unix)]
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn zonder_spraakdetectie_of_programma_een_eerlijke_fout() {
        let (_d, p) = paths();
        assert!(!available(&p));
        assert!(begin(&p).unwrap_err().contains("niet geïnstalleerd"));
        assert!(push(&p, &crate::spraak_sherpa::wav_16k(&[0; 160])).is_err());
    }

    /// Nagebootst arnet-vad met hetzelfde protocol: geluid boven een grens is "spraak".
    #[cfg(unix)]
    fn fake(p: &Paths, works: bool) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::create_dir_all(crate::spraak_sherpa::models_root(p)).unwrap();
        std::fs::write(crate::spraak_sherpa::vad_model(p), vec![0u8; crate::spraak_sherpa::VAD_SIZE as usize]).unwrap();
        let lib = crate::spraak_sherpa::sherpa_lib_dir(p);
        std::fs::create_dir_all(&lib).unwrap();
        std::fs::write(lib.join(crate::spraak_parakeet::c_api_name()), "x").unwrap();
        let bin_dir = crate::spraak_sherpa::sherpa_bin_dir(p);
        std::fs::create_dir_all(&bin_dir).unwrap();
        std::fs::write(crate::spraak_sherpa::vad_exe(p), "x").unwrap();
        // "Spraak" = de base64 van het stuk bevat niet alleen nullen (stilte is "AAAA…").
        let audio = if works { "case \"$l\" in *[B-Za-z0-9+/]*) echo SPRAAK;; *) echo STIL;; esac" } else { "printf 'FOUT\\tkapot\\n'" };
        let body = format!(
            "open=0; echo x >> '{starts}'; echo KLAAR\nwhile IFS= read -r l; do case \"$l\" in\n BEGIN) open=1; echo OK;;\n STOP) open=0; echo OK;;\n AUDIO*) if [ $open = 1 ]; then l=${{l#AUDIO?}}; l=${{l%%=*}}; {audio}; else printf 'FOUT\\teerst BEGIN\\n'; fi;;\n *) printf 'FOUT\\tonbekend\\n';;\n esac; done",
            starts = p.data_dir.join("vad-starts.txt").display()
        );
        let bin = bin_dir.join("arnet-vad");
        std::fs::write(&bin, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn onderbreken_tegen_nagebootst_programma() {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let (_d, p) = paths();
        fake(&p, true);
        let starts = || std::fs::read_to_string(p.data_dir.join("vad-starts.txt")).map(|s| s.lines().count()).unwrap_or(0);
        let stil = crate::spraak_sherpa::wav_16k(&[0; 1_600]);
        let spraak = crate::spraak_sherpa::wav_16k(&[3_000; 1_600]);
        // Zonder lopend programma: een los stuk start niets.
        assert!(push(&p, &stil).unwrap_err().contains("draait niet"));
        assert_eq!(starts(), 0);
        assert!(available(&p));
        begin(&p).unwrap();
        assert!(!push(&p, &stil).unwrap());
        assert!(push(&p, &spraak).unwrap());
        assert_eq!(starts(), 1);
        stop(&p).unwrap();
        // Na STOP weigert het programma een los stuk: een fout, nooit "spraak".
        assert!(push(&p, &spraak).unwrap_err().contains("eerst BEGIN"));
        // Volgende antwoord van ARIA: zelfde of opnieuw gestart programma, weer van voren af aan.
        begin(&p).unwrap();
        assert!(!push(&p, &stil).unwrap());
        let lang = crate::spraak_sherpa::wav_16k(&vec![0; (MAX_PUSH_SECONDS + 1) * 16_000]);
        assert!(push(&p, &lang).unwrap_err().contains("te lang"));
        VAD_LIVE.stop();
    }

    #[cfg(unix)]
    #[test]
    fn kapot_programma_geeft_een_fout_en_geen_spraak() {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let (_d, p) = paths();
        fake(&p, false);
        begin(&p).unwrap();
        assert!(push(&p, &crate::spraak_sherpa::wav_16k(&[3_000; 1_600])).unwrap_err().contains("kapot"));
        assert!(!VAD_LIVE.running());
    }

    #[cfg(unix)]
    #[test]
    fn mislukt_starten_maakt_het_eerlijk_niet_beschikbaar() {
        use std::os::unix::fs::PermissionsExt;
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let (_d, p) = paths();
        fake(&p, true);
        let bin = crate::spraak_sherpa::sherpa_bin_dir(&p).join("arnet-vad");
        std::fs::write(&bin, "#!/bin/sh\nprintf 'FOUT\\tmodel kapot\\n'\nexit 1\n").unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(available(&p));
        assert!(begin(&p).is_err());
        // De kern probeert het niet opnieuw; de status zegt dan ook eerlijk "niet beschikbaar".
        assert!(!available(&p));
        assert!(begin(&p).unwrap_err().contains("niet opnieuw geprobeerd"));
    }

    /// Echte run: `ARNET_VAD_BIN`, `ARNET_SHERPA_LIB` en `ARNET_VAD_MODEL` wijzen naar het gebouwde programma, de
    /// C-bibliotheek en silero_vad.onnx. `cargo test -- --ignored echte_arnet_vad`.
    #[test]
    #[ignore]
    fn echte_arnet_vad() {
        let (Ok(bin), Ok(lib), Ok(model)) = (std::env::var("ARNET_VAD_BIN"), std::env::var("ARNET_SHERPA_LIB"), std::env::var("ARNET_VAD_MODEL")) else {
            return;
        };
        let h = Helper::new();
        let key = Key { bin: bin.into(), args: vec![lib.into(), model.into()] };
        assert_eq!(h.request(&key, &|_| {}, "BEGIN", PUSH_TIMEOUT).unwrap(), "OK");
        let b64 = |s: &[i16]| base64::engine::general_purpose::STANDARD.encode(s.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>());
        assert_eq!(h.request_running(&key, &format!("AUDIO\t{}", b64(&[0; 1_600])), PUSH_TIMEOUT).unwrap(), "STIL");
        h.stop();
    }
}
