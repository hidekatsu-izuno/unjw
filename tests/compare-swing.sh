#!/usr/bin/env bash
# Compile the reference from the checkout, and supply only application classes to unjw.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/app" tests/fixtures/{SwingRange,SwingRangeEvents,SwingSingleSelection,SwingLists,OptionalSwing,SwingTableTree}.java
jar cfe "$work/app.jar" SwingRange -C "$work/app" .
cli=target/debug/unjw
if [[ ${1:-} == disabled ]]; then
    if "$cli" run --java-version 25 "$work/app.jar" >"$work/output" 2>&1; then
        echo "unexpected Swing support without feature" >&2
        exit 1
    fi
    grep -E 'javax[./]swing[./](DefaultBoundedRangeModel|event[./]ChangeListener)' "$work/output"
    exit
fi
(cd java && javac --release 8 -Xlint:-options -d "$work/models" @swing/swing-models.list \
    swing/src/main/java/javax/swing/{DefaultSingleSelectionModel,SingleSelectionModel}.java)
for fixture in SwingRange SwingRangeEvents SwingSingleSelection SwingLists OptionalSwing SwingTableTree; do
    jar cfe "$work/app.jar" "$fixture" -C "$work/app" .
    java --patch-module java.desktop="$work/models" -jar "$work/app.jar" >"$work/reference"
    for release in 8 25; do
        "$cli" run --java-version "$release" "$work/app.jar" >"$work/guest"
        diff -u "$work/reference" "$work/guest"
        echo "PASS $fixture (Java $release)"
    done
done
