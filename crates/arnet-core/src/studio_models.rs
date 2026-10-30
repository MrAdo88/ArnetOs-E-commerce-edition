//! Creative Studio (B65): de modellen. Een vaste catalogus van open modellen waarvan licentie,
//! bron, grootte en sha256 hier vastliggen (gecontroleerd op 30-10-2026 via de Hugging Face-API).
//! Downloaden gebeurt alleen na akkoord van de gebruiker; elk bestand wordt na het downloaden
//! gecontroleerd (studio_engine::download). Bestanden die meerdere modellen delen (bijv. de
//! FLUX-VAE) worden één keer bewaard.

use crate::studio_engine::{self, Tier};
use crate::store::Paths;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub struct ModelFile {
    /// diffusion, model, vae, llm, t5xxl, clip_l, upscale
    pub role: &'static str,
    /// Bestandsnaam op deze computer.
    pub file: &'static str,
    pub url: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

/// Standaardinstellingen per kwaliteit: (breedte, hoogte, stappen, frames)
#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub struct Preset {
    pub width: u32,
    pub height: u32,
    pub steps: u32,
    /// Alleen video.
    pub frames: u32,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub struct Model {
    pub id: &'static str,
    pub name: &'static str,
    /// afbeelding, video of opschalen
    pub kind: &'static str,
    pub description: &'static str,
    pub license: &'static str,
    /// Mag je de uitkomst zakelijk gebruiken (volgens de licentie)?
    pub commercial: bool,
    pub license_note: &'static str,
    /// Minimaal videogeheugen in MB voor een redelijke ervaring (met de lage voorinstelling).
    pub min_vram_mb: u64,
    /// Werkt (traag) zonder videokaart.
    pub cpu_ok: bool,
    /// tekst, beeld (beeld-naar-beeld), inpainting, negatief, tekst-video, beeld-video
    pub caps: &'static [&'static str],
    pub cfg_scale: f32,
    pub sampler: Option<&'static str>,
    pub flow_shift: Option<f32>,
    pub fps: u32,
    pub low: Preset,
    pub medium: Preset,
    pub high: Preset,
    pub files: &'static [ModelFile],
}

const HF: &str = "https://huggingface.co";

const AE_FLUX: ModelFile = ModelFile {
    role: "vae",
    file: "flux-ae.safetensors",
    url: "https://huggingface.co/second-state/FLUX.1-schnell-GGUF/resolve/main/ae.safetensors",
    size: 335_304_388,
    sha256: "afc8e28272cd15db3919bacdb6918ce9c1ed22e96cb12c4d5ed0fba823529e38",
};
const UMT5: ModelFile = ModelFile {
    role: "t5xxl",
    file: "umt5-xxl-encoder-Q4_K_M.gguf",
    url: "https://huggingface.co/city96/umt5-xxl-encoder-gguf/resolve/main/umt5-xxl-encoder-Q4_K_M.gguf",
    size: 3_655_145_312,
    sha256: "17cf97a5bbbc60a646d6105b832b6f657ce904a8a1ad970e4b59df0c67584a40",
};
/// Standaard negatieve prompt van Wan (uit de documentatie van stable-diffusion.cpp).
pub const WAN_NEGATIVE: &str = "色调艳丽，过曝，静态，细节模糊不清，字幕，风格，作品，画作，画面，静止，整体发灰，最差质量，低质量，JPEG压缩残留，丑陋的，残缺的，多余的手指，画得不好的手部，画得不好的脸部，畸形的，毁容的，形态畸形的肢体，手指融合，静止不动的画面，杂乱的背景，三条腿，背景人很多，倒着走";

