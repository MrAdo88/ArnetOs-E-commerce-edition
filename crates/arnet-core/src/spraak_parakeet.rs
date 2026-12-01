//! Parakeet blijvend geladen (B373, spraakplan fase 4a).
//!
//! Het losse `sherpa-onnx-offline` laadt bij elke vraag het hele model opnieuw (gemeten 1,8 s per vraag tegen
//! 0,25 s als het geladen blijft). Het meegeleverde hulpprogramma `arnet-parakeet` (tools/arnet-parakeet, C) laadt
//! de C-bibliotheek uit het Sherpa-ONNX-pakket dat ARNET al downloadt, houdt het model geladen en praat via
//! stdin/stdout: geen netwerkpoort. Eén vraag tegelijk, tijdslimieten, na 10 minuten niets doen stopt het (geheugen
//! vrij), bij afsluiten van de app ook (zonder te wachten op een lopende vraag). Lukt starten of laden niet, dan
//! probeert de kern het met dezelfde instellingen niet opnieuw tot de app herstart, en gebruikt hij meteen het losse
//! programma (rem tegen een terugkerende fout).

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Na zoveel stilte stopt het hulpprogramma.
pub const IDLE: Duration = Duration::from_secs(10 * 60);
/// Zo lang mag starten + het model laden duren.
pub const START_TIMEOUT: Duration = Duration::from_secs(30);
/// Basis-tijdslimiet per vraag; daar komt de duur van de opname bij.
pub const ASK_TIMEOUT: Duration = Duration::from_secs(30);

/// Welk programma met welke argumenten draait; anders = opnieuw starten. Ook gebruikt voor arnet-kroko (B375).
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub bin: PathBuf,
    pub args: Vec<PathBuf>,
}

/// De argumenten van arnet-parakeet: bibliotheek, modelbestanden, rekenkernen, beam (nodig voor eigen woorden).
pub fn parakeet_key(bin: PathBuf, lib: PathBuf, model_dir: &Path, threads: usize, beam: bool) -> Key {
    let args = vec![
        lib,
        model_dir.join("encoder.int8.onnx"),
        model_dir.join("decoder.int8.onnx"),
        model_dir.join("joiner.int8.onnx"),
        model_dir.join("tokens.txt"),
        PathBuf::from(threads.to_string()),
        PathBuf::from(if beam { "1" } else { "0" }),
    ];
    Key { bin, args }
}

struct Running {
    stdin: ChildStdin,
    lines: Receiver<String>,
    key: Key,
    last_used: Instant,
}

/// Eén blijvend hulpprogramma (in de app: `HELPER`; tests maken hun eigen).
pub struct Helper {
    state: Mutex<Option<Running>>,
    /// Apart van `state`, zodat stoppen nooit hoeft te wachten op een lopende vraag.
    child: Mutex<Option<Child>>,
    /// Instellingen waarmee starten of laden mislukte (met de reden): niet opnieuw proberen.
    failed: Mutex<Vec<(Key, String)>>,
    start_timeout: Duration,
}

impl Default for Helper {
    fn default() -> Self {
        Self::new()
    }
}

pub static HELPER: Helper = Helper::new();
static REAPER: std::sync::Once = std::sync::Once::new();

/// Mogelijke namen van de C-bibliotheek in het Sherpa-ONNX-pakket v2.0.3 (`lib/`, op Windows soms ook `bin/`).
pub fn c_api_name() -> &'static str {
    if cfg!(windows) {
        "sherpa-onnx-c-api.dll"
    } else if cfg!(target_os = "macos") {
        "libsherpa-onnx-c-api.dylib"
    } else {
        "libsherpa-onnx-c-api.so"
    }
}

/// De C-bibliotheek in het geïnstalleerde pakket: eerst `lib/`, dan `bin/`.
pub fn c_api_lib(paths: &crate::store::Paths) -> Option<PathBuf> {
    [crate::spraak_sherpa::sherpa_lib_dir(paths), crate::spraak_sherpa::sherpa_bin_dir(paths)].into_iter().map(|d| d.join(c_api_name())).find(|p| p.is_file())
}

