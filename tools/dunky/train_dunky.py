#!/usr/bin/env python3
"""Dunky v0.1 bijtrainen (ARNET-modellen fase 6). QLoRA op een open basismodel, op een gratis GPU.

STAND: de GPU-stand (QLoRA, 4 bit) is NOOIT op een GPU gedraaid. De processorstand (`--cpu`: gewone LoRA in
bfloat16, zonder bitsandbytes) is wel gedraaid; zie tools/dunky/README.md voor de uitkomst.

Wat het doet:
  1. het basismodel in 4 bit laden (past op een gratis T4 met 16 GB);
  2. een kleine "adapter" (LoRA) trainen op tools/dunky/data/train.jsonl;
  3. na elke ronde het verlies op tools/dunky/data/validatie.jsonl meten;
  4. de adapter bewaren, met een verslag (basismodel, instellingen, versies, verlies per ronde).

Het basismodel verandert niet; er komt alleen een adapter bij. Dit is bijtrainen van een bestaand open
model, geen eigen basismodel.

De aanroepen van transformers, peft en bitsandbytes volgen de officiële documentatie zoals gelezen op
25-11-2026 (PEFT "Quantization" en "Quicktour", Transformers "bitsandbytes"):
  BitsAndBytesConfig(load_in_4bit, bnb_4bit_quant_type="nf4", bnb_4bit_use_double_quant, bnb_4bit_compute_dtype),
  prepare_model_for_kbit_training(model), LoraConfig(..., target_modules="all-linear", task_type="CAUSAL_LM"),
  get_peft_model(model, config), model.save_pretrained(map), PeftModel.from_pretrained(basis, map).
Niet in die documentatie gevonden en dus NIET GECONTROLEERD: `merge_and_unload()` (stand --samenvoegen) en
of float16 als rekentype op een T4 de beste keuze is (de documentatie noemt bfloat16 zonder de T4 te noemen).

Gebruik (op Kaggle of Colab, met GPU aan):
  pip install --upgrade transformers accelerate bitsandbytes peft
  python3 train_dunky.py --proef                      # alleen gegevens controleren, geen GPU nodig
  python3 train_dunky.py                              # trainen; schrijft dunky-v0.1-adapter/
  python3 train_dunky.py --samenvoegen                # adapter + basismodel tot één model
  python3 train_dunky.py --cpu --basis /pad/naar/model # op de processor (geen GPU, wel traag)
"""
import argparse
import hashlib
import json
import sys
import time
from pathlib import Path

HIER = Path(__file__).resolve().parent
# Apache-2.0: zakelijk gebruik toegestaan. Controleer de licentie opnieuw als je een ander basismodel kiest;
# qwen2.5 3B valt bijvoorbeeld onder een onderzoekslicentie en mag NIET in het product.
BASIS = "Qwen/Qwen2.5-1.5B-Instruct"
BASIS_LICENTIE = "Apache-2.0"


def lees(pad):
    rijen = []
    for nr, regel in enumerate(Path(pad).read_text(encoding="utf-8").splitlines(), 1):
        if not regel.strip():
            continue
        r = json.loads(regel)
        rollen = [m["role"] for m in r["messages"]]
        if rollen != ["system", "user", "assistant"] or not all(m["content"].strip() for m in r["messages"]):
            sys.exit(f"{pad} regel {nr}: verwacht precies systeem, gebruiker, assistent met tekst")
        rijen.append(r)
    if not rijen:
        sys.exit(f"{pad}: geen voorbeelden")
    return rijen


def sha256(pad):
    return hashlib.sha256(Path(pad).read_bytes()).hexdigest()


def proef(args):
    """Gegevens controleren zonder model of GPU."""
    for naam, pad in [("train", args.train), ("validatie", args.validatie)]:
        rijen = lees(pad)
        per = {}
        for r in rijen:
            per[r.get("soort", "?")] = per.get(r.get("soort", "?"), 0) + 1
        langste = max(sum(len(m["content"]) for m in r["messages"]) for r in rijen)
        print(f"{naam}: {len(rijen)} voorbeelden {dict(sorted(per.items()))}; langste voorbeeld {langste} tekens; sha256 {sha256(pad)[:16]}")
    print(f"basismodel: {args.basis} ({BASIS_LICENTIE}); er is niets getraind")


def codeer(tok, rij, max_tokens):
    """Tokens voor één voorbeeld. Alleen het antwoord van de assistent telt mee in het verlies."""
    berichten = rij["messages"]
    vraag = tok.apply_chat_template(berichten[:-1], tokenize=False, add_generation_prompt=True)
    vol = vraag + berichten[-1]["content"] + (tok.eos_token or "")
    ids_vraag = tok(vraag, add_special_tokens=False)["input_ids"]
    ids = tok(vol, add_special_tokens=False)["input_ids"][:max_tokens]
    labels = [-100] * min(len(ids_vraag), len(ids)) + ids[len(ids_vraag):]
    return ids, labels