pub const CATALOG: [Model; 7] = [
    Model {
        id: "z_image_turbo",
        name: "Z-Image Turbo",
        kind: "afbeelding",
        description: "Aanbevolen: fotorealistisch en snel (8 stappen), ook goed met tekst in beeld. Werkt vanaf ±4 GB videogeheugen.",
        license: "Apache-2.0",
        commercial: true,
        license_note: "Apache-2.0 (Tongyi-MAI); tekstencoder Qwen3-4B Apache-2.0; VAE van FLUX.1-schnell Apache-2.0.",
        min_vram_mb: 4096,
        cpu_ok: false,
        caps: &["tekst", "beeld"],
        cfg_scale: 1.0,
        sampler: None,
        flow_shift: None,
        fps: 0,
        low: Preset { width: 512, height: 512, steps: 8, frames: 0 },
        medium: Preset { width: 768, height: 768, steps: 8, frames: 0 },
        high: Preset { width: 1024, height: 1024, steps: 8, frames: 0 },
        files: &[
            ModelFile {
                role: "diffusion",
                file: "z_image_turbo-Q4_K.gguf",
                url: "https://huggingface.co/leejet/Z-Image-Turbo-GGUF/resolve/main/z_image_turbo-Q4_K.gguf",
                size: 3_864_250_304,
                sha256: "14b375ab4f226bc5378f68f37e899ef3c2242b8541e61e2bc1aff40976086fbd",
            },
            ModelFile {
                role: "llm",
                file: "Qwen3-4B-Instruct-2507-Q4_K_M.gguf",
                url: "https://huggingface.co/unsloth/Qwen3-4B-Instruct-2507-GGUF/resolve/main/Qwen3-4B-Instruct-2507-Q4_K_M.gguf",
                size: 2_497_281_120,
                sha256: "3605803b982cb64aead44f6c1b2ae36e3acdb41d8e46c8a94c6533bc4c67e597",
            },
            AE_FLUX,
        ],
    },
    Model {
        id: "flux_schnell",
        name: "FLUX.1 schnell",
        kind: "afbeelding",
        description: "Zeer goede algemene kwaliteit in 4 stappen. Vraagt ±8 GB videogeheugen.",
        license: "Apache-2.0",
        commercial: true,
        license_note: "Apache-2.0 (Black Forest Labs). Let op: FLUX.1 dev (niet in ARNET) is níet zakelijk te gebruiken.",
        min_vram_mb: 8192,
        cpu_ok: false,
        caps: &["tekst", "beeld"],
        cfg_scale: 1.0,
        sampler: Some("euler"),
        flow_shift: None,
        fps: 0,
        low: Preset { width: 512, height: 512, steps: 4, frames: 0 },
        medium: Preset { width: 768, height: 768, steps: 4, frames: 0 },
        high: Preset { width: 1024, height: 1024, steps: 4, frames: 0 },
        files: &[
            ModelFile {
                role: "diffusion",
                file: "flux1-schnell-Q4_0.gguf",
                url: "https://huggingface.co/second-state/FLUX.1-schnell-GGUF/resolve/main/flux1-schnell-Q4_0.gguf",
                size: 6_688_845_536,
                sha256: "b338a7ab5c81600a54be46c4cf950edb3761a52ae163e419beafd250976fb566",
            },
            ModelFile {
                role: "clip_l",
                file: "clip_l.safetensors",
                url: "https://huggingface.co/second-state/FLUX.1-schnell-GGUF/resolve/main/clip_l.safetensors",
                size: 246_144_152,
                sha256: "660c6f5b1abae9dc498ac2d21e1347d2abdb0cf6c0c0c8576cd796491d9a6cdd",
            },
            ModelFile {
                role: "t5xxl",
                file: "t5xxl-Q4_K.gguf",
                url: "https://huggingface.co/second-state/FLUX.1-schnell-GGUF/resolve/main/t5xxl-Q4_K.gguf",
                size: 2_752_844_256,
                sha256: "8b465525114b89011303969a035ef7e335821f13a32c4f31212912fb6511e128",
            },
            AE_FLUX,
        ],
    },
    Model {
        id: "sdxl",
        name: "Stable Diffusion XL",
        kind: "afbeelding",
        description: "Veelzijdig, met negatieve prompt, beeld-naar-beeld en inpainting (gebied vervangen). ±8 GB videogeheugen.",
        license: "CreativeML Open RAIL++-M",
        commercial: true,
        license_note: "Zakelijk gebruik toegestaan, met gebruiksbeperkingen uit de licentie (geen schadelijke of misleidende inhoud).",
        min_vram_mb: 6144,
        cpu_ok: false,
        caps: &["tekst", "beeld", "inpainting", "negatief"],
        cfg_scale: 7.0,
        sampler: None,
        flow_shift: None,
        fps: 0,
        low: Preset { width: 768, height: 768, steps: 20, frames: 0 },
        medium: Preset { width: 1024, height: 1024, steps: 25, frames: 0 },
        high: Preset { width: 1024, height: 1024, steps: 30, frames: 0 },
        files: &[
            ModelFile {
                role: "model",
                file: "sd_xl_base_1.0.safetensors",
                url: "https://huggingface.co/stabilityai/stable-diffusion-xl-base-1.0/resolve/main/sd_xl_base_1.0.safetensors",
                size: 6_938_078_334,
                sha256: "31e35c80fc4829d14f90153f4c74cd59c90b779f6afe05a74cd6120b893f7e5b",
            },
            ModelFile {
                role: "vae",
                file: "sdxl_vae_fp16_fix.safetensors",
                url: "https://huggingface.co/madebyollin/sdxl-vae-fp16-fix/resolve/main/sdxl_vae.safetensors",
                size: 334_641_162,
                sha256: "235745af8d86bf4a4c1b5b4f529868b37019a10f7c0b2e79ad0abca3a22bc6e1",
            },
        ],
    },
    Model {
        id: "sd15",
        name: "Stable Diffusion 1.5",
        kind: "afbeelding",
        description: "Klein en licht: voor oudere computers en zonder videokaart (dan traag, minuten per beeld). Lagere kwaliteit.",
        license: "CreativeML Open RAIL-M",
        commercial: true,
        license_note: "Zakelijk gebruik toegestaan, met gebruiksbeperkingen uit de licentie.",
        min_vram_mb: 2048,
        cpu_ok: true,
        caps: &["tekst", "beeld", "inpainting", "negatief"],
        cfg_scale: 7.0,
        sampler: None,
        flow_shift: None,
        fps: 0,
        low: Preset { width: 512, height: 512, steps: 15, frames: 0 },
        medium: Preset { width: 512, height: 512, steps: 20, frames: 0 },
        high: Preset { width: 768, height: 768, steps: 25, frames: 0 },
        files: &[ModelFile {
            role: "model",
            file: "v1-5-pruned-emaonly.safetensors",
            url: "https://huggingface.co/stable-diffusion-v1-5/stable-diffusion-v1-5/resolve/main/v1-5-pruned-emaonly.safetensors",
            size: 4_265_146_304,
            sha256: "6ce0161689b3853acaa03779ec93eafe75a02f4ced659bee03f50797806fa2fa",
        }],
    },
    Model {
        id: "wan22_5b",
        name: "Wan 2.2 (5B)",
        kind: "video",
        description: "Tekst-naar-video én beeld-naar-video (24 beelden/s). Vraagt ±8 GB videogeheugen; een clip duurt minuten.",
        license: "Apache-2.0",
        commercial: true,
        license_note: "Apache-2.0 (Wan-AI); tekstencoder umt5-xxl Apache-2.0.",
        min_vram_mb: 8192,
        cpu_ok: false,
        caps: &["tekst-video", "beeld-video", "negatief"],
        cfg_scale: 6.0,
        sampler: Some("euler"),
        flow_shift: Some(3.0),
        fps: 24,
        low: Preset { width: 832, height: 480, steps: 20, frames: 25 },
        medium: Preset { width: 832, height: 480, steps: 20, frames: 49 },
        high: Preset { width: 1280, height: 704, steps: 30, frames: 73 },
        files: &[
            ModelFile {
                role: "diffusion",
                file: "Wan2.2-TI2V-5B-Q4_K_M.gguf",
                url: "https://huggingface.co/QuantStack/Wan2.2-TI2V-5B-GGUF/resolve/main/Wan2.2-TI2V-5B-Q4_K_M.gguf",
                size: 3_433_116_000,
                sha256: "95b19697b7f98e65b0a543640e9ca7b4dfec32e2a6e3731e8e10708be52655e2",
            },
            ModelFile {
                role: "vae",
                file: "Wan2.2_VAE.safetensors",
                url: "https://huggingface.co/QuantStack/Wan2.2-TI2V-5B-GGUF/resolve/main/VAE/Wan2.2_VAE.safetensors",
                size: 1_409_400_960,
                sha256: "e40321bd36b9709991dae2530eb4ac303dd168276980d3e9bc4b6e2b75fed156",
            },
            UMT5,
        ],
    },
    Model {
        id: "wan21_1_3b",
        name: "Wan 2.1 (1.3B)",
        kind: "video",
        description: "Lichter videomodel, alleen tekst-naar-video (16 beelden/s). Voor kaarten met ±6 GB.",
        license: "Apache-2.0",
        commercial: true,
        license_note: "Apache-2.0 (Wan-AI); tekstencoder umt5-xxl Apache-2.0.",
        min_vram_mb: 6144,
        cpu_ok: false,
        caps: &["tekst-video", "negatief"],
        cfg_scale: 6.0,
        sampler: Some("euler"),
        flow_shift: Some(3.0),
        fps: 16,
        low: Preset { width: 832, height: 480, steps: 20, frames: 17 },
        medium: Preset { width: 832, height: 480, steps: 25, frames: 33 },
        high: Preset { width: 832, height: 480, steps: 30, frames: 49 },
        files: &[
            ModelFile {
                role: "diffusion",
                file: "wan2.1_t2v_1.3B_fp16.safetensors",
                url: "https://huggingface.co/Comfy-Org/Wan_2.1_ComfyUI_repackaged/resolve/main/split_files/diffusion_models/wan2.1_t2v_1.3B_fp16.safetensors",
                size: 2_838_303_560,
                sha256: "be531024cd9018cb5b48c40cfbb6a6191645b1c792eb8bf4f8c1c6e10f924dc5",
            },
            ModelFile {
                role: "vae",
                file: "wan_2.1_vae.safetensors",
                url: "https://huggingface.co/Comfy-Org/Wan_2.1_ComfyUI_repackaged/resolve/main/split_files/vae/wan_2.1_vae.safetensors",
                size: 253_815_318,
                sha256: "2fc39d31359a4b0a64f55876d8ff7fa8d780956ae2cb13463b0223e15148976b",
            },
            UMT5,
        ],
    },
    Model {
        id: "realesrgan_x4",
        name: "Real-ESRGAN ×4 (opschalen)",
        kind: "opschalen",
        description: "Maakt een afbeelding 4× groter met meer detail. Klein (67 MB); werkt ook zonder videokaart.",
        license: "BSD-3-Clause",
        commercial: true,
        license_note: "BSD-3-Clause (xinntao/Real-ESRGAN).",
        min_vram_mb: 0,
        cpu_ok: true,
        caps: &["opschalen"],
        cfg_scale: 0.0,
        sampler: None,
        flow_shift: None,
        fps: 0,
        low: Preset { width: 0, height: 0, steps: 0, frames: 0 },
        medium: Preset { width: 0, height: 0, steps: 0, frames: 0 },
        high: Preset { width: 0, height: 0, steps: 0, frames: 0 },
        files: &[ModelFile {
            role: "upscale",
            file: "RealESRGAN_x4plus.pth",
            url: "https://github.com/xinntao/Real-ESRGAN/releases/download/v0.1.0/RealESRGAN_x4plus.pth",
            size: 67_040_989,
            sha256: "4fa0d38905f75ac06eb49a7951b426670021be3018265fd191d2125df9d682f1",
        }],
    },
];

