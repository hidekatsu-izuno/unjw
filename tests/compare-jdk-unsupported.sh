#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# The Java 8 symbol archive omits the internal packages used here.
flags=(--release 11)
if ((release == 8)); then flags=(-source 8 -target 8); fi
javac "${flags[@]}" -Xlint:-options -d "$work/classes" tests/fixtures/JdkUnsupportedProbe.java \
    2>"$work/javac.log" || { cat "$work/javac.log" >&2; exit 1; }
jar cfe "$work/probe.jar" JdkUnsupportedProbe -C "$work/classes" .
"$java" -XX:-UsePerfData -jar "$work/probe.jar" >"$work/expected"
"$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
mv "$work/probe.jar" "$work/original.jar"
"$cli" run "$work/probe.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS JdkUnsupportedProbe (Java $release)"
if ((release >= 25)); then
    javac --release 25 -d "$work/fields" tests/fixtures/JdkPersistentFieldsProbe.java \
        2>"$work/javac.log" || { cat "$work/javac.log" >&2; exit 1; }
    jar cfe "$work/fields.jar" JdkPersistentFieldsProbe -C "$work/fields" .
    "$java" -XX:-UsePerfData -jar "$work/fields.jar" >"$work/expected"
    "$cli" run --java-version "$release" "$work/fields.jar" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS JdkPersistentFieldsProbe (Java $release)"
fi
