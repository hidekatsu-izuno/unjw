#!/usr/bin/env bash
# These expectations include fixes newer than the reference JDKs.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=${UNJW_CLI:-target/debug/unjw}
if (( $# == 0 )); then set -- 8 11 17 21 25; fi
mkdir "$work/files"
printf abc >"$work/files/data"
for probe in LocalTimePrintfProbe CoreLibraryBugsProbe PropertiesXmlWhitespaceProbe ModuleVersionHashProbe; do
    release=8
    if [[ $probe == ModuleVersionHashProbe ]]; then release=11; fi
    javac --release "$release" -encoding UTF-8 -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/$probe.jar" "$probe" -C "$work/$probe" .
    for version in "$@"; do
        if (( version < release )); then continue; fi
        echo "$probe (Java $version)"
        "$cli" run --java-version "$version" --allow-dir "$work/files::." "$work/$probe.jar" -- "$version"
    done
done
