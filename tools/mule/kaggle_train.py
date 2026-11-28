"""The Mule v0.1 (B371): Qwen2.5-7B-Instruct bijtrainen op ARIA-voorbeelden, op een gratis Kaggle-GPU.

Draait als Kaggle-script (GPU aan, internet aan). Invoer: `train.jsonl` en `validatie.jsonl` uit een Kaggle-dataset of anders van GitHub (vaste versie, controlegetal)
(regels {"id", "messages": [system, user, assistant]}, gemaakt met `crates/arnet-core/tests/aria_trainingsdata.rs`,
dus precies in de vorm van de app). Uitvoer in /kaggle/working:
  - adapter/                  de LoRA-adapter (klein; bewaren)
  - mule-v0.1-q4_k_m.gguf     het samengevoegde model, 4-bit, voor Ollama (zelfde formaat als qwen2.5:7b uit Ollama)
  - trainingsverslag.json     instellingen, verlies per ronde, controlegetallen

Alleen de antwoorden van ARIA tellen mee in het verlies (de instructie en de vraag niet). Basismodel:
Qwen/Qwen2.5-7B-Instruct (Apache-2.0), vaste revisie.
"""
import glob, hashlib, json, os, subprocess, sys, time

# Minder versnippering van het GPU-geheugen (vóór het laden van torch).
os.environ.setdefault("PYTORCH_CUDA_ALLOC_CONF", "expandable_segments:True")

BASIS = "Qwen/Qwen2.5-7B-Instruct"
REVISIE = os.environ.get("MULE_REVISIE", "main")
RONDES = int(os.environ.get("MULE_RONDES", "2"))
MAX_TOKENS = int(os.environ.get("MULE_MAX_TOKENS", "6144"))
STARTGETAL = 20261127
UIT = "/kaggle/working"


def sh(cmd):
    print("+", cmd, flush=True)
    subprocess.run(cmd, shell=True, check=True)


def sha256(pad):
    h = hashlib.sha256()
    with open(pad, "rb") as f:
        for blok in iter(lambda: f.read(1 << 20), b""):
            h.update(blok)
    return h.hexdigest()


# Zonder Kaggle-dataset: de data uit de (openbare) repo op een vaste versie, met controle op de inhoud.
DATA_VERSIE = "f9742d52ef83c92f95de93d94245c47ee5c16db1"
DATA_URL = "https://raw.githubusercontent.com/MrAdo88/ArnetOs-E-commerce-edition/{versie}/tools/mule/data/{naam}"
DATA_SHA256 = {
    "train.jsonl": "c3cdbf55d25373c3c4385f72bd1ceeb82a7f988c8543a241b94962d3abef59a1",
    "validatie.jsonl": "abeeee4fd099f6b9fd16d39047b49b4015de3ef055e83ccbff94a3aa82bdf2bf",
}


def controleer(pad, naam):
    """Stopt als het bestand niet precies de vastgelegde trainingsdata is."""
    gezien = sha256(pad)
    if gezien != DATA_SHA256[naam]:
        raise SystemExit(f"{naam}: controlegetal klopt niet ({gezien[:12]}…), training gestopt")
    return pad


def vind(naam):
    gevonden = glob.glob(f"/kaggle/input/**/{naam}", recursive=True)
    if gevonden:
        return controleer(gevonden[0], naam)
    pad = f"{UIT}/data/{naam}"
    if not os.path.exists(pad):
        import urllib.request
        os.makedirs(f"{UIT}/data", exist_ok=True)
        urllib.request.urlretrieve(DATA_URL.format(versie=DATA_VERSIE, naam=naam), pad)
    return controleer(pad, naam)


