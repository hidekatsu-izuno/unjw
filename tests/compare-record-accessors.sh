#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
reference=${UNJW_REFERENCE_JAVA:-java}
release=${1:-25}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for probe in RecordAccessorProbe RecordProbe RecordAnnotationProbe RecordLinkageProbe MissingRecordComponentProbe DefinedRecordComponentProbe; do
    classes="$work/$probe"
    javac --release "$release" -d "$classes" "tests/fixtures/$probe.java"
    main=$probe
    if [[ $probe == MissingRecordComponentProbe ]]; then
        main=probe.records.$probe
        mv "$classes/probe/records/"'MissingRecordComponentProbe$External.class' "$work/"
    elif [[ $probe == DefinedRecordComponentProbe ]]; then
        for suffix in Token Body Hidden Empty Missing Unavailable; do
            name="$classes/DefinedRecordComponent$suffix"
            mv "$name.class" "$name.bin"
        done
    fi
    jar cfe "$work/app.jar" "$main" -C "$classes" .
    "$reference" -jar "$work/app.jar" >"$work/expected"
    "$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe (Java $release, $(wc -c < "$work/app.wasm") bytes)"
done
