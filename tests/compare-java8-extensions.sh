#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
mkdir -p "$dir"/{parent,child}/META-INF/services "$dir/ext"
for side in parent child; do
    javac --release 8 -Xlint:-options -d "$dir/$side" tests/fixtures/java8-extensions/"$side"/*.java
done
provider=META-INF/services/java.util.spi.ResourceBundleControlProvider
echo sample.Extension >"$dir/parent/$provider"
echo 'ExtensionProbe$Local' >"$dir/child/$provider"
echo A >"$dir/parent/shared.txt"
echo B >"$dir/child/shared.txt"
echo C >"$dir/child/child.txt"
echo key=properties >"$dir/child/ExtensionProbe\$Words.properties"
jar cf "$dir/ext/provider.jar" -C "$dir/parent" .
jar cfe "$dir/app.jar" ExtensionProbe -C "$dir/child" .
option="-Djava.ext.dirs=$dir/absent:$dir/ext:$dir/ext"
"$java" "$option" -jar "$dir/app.jar" > "$dir/ref"
"$cli" run --java-version 8 "$option" "$dir/app.jar" > "$dir/direct"
diff -u "$dir/ref" "$dir/direct"
printf '{"wasm": {"args": ["--java-version","8","%s"]}}\n' "$option" > "$dir/unjw.config.json"
"$cli" compile -- --config "$dir/unjw.config.json" "$dir/app.jar" -o "$dir/app.wasm"
mv "$dir/ext" "$dir/removed"
"$cli" run "$dir/app.wasm" > "$dir/compiled"
diff -u "$dir/ref" "$dir/compiled"
if "$cli" compile --java-version 11 "$option" "$dir/app.jar" -o "$dir/invalid.wasm" 2>"$dir/err"; then
    echo "extension path accepted after Java 8" >&2
    exit 1
fi
grep -q 'java.ext.dirs requires --java-version 8' "$dir/err"
echo "PASS Java 8 installed extensions"
