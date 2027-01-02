#!/usr/bin/env bash
# Compare outputs and heap use with a fresh Wasm instance for each case.
set -euo pipefail
cd "$(dirname "$0")/.."
runtime=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
if (( $# == 0 )); then set -- "$runtime"; fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
mkdir "$work/classes"
javac -Xlint:-options --release 8 -d "$work/classes" tests/fixtures/AllocationLifetimeMeasure.java
jar cfe "$work/app.jar" AllocationLifetimeMeasure -C "$work/classes" .
compilers=("$@")
for i in "${!compilers[@]}"; do
    "${compilers[i]}" wasm --java-version "$version" "$work/app.jar" -o "$work/$i.wasm"
done
# Keep the default output usable on systems without GNU time.
measure_rss=${UNJW_MEASURE_RSS:-0}
if [[ $measure_rss == 1 ]]; then
    for i in "${!compilers[@]}"; do
        "$runtime" run "$work/$i.wasm" -- 0 0 >/dev/null
    done
fi
printf 'compiler\tcount\tmask\tchecksum\tcollections\theap delta (B)'
if [[ $measure_rss == 1 ]]; then printf '\tpeak RSS (KiB)'; fi
printf '\n'
while read -r count mask; do
    "$java" -jar "$work/app.jar" "$count" "$mask" >"$work/ref"
    read -r checksum <"$work/ref"
    for i in "${!compilers[@]}"; do
        command=("$runtime" run "$work/$i.wasm" -- "$count" "$mask")
        if [[ $measure_rss == 1 ]]; then
            command=(/usr/bin/time -f %M -o "$work/rss" "${command[@]}")
        fi
        "${command[@]}" >"$work/result"
        mapfile -t result <"$work/result"
        if [[ ${#result[@]} != 3 || ${result[0]} != "$checksum" ]]; then
            cat "$work/result" >&2
            exit 1
        fi
        printf '%s\t%s\t%s\t%s\t%s\t%s' "${compilers[i]}" "$count" "$mask" "${result[@]}"
        if [[ $measure_rss == 1 ]]; then printf '\t%s' "$(<"$work/rss")"; fi
        printf '\n'
    done
done <<'CASES'
0 0
512 0
512 127
1024 0
1024 127
262144 127
2 -1
32 -1
1024 -1
CASES
