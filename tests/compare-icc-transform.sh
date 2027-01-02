#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
probe=IccTransformProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/$probe.jar" "$probe" -C "$work/classes" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$java" -Djava.awt.headless=true -jar "$work/$probe.jar" >"$work/expected"
    "$cli" wasm --java-version "$version" "$work/$probe.jar" -o "$work/$probe.wasm"
    "$cli" run --allow-dir "" "$work/$probe.wasm" >"$work/actual"
    paste "$work/expected" "$work/actual" | awk '
        NF != 4 || $1 != $3 { exit 1 }
        {
            d = $2 - $4
            if (d < 0) d = -d
            pixel = ($1 == "pixel" || $1 == "sample")
            if (d > max[pixel]) max[pixel] = d
            if (d > (pixel ? 0 : 5)) {
                print "Mismatch at line", NR, $0 > "/dev/stderr"
                failed = 1
            }
        }
        END {
            print NR, "components, maximum difference in 1.15 units", max[0]+0, "pixel units", max[1]+0
            if (NR != 98 || failed) exit 1
        }
    '
    echo "PASS $probe (Java $version)"
done
