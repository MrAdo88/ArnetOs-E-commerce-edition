#!/usr/bin/env python3
"""Native ARNET 0.9.2 Linux UAT through Tauri 2 / WebKitWebDriver.

This is not a Chromium / Vite / mock-backend test. The WebDriver session
starts the installed Tauri binary and talks to its real WebKitGTK UI.

A persistent noodstop is installed before app launch. No task is executed,
no OAuth/paid provider keys are supplied, and no external connections are used.
"""
import base64
import http.client
import json
import os
import pathlib
import socket
import time
import traceback
from datetime import datetime, timezone
from urllib.parse import quote

HOST = "127.0.0.1"
PORT = 4444
BASE = f"http://{HOST}:{PORT}"
EVIDENCE = pathlib.Path(os.environ.get("ARNET_NATIVE_UAT_DIR", "native-uat-evidence")).resolve()
APP = os.environ.get("ARNET_NATIVE_UAT_APPLICATION", "/usr/bin/arnet-command-center")
RUNTIME = pathlib.Path(os.environ.get("ARNET_NATIVE_UAT_RUNTIME", str(pathlib.Path.home() / ".local/share/arnet-os/runtime.json")))
EVIDENCE.mkdir(parents=True, exist_ok=True)
SESSION = None
RESULTS = []
ELEMENT = "element-6066-11e4-a52e-4f735466cecf"


def wire(method, path, value=None, timeout=40):
    client = http.client.HTTPConnection(HOST, PORT, timeout=timeout)
    body = json.dumps(value) if value is not None else None
    try:
        client.request(method, path, body=body, headers={"Content-Type": "application/json"})
        response = client.getresponse()
        data = response.read()
        parsed = json.loads(data.decode("utf-8", "replace")) if data else {}
        if response.status >= 400 or (isinstance(parsed.get("value"), dict) and parsed["value"].get("error")):
            raise RuntimeError(f"WebDriver HTTP {response.status} {parsed.get('value')!r}")
        return parsed.get("value")
    finally:
        client.close()


def route(endpoint):
    if SESSION is None:
        raise RuntimeError("No native WebDriver session")
    return f"/session/{quote(SESSION)}/{endpoint.lstrip('/')}"


def wait_for(label, predicate, seconds=30):
    last = None
    until = time.monotonic() + seconds
    while time.monotonic() < until:
        try:
            result = predicate()
            if result:
                return result
        except Exception as exc:
            last = str(exc)
        time.sleep(0.6)
    raise AssertionError(f"Timed out waiting for {label}. Last error: {last}")


def execute(js):
    return wire("POST", route("execute/sync"), {"script": js, "args": []})


def text_contains(snippet):
    return snippet in str(execute("return document.body ? document.body.innerText : '';"))


def element(xpath):
    answer = wire("POST", route("element"), {"using": "xpath", "value": xpath})
    if not isinstance(answer, dict) or ELEMENT not in answer:
        raise AssertionError(f"Missing WebDriver element for {xpath!r}: {answer!r}")
    return answer[ELEMENT]


def find(xpath):
    return wait_for(xpath, lambda: element(xpath), 30)


def click(xpath):
    eid = find(xpath)
    wire("POST", route(f"element/{quote(eid)}/click"), {})
    return eid


def enter(xpath, value):
    eid = find(xpath)
    wire("POST", route(f"element/{quote(eid)}/value"), {"text": value, "value": list(value)})


def screenshot(name):
    data = wire("GET", route("screenshot"), timeout=30)
    if not isinstance(data, str) or len(data) < 200:
        raise RuntimeError("Native WebDriver screenshot did not return image data")
    (EVIDENCE / f"{name}.png").write_bytes(base64.b64decode(data))


def verify_runtime():
    return RUNTIME.exists() and RUNTIME.stat().st_size > 5 and json.loads(RUNTIME.read_text()).get("version", "").startswith("app ")


def case(name, test):
    row = {"scenario": name, "status": "FAIL", "error": None, "screenshot": None}
    try:
        test()
        row["status"] = "PASS"
        print(f"PASS {name}", flush=True)
    except Exception as exc:
        row["error"] = f"{exc}\n{traceback.format_exc()}"[-2400:]
        print(f"FAIL {name}: {exc}", flush=True)
    finally:
        try:
            screenshot(name)
            row["screenshot"] = f"{name}.png"
        except Exception as exc:
            print(f"Screenshot unavailable for {name}: {exc}", flush=True)
        RESULTS.append(row)


def confirm_real_native_window():
    wait_for("native app home or onboarding", lambda: text_contains("Welkom bij ARNET") or text_contains("AI Agent Status"), 60)
    # No fake backend can satisfy this assertion: real Tauri internals must exist.
    assert execute("return Boolean(window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke);"), "UI is not an actual Tauri WebView"
    # Fresh installations open the welcome wizard. Complete it via a real
    # WebDriver click, before testing normal dashboard and agent controls.
    if execute("return Boolean(document.querySelector('section[role=dialog]'));"):
        click("//section[@role='dialog' and @aria-label='Welkom bij ARNET']//button[normalize-space(.)='Overslaan']")
        wait_for("welcome wizard closed", lambda: not execute("return Boolean(document.querySelector('section[role=dialog]'));"), 35)
    wait_for("real native dashboard content", lambda: text_contains("AI Agent Status"), 35)
    wait_for("noodstop active", lambda: text_contains("Noodstop actief"), 35)
    wait_for("native runtime heartbeat", verify_runtime, 35)
    rt = json.loads(RUNTIME.read_text())
    assert not rt.get("last_error"), f"Native runtime reported error: {rt.get('last_error')}"
    (EVIDENCE / "native-runtime.json").write_text(json.dumps({
        "version": rt.get("version"),
        "heartbeat_present": True,
        "last_error": rt.get("last_error"),
    }, indent=2))


