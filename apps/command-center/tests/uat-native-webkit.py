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
TITLE = f"UAT native Finance factuurcontrole {os.environ.get('GITHUB_RUN_ID', 'local')}"
WORK_ID = None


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
    try:
        wire("POST", route(f"element/{quote(eid)}/click"), {})
    except Exception as exc:
        raise AssertionError(f"Native WebDriver click failed at {xpath!r}: {exc}") from exc
    return eid


def enter(xpath, value):
    eid = find(xpath)
    try:
        wire("POST", route(f"element/{quote(eid)}/value"), {"text": value, "value": list(value)})
    except Exception as exc:
        # Do not log entered values: they may contain user data or credentials.
        raise AssertionError(f"Native WebDriver send-keys failed at {xpath!r}: {exc}") from exc


def screenshot(name):
    data = wire("GET", route("screenshot"), timeout=30)
    if not isinstance(data, str) or len(data) < 200:
        raise RuntimeError("Native WebDriver screenshot did not return image data")
    image = base64.b64decode(data, validate=True)
    if not image.startswith(b"\x89PNG\r\n\x1a\n"):
        raise RuntimeError("Native WebDriver screenshot was not a PNG")
    (EVIDENCE / f"{name}.png").write_bytes(image)


def verify_runtime():
    return RUNTIME.exists() and RUNTIME.stat().st_size > 5 and json.loads(RUNTIME.read_text()).get("version", "").startswith("app ")


def native_read(command, args=None):
    """Use actual native Tauri IPC only for read-only assertions, never actions."""
    if command not in ("work_list", "work_steps", "runtime_status"):
        raise ValueError(f"UAT forbids native mutation call: {command}")
    key = f"arnet_uat_read_{time.monotonic_ns()}"
    script = (
        "window.__arnetUatReads = window.__arnetUatReads || {};"
        f"const key = {json.dumps(key)};"
        "window.__arnetUatReads[key] = {done:false};"
        f"window.__TAURI_INTERNALS__.invoke({json.dumps(command)}, {json.dumps(args or {})})"
        ".then(value => {window.__arnetUatReads[key] = {done:true,value};})"
        ".catch(error => {window.__arnetUatReads[key] = {done:true,error:String(error)};});"
        "return true;"
    )
    execute(script)

    def done():
        state = execute(f"return window.__arnetUatReads[{json.dumps(key)}] || null;")
        return state if isinstance(state, dict) and state.get("done") else None

    try:
        state = wait_for(f"native read {command}", done, 20)
    finally:
        execute(f"delete window.__arnetUatReads[{json.dumps(key)}];")
    if "error" in state:
        raise AssertionError(f"Native {command} error: {state['error']}")
    return state["value"]


def work_item():
    if WORK_ID is None:
        raise AssertionError("Missing captured native work item ID")
    return next((item for item in native_read("work_list") if item["id"] == WORK_ID), None)


def runtime_paused():
    rt = json.loads(RUNTIME.read_text()) if RUNTIME.is_file() else {}
    status = native_read("runtime_status")
    return rt.get("paused") is True and status.get("alive") is True and (status.get("status") or {}).get("paused") is True


def case(name, test):
    row = {"scenario": name, "status": "FAIL", "error": None, "screenshot": None}
    try:
        test()
        # Screenshot is mandatory PASS evidence; a WebDriver screenshot failure
        # must never silently turn a failed evidence capture into green CI.
        screenshot(name)
        row["screenshot"] = f"{name}.png"
        row["status"] = "PASS"
        print(f"PASS {name}", flush=True)
    except Exception as exc:
        row["error"] = f"{exc}\n{traceback.format_exc()}"[-2400:]
        print(f"FAIL {name}: {exc}", flush=True)
        try:
            screenshot(name)
            row["screenshot"] = f"{name}.png"
        except Exception as shot_exc:
            print(f"Failure screenshot unavailable for {name}: {shot_exc}", flush=True)
    finally:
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
    wait_for("runtime and Tauri IPC emergency stop acknowledged", runtime_paused, 35)
    (EVIDENCE / "native-runtime.json").write_text(json.dumps({
        "version": rt.get("version"),
        "heartbeat_present": True,
        "last_error": rt.get("last_error"),
        "paused": True,
    }, indent=2))