def main():
    sh("pip install -q 'peft==0.13.2' 'bitsandbytes>=0.43' 'accelerate>=0.34'")
    import torch
    from datasets import Dataset
    from peft import LoraConfig, prepare_model_for_kbit_training, get_peft_model
    from transformers import AutoModelForCausalLM, AutoTokenizer, BitsAndBytesConfig, Trainer, TrainingArguments

    torch.manual_seed(STARTGETAL)
    # De precieze versie van het basismodel vastleggen (commit op Hugging Face), voor het verslag.
    from huggingface_hub import model_info
    revisie = model_info(BASIS, revision=REVISIE).sha
    tok = AutoTokenizer.from_pretrained(BASIS, revision=revisie)
    tok.pad_token = tok.pad_token or tok.eos_token

    def lees(naam):
        return [json.loads(l) for l in open(vind(naam), encoding="utf-8") if l.strip()]

    te_lang = []

    def maak(rijen):
        uit = []
        for r in rijen:
            m = r["messages"]
            vraagdeel = tok.apply_chat_template(m[:2], tokenize=False, add_generation_prompt=True)
            geheel = vraagdeel + m[2]["content"] + "<|im_end|>\n"
            ids_vraag = tok(vraagdeel, add_special_tokens=False)["input_ids"]
            ids = tok(geheel, add_special_tokens=False)["input_ids"]
            if len(ids) > MAX_TOKENS:
                # Niet afkappen: dan valt juist het antwoord weg. Te lang = niet meetrainen (staat in het verslag).
                te_lang.append(r["id"])
                continue
            labels = [-100] * len(ids_vraag) + ids[len(ids_vraag):]
            uit.append({"input_ids": ids, "attention_mask": [1] * len(ids), "labels": labels})
        return Dataset.from_list(uit)

    train, val = lees("train.jsonl"), lees("validatie.jsonl")
    ds_train, ds_val = maak(train), maak(val)
    print(f"train {len(ds_train)} van {len(train)}, validatie {len(ds_val)} van {len(val)}, te lang (weggelaten): {te_lang}, "
          f"langste {max(len(x) for x in ds_train['input_ids'])} tokens", flush=True)
    print("GPU:", torch.cuda.get_device_name(0) if torch.cuda.is_available() else "geen", flush=True)

    bf16 = torch.cuda.is_available() and torch.cuda.is_bf16_supported()
    model = AutoModelForCausalLM.from_pretrained(
        BASIS, revision=revisie, device_map={"": 0},
        quantization_config=BitsAndBytesConfig(load_in_4bit=True, bnb_4bit_quant_type="nf4", bnb_4bit_use_double_quant=True,
                                               bnb_4bit_compute_dtype=torch.bfloat16 if bf16 else torch.float16),
        torch_dtype=torch.bfloat16 if bf16 else torch.float16, attn_implementation="sdpa",
    )
    model = prepare_model_for_kbit_training(model, use_gradient_checkpointing=True)
    lora = LoraConfig(r=16, lora_alpha=32, lora_dropout=0.05, task_type="CAUSAL_LM",
                      target_modules=["q_proj", "k_proj", "v_proj", "o_proj", "gate_proj", "up_proj", "down_proj"])
    model = get_peft_model(model, lora)

    def samen(batch):
        n = max(len(x["input_ids"]) for x in batch)
        pad = lambda xs, v: xs + [v] * (n - len(xs))
        return {k: torch.tensor([pad(x[k], tok.pad_token_id if k == "input_ids" else (0 if k == "attention_mask" else -100)) for x in batch])
                for k in ("input_ids", "attention_mask", "labels")}

    args = TrainingArguments(output_dir=f"{UIT}/tmp", per_device_train_batch_size=1, per_device_eval_batch_size=1, gradient_accumulation_steps=8,
                             num_train_epochs=RONDES, learning_rate=2e-4, lr_scheduler_type="cosine", warmup_steps=5,
                             logging_steps=5, eval_strategy="epoch", save_strategy="no", bf16=bf16, fp16=not bf16,
                             gradient_checkpointing=True, report_to=[], seed=STARTGETAL, remove_unused_columns=False)
    t0 = time.time()
    trainer = Trainer(model=model, args=args, train_dataset=ds_train, eval_dataset=ds_val, data_collator=samen)
    # Run 4 liep vast op de T4 (15 GB): de standaardberekening bouwt bij 5551 tokens een aandachtsmatrix van 5,8 GB.
    # De geheugenzuinige berekening doet hetzelfde in stukken; de trage volle variant staat bewust uit.
    from torch.nn.attention import SDPBackend, sdpa_kernel
    with sdpa_kernel([SDPBackend.EFFICIENT_ATTENTION, SDPBackend.FLASH_ATTENTION]):
        trainer.train()
    minuten = round((time.time() - t0) / 60, 1)
    verlies = [x for x in trainer.state.log_history if "eval_loss" in x or "loss" in x]
    model.save_pretrained(f"{UIT}/adapter")
    tok.save_pretrained(f"{UIT}/adapter")
    del model, trainer
    torch.cuda.empty_cache()

    # Samenvoegen op de processor (Kaggle heeft genoeg werkgeheugen) en omzetten naar GGUF q4_K_M.
    from peft import PeftModel
    basis = AutoModelForCausalLM.from_pretrained(BASIS, revision=revisie, torch_dtype=torch.float16, device_map={"": "cpu"}, low_cpu_mem_usage=True)
    samengevoegd = PeftModel.from_pretrained(basis, f"{UIT}/adapter").merge_and_unload()
    samengevoegd.save_pretrained("/tmp/mule", safe_serialization=True)
    tok.save_pretrained("/tmp/mule")
    del basis, samengevoegd
    sh("git clone --depth 1 https://github.com/ggml-org/llama.cpp /tmp/llama.cpp")
    sh("pip install -q -r /tmp/llama.cpp/requirements/requirements-convert_hf_to_gguf.txt || true")
    sh("python /tmp/llama.cpp/convert_hf_to_gguf.py /tmp/mule --outtype f16 --outfile /tmp/mule-f16.gguf")
    sh("cmake -S /tmp/llama.cpp -B /tmp/build -DGGML_CUDA=OFF -DLLAMA_CURL=OFF >/dev/null && cmake --build /tmp/build --target llama-quantize -j 4 >/dev/null")
    sh(f"/tmp/build/bin/llama-quantize /tmp/mule-f16.gguf {UIT}/mule-v0.1-q4_k_m.gguf Q4_K_M")
    verslag = {
        "model": "The Mule v0.1 (adapter)", "basis": BASIS, "basis_revisie": revisie, "basis_licentie": "Apache-2.0",
        "methode": "QLoRA (4-bit nf4) op alle lineaire lagen, alleen antwoorden in het verlies", "rang": 16, "rondes": RONDES,
        "leertempo": 2e-4, "partij": 8, "max_tokens": MAX_TOKENS, "startgetal": STARTGETAL, "bf16": bf16,
        "gpu": torch.cuda.get_device_name(0) if torch.cuda.is_available() else None,
        "train": len(ds_train), "validatie": len(ds_val), "te_lang_weggelaten": te_lang, "minuten_training": minuten, "verlies": verlies,
        "invoer_sha256": {"train.jsonl": sha256(vind("train.jsonl")), "validatie.jsonl": sha256(vind("validatie.jsonl"))},
        "adapter_sha256": sha256(f"{UIT}/adapter/adapter_model.safetensors"),
        "gguf_q4_k_m_sha256": sha256(f"{UIT}/mule-v0.1-q4_k_m.gguf"),
    }
    json.dump(verslag, open(f"{UIT}/trainingsverslag.json", "w"), indent=2)
    print(json.dumps({k: v for k, v in verslag.items() if k != "verlies"}, indent=2), flush=True)


if __name__ == "__main__":
    main()
