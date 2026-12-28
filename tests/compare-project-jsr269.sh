#!/usr/bin/env bash
# Run the build-time JSR 269 differential suite with a single shared CLI.
# JDK 25 builds the fixtures and serves as the reference compiler only.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $(uname -s) == Linux && ${UNJW_LOW_LOAD_ROOT:-} != "$PWD" ]]; then
    exec tools/low-load bash tests/compare-project-jsr269.sh
fi
cargo build --offline --locked --bin unjw
for release in 8 11 17 21 25; do
    bash tests/compare-project-model.sh "$release"
    bash tests/compare-project-deferred.sh "$release"
    bash tests/compare-project-annotation-paths.sh "$release"
    if (( release >= 17 )); then
        bash tests/compare-project-record-annotations.sh "$release"
    fi
done
for test in types visitors modules records filer-inputs class-round errors diagnostics processors rounds; do
    bash "tests/compare-project-$test.sh"
done
bash tests/check-project-no-jdk.sh
