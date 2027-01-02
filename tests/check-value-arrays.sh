#!/usr/bin/env bash
# Check both the allocation decisions and rejection of escaping references.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/classes"
javac --release 8 -Xlint:-options -g -d "$work/classes" \
    tests/fixtures/{ValueArrayProbe,EnumArrayProbe}.java
for name in ValueArrayProbe EnumArrayProbe; do
    jar cfe "$work/$name.jar" "$name" -C "$work/classes" .
    "$cli" wasm --java-version 25 --lifetime-report "$work/$name.json" \
        "$work/$name.jar" -o "$work/$name.wasm"
done
python3 - "$work" <<'PY'
from pathlib import Path
import json
import sys

def reasons(name):
    data = json.loads((Path(sys.argv[1]) / (name + '.json')).read_text())
    return {method['method']: [s['reason'] for s in method['sites'].values()
                               if s['allocated_type'].startswith('[L')]
            for method in data['methods'] if method['class'] == name}

values = reasons('ValueArrayProbe')
local = 'primitive array with local presence mask'
bitmap = 'primitive array with presence bitmap'
normal = 'reference array requires normal storage'
for method in ('integers', 'strings', 'unbox'):
    assert values[method] == [bitmap], (method, values[method])
for method, count in [('fixed', 1), ('narrow', 4), ('wide', 3), ('nullChar', 1)]:
    assert values[method] == [local] * count, (method, values[method])
for method in ('identity', 'expose'):
    assert values[method] == [normal], (method, values[method])

enums = reasons('EnumArrayProbe')
for method in ('scan', 'read'):
    assert enums[method] == ['byte array of enum argument indices'], (method, enums[method])
for method in ('nested', 'unchanged', 'escaped'):
    assert enums[method] == [normal], (method, enums[method])
print('PASS primitive storage, presence masks, enum indices and reference fallbacks')
PY
