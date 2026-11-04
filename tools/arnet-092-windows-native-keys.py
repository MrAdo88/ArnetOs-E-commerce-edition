"""Only native Win32 keyboard events for a disposable ARNET 0.9.2 Windows runner."""
import ctypes
from ctypes import wintypes
import json
import os
import sys
import time

assert sys.platform == "win32"
assert os.environ.get("GITHUB_ACTIONS") == "true"
assert os.environ.get("GITHUB_REPOSITORY") == "MrAdo88/ArnetOs-E-commerce-edition"
probe = json.loads(sys.stdin.read(4096))
assert set(probe) == {"action", "pid"}
assert probe["action"] in {"ctrl_k", "escape", "type_agents", "enter"}
pid = int(probe["pid"])
assert pid > 0

user = ctypes.windll.user32
user.SetProcessDPIAware()
user.GetForegroundWindow.restype = wintypes.HWND
user.IsWindowVisible.argtypes = [wintypes.HWND]
user.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
user.GetWindowTextW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
user.SetForegroundWindow.argtypes = [wintypes.HWND]
user.keybd_event.argtypes = [wintypes.BYTE, wintypes.BYTE, wintypes.DWORD, ctypes.c_size_t]
user.VkKeyScanW.argtypes = [wintypes.WCHAR]
user.VkKeyScanW.restype = ctypes.c_short
matches = []
callback = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)


@callback
def collect(window, _):
    owner = wintypes.DWORD()
    user.GetWindowThreadProcessId(window, ctypes.byref(owner))
    title = ctypes.create_unicode_buffer(256)
    user.GetWindowTextW(window, title, len(title))
    if owner.value == pid and user.IsWindowVisible(window) and title.value == "ARNET Command Center":
        matches.append(window)
    return True


user.EnumWindows(collect, 0)
assert len(matches) == 1, "Need exactly one visible ARNET app window owned by the tested process"
window = matches[0]
assert user.SetForegroundWindow(window), "Win32 cannot focus the actual native app window"
time.sleep(0.15)
assert user.GetForegroundWindow() == window, "The actual ARNET window did not receive foreground focus"

KEYUP = 0x0002
CONTROL = 0x11
SHIFT = 0x10
ESCAPE = 0x1B
ENTER = 0x0D


def key(vk, down):
    user.keybd_event(vk, 0, 0 if down else KEYUP, 0)
    time.sleep(0.035)


def press(vk):
    key(vk, True)
    key(vk, False)


action = probe["action"]
if action == "ctrl_k":
    key(CONTROL, True)
    press(ord("K"))
    key(CONTROL, False)
elif action == "escape":
    press(ESCAPE)
elif action == "enter":
    press(ENTER)
else:
    for ch in "Agents":
        combo = user.VkKeyScanW(ch)
        assert combo != -1, "Character cannot be typed on this keyboard"
        vk = combo & 0xFF
        shift = bool((combo >> 8) & 1)
        ctrl = bool((combo >> 8) & 2)
        alt = bool((combo >> 8) & 4)
        assert not ctrl and not alt, "Unexpected unsafe keyboard layout"
        if shift:
            key(SHIFT, True)
        press(vk)
        if shift:
            key(SHIFT, False)

print(json.dumps({"action": action, "pid": pid, "nativeWindow": int(window)}))
