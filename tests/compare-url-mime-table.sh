#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/root"
cat > "$work/root/content" <<'TABLE'
application/x-test=description=Example; \
    file_extensions=.custom,.extra
application/x-png=file_extensions=.png
application/x-hidden=file_extensions=hidden
application/x-ext=FILE_EXTENSIONS=.e\u0078t
text/test=file_extensions=.BARE
TABLE
touch "$work/root/empty"
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/UrlMimeTableProbe.java
jar cfe "$work/app.jar" UrlMimeTableProbe -C "$work/classes" .
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
for table in content empty missing; do
    (cd "$work/root" && "$java" -jar ../app.jar "$table") >"$work/ref"
    "$cli" run --allow-dir "$work/root::." "$work/app.wasm" -- "$table" >"$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS UrlMimeTableProbe ($table, Java $version)"
done
# Without a preopen even a valid absolute host path must behave as missing.
"$cli" run --allow-dir "" "$work/app.wasm" -- "$work/root/content" >"$work/out"
diff -u "$work/ref" "$work/out"
echo "PASS UrlMimeTableProbe (unmounted, Java $version)"
