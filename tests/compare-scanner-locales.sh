#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
cat >"$work/ScannerLocaleTags.java" <<'JAVA'
import java.text.NumberFormat;
import java.util.Locale;
import java.util.TreeSet;
class ScannerLocaleTags {
    public static void main(String[] args) {
        TreeSet<String> tags = new TreeSet<>();
        for (Locale l : NumberFormat.getAvailableLocales()) tags.add(l.toLanguageTag());
        for (String tag : tags) System.out.println(tag);
    }
}
JAVA
javac --release 8 -Xlint:-options -d "$work" "$work/ScannerLocaleTags.java" tests/fixtures/ScannerLocaleProbe.java
jar cfe "$work/probe.jar" ScannerLocaleProbe -C "$work" ScannerLocaleProbe.class
for java in "$@"; do
    release=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$java" -cp "$work" ScannerLocaleTags >"$work/tags"
    mapfile -t tags <"$work/tags"
    "$java" -Dfile.encoding=UTF-8 -jar "$work/probe.jar" "${tags[@]}" >"$work/expected"
    "$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
    "$cli" run "$work/probe.wasm" -- "${tags[@]}" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS ScannerLocaleProbe (Java $release, ${#tags[@]} locale tags)"
done
