#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
# Use an isolated checkout lock even when invoked through tools/low-load.
unset UNJW_LOW_LOAD_ROOT
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/tools"
cp tools/low-load tools/load-monitor.py "$work/tools/"
source_root=$PWD
mkdir "$work/tests"
cp tests/compare-project-jsr269.sh "$work/tests/"
cd "$work"
export expected=$(python3 -c 'import os; print(min(4, len(os.sched_getaffinity(0))))')
tools/low-load bash -ec '
    [[ $CARGO_BUILD_JOBS == 1 && $RUST_TEST_THREADS == 1 && $RAYON_NUM_THREADS == "$expected" ]]
    [[ $(nproc) -eq "$expected" ]]
    [[ $(ps -o ni= -p $$) -ge 15 ]]
    [[ $(LC_ALL=C ionice -p $$) == idle* ]]
    tools/low-load true
    touch "$1/ready"
    for i in {1..100}; do
        if [[ -f $1/release ]]; then exit 0; fi
        sleep 0.05
    done
    exit 1
' _ "$work" &
first=$!
for i in {1..100}; do
    if [[ -f $work/ready ]]; then break; fi
    sleep 0.05
done
test -f "$work/ready"
if flock -n "$PWD" true; then
    echo "missing checkout lock" >&2
    exit 1
fi
touch "$work/release"
wait "$first"
cpu=$(python3 -c 'import os; print(max(os.sched_getaffinity(0)))')
taskset -c "$cpu" tools/low-load bash -ec '
    [[ $(nproc) == 1 && $CARGO_BUILD_JOBS == 1 && $RAYON_NUM_THREADS == 1 ]]
'
printf 'exit 0\n' >probe.sh
tools/low-load env TEST_VALUE=private-value bash probe.sh
grep -q "cmd='probe.sh' start cpus=$expected" target/low-load.log
if grep -q 'private-value' target/low-load.log; then exit 1; fi
status=0
tools/low-load bash -c 'exit 42' || status=$?
[[ $status == 42 ]]
grep -q 'exit=42 maxrss_KiB=' target/low-load.log
grep -q 'MemAvailable_MiB=' target/low-load.log
if grep -q 'exit 42' target/low-load.log; then exit 1; fi
echo "PASS low-load affinity, priority, worker limits, locking and exit status"

python3 -B "$source_root/tests/check-low-load.py"
printf 'FooTest\n\nBar Test' >classes
tools/low-load --each-test junit classes bash -ec '
    [[ $(nproc) -le 2 ]]
    printf "%s\n" "$1" >>seen
    flock -n "$PWD" true
' _
printf 'FooTest\nBar Test\n' | diff -u - seen
[[ $(grep -c 'start .*slot=2' target/low-load.log) == 2 ]]
status=0
tools/low-load --each-test junit classes bash -c 'exit 37' || status=$?
[[ $status == 37 ]]
[[ $(grep -c 'start .*slot=2' target/low-load.log) == 3 ]]
echo "PASS low-load per-class admission and failure propagation"

# Queue a job against the first class's output and verify it runs before the next.
printf 'first\nsecond\n' >classes
tools/low-load --each-test junit classes bash -ec '
    if [[ $1 == first ]]; then
        touch class-ready
        for i in {1..100}; do
            if [[ -e queued ]]; then break; fi
            sleep 0.05
        done
        test -e queued
    fi
    echo "$1" >>order
' _ &
suite=$!
for i in {1..100}; do
    if [[ -e class-ready ]]; then break; fi
    sleep 0.05
done
test -e class-ready
tools/low-load --test junit bash -ec 'echo waiting >>order' &
waiting=$!
# Wait until the second process actually blocks on the output key.
for i in {1..100}; do
    if grep -q 'lock' "/proc/$waiting/wchan" 2>/dev/null; then break; fi
    sleep 0.02
done
touch queued
wait "$suite"
wait "$waiting"
printf 'first\nwaiting\nsecond\n' | diff -u - order
status=0
tools/low-load --test isolated env FOO=bar cargo --version 2>refused || status=$?
[[ $status == 2 ]]
grep -q 'Cargo cannot run' refused
echo "PASS low-load queued work between classes and Cargo isolation"

# No compiler is needed to check the suite dispatch. Stop at the first case.
mkdir bin
printf '#!/bin/sh\ntest "$UNJW_LOW_LOAD_ROOT" = "$PWD"\n' >bin/cargo
chmod +x bin/cargo
printf 'test "$UNJW_LOW_LOAD_ROOT" = "$PWD" || exit 1\nexit 38\n' >tests/compare-project-model.sh
status=0
UNJW_KEEP_GOING=0 PATH="$PWD/bin:$PATH" tools/low-load bash tests/compare-project-jsr269.sh 17 || status=$?
[[ $status == 38 ]]
grep -q "cmd='cargo' start .*slot=1" target/low-load.log
grep -q "cmd='compare-project-jsr269.sh' start .*slot=2" target/low-load.log
echo "PASS separate build and comparison slots in JSR 269 suite"

# Reuse a CLI without invoking Cargo. A comparison failure must not hide
# later cases, and a scheduler rejection must still stop the batch.
mkdir -p target/debug
touch target/debug/unjw
chmod +x target/debug/unjw
for script in "$source_root"/tests/compare-project-*.sh "$source_root"/tests/check-project-no-jdk.sh; do
    name=${script##*/}
    [[ -e tests/$name ]] || printf 'exit 0\n' >"tests/$name"
done
printf 'echo reached >last-check\n' >tests/check-project-no-jdk.sh
status=0
UNJW_CHECK_SISU=1 tools/low-load bash tests/compare-project-jsr269.sh --no-build --report report >matrix 2>&1 || status=$?
[[ $status == 1 && -e last-check ]]
grep -qx 'CHECKED 135/135' matrix
[[ $(grep -c '^FAILED tests/compare-project-model.sh ' matrix) == 5 ]]
[[ $(grep -c "cmd='cargo' start" target/low-load.log) == 1 ]]
head -n 132 report >partial
status=0
UNJW_CHECK_SISU=1 tools/low-load bash tests/compare-project-jsr269.sh --no-build --report partial >resumed 2>&1 || status=$?
[[ $status == 1 && $(grep -c '^RUN ' resumed) == 3 ]]
cmp report partial
status=0
tools/low-load bash tests/compare-project-jsr269.sh --no-build --report partial 17 >mismatch 2>&1 || status=$?
[[ $status == 2 && $(grep -c '^RUN ' mismatch) == 0 ]]
echo "PASS resuming JSR 269 comparisons preserves failures and checks case order"
printf 'exit 75\n' >tests/compare-project-model.sh
status=0
tools/low-load bash tests/compare-project-jsr269.sh --no-build 17 >guard 2>&1 || status=$?
[[ $status == 75 && $(grep -c '^RUN ' guard) == 1 ]]
echo "PASS no-build JSR 269 failure collection and disk guard"