/// Het meegeleverde hulpprogramma (naast whisper), of anders in de Sherpa-ONNX-map; `None` als het er niet is.
pub fn helper_bin(paths: &crate::store::Paths) -> Option<PathBuf> {
    let name = format!("arnet-parakeet{}", std::env::consts::EXE_SUFFIX);
    [crate::subtitles::whisper_dir().join(&name), crate::spraak_sherpa::sherpa_bin_dir(paths).join(&name)].into_iter().find(|p| p.is_file())
}

/// Woorden die het protocol zouden breken (tab, regeleinde) of waar "/" in staat (scheidt de woorden): weg.
/// Zelfde filter voor het hulpprogramma en het losse programma.
pub fn usable_hotwords(lines: &[String]) -> Vec<String> {
    lines.iter().filter(|w| !w.trim().is_empty() && !w.contains(['\t', '\n', '\r', '/'])).cloned().collect()
}

/// Opname (16 kHz mono WAV) als rauwe 16-bit samples voor het hulpprogramma.
pub fn pcm_file(dir: &Path, wav: &[u8]) -> Result<PathBuf, String> {
    let samples = crate::spraak_sherpa::wav_samples_16k(wav)?;
    let mut bytes = Vec::with_capacity(samples.len() * 2);
    for s in samples {
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    let path = dir.join("opname.pcm");
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Wacht op één regel van het hulpprogramma.
fn line(lines: &Receiver<String>, timeout: Duration) -> Result<String, String> {
    match lines.recv_timeout(timeout) {
        Ok(l) => Ok(l),
        Err(RecvTimeoutError::Timeout) => Err(format!("gaf binnen {} seconden geen antwoord", timeout.as_secs_f32().ceil())),
        Err(RecvTimeoutError::Disconnected) => Err("stopte onverwacht".into()),
    }
}

impl Helper {
    pub const fn new() -> Self {
        Self::with_start_timeout(START_TIMEOUT)
    }

    /// Met een andere laadtijdslimiet (tests).
    pub const fn with_start_timeout(start_timeout: Duration) -> Self {
        Helper { state: Mutex::new(None), child: Mutex::new(None), failed: Mutex::new(Vec::new()), start_timeout }
    }

    fn kill_child(&self) {
        if let Ok(mut c) = self.child.lock() {
            if let Some(mut child) = c.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    fn alive(&self) -> bool {
        self.child.lock().map(|mut c| c.as_mut().is_some_and(|ch| matches!(ch.try_wait(), Ok(None)))).unwrap_or(false)
    }

    fn start(&self, key: &Key, configure: &dyn Fn(&mut std::process::Command)) -> Result<Running, String> {
        let mut cmd = crate::proces::stil(&key.bin);
        configure(&mut cmd);
        cmd.args(&key.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        // "Text file busy" (Linux, net geschreven programma) is tijdelijk: kort opnieuw proberen.
        let mut tries = 0;
        let mut child = loop {
            match cmd.spawn() {
                Ok(c) => break c,
                Err(e) if e.raw_os_error() == Some(26) && tries < 5 => {
                    tries += 1;
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(e) => return Err(format!("kon niet starten: {e}")),
            }
        };
        let stdin = child.stdin.take().ok_or("geen invoer")?;
        let stdout = child.stdout.take().ok_or("geen uitvoer")?;
        if let Ok(mut c) = self.child.lock() {
            *c = Some(child);
        }
        let (tx, lines) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for l in std::io::BufReader::new(stdout).lines().map_while(Result::ok) {
                if tx.send(l).is_err() {
                    break;
                }
            }
        });
        match line(&lines, self.start_timeout) {
            Ok(l) if l.trim_end() == "KLAAR" || l.starts_with("KLAAR\t") => Ok(Running { stdin, lines, key: key.clone(), last_used: Instant::now() }),
            Ok(l) => {
                self.kill_child();
                Err(format!("kon het model niet laden: {}", l.strip_prefix("FOUT\t").unwrap_or(&l)))
            }
            Err(e) => {
                self.kill_child();
                Err(format!("laden {e}"))
            }
        }
    }

    /// Eén herkenning met arnet-parakeet. `hotwords`: regels met modeltokens (eigen woorden), leeg = geen.
    pub fn ask(&self, key: &Key, configure: &dyn Fn(&mut std::process::Command), pcm: &Path, hotwords: &[String], timeout: Duration) -> Result<String, String> {
        let words = usable_hotwords(hotwords);
        let request = format!("HERKEN\t{}\t{}", pcm.display(), words.join("/"));
        let l = self.request(key, configure, &request, timeout)?;
        match l.strip_prefix("TEKST") {
            Some(t) if t.is_empty() || t.starts_with('\t') => Ok(t.trim_start_matches('\t').trim().to_string()),
            _ => {
                self.stop();
                Err(format!("onverwacht antwoord: {l}"))
            }
        }
    }

    /// Eén regel heen, één regel terug. Bij een fout tijdens een vraag (ook een antwoord "FOUT") stopt het
    /// hulpprogramma (de volgende vraag begint schoon); mislukt starten of laden, dan onthoudt het dat voor deze
    /// instellingen en probeert het niet opnieuw.
    pub fn request(&self, key: &Key, configure: &dyn Fn(&mut std::process::Command), request: &str, timeout: Duration) -> Result<String, String> {
        self.request_with(key, configure, request, timeout, true)
    }

    /// Zoals `request`, maar alleen als het programma met deze instellingen al draait: geen nieuwe laadronde
    /// (B375: een stuk opname of het einde heeft zonder lopende opname geen zin).
    pub fn request_running(&self, key: &Key, request: &str, timeout: Duration) -> Result<String, String> {
        self.request_with(key, &|_| {}, request, timeout, false)
    }

    fn request_with(&self, key: &Key, configure: &dyn Fn(&mut std::process::Command), request: &str, timeout: Duration, may_start: bool) -> Result<String, String> {
        if let Some((_, why)) = self.failed.lock().ok().and_then(|f| f.iter().find(|(k, _)| k == key).cloned()) {
            return Err(format!("niet opnieuw geprobeerd (eerder: {why})"));
        }
        let mut guard = self.state.lock().map_err(|_| "interne fout".to_string())?;
        let reuse = guard.as_ref().is_some_and(|r| r.key == *key) && self.alive();
        if !reuse && !may_start {
            return Err("draait niet (meer)".into());
        }
        if !reuse {
            guard.take();
            self.kill_child();
            match self.start(key, configure) {
                Ok(r) => *guard = Some(r),
                Err(e) => {
                    if let Ok(mut f) = self.failed.lock() {
                        f.push((key.clone(), e.clone()));
                    }
                    return Err(e);
                }
            }
        }
        let r = guard.as_mut().expect("net gestart");
        let answer = r.stdin.write_all(format!("{request}\n").as_bytes()).and_then(|_| r.stdin.flush()).map_err(|e| format!("vraag niet verstuurd: {e}")).and_then(|_| line(&r.lines, timeout));
        r.last_used = Instant::now();
        match answer {
            Ok(l) if !l.starts_with("FOUT") => Ok(l),
            other => {
                guard.take();
                self.kill_child();
                match other {
                    Ok(l) => Err(l.strip_prefix("FOUT\t").unwrap_or(&l).to_string()),
                    Err(e) => Err(e),
                }
            }
        }
    }

    /// Stopt het hulpprogramma als het langer dan `idle` niet gebruikt is (niet tijdens een vraag).
    pub fn stop_if_idle(&self, idle: Duration) {
        if let Ok(mut guard) = self.state.try_lock() {
            if guard.as_ref().is_some_and(|r| r.last_used.elapsed() >= idle) {
                guard.take();
                self.kill_child();
            }
        }
    }

    /// Stopt het hulpprogramma (bij afsluiten van de app). Wacht niet op een lopende vraag: die krijgt dan een
    /// fout en de kern valt terug op het losse programma.
    pub fn stop(&self) {
        self.kill_child();
        if let Ok(mut guard) = self.state.try_lock() {
            guard.take();
        }
    }

    /// Waarom starten met deze instellingen eerder mislukte (dan wordt het niet opnieuw geprobeerd).
    pub fn start_failed(&self, key: &Key) -> Option<String> {
        self.failed.lock().ok().and_then(|f| f.iter().find(|(k, _)| k == key).map(|(_, why)| why.clone()))
    }

    /// Draait het nu? (diagnose en tests)
    pub fn running(&self) -> bool {
        self.alive()
    }
}

/// Herkennen met het blijvend geladen hulpprogramma, als dat meegeleverd is en de C-bibliotheek er is. `None` =
/// niet beschikbaar (dan gewoon het losse programma); `Some(Err)` = het ging mis (ook dan het losse programma).
pub fn transcribe(paths: &crate::store::Paths, wav: &[u8], hotwords: &[String]) -> Option<Result<String, String>> {
    let bin = helper_bin(paths)?;
    let lib = c_api_lib(paths)?;
    REAPER.call_once(|| {
        std::thread::spawn(|| loop {
            std::thread::sleep(Duration::from_secs(30));
            HELPER.stop_if_idle(IDLE);
        });
    });
    let words = usable_hotwords(hotwords);
    let key = parakeet_key(bin, lib, &crate::spraak_sherpa::parakeet_dir(paths), crate::spraak::stt_threads(), !words.is_empty());
    let work = match tempfile::tempdir() {
        Ok(w) => w,
        Err(e) => return Some(Err(e.to_string())),
    };
    let pcm = match pcm_file(work.path(), wav) {
        Ok(p) => p,
        Err(e) => return Some(Err(e)),
    };
    let timeout = ASK_TIMEOUT + Duration::from_secs_f32(crate::spraak::wav_seconds(wav));
    let configure = |cmd: &mut std::process::Command| crate::spraak_sherpa::configure_lib_env(cmd, paths);
    Some(HELPER.ask(&key, &configure, &pcm, &words, timeout))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// Nagebootst hulpprogramma met hetzelfde protocol. `mode`: "goed", "fout" (antwoordt FOUT), "traag"
    /// (antwoordt niet), "laadfout" (model niet te laden), "traagladen" (meldt nooit KLAAR), "eenmalig"
    /// (beantwoordt één vraag en stopt dan, als een crash). Elke start komt in `starts.txt`.
    fn fake(dir: &Path, mode: &str) -> Key {
        let bin = dir.join(format!("arnet-parakeet-{mode}"));
        let d = dir.display();
        let body = match mode {
            "laadfout" => format!("echo x >> '{d}/starts.txt'; printf 'FOUT\\tmodel kapot\\n'; exit 1"),
            "traagladen" => format!("echo x >> '{d}/starts.txt'; exec sleep 30"),
            _ => format!(
                "echo x >> '{d}/starts.txt'; echo \"$7\" > '{d}/beam.txt'; echo KLAAR\nwhile IFS= read -r l; do\n  echo \"$l\" >> '{d}/vragen.txt'\n  case \"{mode}\" in\n    fout) printf 'FOUT\\tde opname kon niet gelezen worden\\n';;\n    traag) exec sleep 30;;\n    *) p=$(printf '%s' \"$l\" | cut -f2); printf 'TEKST\\tgrootte %s\\n' $(wc -c < \"$p\" | tr -d ' ');;\n  esac\n  [ \"{mode}\" = eenmalig ] && exit 0\ndone"
            ),
        };
        std::fs::write(&bin, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        parakeet_key(bin, dir.join("lib.so"), &dir.join("model"), 2, false)
    }

    fn starts(dir: &Path) -> usize {
        std::fs::read_to_string(dir.join("starts.txt")).map(|s| s.lines().count()).unwrap_or(0)
    }

    fn pcm(dir: &Path) -> PathBuf {
        let wav = crate::spraak_sherpa::wav_16k(&[1, 2, 3, 4]);
        pcm_file(dir, &wav).unwrap()
    }

    const T: Duration = Duration::from_secs(5);

    #[test]
    fn vraag_en_antwoord_en_het_model_blijft_geladen() {
        let d = tempfile::tempdir().unwrap();
        let h = Helper::new();
        let key = fake(d.path(), "goed");
        let p = pcm(d.path());
        assert_eq!(std::fs::read(&p).unwrap(), vec![1, 0, 2, 0, 3, 0, 4, 0]);
        assert_eq!(h.ask(&key, &|_| {}, &p, &[], T).unwrap(), "grootte 8");
        // Tweede vraag: zelfde programma (niet opnieuw gestart), eigen woorden gescheiden door "/".
        let words = vec!["▁L um ora".to_string(), "fout/woord".to_string(), "tab\twoord".to_string(), "▁Ze eb".to_string()];
        assert_eq!(h.ask(&key, &|_| {}, &p, &words, T).unwrap(), "grootte 8");
        assert_eq!(starts(d.path()), 1);
        let asked = std::fs::read_to_string(d.path().join("vragen.txt")).unwrap();
        assert_eq!(asked.lines().count(), 2);
        assert!(asked.lines().nth(1).unwrap().ends_with("\t▁L um ora/▁Ze eb"), "{asked}");
        assert!(h.running());
        // Andere instelling (eigen woorden = beam): opnieuw gestart met beam 1.
        let beam = parakeet_key(key.bin.clone(), d.path().join("lib.so"), &d.path().join("model"), 2, true);
        h.ask(&beam, &|_| {}, &p, &words, T).unwrap();
        assert_eq!(std::fs::read_to_string(d.path().join("beam.txt")).unwrap().trim(), "1");
        h.stop();
        assert!(!h.running());
    }

    #[test]
    fn woorden_eenduidig_gefilterd() {
        let w = vec!["▁a b".to_string(), "x/y".to_string(), "x\ty".to_string(), "x\ny".to_string(), " ".to_string()];
        assert_eq!(usable_hotwords(&w), vec!["▁a b".to_string()]);
    }

    #[test]
    fn fout_en_tijdslimiet_stoppen_het_hulpprogramma() {
        let d = tempfile::tempdir().unwrap();
        let p = pcm(d.path());
        let h = Helper::new();
        let err = h.ask(&fake(d.path(), "fout"), &|_| {}, &p, &[], T).unwrap_err();
        assert!(err.contains("niet gelezen"), "{err}");
        assert!(!h.running(), "na een fout gestopt: de volgende vraag begint schoon");
        let t = Instant::now();
        let err = h.ask(&fake(d.path(), "traag"), &|_| {}, &p, &[], Duration::from_millis(300)).unwrap_err();
        assert!(err.contains("geen antwoord") && t.elapsed() < Duration::from_secs(5), "{err}");
        assert!(!h.running());
    }

    #[test]
    fn mislukt_laden_wordt_niet_steeds_opnieuw_geprobeerd() {
        let d = tempfile::tempdir().unwrap();
        let p = pcm(d.path());
        let h = Helper::new();
        let key = fake(d.path(), "laadfout");
        let err = h.ask(&key, &|_| {}, &p, &[], T).unwrap_err();
        assert!(err.contains("model kapot"), "{err}");
        let err = h.ask(&key, &|_| {}, &p, &[], T).unwrap_err();
        assert!(err.contains("niet opnieuw geprobeerd") && err.contains("model kapot"), "{err}");
        assert_eq!(starts(d.path()), 1, "de tweede vraag start het hulpprogramma niet opnieuw");
        // Andere instellingen: wél weer proberen.
        let other = parakeet_key(key.bin.clone(), d.path().join("lib.so"), &d.path().join("model"), 2, true);
        let _ = h.ask(&other, &|_| {}, &p, &[], T);
        assert_eq!(starts(d.path()), 2);
    }

    #[test]
    fn laadtijdslimiet() {
        let d = tempfile::tempdir().unwrap();
        let h = Helper::with_start_timeout(Duration::from_millis(300));
        let t = Instant::now();
        let err = h.ask(&fake(d.path(), "traagladen"), &|_| {}, &pcm(d.path()), &[], T).unwrap_err();
        assert!(err.contains("laden") && err.contains("geen antwoord") && t.elapsed() < Duration::from_secs(5), "{err}");
        assert!(!h.running());
    }

    #[test]
    fn herstart_na_een_crash_tussen_vragen() {
        let d = tempfile::tempdir().unwrap();
        let h = Helper::new();
        let key = fake(d.path(), "eenmalig");
        let p = pcm(d.path());
        assert_eq!(h.ask(&key, &|_| {}, &p, &[], T).unwrap(), "grootte 8");
        // Het hulpprogramma is intussen gestopt (crash): de volgende vraag start het gewoon opnieuw.
        let deadline = Instant::now() + T;
        while h.running() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(h.ask(&key, &|_| {}, &p, &[], T).unwrap(), "grootte 8");
        assert_eq!(starts(d.path()), 2);
        h.stop();
    }

    #[test]
    fn stopt_na_niets_doen_en_stoppen_wacht_niet() {
        let d = tempfile::tempdir().unwrap();
        let h = std::sync::Arc::new(Helper::new());
        let key = fake(d.path(), "goed");
        h.ask(&key, &|_| {}, &pcm(d.path()), &[], T).unwrap();
        h.stop_if_idle(Duration::from_secs(600));
        assert!(h.running(), "nog niet lang genoeg stil");
        h.stop_if_idle(Duration::ZERO);
        assert!(!h.running());
        // Een vraag die blijft hangen: stop() wacht er niet op, de vraag krijgt een fout.
        let slow = fake(d.path(), "traag");
        let p = pcm(d.path());
        let h2 = h.clone();
        let asking = std::thread::spawn(move || h2.ask(&slow, &|_| {}, &p, &[], Duration::from_secs(20)));
        let deadline = Instant::now() + T;
        while !h.running() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        std::thread::sleep(Duration::from_millis(200));
        let t = Instant::now();
        h.stop();
        assert!(t.elapsed() < Duration::from_secs(2), "stoppen wachtte");
        assert!(asking.join().unwrap().is_err());
    }

    /// Echte run (handmatig): ARNET_PARAKEET_BIN (zelf gebouwd uit tools/arnet-parakeet), ARNET_PARAKEET_LIB
    /// (libsherpa-onnx-c-api v2.0.3), ARNET_PARAKEET_MODEL (map met Parakeet int8) en ARNET_PARAKEET_WAV
    /// (16 kHz mono WAV met spraak). Meet ook koud tegenover warm.
    #[test]
    #[ignore]
    fn echte_arnet_parakeet() {
        let var = |k: &str| PathBuf::from(std::env::var_os(k).unwrap_or_else(|| panic!("{k} ontbreekt")));
        let lib = var("ARNET_PARAKEET_LIB");
        let key = parakeet_key(var("ARNET_PARAKEET_BIN"), lib.clone(), &var("ARNET_PARAKEET_MODEL"), 4, false);
        let d = tempfile::tempdir().unwrap();
        let p = pcm_file(d.path(), &std::fs::read(var("ARNET_PARAKEET_WAV")).unwrap()).unwrap();
        let env = |c: &mut std::process::Command| {
            c.env("LD_LIBRARY_PATH", lib.parent().unwrap());
        };
        let h = Helper::new();
        let t = Instant::now();
        let first = h.ask(&key, &env, &p, &[], ASK_TIMEOUT).unwrap();
        let cold = t.elapsed();
        let t = Instant::now();
        let again = h.ask(&key, &env, &p, &[], ASK_TIMEOUT).unwrap();
        let warm = t.elapsed();
        eprintln!("koud (starten + laden + herkennen): {cold:?}, warm: {warm:?}, tekst: {first}");
        assert_eq!(first, again);
        assert!(!first.is_empty() && warm < cold);
        h.stop();
    }
}