def select_finance_agent():
    """Select the finance option with native WebDriver keyboard input."""
    selector = "Array.from(document.querySelectorAll('select')).find(e => e.getAttribute('aria-label') === 'Agent voor werkstroom')"
    options = execute(f"return Array.from(({selector}).options).map(e => e.value);")
    initial = execute(f"return ({selector}).selectedIndex;")
    assert isinstance(options, list) and "finance" in options, f"Finance option missing: {options!r}"
    index = options.index("finance")
    assert isinstance(initial, int) and initial >= 0, f"Unexpected select index: {initial!r}"
    target = find("//select[@aria-label='Agent voor werkstroom']")
    click("//select[@aria-label='Agent voor werkstroom']")
    direction = "\ue015" if index >= initial else "\ue013"  # WebDriver ARROW_DOWN / ARROW_UP
    keys = direction * abs(index - initial) + "\ue007"  # ENTER closes native combo
    wire("POST", route(f"element/{quote(target)}/value"), {"text": keys, "value": list(keys)})
    wait_for("Finance chosen using native WebDriver keyboard input",
             lambda: execute(f"return ({selector}).value === 'finance';"), 15)


def create_cancel_native_workflow():
    global WORK_ID
    click("//nav[@aria-label='Hoofdmenu']//button[.//span[normalize-space(.)='AI Workspace']]")
    wait_for("Agents submenu", lambda: execute("return Array.from(document.querySelectorAll('nav button')).some(b => b.textContent.trim() === 'Agents');"), 20)
    click("//nav[@aria-label='Hoofdmenu']//button[.//span[normalize-space(.)='Agents']]")
    try:
        wait_for("native Agents workflow form", lambda: execute("return Array.from(document.querySelectorAll('select')).some(e => e.getAttribute('aria-label') === 'Agent voor werkstroom');"), 35)
    except AssertionError as exc:
        visible = execute("return document.body ? document.body.innerText.slice(0, 1200) : '';")
        raise AssertionError(f"{exc}. Visible native UI text: {visible!r}") from exc

    assert not any(w["title"] == TITLE for w in native_read("work_list")), "UAT test title already exists"
    wait_for("runtime paused before native work creation", runtime_paused, 35)
    select_finance_agent()
    enter("//input[@aria-label='Titel werkstroom']", TITLE)
    enter("//textarea[@aria-label='Omschrijving werkstroom']", "Lees lokale gegevens; test mag geen AI of externe netwerkacties starten")
    click("//button[normalize-space(.)='Werkstroom starten']")
    wait_for("native IPC work created", lambda: text_contains("staat in de wachtrij bij Finance"), 35)
    created = wait_for("exact Finance work item stored through real Rust IPC",
                       lambda: next((w for w in native_read("work_list") if w["title"] == TITLE), None), 35)
    WORK_ID = created["id"]
    assert created["agent_id"] == "finance", f"Native item {WORK_ID} assigned to {created['agent_id']!r}, not finance"
    assert created["state"] == "QUEUED", f"New work item {WORK_ID} is {created['state']!r}"
    assert created["steps_used"] == 0 and native_read("work_steps", {"id": WORK_ID}) == [], "Unapproved step already ran"
    find(f"//tr[.//button[normalize-space(.)='{TITLE}']]")

    # The persistent emergency stop must block this exact work item, even
    # when the user explicitly clicks "Nu uitvoeren".
    click("//button[normalize-space(.)='Nu uitvoeren']")
    wait_for("native workRunNow processed 0 work items",
             lambda: execute("return Array.from(document.querySelectorAll('[role=status]')).some(e => e.textContent.includes('0 werkstroom/-stromen bewerkt.'));"), 35)
    assert runtime_paused(), "Native runtime emergency stop unexpectedly inactive after Run Now"
    item = work_item()
    assert item is not None and item["agent_id"] == "finance" and item["state"] == "QUEUED", f"Stopped item changed unexpectedly: {item!r}"
    assert item["steps_used"] == 0 and native_read("work_steps", {"id": WORK_ID}) == [], f"Stopped item {WORK_ID} executed steps"
    # Cancel precisely this row, not an arbitrary "Annuleren" button.
    click(f"//tr[.//button[normalize-space(.)='{TITLE}']]//button[normalize-space(.)='Annuleren']")
    cancelled = wait_for("exact work item cancelled via real Rust IPC",
                         lambda: (w if (w := work_item()) and w["state"] == "CANCELLED" else None), 35)
    assert cancelled["id"] == WORK_ID and cancelled["agent_id"] == "finance"
    steps = native_read("work_steps", {"id": WORK_ID})
    assert len(steps) == 1 and steps[0]["kind"] == "notitie" and not steps[0].get("tool"), f"Unexpected execution steps: {steps!r}"
    find(f"//tr[.//button[normalize-space(.)='{TITLE}']]//span[normalize-space(.)='Geannuleerd']")


