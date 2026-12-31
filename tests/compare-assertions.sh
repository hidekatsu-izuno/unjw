#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {sub(/^1\./, "", $3); print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac -Xlint:-options --release "$version" -d "$work/classes" tests/fixtures/assertions/*.java
cd "$work"
printf '%s\n' 0 20 manual > stripped
echo '{"wasm": {"args": ["--keep-assertions"]},"run": {"args": ["--keep-assertions"]}}' > unjw.config.json
jar cfe probe.jar StripProbe -C classes .
"$cli" compile --java-version "$version" probe.jar -o default.wasm
"$cli" compile -- --java-version "$version" --config unjw.config.json probe.jar -o keep.wasm
grep -aq 'unjw-stripped-assertions' default.wasm
if grep -aq 'unjw-stripped-assertions' keep.wasm; then exit 1; fi
"$cli" run default.wasm > actual
diff -u stripped actual
"$cli" run --java-version "$version" probe.jar > actual
diff -u stripped actual
for switch in -ea -enableassertions:StripProbe -esa; do
    if "$cli" run "$switch" default.wasm >actual 2>err; then exit 1; fi
    grep -q -- '--keep-assertions' err
done
for switch in -da -ea -ea:StripProbe; do
    "$java" "$switch" -jar probe.jar > ref
    "$cli" run "$switch" keep.wasm > actual
    diff -u ref actual
    "$cli" run -- --java-version "$version" --config unjw.config.json "$switch" probe.jar > actual
    diff -u ref actual
done
"$java" -ea -jar probe.jar > ref
"$cli" run --java-version "$version" -ea probe.jar > actual
diff -u ref actual

jar cfe loader.jar AssertionProbe -C classes .
"$cli" compile --keep-assertions --java-version "$version" loader.jar -o loader.wasm
for switch in -da -ea -ea:test.assertions...; do
    "$java" "$switch" -jar loader.jar > ref
    "$cli" run "$switch" loader.wasm > actual
    diff -u ref actual
done
echo "PASS assertions (Java $version, stripped $(wc -c <default.wasm) B, retained $(wc -c <keep.wasm) B)"
