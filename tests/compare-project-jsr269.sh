#!/usr/bin/env bash
# JDK 25 builds the fixtures and serves as the reference compiler only.
set -euo pipefail
cd "$(dirname "$0")/.."
build=()
compare=()
if [[ $(uname -s) == Linux ]]; then
    build=(tools/low-load)
    compare=(tools/low-load --test cli)
fi

# Work through short comparisons in one admission. Finish the current case
# before yielding, even when it takes longer than the batch budget.
if [[ ${1:-} == --batch ]]; then
    shift
    report=$1
    shift
    if [[ -x target/debug/unjw && $(uname -s) == Linux ]]; then
        stat -c 'CLI %i %y' target/debug/unjw
    fi
    started=$SECONDS
    for item in "$@"; do
        read -r script release <<<"$item"
        echo "RUN $item"
        result=0
        bash "$script" ${release:+"$release"} || result=$?
        if (( result != 0 )); then
            echo "FAIL $item ($result)" >&2
            if (( result == 75 || result >= 128 )) || [[ ${UNJW_KEEP_GOING:-1} != 1 ]]; then
                exit "$result"
            fi
        fi
        printf '%s %s\n' "$result" "$item" >>"$report"
        if (( SECONDS - started >= 90 )); then break; fi
    done
    exit 0
fi
report=
if [[ ${1:-} == --no-build ]]; then
    shift
    [[ -x target/debug/unjw ]] || { echo "Missing target/debug/unjw" >&2; exit 1; }
    if [[ ${1:-} == --report ]]; then
        report=${2:?missing report path}
        shift 2
    fi
else
    "${build[@]}" cargo build --offline --locked --bin unjw
fi
if (( $# == 0 )); then set -- 8 11 17 21 25; fi
cases=()
for release in "$@"; do
    tests=(model module-view package-members deferred annotation-paths annotation-values types type-kinds owner-types method-types visitors class-round errors diagnostics messager element-positions filer-names filer-lifecycle filer-rounds filer-sources rounds round-search)
    if (( release >= 11 )); then tests+=(modules filer-inputs default-module); fi
    if (( release >= 17 )); then tests+=(record-annotations records); fi
    if [[ ${UNJW_CHECK_SISU:-0} == 1 ]]; then tests+=(sisu); fi
    for test in "${tests[@]}"; do
        cases+=("tests/compare-project-$test.sh $release")
    done
done
cases+=(tests/compare-project-processors.sh tests/check-project-no-jdk.sh)
completed=0
if [[ -z $report ]]; then
    report=$(mktemp)
    trap 'rm -f "$report"' EXIT
elif [[ -f $report ]]; then
    # Never skip a different case after a change of release order or suite.
    while read -r result item; do
        if [[ ! $result =~ ^[0-9]+$ || $item != "${cases[completed]:-}" ]]; then
            echo "Report does not match case $((completed+1))" >&2
            exit 2
        fi
        completed=$((completed+1))
    done <"$report"
    echo "RESUME $completed/${#cases[@]}"
fi
while (( completed < ${#cases[@]} )); do
    "${compare[@]}" bash tests/compare-project-jsr269.sh --batch "$report" "${cases[@]:completed}"
    completed=$(wc -l <"$report")
    echo "CHECKED $completed/${#cases[@]}"
done
if grep -qv '^0 ' "$report"; then
    sed -n '/^0 /!s/^[0-9]* /FAILED /p' "$report" >&2
    exit 1
fi
