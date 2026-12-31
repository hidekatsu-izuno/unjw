#!/usr/bin/env bash
# Validate allocation decisions, command defaults, and report isolation.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/classes"
cat >"$work/Main.java" <<'JAVA'
public class Main {
    public static void main(String[] args) {
        ScalarPairProbe.main(args);
        ScalarArrayProbe.main(args);
        ArrayDimensionsProbe.main(args);
    }
}
JAVA
javac --release 8 -Xlint:-options -g -d "$work/classes" "$work/Main.java" \
    tests/fixtures/{ScalarPairProbe,ScalarArrayProbe,ArrayDimensionsProbe}.java
jar cfe "$work/app.jar" Main -C "$work/classes" .
cp "$work/app.jar" "$work/input.jar"
printf '{"wasm": {"args": ["--lifetime-report","%s/default.json"]}}\n' "$work" >"$work/unjw.config.json"
"$cli" compile "$work/app.jar" -o "$work/base.wasm"
"$cli" --config "$work/unjw.config.json" compile -- "$work/app.jar" -o "$work/config.wasm"
"$cli" --config "$work/unjw.config.json" compile -- --lifetime-report "$work/cli.json" \
    "$work/app.jar" -o "$work/cli.wasm"
cmp "$work/base.wasm" "$work/cli.wasm"
cmp "$work/base.wasm" "$work/config.wasm"
cmp "$work/default.json" "$work/cli.json"
python3 - "$work/cli.json" <<'PY'
import json, sys
with open(sys.argv[1]) as f:
    report = json.load(f)
assert report["version"] == 1
sites = {(method["class"], method["method"]): method["sites"]
         for method in report["methods"]}
def site(cls, method, kind):
    matches = [(int(pc), entry) for pc, entry in sites[cls, method].items()
               if entry["allocated_type"] == kind]
    assert len(matches) == 1, (method, matches)
    pc, entry = matches[0]
    assert entry["line"] > 0
    if entry["decision"] == "wasm_gc":
        assert entry["reason"] and entry["max_live_objects"] is None
    else:
        assert entry["reason"] is None and entry["last_scalar_use"] > pc
    return entry
def pair(name):
    return site("ScalarPairProbe", name, "ScalarPairProbe$Pair")
for method in ["sum", "getters"]:
    row = pair(method)
    assert row["decision"] == "scalar_object" and row["max_live_objects"] == 0, row
assert pair("withEffects")["decision"] == "wasm_gc"
assert pair("joined")["decision"] == "wasm_gc"
assert pair("sideEffect")["decision"] == "wasm_gc"
row = pair("conditional")
assert row["decision"] == "conditional_object", row
assert row["last_scalar_use"] < row["materialize_at"] <= min(row["reference_uses"])
assert row["fields"] == ["x", "y"] and len(row["reference_uses"]) == 3
assert site("ScalarPairProbe", "refs", "ScalarPairProbe$View")["decision"] == "scalar_object"
assert site("ScalarPairProbe", "onlyText", "ScalarPairProbe$View")["fields"] == ["text"]
assert site("ScalarPairProbe", "nullable", "ScalarPairProbe$View")["fields"] == ["values"]
assert site("ScalarPairProbe", "wide", "ScalarPairProbe$Wide")["decision"] == "scalar_object"
row = site("ScalarArrayProbe", "bytes", "[B")
assert row["decision"] == "scalar_array" and row["indices"] == [0, 1], row
for method in ["dynamic", "computed", "bad"]:
    assert site("ScalarArrayProbe", method, "[I")["decision"] == "wasm_gc"
assert site("ScalarArrayProbe", "computed", "[I")["reason"] == "computed array index"
assert site("ScalarArrayProbe", "bad", "[I")["reason"] == "index outside array bounds"
assert site("ArrayDimensionsProbe", "singleRead", "[J")["decision"] == "guarded_length"
PY
for path in "$work/./app.jar" "$work/cli.wasm" "$work/classes/../missing.wasm"; do
    out="$work/cli.wasm"
    if [[ $path == *missing.wasm ]]; then out="$work/missing.wasm"; fi
    if "$cli" compile "$work/app.jar" -o "$out" --lifetime-report "$path" >"$work/log" 2>&1; then
        echo "conflicting lifetime report accepted" >&2
        exit 1
    fi
    grep -q -- '--lifetime-report must differ' "$work/log"
done
cmp "$work/input.jar" "$work/app.jar"
cmp "$work/base.wasm" "$work/cli.wasm"
test ! -e "$work/missing.wasm"
echo 'PASS lifetime report decisions, config, output isolation and path conflicts'
