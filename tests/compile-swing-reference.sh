#!/usr/bin/env bash
# Called inside the comparison's existing low-load slot.
set -euo pipefail
work=${1:?missing comparison directory}
cd "$(dirname "$0")/.."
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