def persistence_on_webview_reload():
    # Reload the native WebView; require the identical work item ID and status
    # from Rust/SQLite, not generic text from another task in the UI.
    wire("POST", route("refresh"), {})
    wait_for("dashboard after reload", lambda: text_contains("AI Agent Status"), 35)
    click("//nav[@aria-label='Hoofdmenu']//button[.//span[normalize-space(.)='AI Workspace']]")
    wait_for("Agents submenu after reload", lambda: execute("return Array.from(document.querySelectorAll('nav button')).some(b => b.textContent.trim() === 'Agents');"), 20)
    click("//nav[@aria-label='Hoofdmenu']//button[.//span[normalize-space(.)='Agents']]")
    find(f"//tr[.//button[normalize-space(.)='{TITLE}']]//span[normalize-space(.)='Geannuleerd']")
    persisted = wait_for("exact native work item persisted as CANCELLED",
                         lambda: (w if (w := work_item()) and w["state"] == "CANCELLED" else None), 35)
    assert persisted["id"] == WORK_ID and persisted["agent_id"] == "finance" and persisted["title"] == TITLE
    steps = native_read("work_steps", {"id": WORK_ID})
    assert len(steps) == 1 and steps[0]["kind"] == "notitie" and not steps[0].get("tool"), f"Work executed after reload: {steps!r}"
    assert runtime_paused(), "Native persisted emergency stop inactive after reload"
    assert text_contains("Noodstop actief"), "Emergency stop banner disappeared after reload"

def open_practice_desktop():
    wait_for("installed ARNET window", lambda: text_contains("Welkom bij ARNET") or text_contains("Learning Studio") or text_contains("Mijn Werk"), 60)
    assert execute("return typeof window.__TAURI_INTERNALS__?.invoke === 'function'")
    # Settings load asynchronously: do not inspect the wizard before hydration.
    # Otherwise the test may navigate while onboarding is still mounting.
    wait_for("onboarding or hydrated dashboard", lambda: execute(
        "return Boolean(document.querySelector('section.onboarding[role=dialog]')) || "
        "Array.from(document.querySelectorAll('main .content h2')).some(h => h.textContent.trim() === 'Systeemstatus')"), 60)
    if execute("return Boolean(document.querySelector('section.onboarding[role=dialog]'))"):
        click("//section[contains(@class,'onboarding') and @role='dialog']//button[normalize-space(.)='Overslaan']")
        wait_for("onboarding closed and dashboard visible", lambda: execute(
            "return !document.querySelector('section.onboarding[role=dialog]') && "
            "Array.from(document.querySelectorAll('main .content h2')).some(h => h.textContent.trim() === 'Systeemstatus')"), 35)
    wait_for("emergency stop banner", lambda: text_contains("Noodstop actief"))


