#!/usr/bin/env bash
# Run the build-time JSR 269 differential suite with a single shared CLI.
# JDK 25 builds the fixtures and serves as the reference compiler only.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $(uname -s) == Linux && ${UNJW_LOW_LOAD_ROOT:-} != "$PWD" ]]; then
    exec tools/low-load bash tests/compare-project-jsr269.sh "$@"
fi
cargo build --offline --locked --bin unjw
if (( $# == 0 )); then set -- 8 11 17 21 25; fi
for release in "$@"; do
    tests=(model module-view package-members deferred annotation-paths annotation-values types type-kinds owner-types method-types visitors class-round errors diagnostics messager element-positions filer-names filer-lifecycle filer-rounds filer-sources rounds round-search)
    if (( release >= 11 )); then tests+=(modules filer-inputs); fi
    if (( release >= 17 )); then tests+=(record-annotations records); fi
    for test in "${tests[@]}"; do
        bash "tests/compare-project-$test.sh" "$release"
    done
done
# Project-level checks exercise packaging, isolation and the embedded compiler.
bash tests/compare-project-processors.sh
bash tests/check-project-no-jdk.sh
