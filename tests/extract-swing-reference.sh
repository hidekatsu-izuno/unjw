#!/usr/bin/env bash
# Test oracle only. This is the last revision of the project's Swing fork.
# Keep the historical sources out of Cargo, Maven and guest application jars.
set -euo pipefail
work=${1:?missing temporary comparison directory}
cd "$(dirname "$0")/.."
revision=83139b2fd4adccea1b69c1ea91f163a533d64f78d42f788fb7145fd051021eea
if ! git cat-file -e "$revision:java/swing" 2>/dev/null; then
    echo "Swing comparisons require project history containing $revision (java/swing)." >&2
    exit 1
fi
git archive "$revision" java/swing | tar -xf - -C "$work"
