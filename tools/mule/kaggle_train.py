"""The Mule (B389 / v0.2): Qwen2.5-7B-Instruct bijtrainen op ARIA-voorbeelden, op een gratis GPU (Colab/Kaggle).

Invoer: `train-v0.2.jsonl` en `validatie-v0.2.jsonl` (of v0.1 met `MULE_VERSIE=v0.1`) van GitHub op een vaste commit
met SHA-256-controle (regels {"id", "messages": [system, user, assistant]}, gemaakt met
`crates/arnet-core/tests/aria_trainingsdata.rs`, dus precies in de vorm van de app). Uitvoer in MULE_UIT:
  - adapter/                      de LoRA-adapter (direct na training ook geback-upt naar MULE_DRIVE_BACKUP)
  - mule-v0.2-q4_k_m.gguf         het samengevoegde model, 4-bit, voor Ollama (zelfde formaat als qwen2.5:7b)
  - trainingsverslag-v0.2.json    instellingen, verlies per ronde, controlegetallen

Alleen de antwoorden van ARIA tellen mee in het verlies (de instructie en de vraag niet). Basismodel:
Qwen/Qwen2.5-7B-Instruct (Apache-2.0), vastgepinde revisie.
"""
import glob, hashlib, json, os, shutil, subprocess, sys, time

# Minder versnippering van het GPU-geheugen (vóór het laden van torch).
os.environ.setdefault("PYTORCH_CUDA_ALLOC_CONF", "expandable_segments:True")

BASIS = "Qwen/Qwen2.5-7B-Instruct"
REVISIE = os.environ.get("MULE_REVISIE", "a09a35458c702b33eeacc393d103063234e8bc28")
MULE_VERSIE = os.environ.get("MULE_VERSIE", "v0.4")
RONDES = int(os.environ.get("MULE_RONDES", "2"))
MAX_TOKENS = int(os.environ.get("MULE_MAX_TOKENS", "6144"))
STARTGETALLEN = {"v0.1": 20261127, "v0.2": 20261130, "v0.3": 20261206, "v0.4": 20261209}
STARTGETAL = STARTGETALLEN.get(MULE_VERSIE, 20261209)
# Uitvoer, werkmap en optionele directe back-upmap (bijv. Google Drive in Colab) na het trainen.
UIT = os.environ.get("MULE_UIT", "/kaggle/working")
WERK = os.environ.get("MULE_WERK", "/tmp")
DRIVE_BACKUP = os.environ.get("MULE_DRIVE_BACKUP", "")
# Vaste versies, zodat Kaggle en Colab hetzelfde draaien.
# llama.cpp-versie waarmee Dunky v0.7 bit voor bit reproduceerbaar is omgezet (B346).
LLAMACPP = "a28feb45892a417176f5c3665c786715aff3c12a"
PAKKETTEN = "'transformers==4.57.6' 'peft==0.17.1' 'bitsandbytes>=0.45' 'accelerate>=1.0' datasets safetensors"


def sh(cmd):
    print("+", cmd, flush=True)
    subprocess.run(cmd, shell=True, check=True)


def sha256(pad):
    h = hashlib.sha256()
    with open(pad, "rb") as f:
        for blok in iter(lambda: f.read(1 << 20), b""):
            h.update(blok)
    return h.hexdigest()


