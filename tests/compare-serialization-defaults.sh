#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/classes"
release=25
javac --release "$release" -Xlint:-options -d "$work/classes" tests/fixtures/SerializationDefaultsProbe.java \
    2>"$work/javac.log" || { cat "$work/javac.log" >&2; exit 1; }
jar cfe "$work/probe.jar" SerializationDefaultsProbe -C "$work/classes" .
"$java" -XX:-UsePerfData -jar "$work/probe.jar" >"$work/expected"
"$cli" wasm --java-version "$release" "$work/probe.jar" -o "$work/probe.wasm"
mv "$work/probe.jar" "$work/original.jar"
"$cli" run "$work/probe.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
"$cli" run "$work/probe.wasm" -- export >"$work/ReflectionFactory.class"
javap -public sun.reflect.ReflectionFactory | grep '^  public' | sort >"$work/reference"
javap -public "$work/ReflectionFactory.class" | grep '^  public' | sort >"$work/declarations"
diff -u "$work/reference" "$work/declarations"
echo "PASS SerializationDefaultsProbe (Java $release)"