def groepeer(voorbeelden, grootte, rng):
    """Partijen van voorbeelden met ongeveer dezelfde lengte (minder opvulling, dus sneller), in willekeurige volgorde."""
    gesorteerd = sorted(voorbeelden, key=lambda v: len(v[0]))
    groepen = [gesorteerd[i:i + grootte] for i in range(0, len(gesorteerd), grootte)]
    rng.shuffle(groepen)
    return groepen


def partijen(voorbeelden, grootte, pad_id, torch, apparaat, groepen=None):
    for deel in groepen if groepen is not None else (voorbeelden[i:i + grootte] for i in range(0, len(voorbeelden), grootte)):
        lengte = max(len(ids) for ids, _ in deel)
        invoer = torch.full((len(deel), lengte), pad_id, dtype=torch.long)
        labels = torch.full((len(deel), lengte), -100, dtype=torch.long)
        masker = torch.zeros((len(deel), lengte), dtype=torch.long)
        for j, (ids, lab) in enumerate(deel):
            invoer[j, :len(ids)] = torch.tensor(ids)
            labels[j, :len(lab)] = torch.tensor(lab)
            masker[j, :len(ids)] = 1
        yield invoer.to(apparaat), masker.to(apparaat), labels.to(apparaat)


def train(args):
    import os
    import random

    import torch
    import transformers
    import peft
    from peft import LoraConfig, get_peft_model
    from transformers import AutoModelForCausalLM, AutoTokenizer

    if not args.cpu and not torch.cuda.is_available():
        sys.exit("Geen GPU gevonden. Zet op Kaggle/Colab de GPU aan, of gebruik --cpu (werkt, maar traag).")
    rng = random.Random(args.startgetal)
    torch.manual_seed(args.startgetal)
    if args.cpu:
        torch.set_num_threads(os.cpu_count() or 1)

    tok = AutoTokenizer.from_pretrained(args.basis)
    if tok.pad_token_id is None:
        tok.pad_token = tok.eos_token
    if args.cpu:
        # Processor: gewone LoRA op het basismodel in bfloat16 (bitsandbytes 4 bit vraagt een GPU).
        model = AutoModelForCausalLM.from_pretrained(args.basis, dtype=torch.bfloat16)
        # Zonder dit raakte het geheugen vol (14 GB, 25-11-2026): tussenresultaten opnieuw uitrekenen in plaats
        # van bewaren. Ongeveer 30% trager, veel minder geheugen.
        # Nieuwere transformers noemen dit activation_checkpointing_enable; de oude naam werkt nog (met waarschuwing).
        getattr(model, "activation_checkpointing_enable", model.gradient_checkpointing_enable)()
        model.config.use_cache = False
        model.enable_input_require_grads()
    else:
        from peft import prepare_model_for_kbit_training
        from transformers import BitsAndBytesConfig

        kwant = BitsAndBytesConfig(load_in_4bit=True, bnb_4bit_quant_type="nf4", bnb_4bit_use_double_quant=True, bnb_4bit_compute_dtype=torch.float16)
        model = AutoModelForCausalLM.from_pretrained(args.basis, quantization_config=kwant, device_map="auto")
        model = prepare_model_for_kbit_training(model)
    model = get_peft_model(model, LoraConfig(r=args.rang, lora_alpha=2 * args.rang, target_modules="all-linear", lora_dropout=0.05, bias="none", task_type="CAUSAL_LM"))
    model.print_trainable_parameters()
    apparaat = next(model.parameters()).device

    train_rijen, val_rijen = lees(args.train), lees(args.validatie)
    train_ex = [codeer(tok, r, args.max_tokens) for r in train_rijen]
    val_ex = [codeer(tok, r, args.max_tokens) for r in val_rijen]
    afgekapt = sum(1 for ids, _ in train_ex + val_ex if len(ids) >= args.max_tokens)
    if afgekapt:
        print(f"LET OP: {afgekapt} voorbeeld(en) afgekapt op {args.max_tokens} tokens")

    optimizer = torch.optim.AdamW([p for p in model.parameters() if p.requires_grad], lr=args.leertempo)
    verslag = {
        "model": "Dunky v0.1 (adapter)", "basis": args.basis, "basis_licentie": BASIS_LICENTIE,
        "methode": "LoRA op alle lineaire lagen, basismodel in bfloat16 (processor)" if args.cpu else "QLoRA (4 bit, LoRA op alle lineaire lagen)",
        "rang": args.rang, "leertempo": args.leertempo, "rondes": args.rondes, "partij": args.partij, "max_tokens": args.max_tokens, "startgetal": args.startgetal,
        "train": {"bestand": str(args.train), "voorbeelden": len(train_rijen), "sha256": sha256(args.train)},
        "validatie": {"bestand": str(args.validatie), "voorbeelden": len(val_rijen), "sha256": sha256(args.validatie)},
        "versies": {"torch": torch.__version__, "transformers": transformers.__version__, "peft": peft.__version__},
        "apparaat": "processor (bfloat16, gewone LoRA)" if args.cpu else torch.cuda.get_device_name(0), "verlies_per_ronde": [],
        "let_op": "Een lager verlies bewijst niet dat het model beter is. Meet daarna met de takenset (arnet_meting) en breng alleen uit als Dunky beter is dan het basismodel.",
    }
    uit = Path(args.uit)
    begin = time.time()
    for ronde in range(1, args.rondes + 1):
        model.train()
        groepen = groepeer(train_ex, args.partij, rng)
        som, n = 0.0, 0
        for invoer, masker, labels in partijen(train_ex, args.partij, tok.pad_token_id, torch, apparaat, groepen):
            verlies = model(input_ids=invoer, attention_mask=masker, labels=labels).loss
            verlies.backward()
            torch.nn.utils.clip_grad_norm_([p for p in model.parameters() if p.requires_grad], 1.0)
            optimizer.step()
            optimizer.zero_grad()
            som, n = som + verlies.item(), n + 1
            if n % 10 == 0:
                print(f"ronde {ronde} stap {n}/{len(groepen)} verlies {som / n:.4f} ({(time.time() - begin) / 60:.1f} min)", flush=True)
            if args.max_stappen and n >= args.max_stappen:
                break
        model.eval()
        vsom, vn = 0.0, 0
        with torch.no_grad():
            for invoer, masker, labels in partijen(val_ex, args.partij, tok.pad_token_id, torch, apparaat):
                vsom, vn = vsom + model(input_ids=invoer, attention_mask=masker, labels=labels).loss.item(), vn + 1
        regel = {"ronde": ronde, "train": round(som / max(n, 1), 4), "validatie": round(vsom / max(vn, 1), 4), "minuten": round((time.time() - begin) / 60, 1)}
        verslag["verlies_per_ronde"].append(regel)
        print(regel, flush=True)
        # Na elke ronde bewaren: valt de run halverwege weg, dan is het werk tot dan niet verloren.
        model.save_pretrained(uit / f"ronde-{ronde}")
    verslag["minuten"] = round((time.time() - begin) / 60, 1)
    model.save_pretrained(uit)
    tok.save_pretrained(uit)
    (uit / "trainingsverslag.json").write_text(json.dumps(verslag, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"Adapter en verslag staan in {uit}/. Nog niet uitgebracht: eerst meten.")


def samenvoegen(args):
    """Adapter en basismodel tot één model, om het in Ollama te kunnen laden. NIET GECONTROLEERD."""
    import torch
    from peft import PeftModel
    from transformers import AutoModelForCausalLM, AutoTokenizer

    basis = AutoModelForCausalLM.from_pretrained(args.basis, dtype=torch.bfloat16 if args.cpu else torch.float16)
    model = PeftModel.from_pretrained(basis, args.uit).merge_and_unload()
    doel = Path(args.uit + "-samengevoegd")
    model.save_pretrained(doel)
    AutoTokenizer.from_pretrained(args.basis).save_pretrained(doel)
    print(f"Samengevoegd model in {doel}/. Zie tools/dunky/README.md voor de stap naar Ollama (ook niet gecontroleerd).")


def main():
    p = argparse.ArgumentParser(description="Dunky v0.1 bijtrainen met QLoRA (nog niet op een GPU gedraaid)")
    p.add_argument("--basis", default=BASIS)
    p.add_argument("--train", default=str(HIER / "data" / "train.jsonl"))
    p.add_argument("--validatie", default=str(HIER / "data" / "validatie.jsonl"))
    p.add_argument("--uit", default="dunky-v0.1-adapter")
    p.add_argument("--rondes", type=int, default=3)
    p.add_argument("--leertempo", type=float, default=2e-4)
    p.add_argument("--partij", type=int, default=4)
    p.add_argument("--rang", type=int, default=16)
    p.add_argument("--max-tokens", dest="max_tokens", type=int, default=768)
    p.add_argument("--startgetal", type=int, default=20261125)
    p.add_argument("--proef", action="store_true", help="alleen de gegevens controleren, zonder model of GPU")
    p.add_argument("--samenvoegen", action="store_true", help="adapter en basismodel samenvoegen")
    p.add_argument("--cpu", action="store_true", help="op de processor trainen (bfloat16, gewone LoRA; traag)")
    p.add_argument("--max-stappen", dest="max_stappen", type=int, default=0, help="alleen om te proberen: stop elke ronde na zoveel stappen")
    args = p.parse_args()
    if args.proef:
        proef(args)
    elif args.samenvoegen:
        samenvoegen(args)
    else:
        train(args)


if __name__ == "__main__":
    main()