# De data uit de (openbare) repo op een vaste versie, met controle op de inhoud.
DATA_URL = "https://raw.githubusercontent.com/MrAdo88/ArnetOs-E-commerce-edition/{versie}/tools/mule/data/{naam}"
VERSIES = {
    "v0.1": {
        "data_versie": "f9742d52ef83c92f95de93d94245c47ee5c16db1",
        "train": "train.jsonl",
        "validatie": "validatie.jsonl",
        "gguf": "mule-v0.1-q4_k_m.gguf",
        "verslag": "trainingsverslag.json",
        "herkomst": "synthetisch (v0.1 proefmodel, niet voor openbare distributie)",
    },
    "v0.2": {
        "data_versie": "d55abca715c7ee7f1b717e88a61b661ceaa14bd4",
        "train": "train-v0.2.jsonl",
        "validatie": "validatie-v0.2.jsonl",
        "gguf": "mule-v0.2-q4_k_m.gguf",
        "verslag": "trainingsverslag-v0.2.json",
        "herkomst": "100% eigen ARNET-voorbeelden in repo (geen Claude/OpenAI-uitvoer)",
    },
    "v0.3": {
        "data_versie": "cf4c3aef6023a1ed8c6f41f3f581468a12187189",
        "train": "train-v0.3.jsonl",
        "validatie": "validatie-v0.3.jsonl",
        "gguf": "mule-v0.3-q4_k_m.gguf",
        "verslag": "trainingsverslag-v0.3.json",
        "herkomst": "eigen ARNET-voorbeelden in repo op B403 system_compact (geen Claude/OpenAI-uitvoer)",
    },
    "v0.4": {
        "data_versie": "b1e513625d3b022a385a439908aefd90e8e705ec",
        "train": "train-v0.4.jsonl",
        "validatie": "validatie-v0.4.jsonl",
        "gguf": "mule-v0.4-q4_k_m.gguf",
        "verslag": "trainingsverslag-v0.4.json",
        "herkomst": "eigen ARNET-voorbeelden in repo op B403 system_compact + vak4 verlopen regels en korte NL-teksten (geen Claude/OpenAI-uitvoer)",
    },
}
DATA_VERSIE = VERSIES[MULE_VERSIE]["data_versie"]
DATA_SHA256 = {
    "train.jsonl": "c3cdbf55d25373c3c4385f72bd1ceeb82a7f988c8543a241b94962d3abef59a1",
    "validatie.jsonl": "abeeee4fd099f6b9fd16d39047b49b4015de3ef055e83ccbff94a3aa82bdf2bf",
    "train-v0.2.jsonl": "b2674c94cbc6dfb0eef27637438b4e06c10ced320b7b7b50aa7a4a601911ab9f",
    "validatie-v0.2.jsonl": "dc847e947d2e340e1afff916d50cc337ba3d6f61bbcdc748f222a1d96c07fa9c",
    "train-v0.3.jsonl": "29dd6774501469d9c64ff580ee3fef23b25e946065e7afc0fbc946c8e879d8fe",
    "validatie-v0.3.jsonl": "dc2eb9de1d76d891f044f792198231dfedea04cde1852d191858981c9b2d0027",
    "train-v0.4.jsonl": "7e8ac92da903e5993fa3fefb61280ef8ff4aa28ee13be980590c660fc695f87d",
    "validatie-v0.4.jsonl": "290ab7a6254a3b593664a88554052f730b333751c8319b82363e001fd055be96",
}


def controleer(pad, naam):
    """Stopt als het bestand niet precies de vastgelegde trainingsdata is."""
    gezien = sha256(pad)
    if gezien != DATA_SHA256[naam]:
        raise SystemExit(f"{naam}: controlegetal klopt niet ({gezien[:12]}…), training gestopt")
    return pad


def vind(naam, data_versie=None):
    gevonden = glob.glob(f"/kaggle/input/**/{naam}", recursive=True)
    if gevonden:
        return controleer(gevonden[0], naam)
    pad = f"{UIT}/data/{naam}"
    if not os.path.exists(pad):
        import urllib.request
        os.makedirs(f"{UIT}/data", exist_ok=True)
        urllib.request.urlretrieve(DATA_URL.format(versie=data_versie or DATA_VERSIE, naam=naam), pad)
    return controleer(pad, naam)


