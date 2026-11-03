#!/usr/bin/env python3
"""Check a real isolated desktop runtime heartbeat; never invent PASS."""
import json
from pathlib import Path
import sys

if len(sys.argv) != 2:
    raise SystemExit("Usage: arnet-release-heartbeat.py runtime.json")
source = Path(sys.argv[1])
data = json.loads(source.read_text(encoding="utf-8"))
assert isinstance(data.get("pid"), int) and data["pid"] > 0, "Missing real PID"
assert str(data.get("version", "")).startswith("app "), "Not a desktop heartbeat"
assert data.get("paused") is True, "Emergency stop did not pause the runtime"
assert data.get("last_error") is None, "Desktop runtime reports an error"
assert isinstance(data.get("last_tick"), str) and data["last_tick"], "No heartbeat timestamp"
print("PASS: native desktop runtime heartbeat", source)
