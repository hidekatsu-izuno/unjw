#!/usr/bin/env bash
# Run under tools/low-load with JDK 25 on PATH.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
data=src/runtime_cli/archive/message_format/lists.tsv
java tools/MessageListPatterns.java > "$work/patterns"
diff -u "$data" "$work/patterns"
mapfile -t tags < <(cut -f1 "$data" | tr ' ' '\n')
javac --release 25 -d "$work/classes" tests/fixtures/MessageListProbe.java
jar cfe "$work/msg.jar" MessageListProbe -C "$work/classes" .
java -jar "$work/msg.jar" "${tags[@]}" > "$work/expected"
cli=target/debug/unjw
"$cli" wasm --java-version 25 "$work/msg.jar" -o "$work/app.wasm"
"$cli" run "$work/app.wasm" -- "${tags[@]}" > "$work/out"
diff -u "$work/expected" "$work/out"
echo "PASS MessageFormat lists (${#tags[@]} locale tags, Java 25)"