def bewaar_tussenstand(uit_map, backup_map):
    """Kopieer de net getrainde adapter en training.json direct naar een veilige map (bijv. Google Drive),
    nog vóór samenvoegen en GGUF-omzetting, zodat hervatten altijd werkt na een verbroken Colab-sessie."""
    if not backup_map or os.path.abspath(uit_map) == os.path.abspath(backup_map):
        return False
    adapter_bron = os.path.join(uit_map, "adapter")
    adapter_gewichten = os.path.join(adapter_bron, "adapter_model.safetensors")
    adapter_cfg = os.path.join(adapter_bron, "adapter_config.json")
    stand_bron = os.path.join(uit_map, "training.json")
    if not (os.path.isfile(adapter_gewichten) and os.path.isfile(adapter_cfg) and os.path.isfile(stand_bron)):
        return False
    os.makedirs(backup_map, exist_ok=True)
    shutil.copytree(adapter_bron, os.path.join(backup_map, "adapter"), dirs_exist_ok=True)
    shutil.copy2(stand_bron, os.path.join(backup_map, "training.json"))
    # Ruim eventuele tussentijdse epoch-checkpoint op Drive op zodat er ruimte blijft voor de GGUF.
    shutil.rmtree(os.path.join(backup_map, "checkpoint"), ignore_errors=True)
    return True


def laatste_checkpoint(tmp_map):
    """Vind de nieuwste `checkpoint-<stap>` map met `trainer_state.json` en `adapter_model.safetensors`."""
    if not tmp_map or not os.path.isdir(tmp_map):
        return None
    kandidaten = []
    for naam in os.listdir(tmp_map):
        if naam.startswith("checkpoint-") and naam.split("-", 1)[1].isdigit():
            pad = os.path.join(tmp_map, naam)
            if os.path.isfile(os.path.join(pad, "trainer_state.json")) and os.path.isfile(os.path.join(pad, "adapter_model.safetensors")):
                kandidaten.append((int(naam.split("-", 1)[1]), pad))
    return max(kandidaten)[1] if kandidaten else None


def bewaar_checkpoint(tmp_map, backup_map):
    """Kopieer de nieuwste epoch-checkpoint direct naar Google Drive (`backup_map/checkpoint`),
    zodat een training die na ~2 uur wordt verbroken op Colab direct bij ronde 2 kan hervatten."""
    if not backup_map or os.path.abspath(tmp_map) == os.path.abspath(backup_map):
        return False
    bron = laatste_checkpoint(tmp_map)
    if not bron:
        return False
    doel = os.path.join(backup_map, "checkpoint")
    tijdelijk = os.path.join(backup_map, "checkpoint.nieuw")
    os.makedirs(backup_map, exist_ok=True)
    shutil.rmtree(tijdelijk, ignore_errors=True)
    shutil.copytree(bron, tijdelijk)
    shutil.rmtree(doel, ignore_errors=True)
    os.replace(tijdelijk, doel)
    return True


def vind_hervat_checkpoint(uit_map, backup_map):
    """Zoek een geldige checkpoint (lokaal of op Google Drive) om `trainer.train(resume_from_checkpoint=...)` te hervatten."""
    tmp_map = os.path.join(uit_map, "tmp")
    lokaal = laatste_checkpoint(tmp_map)
    if lokaal:
        return lokaal
    if backup_map:
        drive_cp = os.path.join(backup_map, "checkpoint")
        state_pad = os.path.join(drive_cp, "trainer_state.json")
        if os.path.isfile(state_pad) and os.path.isfile(os.path.join(drive_cp, "adapter_model.safetensors")):
            with open(state_pad, encoding="utf-8") as f:
                stap = int(json.load(f).get("global_step", 0))
            doel = os.path.join(tmp_map, f"checkpoint-{stap}")
            os.makedirs(tmp_map, exist_ok=True)
            shutil.rmtree(doel, ignore_errors=True)
            shutil.copytree(drive_cp, doel)
            return doel
    return None


def lora_schaal(cfg):
    """De factor waarmee PEFT B@A optelt: alpha/r, of alpha/sqrt(r) met rsLoRA."""
    r, alpha = cfg["r"], cfg["lora_alpha"]
    return alpha / (r ** 0.5) if cfg.get("use_rslora") else alpha / r


