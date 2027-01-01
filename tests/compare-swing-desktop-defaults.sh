#!/usr/bin/env bash
# These project-only helper classes are absent from the JDK public API.
# Compile them for the reference process and keep them out of the guest jar.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
bash tests/extract-swing-reference.sh "$work"
src="$work/java/swing/src/main/java/javax/swing/internal"
javac -d "$work/reference" "$src"/{SwingContext,plaf/DesktopProperty,plaf/GTKKeybindings,plaf/WindowsKeybindings}.java
javac --release 8 -Xlint:-options -cp "$work/reference" -d "$work/app" tests/fixtures/SwingDesktopDefaults.java
jar cfe "$work/app.jar" SwingDesktopDefaults -C "$work/app" .
java -Djava.awt.headless=true -cp "$work/reference:$work/app.jar" SwingDesktopDefaults >"$work/expected"
for version in 8 25; do
    target/debug/unjw run --java-version "$version" "$work/app.jar" >"$work/guest"
    diff -u "$work/expected" "$work/guest"
    echo "PASS SwingDesktopDefaults (Java $version)"
done