def create_cancel_native_workflow():
    click("//nav[@aria-label='Hoofdmenu']//button[.//span[normalize-space(.)='AI Workspace']]")
    wait_for("Agents submenu", lambda: execute("return Array.from(document.querySelectorAll('nav button')).some(b => b.textContent.trim() === 'Agents');"), 20)
    click("//nav[@aria-label='Hoofdmenu']//button[.//span[normalize-space(.)='Agents']]")
    try:
        wait_for("native Agents workflow form", lambda: execute("return Array.from(document.querySelectorAll('select')).some(e => e.getAttribute('aria-label') === 'Agent voor werkstroom');"), 35)
    except AssertionError as exc:
        visible = execute("return document.body ? document.body.innerText.slice(0, 1200) : '';")
        raise AssertionError(f"{exc}. Visible native UI text: {visible!r}") from exc
    # The default CEO agent is selected in the actual native form; avoid
    # synthetic DOM mutation or WebKit-specific option-click behavior.
    assert execute("return Array.from(document.querySelectorAll('select')).find(e => e.getAttribute('aria-label') === 'Agent voor werkstroom')?.value;") == "ceo", "Native form did not select the default CEO agent"
    enter("//input[@aria-label='Titel werkstroom']", "UAT native factuurcontrole")
    enter("//textarea[@aria-label='Omschrijving werkstroom']", "Lees lokale gegevens; test mag geen echte AI of netwerkacties starten")
    click("//button[normalize-space(.)='Werkstroom starten']")
    wait_for("native IPC work created", lambda: text_contains("staat in de wachtrij bij"), 35)
    wait_for("native work listed", lambda: text_contains("UAT native factuurcontrole"), 25)
    # Since the persistent emergency-stop is active, agent work MUST remain queued.
    click("//button[normalize-space(.)='Nu uitvoeren']")
    time.sleep(2)
    assert text_contains("In de wachtrij") or text_contains("Geblokkeerd"), "Noodstop failed to block work execution"
    click("//button[normalize-space(.)='Annuleren']")
    wait_for("native work cancelled", lambda: text_contains("geannuleerd"), 35)
    wait_for("cancelled work item", lambda: text_contains("Geannuleerd"), 25)


def persistence_on_webview_reload():
    # Reload the installed app's WebView: Rust/SQLite must retain the previous work.
    wire("POST", route("refresh"), {})
    wait_for("dashboard after reload", lambda: text_contains("AI Agent Status"), 35)
    click("//nav[@aria-label='Hoofdmenu']//button[.//span[normalize-space(.)='AI Workspace']]")
    wait_for("Agents submenu after reload", lambda: execute("return Array.from(document.querySelectorAll('nav button')).some(b => b.textContent.trim() === 'Agents');"), 20)
    click("//nav[@aria-label='Hoofdmenu']//button[.//span[normalize-space(.)='Agents']]")
    wait_for("native persisted workflow title", lambda: text_contains("UAT native factuurcontrole"), 35)
    wait_for("native persisted cancellation", lambda: text_contains("Geannuleerd"), 25)
    assert text_contains("Noodstop actief"), "Emergency stop banner disappeared after reload"


try:
    wait_for("native tauri-driver TCP port", lambda: socket.create_connection((HOST, PORT), timeout=2).close() or True, 40)
    assert pathlib.Path(APP).is_file(), f"Installed ARNET binary missing: {APP}"
    # wry is the native WebView, not Chromium. No BiDi/webSocketUrl capabilities.
    created = wire("POST", "/session", {"capabilities": {"alwaysMatch": {
        "browserName": "wry", "tauri:options": {"application": APP, "webviewOptions": {}}
    }}, "desiredCapabilities": {}}, timeout=80)
    if not isinstance(created, dict):
        raise RuntimeError(f"Invalid WebDriver session response: {created!r}")
    SESSION = created.get("sessionId")
    if not SESSION:
        raise RuntimeError(f"No native WebDriver session ID: {created!r}")
    case("01-native-webkit-window", confirm_real_native_window)
    if RESULTS[-1]["status"] == "PASS":
        case("02-native-workflow-stop-cancel", create_cancel_native_workflow)
        if RESULTS[-1]["status"] == "PASS":
            case("03-native-persistence-reload", persistence_on_webview_reload)
finally:
    if SESSION:
        try:
            wire("DELETE", f"/session/{quote(SESSION)}", timeout=15)
        except Exception as exc:
            print("WebDriver session shutdown: " + str(exc), flush=True)
    summary = {
        "tested_at": datetime.now(timezone.utc).isoformat(),
        "commit": os.environ.get("GITHUB_SHA", "local"),
        "driver": "tauri-driver + WebKitWebDriver + installed ARNET Desktop",
        "backend": "native Rust/Tauri with isolated local app database; NOT mock",
        "scenarios": RESULTS,
        "not_run": [
            "Windows and macOS native UI interactions",
            "Real paid AI and Ollama inference",
            "Live OAuth, Gmail, Outlook, Shopify and remote APIs",
            "Real emails, publications, purchases and physical hardware"
        ]
    }
    (EVIDENCE / "summary.json").write_text(json.dumps(summary, indent=2, ensure_ascii=False))
    passed = sum(row["status"] == "PASS" for row in RESULTS)
    print(f"ARNET NATIVE WEBKIT UAT: {passed}/{len(RESULTS)} executed scenarios passed", flush=True)

if len(RESULTS) != 3 or any(row["status"] != "PASS" for row in RESULTS):
    raise SystemExit(1)