def samenvoegen(basis_map, adapter_map, uit_map):
    """Telt de LoRA-adapter op bij het basismodel, tensor voor tensor.

    Zo past het ook op een machine met minder werkgeheugen dan het hele model (Colab: 12,7 GB, model 15 GB):
    er staat nooit meer dan een deelbestand (shard) tegelijk in het geheugen. Rekent in float32 en schrijft
    terug in het oorspronkelijke formaat. Stopt als er een adapterdeel overblijft dat nergens bij hoort.
    """
    import shutil
    import torch
    from safetensors import safe_open
    from safetensors.torch import load_file, save_file

    with open(f"{adapter_map}/adapter_config.json") as f:
        cfg = json.load(f)
    if cfg.get("fan_in_fan_out") or cfg.get("modules_to_save"):
        raise SystemExit("adapter heeft fan_in_fan_out of modules_to_save; deze samenvoeging kent dat niet")
    schaal = lora_schaal(cfg)
    lora = load_file(f"{adapter_map}/adapter_model.safetensors")
    paren = {}
    for sleutel in lora:
        if ".lora_A." in sleutel:
            naam = sleutel.split("base_model.model.", 1)[1].replace(".lora_A.weight", ".weight")
            paren[naam] = (sleutel, sleutel.replace(".lora_A.", ".lora_B."))
    over = set(lora) - {k for p in paren.values() for k in p}
    if over:
        raise SystemExit(f"onbekende adapterdelen: {sorted(over)[:3]}")

    os.makedirs(uit_map, exist_ok=True)
    gebruikt = set()
    for bestand in sorted(os.listdir(basis_map)):
        bron = f"{basis_map}/{bestand}"
        if not bestand.endswith(".safetensors"):
            if os.path.isfile(bron):
                shutil.copy(bron, f"{uit_map}/{bestand}")
            continue
        uit = {}
        with safe_open(bron, framework="pt") as f:
            for naam in f.keys():
                t = f.get_tensor(naam)
                if naam in paren:
                    a, b = lora[paren[naam][0]].float(), lora[paren[naam][1]].float()
                    t = (t.float() + schaal * (b @ a)).to(t.dtype)
                    gebruikt.add(naam)
                uit[naam] = t
        save_file(uit, f"{uit_map}/{bestand}", metadata={"format": "pt"})
        del uit
    ontbreekt = set(paren) - gebruikt
    if ontbreekt:
        raise SystemExit(f"adapterdelen zonder basisgewicht: {sorted(ontbreekt)[:3]}")
    return len(gebruikt)


def antwoord_verlies(model, inputs, num_items_in_batch=None):
    """Het verlies over alleen het antwoord van ARIA, zonder de logits van de hele vraag te berekenen.

    De vraag (met de lange systeeminstructie) is tot 5000+ tokens; het antwoord staat achteraan en is kort.
    De standaardberekening maakt logits voor élke positie (5551 x 152064 getallen, in fp32 3,4 GB, plus nog
    eens zoveel voor softmax): dat past niet op een T4. Hier rekent het model alleen de laatste n posities uit
    (logits_to_keep). Werkt met partijgrootte 1 en zonder opvulling, zoals deze training draait.
    """
    import torch.nn.functional as F
    labels = inputs["labels"]
    if labels.shape[0] != 1:
        raise ValueError("antwoord_verlies verwacht partijgrootte 1")
    doelen = (labels[0] != -100).nonzero().flatten()
    if len(doelen) == 0:
        raise ValueError("antwoord_verlies verwacht minstens één antwoordtoken")
    eerste = int(doelen[0])
    if eerste == 0:
        raise ValueError("antwoord_verlies verwacht minstens één vraagtoken vóór het antwoord")
    if int(doelen[-1]) != labels.shape[1] - 1 or len(doelen) != labels.shape[1] - eerste:
        raise ValueError("het antwoord moet aaneengesloten achteraan staan")
    n = labels.shape[1] - eerste + 1  # logits vanaf de positie vóór het eerste antwoordtoken
    out = model(input_ids=inputs["input_ids"], attention_mask=inputs["attention_mask"], logits_to_keep=n)
    logits = out.logits[:, :-1, :].float()
    doel = labels[:, eerste:]
    som = F.cross_entropy(logits.reshape(-1, logits.shape[-1]), doel.reshape(-1), reduction="sum")
    # Bij gradient-accumulatie geeft de Trainer het totaal aantal antwoordtokens mee; zonder: gemiddelde.
    noemer = num_items_in_batch if num_items_in_batch is not None else doel.numel()
    if hasattr(noemer, "to"):
        noemer = noemer.to(som.device)
    return som / noemer, out


