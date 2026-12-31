#!/usr/bin/env bash
# A single Java 8 classfile can exercise all supported guest releases.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XX:-UsePerfData -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/classes"
if (($# == 0)); then set -- Arrays Fields Allocate Initialize Native Runtime Ordering; fi
for test in "$@"; do
    case "$test" in
        Arrays|Fields|Allocate|AllocatePages|Initialize|Native|Runtime|Ordering) ;;
        *) echo "Unknown comparison probe $test" >&2; exit 2 ;;
    esac
    if [[ $test == Initialize ]] && ((release >= 22)); then continue; fi
    probe="Unsafe${test}Probe"
    sources=("tests/fixtures/$probe.java")
    if [[ $test == AllocatePages ]]; then
        {
            echo 'class AllocationTargets {'
            for ((i=0; i<193; i++)); do
                modifier=final
                if ((i % 7 == 0)); then modifier=abstract; fi
                echo "    static $modifier class Target$i extends UnsafeAllocatePagesProbe.Base {"
                echo "        static { UnsafeAllocatePagesProbe.initialized($i); }"
                echo "        int index() { return $i; }"
                echo '    }'
            done
            echo '    static final Class<?>[] types = {'
            for ((i=0; i<193; i++)); do echo "        Target$i.class,"; done
            echo '    };'
            echo '}'
        } >"$work/AllocationTargets.java"
        sources+=("$work/AllocationTargets.java")
    fi
    # --release 8 omits the nonstandard sun.misc API.
    flags=(-source 8 -target 8 -Xlint:-options)
    if [[ $test == Runtime ]]; then
        if ((release < 11)); then continue; fi
        flags=(--release 11)
    fi
    "${UNJW_REFERENCE_JAVAC:-javac}" -J-XX:-UsePerfData "${flags[@]}" -d "$work/classes/$probe" "${sources[@]}" \
        2>"$work/javac.log" || { cat "$work/javac.log" >&2; exit 1; }
    jar -J-XX:-UsePerfData cfe "$work/probe.jar" "$probe" -C "$work/classes/$probe" .
    "$java" -XX:-UsePerfData -jar "$work/probe.jar" >"$work/expected"
    for target in ${UNJW_TEST_RELEASES:-$release}; do
        if [[ $test == Initialize ]] && ((target >= 22)); then continue; fi
        if [[ $test == Runtime ]] && ((target < 11)); then continue; fi
        "$cli" compile --java-version "$target" "$work/probe.jar" -o "$work/probe.wasm"
        mv "$work/probe.jar" "$work/original.jar"
        "$cli" run "$work/probe.wasm" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        mv "$work/original.jar" "$work/probe.jar"
        echo "PASS $probe (guest $target, OpenJDK $release)"
    done
done
