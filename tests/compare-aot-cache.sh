#!/usr/bin/env bash
# Exercise the Linux CLI cache across processes using a single Java archive.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'chmod u+w "$work/xdg/unjw/aot" 2>/dev/null || true; rm -rf "$work"' EXIT
export TMPDIR="$work/tmp" XDG_CACHE_HOME="$work/xdg"
mkdir -p "$TMPDIR" "$XDG_CACHE_HOME/unjw/aot"
chmod 500 "$XDG_CACHE_HOME/unjw/aot"
fallback="$TMPDIR/unjw-aot-$(id -u)"

# Keep repeated cold compilations small. Method-handle linkage is covered
# separately in compare-runtime.sh.
javac --release 11 -d "$work/classes" tests/fixtures/LiteralHashInternProbe.java
jar cfe "$work/app.jar" LiteralHashInternProbe -C "$work/classes" .
java -jar "$work/app.jar" >"$work/reference"
"$cli" wasm "$work/app.jar" -o "$work/app.wasm"

compare() {
    local defaults=()
    if [[ $1 == --config ]]; then defaults=(--); fi
    "$cli" run "${defaults[@]}" --allow-dir "" "$@" -- >"$work/actual"
    diff -u "$work/reference" "$work/actual"
}

compare --no-aot-cache "$work/app.wasm"
test ! -e "$fallback"
compare "$work/app.jar"
files=("$fallback"/*.cwasm)
test "${#files[@]}" -eq 1
entry=$(stat -c '%i %s %y' "${files[0]}")
compare "$work/app.wasm"
compare "$work/app.jar"
after=("$fallback"/*.cwasm)
test "${#after[@]}" -eq 1
test "$entry" = "$(stat -c '%i %s %y' "${files[0]}")"
test -z "$(ls -A "$XDG_CACHE_HOME/unjw/aot")"

"$cli" wasm --with-aot-cache "$work/app.jar" -o "$work/app.wasm" >"$work/fallback"
grep -Fxq "AOT cache ${files[0]}" "$work/fallback"

printf '{"run": {"args": ["--aot-cache-dir","%s"]}}\n' "$work/off" >"$work/unjw.config.json"
compare --config "$work/unjw.config.json" "$work/app.wasm"
test -f "$work/off/${files[0]##*/}"
# An entry with write permission must stay untouched. Ordinary execution
# can compile in memory, while an explicit persistence request must fail.
cached="$work/off/${files[0]##*/}"
test "$(stat -c %a "$cached")" = 400
"$cli" wasm --with-aot-cache --aot-cache-dir "$work/off" "$work/app.jar" -o "$work/app.wasm" >"$work/reused"
grep -q '^AOT reused ' "$work/reused"
grep -Fxq "AOT cache $cached" "$work/reused"
chmod 600 "$cached"
before=$(stat -c '%i %s %y %a' "$cached")
compare --config "$work/unjw.config.json" "$work/app.wasm"
if "$cli" wasm --with-aot-cache --aot-cache-dir "$work/off" "$work/app.jar" -o "$work/app.wasm" >"$work/error" 2>&1; then
    echo 'unexpectedly accepted writable cache entry' >&2
    exit 1
fi
grep -q 'unable to persist AOT cache' "$work/error"
test "$before" = "$(stat -c '%i %s %y %a' "$cached")"
echo 'PASS Linux AOT cache'
