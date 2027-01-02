#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
ref=${UNJW_REFERENCE_JAVA:-java}
version=$("$ref" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {sub(/^1\./, "", $3); print $3}')
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
javac -Xlint:-options --release "$version" -d "$dir" tests/fixtures/EmptyCloseProbe.java
jar cfe "$dir/test.jar" EmptyCloseProbe -C "$dir" EmptyCloseProbe.class -C "$dir" 'EmptyCloseProbe$Empty.class' -C "$dir" 'EmptyCloseProbe$Observed.class'
"$ref" -jar "$dir/test.jar" > "$dir/ref"
"$cli" run --java-version "$version" "$dir/test.jar" > "$dir/actual"
diff -u "$dir/ref" "$dir/actual"

# Other helpers can have their own catch blocks. Compare with the same body without cleanup.
"$cli" wasm --java-version "$version" --entry 'EmptyCloseProbe.empty(I)I' "$dir/test.jar" -o "$dir/body.wasm"
if command -v wasm-dis >/dev/null; then
    wasm-dis --all-features "$dir/body.wasm" -o "$dir/body.wat"
    "$cli" wasm --java-version "$version" --entry 'EmptyCloseProbe.manual(I)I' "$dir/test.jar" -o "$dir/manual.wasm"
    wasm-dis --all-features "$dir/manual.wasm" -o "$dir/manual.wat"
    if [[ $(grep -c 'try_table' "$dir/body.wat" || true) != $(grep -c 'try_table' "$dir/manual.wat" || true) ]]; then
        echo 'empty close still has an exception handler' >&2
        exit 1
    fi
fi
echo "PASS EmptyCloseProbe (Java $version)"
