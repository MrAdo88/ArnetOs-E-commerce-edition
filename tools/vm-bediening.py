#!/usr/bin/env python3
"""Bedient een virtuele pc (QEMU met KVM) volgens een stappenbestand, zoals een mens dat zou doen:
kijken (schermafbeelding + tekstherkenning met tesseract), klikken en typen.

    tools/vm-bediening.py <iso> <stappenbestand> <uitvoermap>

Stappen (één per regel, # is commentaar):
    start cd|schijf          virtuele pc starten vanaf de ISO (met lege schijf) of vanaf de schijf
    stop                     virtuele pc uitzetten
    wacht <sec>              wachten
    foto <naam>              schermafbeelding opslaan als <naam>.png
    zoek <tekst> [sec]       wachten tot <tekst> op het scherm staat (anders: fout)
    klik <tekst> [sec] [dx dy]   op <tekst> klikken (eventueel verschoven met dx,dy pixels)
    klik-laatste <tekst> [sec]   op de onderste plek waar <tekst> staat klikken (knoppen onderaan)
    klik-tot <tekst> <doel> [sec]  op <tekst> blijven klikken tot <doel> op het scherm staat
    klikxy <x> <y>           op een plek klikken
    toets <a-b-c>            toetscombinatie, bijv. alt-f2, ret, tab, meta_l
    typ <tekst>              tekst typen (\\n = Enter)
    als <tekst> <sec> :: <stap>  stap alleen uitvoeren als <tekst> binnen <sec> verschijnt
Bij een fout komt er een schermafbeelding FOUT-<stap>.png en stopt het script met code 1.
"""
import json
import os
import re
import shlex
import socket
import subprocess
import sys
import time

ISO, STEPS, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
os.makedirs(OUT, exist_ok=True)
DISK = os.path.join(OUT, "schijf.qcow2")
VARS = os.path.join(OUT, "vars.fd")
QMP_SOCK = os.path.join(OUT, "qmp.sock")

qemu = None
qmp = None
size = (1280, 800)
step_no = 0


def log(msg):
    print(f"[{time.strftime('%H:%M:%S')}] {msg}", flush=True)


class Qmp:
    def __init__(self, path):
        for _ in range(100):
            try:
                self.s = socket.socket(socket.AF_UNIX)
                self.s.connect(path)
                break
            except OSError:
                time.sleep(0.2)
        self.f = self.s.makefile("rw")
        self.f.readline()  # begroeting
        self.cmd("qmp_capabilities")

    def cmd(self, name, **args):
        self.f.write(json.dumps({"execute": name, "arguments": args}) + "\n")
        self.f.flush()
        while True:
            reply = json.loads(self.f.readline())
            if "event" in reply:
                continue
            if "error" in reply:
                raise RuntimeError(f"{name}: {reply['error']}")
            return reply.get("return")


def start(medium):
    global qemu, qmp
    if not os.path.exists(DISK):
        subprocess.run(["qemu-img", "create", "-q", "-f", "qcow2", DISK, "40G"], check=True)
        subprocess.run(["cp", "/usr/share/OVMF/OVMF_VARS_4M.fd", VARS], check=True)
    if os.path.exists(QMP_SOCK):
        os.remove(QMP_SOCK)
    args = [
        "qemu-system-x86_64", "-accel", os.environ.get("VM_ACCEL", "kvm"), "-cpu", os.environ.get("VM_CPU", "host"), "-smp", "4", "-m", "6144",
        "-drive", "if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd",
        "-drive", f"if=pflash,format=raw,file={VARS}",
        "-drive", f"file={DISK},if=virtio,format=qcow2",
        "-vga", "virtio", "-display", "none",
        "-device", "qemu-xhci", "-device", "usb-tablet",
        "-nic", "user,model=virtio-net-pci",
        "-qmp", f"unix:{QMP_SOCK},server,nowait",
        "-serial", f"file:{os.path.join(OUT, 'serial-' + medium + '.log')}",
    ]
    if medium == "cd":
        args += ["-cdrom", ISO, "-boot", "d"]
    qemu = subprocess.Popen(args)
    time.sleep(1)
    qmp = Qmp(QMP_SOCK)
    log(f"virtuele pc gestart vanaf {medium}")


