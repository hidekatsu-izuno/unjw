#!/usr/bin/env bash
# Compile the reference from the checkout, and supply only application classes to unjw.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fixtures=(SwingRange SwingRangeEvents SwingSingleSelection SwingLists OptionalSwing
          SwingTableTree SwingIntervals SwingSizes SwingPaths SwingResources SwingGeometry SwingButtons SwingComponents SwingThemes
          SwingDocument SwingSegment SwingText SwingCaret SwingPositions SwingElements SwingUndo SwingCompoundEdit SwingState SwingEventList SwingEvents SwingColumns SwingUndoHooks SwingMenus SwingPropertyEvents SwingLineChanges SwingSorter SwingEnums SwingFilter SwingTableSorter SwingTableData SwingWrappedRows SwingFrame SwingTableVectors SwingTreeSelection)
sources=()
for fixture in "${fixtures[@]}"; do
    sources+=("tests/fixtures/$fixture.java")
done
javac --release 8 -Xlint:-options -d "$work/app" "${sources[@]}"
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
javac --release 25 -d "$work/app" tests/fixtures/SwingSelectedIndices.java
fixtures+=(SwingSelectedIndices)
# A focused run still uses the same patched reference and application JAR.
if (( $# )); then
    for requested in "$@"; do
        if [[ " ${fixtures[*]} " != *" $requested "* ]]; then
            echo "Unknown Swing fixture: $requested" >&2
            exit 2
        fi
    done
    fixtures=("$@")
fi
# Use the local implementation for the reference, including SwingUtilities
# and its package-private dependencies. Never put it on the guest classpath.
src=java/swing/src/main/java
find "$src" -name '*.java' -print | LC_ALL=C sort >"$work/reference-sources"
javac --patch-module "java.desktop=$src" -proc:none -encoding UTF-8 \
    -d "$work/models" @"$work/reference-sources"
while IFS= read -r -d '' file; do
    dest="$work/models/${file#"$src"/}"
    mkdir -p "$(dirname "$dest")"
    cp "$file" "$dest"
done < <(find "$src" -type f ! -name '*.java' -print0)
javac --patch-module "java.desktop=$work/models:tests/fixtures/swing-host" \
    -d "$work/host" tests/fixtures/swing-host/SwingHost.java
failed=0
for fixture in "${fixtures[@]}"; do
    jar cfe "$work/app.jar" "$fixture" -C "$work/app" .
    java -Djava.awt.headless=true --patch-module "java.desktop=$work/models:$work/host" \
        -cp "$work/app.jar" javax.swing.SwingHost "$fixture" >"$work/reference"
    releases=(8 25)
    if [[ $fixture == SwingSelectedIndices ]]; then releases=(25); fi
    for release in "${releases[@]}"; do
        if "$cli" run --java-version "$release" "$work/app.jar" >"$work/guest" &&
            diff -u "$work/reference" "$work/guest"; then
            echo "PASS $fixture (Java $release)"
        else
            echo "FAIL $fixture (Java $release)" >&2
            failed=1
            break
        fi
    done
done
exit "$failed"
