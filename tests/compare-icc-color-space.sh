#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
probe=IccColorSpaceProbe
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
jar cfe "$work/$probe.jar" "$probe" -C "$work/classes" .
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
    "$java" -Djava.awt.headless=true -jar "$work/$probe.jar" >"$work/expected"
    "$cli" wasm --java-version "$version" "$work/$probe.jar" -o "$work/$probe.wasm"
    "$cli" run --allow-dir "" "$work/$probe.wasm" >"$work/actual"
    # Compare unsigned 16-bit ICC samples. Equal-space conversions must be
    # exact. Matrix and transfer curve evaluation can differ from LittleCMS.
    paste "$work/expected" "$work/actual" | awk '
        NF != 6 || $1 != $4 || $2 != $5 { exit 1 }
        {
            d = $3 - $6
            if (d < 0) d = -d
            photo = ($1 == 1002 || $2 == 1002)
            if (photo) count++
            if (d > max[photo]) max[photo] = d
            if (d > ($1 == $2 ? 0 : (photo ? 6 : 5))) {
                print "Mismatch at sample", NR, $0 > "/dev/stderr"
                failed = 1
            }
        }
        END {
            print NR-count, "matrix samples, maximum difference", max[0]+0
            print count, "PhotoYCC samples, maximum difference", max[1]+0
            if (failed || NR != 504 || count != 108) exit 1
        }
    '
    echo "PASS $probe (Java $version)"
done