def stop():
    global qemu, qmp
    if qmp:
        try:
            qmp.cmd("quit")
        except Exception:
            pass
    if qemu:
        qemu.wait(timeout=60)
    qemu = qmp = None
    log("virtuele pc uit")


def screenshot(path_png):
    global size
    ppm = path_png[:-4] + ".ppm"
    qmp.cmd("screendump", filename=os.path.abspath(ppm))
    subprocess.run(["convert", ppm, path_png], check=True)
    os.remove(ppm)
    out = subprocess.run(["identify", "-format", "%w %h", path_png], capture_output=True, text=True).stdout.split()
    size = (int(out[0]), int(out[1]))


def ocr_words(png):
    """Woorden met hun plek, uit een donkere en een lichte variant (werkt bij licht en donker thema)."""
    words = []
    for neg in (False, True):
        tmp = os.path.join(OUT, "ocr.png")
        cmd = ["convert", png, "-resize", "200%", "-colorspace", "Gray"] + (["-negate"] if neg else []) + [tmp]
        subprocess.run(cmd, check=True)
        tsv = subprocess.run(["tesseract", tmp, "-", "tsv"], capture_output=True, text=True).stdout
        lines = {}
        for row in tsv.splitlines()[1:]:
            c = row.split("\t")
            if len(c) < 12 or not c[11].strip() or float(c[10]) < 30:
                continue
            key = (neg, c[2], c[3], c[4])
            x, y, w, h = (int(v) // 2 for v in c[6:10])
            lines.setdefault(key, []).append((c[11].strip(), x, y, w, h))
        words += lines.values()
    return words


def norm(s):
    return re.sub(r"[^a-z0-9]", "", s.lower())


_nudge = 0


def nudge():
    """Muis een klein stukje bewegen (bovenaan in het midden): zo gaat het scherm tijdens lange
    stappen, zoals het installeren, niet op zwart of op slot."""
    global _nudge
    _nudge ^= 1
    move = [{"type": "abs", "data": {"axis": "x", "value": 16384 + 200 * _nudge}},
            {"type": "abs", "data": {"axis": "y", "value": 200}}]
    qmp.cmd("input-send-event", events=move)
    time.sleep(0.3)


def find_all(text):
    """Middens van alle plekken waar <tekst> (één of meer woorden) staat, van boven naar onder."""
    want = [norm(w) for w in text.split() if norm(w)]
    nudge()
    png = os.path.join(OUT, "kijk.png")
    screenshot(png)
    found = []
    for line in ocr_words(png):
        n = [norm(w[0]) for w in line]
        for i in range(len(n) - len(want) + 1):
            if all(want[j] in n[i + j] for j in range(len(want))):
                part = line[i:i + len(want)]
                x0 = min(p[1] for p in part)
                y0 = min(p[2] for p in part)
                x1 = max(p[1] + p[3] for p in part)
                y1 = max(p[2] + p[4] for p in part)
                found.append(((x0 + x1) // 2, (y0 + y1) // 2))
    return sorted(found, key=lambda p: (p[1], p[0]))


def find(text):
    """Midden van de bovenste plek waar <tekst> staat, of None."""
    found = find_all(text)
    return found[0] if found else None


def wait_for(text, secs, last=False):
    end = time.time() + secs
    while True:
        found = find_all(text)
        if found or time.time() > end:
            return (found[-1] if last else found[0]) if found else None
        time.sleep(3)


def click(x, y):
    w, h = size
    ax, ay = int(x * 32767 / (w - 1)), int(y * 32767 / (h - 1))
    move = [{"type": "abs", "data": {"axis": "x", "value": ax}}, {"type": "abs", "data": {"axis": "y", "value": ay}}]
    qmp.cmd("input-send-event", events=move)
    time.sleep(0.2)
    for down in (True, False):
        qmp.cmd("input-send-event", events=[{"type": "btn", "data": {"down": down, "button": "left"}}])
        time.sleep(0.1)
    # Muis daarna weg (bovenaan in het midden): zolang de muis op een melding staat, blijft die staan.
    time.sleep(0.3)
    away = [{"type": "abs", "data": {"axis": "x", "value": 16384}}, {"type": "abs", "data": {"axis": "y", "value": 200}}]
    qmp.cmd("input-send-event", events=away)


SHIFTED = {'_': 'minus', ':': 'semicolon', '|': 'backslash', '>': 'dot', '<': 'comma', '&': '7', '"': 'apostrophe',
           '~': 'grave_accent', '*': '8', '(': '9', ')': '0', '+': 'equal', '@': '2', '$': '4', '!': '1', '?': 'slash',
           '{': 'bracket_left', '}': 'bracket_right', '#': '3', '%': '5', '^': '6'}
PLAIN = {' ': 'spc', '-': 'minus', '.': 'dot', '/': 'slash', '=': 'equal', ',': 'comma', '\n': 'ret',
         "'": 'apostrophe', ';': 'semicolon', '\\': 'backslash', '`': 'grave_accent', '[': 'bracket_left',
         ']': 'bracket_right', '\t': 'tab'}


def keys(names):
    qmp.cmd("send-key", keys=[{"type": "qcode", "data": k} for k in names])
    time.sleep(0.08)


def type_text(text):
    for ch in text:
        if ch in PLAIN:
            keys([PLAIN[ch]])
        elif ch in SHIFTED:
            keys(["shift", SHIFTED[ch]])
        elif ch.isupper():
            keys(["shift", ch.lower()])
        else:
            keys([ch])


def fail(why):
    log(f"FOUT bij stap {step_no}: {why}")
    try:
        screenshot(os.path.join(OUT, f"FOUT-{step_no:02d}.png"))
    finally:
        stop()
    sys.exit(1)


def run(line):
    if line.startswith("typ "):
        type_text(line[4:].replace("\\n", "\n"))
        return
    parts = shlex.split(line)
    cmd, rest = parts[0], parts[1:]
    if cmd == "start":
        start(rest[0])
    elif cmd == "stop":
        stop()
    elif cmd == "wacht":
        time.sleep(float(rest[0]))
    elif cmd == "foto":
        screenshot(os.path.join(OUT, f"{step_no:02d}-{rest[0]}.png"))
    elif cmd == "zoek":
        if not wait_for(rest[0], float(rest[1]) if len(rest) > 1 else 60):
            fail(f"'{rest[0]}' niet gezien")
    elif cmd == "klik":
        pos = wait_for(rest[0], float(rest[1]) if len(rest) > 1 else 60)
        if not pos:
            fail(f"'{rest[0]}' niet gezien")
        dx, dy = (int(rest[2]), int(rest[3])) if len(rest) > 3 else (0, 0)
        click(pos[0] + dx, pos[1] + dy)
    elif cmd == "klik-laatste":
        pos = wait_for(rest[0], float(rest[1]) if len(rest) > 1 else 60, last=True)
        if not pos:
            fail(f"'{rest[0]}' niet gezien")
        click(*pos)
    elif cmd == "klik-tot":
        end = time.time() + (float(rest[2]) if len(rest) > 2 else 90)
        while not find(rest[1]):
            if time.time() > end:
                fail(f"na klikken op '{rest[0]}' verscheen '{rest[1]}' niet")
            pos = find(rest[0])
            if pos:
                click(*pos)
            time.sleep(5)
    elif cmd == "klikxy":
        click(int(rest[0]), int(rest[1]))
    elif cmd == "toets":
        keys(rest[0].split("-"))
    else:
        fail(f"onbekende stap '{cmd}'")


def main():
    global step_no
    with open(STEPS, encoding="utf-8") as f:
        lines = [l.strip() for l in f if l.strip() and not l.strip().startswith("#")]
    for line in lines:
        step_no += 1
        log(f"stap {step_no}: {line}")
        if line.startswith("als "):
            cond, action = line[4:].split("::", 1)
            c = shlex.split(cond)
            if wait_for(c[0], float(c[1])):
                run(action.strip())
            else:
                log("  (niet nodig)")
        else:
            run(line)
    if qemu:
        stop()
    log("alle stappen gelukt")


if __name__ == "__main__":
    main()
