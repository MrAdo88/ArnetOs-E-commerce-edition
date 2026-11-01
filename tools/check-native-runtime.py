"""Check the real Linux app PID, including an AppImage launcher parent."""
import datetime
import json
import os
from pathlib import Path
import sys

runtime, launcher, started = Path(sys.argv[1]), int(sys.argv[2]), int(sys.argv[3])
state = json.loads(runtime.read_text())
actual = int(state['pid'])
assert actual > 1 and state['version'].startswith('app '), 'invalid native app identity'
assert state['paused'] and not state['last_error'], 'runtime must be paused and healthy'
assert datetime.datetime.fromisoformat(state['last_tick'].replace('Z', '+00:00')).timestamp() >= started, 'stale heartbeat'
os.kill(actual, 0)
assert Path(os.readlink(f'/proc/{actual}/exe')).name == 'arnet-command-center', 'heartbeat PID is not the native app'
ancestor = actual
lineage = []
while ancestor > 1 and ancestor not in lineage:
    lineage.append(ancestor)
    if ancestor == launcher:
        break
    status = Path(f'/proc/{ancestor}/status').read_text()
    ancestor = int(next(line.split(':', 1)[1].strip() for line in status.splitlines() if line.startswith('PPid:')))
assert launcher in lineage, f'app PID {actual} is not launcher {launcher} or its child: {lineage}'
print(actual)
