// Fase 3: LLM-catalogus van de demo-backend (verplaatst uit mock.ts).



/** Kopie van arnet_llm_catalog::CATALOG (Rust-kern) voor de demo; zelfde id's, bestanden en controlegetallen. */
export const LLM_CATALOG = [
  { id: "qwen2.5-0.5b", name: "Qwen2.5 0,5B Instruct", summary: "Heel klein en snel. Goed voor korte teksten en eenvoudige vragen; maakt sneller fouten.", file: "qwen2.5-0.5b-instruct-q4_0.gguf", url: "https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/9217f5db79a29953eb74d5343926648285ec7e67/qwen2.5-0.5b-instruct-q4_0.gguf", size: 428_730_208, sha256: "7671c0c304e6ce5a7fc577bcb12aba01e2c155cc2efd29b2213c95b18edaf6ed", license: "Apache-2.0", license_url: "https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/blob/main/LICENSE" },
  { id: "qwen2.5-1.5b", name: "Qwen2.5 1,5B Instruct", summary: "Goede balans tussen snelheid en kwaliteit. Aanbevolen om mee te beginnen.", file: "qwen2.5-1.5b-instruct-q4_k_m.gguf", url: "https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/91cad51170dc346986eccefdc2dd33a9da36ead9/qwen2.5-1.5b-instruct-q4_k_m.gguf", size: 1_117_320_736, sha256: "6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e", license: "Apache-2.0", license_url: "https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/blob/main/LICENSE" },
  { id: "phi-3-mini", name: "Phi-3 mini 4K Instruct", summary: "Slimmer bij redeneren en samenvatten, maar trager. Vooral Engelstalig; 8 GB werkgeheugen of meer.", file: "Phi-3-mini-4k-instruct-q4.gguf", url: "https://huggingface.co/microsoft/Phi-3-mini-4k-instruct-gguf/resolve/a64113399c2f6b8ad3e11c394733a2ddadaa7f33/Phi-3-mini-4k-instruct-q4.gguf", size: 2_393_231_072, sha256: "8a83c7fb9049a9b2e92266fa7ad04933bb53aa1e85136b7b30f1b8000ff2edef", license: "MIT", license_url: "https://huggingface.co/microsoft/Phi-3-mini-4k-instruct-gguf/blob/main/LICENSE" },
];