def practice_session():
    click("//button[starts-with(@aria-label,'Zoeken in ARNET')]")
    enter("//input[@role='combobox']", "Learning Studio")
    # Native WebKit may not dispatch a reliable click on an <li> option.
    # Use the palette's documented keyboard activation and assert the exact target.
    wait_for("Learning Studio search result selected", lambda: execute(
        "return document.querySelector('[role=option][aria-selected=true]')?.id === 'palette-p-learning'"), 15)
    enter("//input[@role='combobox']", "\ue007")  # WebDriver ENTER
    try:
        wait_for("Learning Studio page after palette navigation", lambda: execute(
            "return Array.from(document.querySelectorAll('h1')).some(h => h.textContent.trim() === 'Learning Studio')"), 20)
    except AssertionError as exc:
        visible = execute("return document.body ? document.body.innerText.slice(0, 1500) : '';")
        raise AssertionError(f"{exc}. Native UI after search: {visible!r}") from exc
    click("//button[@role='tab' and normalize-space(.)='Algemene kennis']")
    # WebKitGTK does not consistently allow send-keys on an unfocused select.
    # Click the real select first; then send ArrowDown to its active element.
    # Keep the selection as a native WebDriver interaction (not JS mutation).
    category_xpath = "//select[@aria-label='Oefencategorie' and not(@disabled)]"
    try:
        click(category_xpath)
        focused = wire("GET", route("element/active"))
        assert isinstance(focused, dict) and ELEMENT in focused, f"No focused element: {focused!r}"
        wire("POST", route(f"element/{quote(focused[ELEMENT])}/value"),
             {"text": "\ue015", "value": ["\ue015"]})
        wait_for("Rekenen selected in native UI", lambda: execute(
            "return document.querySelector('select[aria-label=Oefencategorie]')?.value === 'rekenen'"), 10)
    except Exception as exc:
        state = execute("return JSON.stringify({active:document.activeElement?.outerHTML?.slice(0,400), "
                        "category:document.querySelector('select[aria-label=Oefencategorie]')?.outerHTML?.slice(0,500)})")
        raise AssertionError(f"Native category selection failed: {exc}. DOM: {state}") from exc
    wait_for("three math questions", lambda: text_contains("3 vragen beschikbaar"))
    click("//button[normalize-space(.)='Start oefenen']")
    answers = ["Antwoord 1: 0 en 1", "Antwoord 2: Eén honderdste", "Antwoord 3: De teller"]
    for index, answer in enumerate(answers, 1):
        click(f"//button[@aria-label='{answer}']")
        wait_for("feedback and progress", lambda: text_contains("Goed gedaan!") and text_contains(f"Voortgang: {index}/3"))
        label = "Bekijk resultaat" if index == 3 else "Volgende vraag"
        result_xpath = f"//button[normalize-space(.)='{label}']"
        if index == 3:
            # WebKitGTK can report element-not-interactable for the last button
            # even when it is visible. Activate it with a real WebDriver Enter key.
            focused = execute("const b=document.evaluate(" + json.dumps(result_xpath) +
                              ",document,null,XPathResult.FIRST_ORDERED_NODE_TYPE,null).singleNodeValue;"
                              "if(!b || b.disabled) return false;"
                              "b.scrollIntoView({block:'center'});b.focus();return document.activeElement===b;")
            assert focused, "Result button missing, disabled or not focusable"
            active = wire("GET", route("element/active"))
            assert isinstance(active, dict) and ELEMENT in active, f"No focused result button: {active!r}"
            wire("POST", route(f"element/{quote(active[ELEMENT])}/value"),
                 {"text": "\ue007", "value": ["\ue007"]})
        else:
            click(result_xpath)
    wait_for("complete score", lambda: text_contains("Je score: 3 van 3 (100%)"))
    screenshot("practice-score")
    click("//button[normalize-space(.)='Opnieuw oefenen']")
    wait_for("fresh practice", lambda: text_contains("Goed: 0") and text_contains("Voortgang: 0/3"))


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
    case("01-native-webkit-window", open_practice_desktop if os.environ.get("ARNET_UAT_SCENARIO") == "practice" else confirm_real_native_window)
    if RESULTS[-1]["status"] == "PASS" and os.environ.get("ARNET_UAT_SCENARIO") == "practice":
        case("02-native-practice-score-reset", practice_session)
    elif RESULTS[-1]["status"] == "PASS":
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
        "commit": os.environ.get("ARNET_UAT_HEAD", os.environ.get("GITHUB_SHA", "local")),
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

expected = 2 if os.environ.get("ARNET_UAT_SCENARIO") == "practice" else 3
if len(RESULTS) != expected or any(row["status"] != "PASS" for row in RESULTS):
    raise SystemExit(1)