pub fn model(id: &str) -> Option<&'static Model> {
    CATALOG.iter().find(|m| m.id == id)
}

pub fn models_dir(paths: &Paths, settings: &crate::store::Settings) -> PathBuf {
    let own = settings.studio_models_dir.trim();
    if own.is_empty() { studio_engine::studio_dir(paths).join("modellen") } else { PathBuf::from(own) }
}

/// Een bestand telt als aanwezig als het er is met precies de juiste grootte; de sha256 is bij het
/// downloaden al gecontroleerd (opnieuw controleren kost bij gigabytes minuten).
fn present(dir: &Path, f: &ModelFile) -> bool {
    std::fs::metadata(dir.join(f.file)).map(|m| m.is_file() && m.len() == f.size).unwrap_or(false)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ModelStatus {
    pub model: Model,
    pub installed: bool,
    /// Nog te downloaden (bytes); gedeelde bestanden die er al zijn tellen niet mee.
    pub missing_bytes: u64,
    pub total_bytes: u64,
    /// Past bij deze computer (videogeheugen of processor).
    pub fits: bool,
    pub fit_note: String,
}

pub fn fit(m: &Model, hw: &studio_engine::Hardware) -> (bool, String) {
    let tier = studio_engine::tier(hw);
    if tier == Tier::Processor {
        return if m.cpu_ok {
            (true, "Werkt zonder videokaart, maar traag (minuten per afbeelding)".into())
        } else {
            (false, "Vraagt een videokaart; op alleen de processor is dit onwerkbaar traag".into())
        };
    }
    match studio_engine::usable_vram(hw) {
        Some(v) if v >= m.min_vram_mb => (true, format!("Past ({} GB videogeheugen)", v / 1024)),
        Some(v) => (false, format!("Vraagt ±{} GB videogeheugen; deze computer heeft {} GB", m.min_vram_mb / 1024, v / 1024)),
        None => (m.min_vram_mb <= 6144, "Videogeheugen onbekend: probeer eerst de lage kwaliteit".into()),
    }
}

pub fn status(dir: &Path, hw: &studio_engine::Hardware) -> Vec<ModelStatus> {
    CATALOG
        .iter()
        .map(|m| {
            let missing: u64 = m.files.iter().filter(|f| !present(dir, f)).map(|f| f.size).sum();
            let (fits, fit_note) = fit(m, hw);
            ModelStatus { model: *m, installed: missing == 0, missing_bytes: missing, total_bytes: m.files.iter().map(|f| f.size).sum(), fits, fit_note }
        })
        .collect()
}

pub fn is_installed(dir: &Path, m: &Model) -> bool {
    m.files.iter().all(|f| present(dir, f))
}

/// Paden van de bestanden per rol (alleen als alles aanwezig is).
pub fn file_paths(dir: &Path, m: &Model) -> Result<Vec<(&'static str, PathBuf)>, String> {
    if !is_installed(dir, m) {
        return Err(format!("{} is nog niet (volledig) gedownload; ga naar Studio → Modellen", m.name));
    }
    Ok(m.files.iter().map(|f| (f.role, dir.join(f.file))).collect())
}

/// Downloadt alle ontbrekende bestanden van een model (na akkoord, zie studio.rs).
pub fn download(dir: &Path, m: &Model, cancel: &AtomicBool, progress: &mut dyn FnMut(u64, u64)) -> Result<(), String> {
    let total: u64 = m.files.iter().filter(|f| !present(dir, f)).map(|f| f.size).sum();
    let mut done_before = 0u64;
    for f in m.files.iter().filter(|f| !present(dir, f)) {
        if !(f.url.starts_with(HF) || f.url.starts_with("https://github.com/")) {
            return Err(format!("Onbekende bron voor {}", f.file));
        }
        studio_engine::download(f.url, &dir.join(f.file), f.sha256, f.size, cancel, &mut |d, _| progress(done_before + d, total))?;
        done_before += f.size;
    }
    Ok(())
}

/// Verwijdert de bestanden van een model, behalve bestanden die een ander geïnstalleerd model nog gebruikt.
pub fn remove(dir: &Path, m: &Model) -> Result<u64, String> {
    let mut freed = 0;
    for f in m.files {
        let shared = CATALOG.iter().any(|o| o.id != m.id && o.files.iter().any(|g| g.file == f.file) && is_installed(dir, o));
        let p = dir.join(f.file);
        if !shared && p.exists() {
            freed += std::fs::metadata(&p).map(|x| x.len()).unwrap_or(0);
            std::fs::remove_file(&p).map_err(|e| format!("{} niet te verwijderen: {e}", f.file))?;
        }
    }
    Ok(freed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio_engine::{Gpu, Hardware};

    fn hw(vram: Option<u64>) -> Hardware {
        Hardware {
            os: "windows".into(),
            arch: "x86_64".into(),
            gpus: vram.map(|v| vec![Gpu { name: "NVIDIA".into(), vendor: "nvidia".into(), vram_mb: Some(v) }]).unwrap_or_default(),
            ram_mb: Some(16384),
            free_disk_mb: None,
            unified_memory: false,
        }
    }

    #[test]
    fn catalogus_is_volledig_en_zakelijk_bruikbaar() {
        let mut ids = std::collections::HashSet::new();
        for m in &CATALOG {
            assert!(ids.insert(m.id), "dubbel id {}", m.id);
            assert!(m.commercial, "{} moet zakelijk bruikbaar zijn", m.id);
            assert!(!m.license.is_empty() && !m.files.is_empty());
            for f in m.files {
                assert_eq!(f.sha256.len(), 64, "{}", f.file);
                assert!(f.sha256.chars().all(|c| c.is_ascii_hexdigit()));
                assert!(f.size > 1_000_000, "{}", f.file);
                assert!(f.url.starts_with("https://"));
                // Zelfde bestandsnaam = zelfde bestand
                for o in CATALOG.iter().flat_map(|o| o.files.iter()) {
                    if o.file == f.file {
                        assert_eq!(o.sha256, f.sha256);
                    }
                }
            }
        }
        // Afbeeldingen, video's en opschalen zijn er allemaal
        for kind in ["afbeelding", "video", "opschalen"] {
            assert!(CATALOG.iter().any(|m| m.kind == kind));
        }
        assert!(model("wan22_5b").unwrap().caps.contains(&"beeld-video"));
        assert!(!model("wan21_1_3b").unwrap().caps.contains(&"beeld-video"), "1.3B kan geen beeld-naar-video");
    }

    #[test]
    fn past_bij_de_computer() {
        let z = model("z_image_turbo").unwrap();
        assert!(fit(z, &hw(Some(4096))).0);
        assert!(!fit(model("flux_schnell").unwrap(), &hw(Some(4096))).0);
        let (ok, note) = fit(z, &hw(None));
        assert!(!ok && note.contains("videokaart"), "zonder kaart geen Z-Image");
        assert!(fit(model("sd15").unwrap(), &hw(None)).0, "SD 1.5 kan (traag) op de processor");
    }

    #[test]
    fn status_gedeelde_bestanden_en_verwijderen() {
        let d = tempfile::tempdir().unwrap();
        let z = model("z_image_turbo").unwrap();
        let st = status(d.path(), &hw(Some(8192)));
        let zs = st.iter().find(|s| s.model.id == "z_image_turbo").unwrap();
        assert!(!zs.installed && zs.missing_bytes == zs.total_bytes);
        // Doe alsof Z-Image er helemaal is (juiste groottes; zonder echte gigabytes te schrijven)
        for f in z.files {
            let file = std::fs::File::create(d.path().join(f.file)).unwrap();
            file.set_len(f.size).unwrap();
        }
        assert!(is_installed(d.path(), z));
        assert_eq!(file_paths(d.path(), z).unwrap().iter().find(|(r, _)| *r == "llm").unwrap().1, d.path().join("Qwen3-4B-Instruct-2507-Q4_K_M.gguf"));
        // FLUX deelt de VAE: die hoeft niet opnieuw
        let fs = status(d.path(), &hw(Some(8192))).into_iter().find(|s| s.model.id == "flux_schnell").unwrap();
        assert_eq!(fs.missing_bytes, fs.total_bytes - AE_FLUX.size);
        assert!(file_paths(d.path(), model("flux_schnell").unwrap()).unwrap_err().contains("Studio → Modellen"));
        // Half bestand (verkeerde grootte) telt niet
        std::fs::File::create(d.path().join(AE_FLUX.file)).unwrap().set_len(10).unwrap();
        assert!(!is_installed(d.path(), z));
        std::fs::File::create(d.path().join(AE_FLUX.file)).unwrap().set_len(AE_FLUX.size).unwrap();
        // Verwijderen
        let freed = remove(d.path(), z).unwrap();
        assert_eq!(freed, z.files.iter().map(|f| f.size).sum::<u64>());
        assert!(!is_installed(d.path(), z));
    }
}