def mag_bf16(torch):
    """Alleen echte hardware-bf16 (Ampere sm_80+); op een Tesla T4 (sm_75) geeft is_bf16_supported()
    in nieuwere PyTorch True via software-emulatie, maar EFFICIENT_ATTENTION ondersteunt op T4
    alleen float16 (Half)."""
    if not torch.cuda.is_available():
        return False
    major, _ = torch.cuda.get_device_capability(0)
    return major >= 8 and torch.cuda.is_bf16_supported()


def train(torch, ds_train, ds_val, tok, revisie, bf16):
    """QLoRA-training op de GPU; bewaart de adapter in UIT/adapter. Geeft (minuten, verloop van het verlies)."""
    from peft import LoraConfig, prepare_model_for_kbit_training, get_peft_model
    from transformers import AutoModelForCausalLM, BitsAndBytesConfig, Trainer, TrainerCallback, TrainingArguments

    model = AutoModelForCausalLM.from_pretrained(
        BASIS, revision=revisie, device_map={"": 0},
        quantization_config=BitsAndBytesConfig(load_in_4bit=True, bnb_4bit_quant_type="nf4", bnb_4bit_use_double_quant=True,
                                               bnb_4bit_compute_dtype=torch.bfloat16 if bf16 else torch.float16),
        torch_dtype=torch.bfloat16 if bf16 else torch.float16, attn_implementation="sdpa",
    )
    model = prepare_model_for_kbit_training(model, use_gradient_checkpointing=True)
    # prepare_... zet ook embed_tokens en lm_head (elk 152064 x 3584) om naar fp32: 4,4 GB. Ze leren niet mee,
    # dus terug naar fp16/bf16 scheelt 2,2 GB op de T4.
    halfdtype = torch.bfloat16 if bf16 else torch.float16
    model.get_input_embeddings().to(halfdtype)
    model.get_output_embeddings().to(halfdtype)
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
                             logging_steps=5, eval_strategy="epoch", save_strategy="steps", save_steps=15, save_total_limit=1, bf16=bf16, fp16=not bf16,
                             gradient_checkpointing=True, report_to=[], seed=STARTGETAL, remove_unused_columns=False)
    class AntwoordTrainer(Trainer):
        def compute_loss(self, model, inputs, return_outputs=False, num_items_in_batch=None):
            verlies, out = antwoord_verlies(model, inputs, num_items_in_batch)
            return (verlies, out) if return_outputs else verlies

    class DriveCheckpointCallback(TrainerCallback):
        def on_save(self, args, state, control, **kwargs):
            if bewaar_checkpoint(args.output_dir, DRIVE_BACKUP):
                print(f"Tussentijdse checkpoint (stap {state.global_step}) veiliggesteld op Drive.", flush=True)

    trainer = AntwoordTrainer(model=model, args=args, train_dataset=ds_train, eval_dataset=ds_val, data_collator=samen,
                              callbacks=[DriveCheckpointCallback()])
    # antwoord_verlies deelt zelf door het totaal aantal antwoordtokens van de accumulatie; de Trainer mag dan niet
    # nóg eens door gradient_accumulation_steps delen.
    trainer.model_accepts_loss_kwargs = True
    hervat_cp = vind_hervat_checkpoint(UIT, DRIVE_BACKUP)
    if hervat_cp:
        print(f"Hervat training vanaf bestaande checkpoint: {hervat_cp}", flush=True)
    t0 = time.time()
    # Run 4 liep vast op de T4 (15 GB): de standaardberekening bouwt bij 5551 tokens een aandachtsmatrix van 5,8 GB.
    # De geheugenzuinige berekening doet hetzelfde in stukken; de trage volle variant staat bewust uit.
    from torch.nn.attention import SDPBackend, sdpa_kernel
    with sdpa_kernel([SDPBackend.EFFICIENT_ATTENTION, SDPBackend.FLASH_ATTENTION]):
        trainer.train(resume_from_checkpoint=hervat_cp)
    minuten = round((time.time() - t0) / 60, 1)
    verlies = [x for x in trainer.state.log_history if "eval_loss" in x or "loss" in x]
    model.save_pretrained(f"{UIT}/adapter")
    tok.save_pretrained(f"{UIT}/adapter")
    shutil.rmtree(f"{UIT}/tmp", ignore_errors=True)
    del model, trainer
    return minuten, verlies



