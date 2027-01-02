#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/ref" "$work/out" "$work/bin"
printf '%s\n' '#!/bin/sh' 'printf OUT' 'printf ERR >&2' > "$work/bin/emit"
chmod +x "$work/bin/emit"
# A buffered intermediate stream would stall before this file reached the sink.
python3 -c 'import sys; sys.stdout.buffer.write(b"abXYZ0123456789\n" * 65536)' > "$work/ref/data"
cp "$work/ref/data" "$work/out/data"
javac --release 11 -d "$work" tests/fixtures/ProcessPipelineProbe.java
jar cfe "$work/app.jar" ProcessPipelineProbe -C "$work" ProcessPipelineProbe.class
(cd "$work/ref" && PATH="$work/bin:$PATH" timeout 30s java -jar "$work/app.jar") > "$work/expected"
if (( $# == 0 )); then set -- 25 11; fi
for release in "$@"; do
    target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    timeout 180s target/debug/unjw run --allow-dir "$work/out::." --allow-process "cat=$(type -P cat)" \
        --allow-process "tr=$(type -P tr)" --allow-process "emit=$work/bin/emit" "$work/app.wasm" > "$work/actual" || { cat "$work/actual"; exit 1; }
    diff -u "$work/expected" "$work/actual"
    cmp "$work/ref/result" "$work/out/result"
    echo "PASS ProcessBuilder.startPipeline (Java $release)"
done
