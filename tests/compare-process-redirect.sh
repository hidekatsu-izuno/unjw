#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/ref" "$work/out" "$work/bin"
printf '%s\n' '#!/bin/sh' 'printf OUT' 'printf ERR >&2' > "$work/bin/emit"
chmod +x "$work/bin/emit"
javac --release 8 -Xlint:-options -d "$work" tests/fixtures/ProcessRedirectProbe.java
javac --release 11 -d "$work" tests/fixtures/ProcessDiscardProbe.java
opts=(--allow-dir "$work/out::." --allow-process "cat=$(type -P cat)" --allow-process "emit=$work/bin/emit")
if (( $# == 0 )); then set -- 8 25; fi
for release in "$@"; do
    for main in ProcessRedirectProbe ProcessDiscardProbe; do
        if [[ $release == 8 && $main == ProcessDiscardProbe ]]; then continue; fi
        jar cfe "$work/app.jar" "$main" -C "$work" "$main.class"
        for dir in ref out; do
            printf 'abc\n' > "$work/$dir/input"
            printf 'longer than expected' > "$work/$dir/output"
        done
        (cd "$work/ref" && PATH="$work/bin:$PATH" timeout 20s java -jar "$work/app.jar") > "$work/ref.log"
        target/debug/unjw wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
        timeout 180s target/debug/unjw run "${opts[@]}" "$work/app.wasm" > "$work/out.log"
        diff -u "$work/ref.log" "$work/out.log"
        diff -ru "$work/ref" "$work/out"
        if [[ $main == ProcessRedirectProbe ]]; then
            target/debug/unjw run "${opts[@]}" "$work/app.wasm" -- ../outside | grep -Fx denied
            test ! -e "$work/outside"
        fi
        echo "PASS $main (Java $release)"
    done
done
