"""Native mouse/wheel probe, ONLY for a disposable GitHub Windows test runner."""
import ctypes
from ctypes import wintypes
import json
import os
import sys
import time

assert sys.platform == 'win32'
assert os.environ.get('GITHUB_ACTIONS') == 'true'
assert os.environ.get('GITHUB_REPOSITORY') == 'MrAdo88/ArnetOs-E-commerce-edition'
probe = json.loads(sys.stdin.read(4096))
assert probe['action'] in ('click', 'wheel')
assert int(probe['pid']) > 0
assert 0 <= probe['x'] < probe['cssWidth'] and 0 <= probe['y'] < probe['cssHeight']
user = ctypes.windll.user32
user.SetProcessDPIAware()
user.GetForegroundWindow.restype = wintypes.HWND
user.IsWindowVisible.argtypes = [wintypes.HWND]
user.GetWindowTextW.argtypes = [wintypes.HWND, wintypes.LPWSTR, ctypes.c_int]
user.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.DWORD)]
user.GetClientRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
user.ClientToScreen.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.POINT)]
user.SetForegroundWindow.argtypes = [wintypes.HWND]
user.mouse_event.argtypes = [wintypes.DWORD, wintypes.DWORD, wintypes.DWORD, wintypes.DWORD, ctypes.c_size_t]
matches = []
enum_type = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

@enum_type
def collect(window, _):
    owner = wintypes.DWORD()
    user.GetWindowThreadProcessId(window, ctypes.byref(owner))
    title = ctypes.create_unicode_buffer(256)
    user.GetWindowTextW(window, title, len(title))
    if owner.value == int(probe['pid']) and user.IsWindowVisible(window) and title.value == 'ARNET Command Center':
        matches.append(window)
    return True

user.EnumWindows(collect, 0)
assert len(matches) == 1, 'native acceptance window must be unique'
window = matches[0]
user.SetForegroundWindow(window)
time.sleep(0.2)
assert user.GetForegroundWindow() == window, 'native window did not receive foreground focus'
rect = wintypes.RECT()
assert user.GetClientRect(window, ctypes.byref(rect))
point = wintypes.POINT(
    round(probe['x'] * (rect.right - rect.left) / probe['cssWidth']),
    round(probe['y'] * (rect.bottom - rect.top) / probe['cssHeight']),
)
assert user.ClientToScreen(window, ctypes.byref(point))
assert user.SetCursorPos(point.x, point.y)
time.sleep(0.1)
if probe['action'] == 'click':
    user.mouse_event(0x0002, 0, 0, 0, 0)
    user.mouse_event(0x0004, 0, 0, 0, 0)
else:
    user.mouse_event(0x0800, 0, 0, ctypes.c_uint32(-600).value, 0)
print(json.dumps({'action': probe['action'], 'pid': probe['pid'], 'nativeWindow': int(window), 'screenX': point.x, 'screenY': point.y}))