def main():
    sh(f"pip install -q {PAKKETTEN}")
    import torch
    from datasets import Dataset
    from transformers import AutoTokenizer

    torch.manual_seed(STARTGETAL)
    # De precieze versie van het basismodel vastleggen (commit op Hugging Face), voor het verslag.
    from huggingface_hub import model_info
    revisie = model_info(BASIS, revision=REVISIE).sha
    tok = AutoTokenizer.from_pretrained(BASIS, revision=revisie)
    tok.pad_token = tok.pad_token or tok.eos_token

    cfg = VERSIES[MULE_VERSIE]
    train_naam, val_naam = cfg["train"], cfg["validatie"]

    def lees(naam):
        with open(vind(naam, cfg["data_versie"]), encoding="utf-8") as f:
            return [json.loads(l) for l in f if l.strip()]

    te_lang = []

    def maak(rijen):
        uit = []
        for r in rijen:
            m = r["messages"]
            vraagdeel = tok.apply_chat_template(m[:2], tokenize=False, add_generation_prompt=True)
            geheel = vraagdeel + m[2]["content"] + "<|im_end|>\n"
            ids_vraag = tok(vraagdeel, add_special_tokens=False)["input_ids"]
            ids = tok(geheel, add_special_tokens=False)["input_ids"]
            if ids[:len(ids_vraag)] != ids_vraag:
                raise ValueError(f"{r['id']}: BPE-grens tussen vraag en antwoord verschoven")
            if len(ids) > MAX_TOKENS:
                # Niet afkappen: dan valt juist het antwoord weg. Te lang = niet meetrainen (staat in het verslag).
                te_lang.append(r["id"])
                continue
            labels = [-100] * len(ids_vraag) + ids[len(ids_vraag):]
            uit.append({"input_ids": ids, "attention_mask": [1] * len(ids), "labels": labels})
        return Dataset.from_list(uit)

    train_rijen, val_rijen = lees(train_naam), lees(val_naam)
    ds_train, ds_val = maak(train_rijen), maak(val_rijen)
    print(f"[{MULE_VERSIE}] train {len(ds_train)} van {len(train_rijen)}, validatie {len(ds_val)} van {len(val_rijen)}, te lang (weggelaten): {te_lang}, "
          f"langste {max(len(x) for x in ds_train['input_ids'])} tokens", flush=True)
    bf16 = mag_bf16(torch)
    gpu_naam = torch.cuda.get_device_name(0) if torch.cuda.is_available() else None
    print(f"GPU: {gpu_naam or 'geen'}, bf16={bf16}", flush=True)
    stand = f"{UIT}/training.json"
    adapter_gewichten = f"{UIT}/adapter/adapter_model.safetensors"
    adapter_cfg = f"{UIT}/adapter/adapter_config.json"
    hervat = False
    if os.path.isfile(adapter_gewichten) and os.path.isfile(adapter_cfg) and os.path.isfile(stand):
        with open(stand, encoding="utf-8") as f:
            vorige = json.load(f)
        verwacht_hash = vorige.get("adapter_sha256")
        if not verwacht_hash or sha256(adapter_gewichten) == verwacht_hash:
            print("adapter bestaat al en is geldig; training overgeslagen", flush=True)
            minuten, verlies = vorige["minuten"], vorige["verlies"]
            bf16 = vorige.get("bf16", bf16)
            gpu_naam = vorige.get("gpu", gpu_naam)
            hervat = True
        else:
            print("opgeslagen adapter beschadigd (hash wijkt af); training start opnieuw", flush=True)
    if not hervat:
        minuten, verlies = train(torch, ds_train, ds_val, tok, revisie, bf16)
        with open(stand, "w", encoding="utf-8") as f:
            json.dump({
                "minuten": minuten, "verlies": verlies, "bf16": bf16, "gpu": gpu_naam,
                "adapter_sha256": sha256(adapter_gewichten),
            }, f)
        if bewaar_tussenstand(UIT, DRIVE_BACKUP):
            print(f"Adapter en training.json direct veiliggesteld in {DRIVE_BACKUP}", flush=True)
    import gc
    gc.collect()
    torch.cuda.empty_cache()

    # Samenvoegen tensor voor tensor (past ook in het kleinere werkgeheugen van Colab) en omzetten naar GGUF q4_K_M.
    from huggingface_hub import snapshot_download
    basis_map = snapshot_download(BASIS, revision=revisie, allow_patterns=["*.json", "*.safetensors", "*.txt", "*.model"])
    print("samengevoegde lagen:", samenvoegen(basis_map, f"{UIT}/adapter", f"{WERK}/mule"), flush=True)
    if not os.path.exists(f"{WERK}/llama.cpp/convert_hf_to_gguf.py"):
        sh(f"git clone --filter=blob:none https://github.com/ggml-org/llama.cpp {WERK}/llama.cpp")
    sh(f"git -C {WERK}/llama.cpp checkout -q {LLAMACPP}")
    # Alleen wat de omzetting nodig heeft; de volledige requirements zouden torch/numpy van de GPU-omgeving vervangen.
    sh(f"pip install -q {WERK}/llama.cpp/gguf-py sentencepiece protobuf")
    sh(f"python {WERK}/llama.cpp/convert_hf_to_gguf.py {WERK}/mule --outtype f16 --outfile {WERK}/mule-f16.gguf")
    shutil.rmtree(f"{WERK}/mule", ignore_errors=True)
    sh(f"cmake -S {WERK}/llama.cpp -B {WERK}/build -DGGML_CUDA=OFF -DLLAMA_CURL=OFF >/dev/null && cmake --build {WERK}/build --target llama-quantize -j 4 >/dev/null")
    gguf_pad = f"{UIT}/{cfg['gguf']}"
    sh(f"{WERK}/build/bin/llama-quantize {WERK}/mule-f16.gguf {gguf_pad} Q4_K_M")
    if os.path.exists(f"{WERK}/mule-f16.gguf"):
        os.remove(f"{WERK}/mule-f16.gguf")
    verslag = {
        "model": f"The Mule {MULE_VERSIE} (adapter)", "basis": BASIS, "basis_revisie": revisie, "basis_licentie": "Apache-2.0",
        "herkomst": cfg["herkomst"],
        "methode": "QLoRA (4-bit nf4) op alle lineaire lagen, alleen antwoorden in het verlies", "rang": 16, "rondes": RONDES,
        "leertempo": 2e-4, "partij": 8, "max_tokens": MAX_TOKENS, "startgetal": STARTGETAL, "bf16": bf16,
        "gpu": gpu_naam,
        "train": len(ds_train), "validatie": len(ds_val), "te_lang_weggelaten": te_lang, "minuten_training": minuten, "verlies": verlies,
        "invoer_sha256": {train_naam: sha256(vind(train_naam, cfg["data_versie"])), val_naam: sha256(vind(val_naam, cfg["data_versie"]))},
        "adapter_sha256": sha256(f"{UIT}/adapter/adapter_model.safetensors"),
        "gguf_q4_k_m_sha256": sha256(gguf_pad),
    }
    with open(f"{UIT}/{cfg['verslag']}", "w", encoding="utf-8") as f:
        json.dump(verslag, f, indent=2)
    print(json.dumps({k: v for k, v in verslag.items() if k != "verlies"}, indent=2), flush=True)


if __name__ == "__main__":
    main()
