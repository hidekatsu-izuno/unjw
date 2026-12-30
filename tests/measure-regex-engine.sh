#!/usr/bin/env bash
# Run via tools/low-load with a JDK 25 compiler and the shared CLI.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 17 -d "$work" tests/fixtures/RegexEngineBench.java
jar cfe "$work/bench.jar" RegexEngineBench -C "$work" RegexEngineBench.class
java -jar "$work/bench.jar"
target/debug/unjw wasm --java-version 25 "$work/bench.jar" -o "$work/bench.wasm"
target/debug/unjw run "$work/bench.wasm"

javac --release 17 -d "$work" tests/fixtures/RegexLinearBench.java
jar cfe "$work/linear.jar" RegexLinearBench -C "$work" RegexLinearBench.class
target/debug/unjw wasm --java-version 25 "$work/linear.jar" -o "$work/linear.wasm"
target/debug/unjw run "$work/linear.wasm"

javac --release 17 -d "$work" tests/fixtures/RegexWidthBench.java
jar cfe "$work/width.jar" RegexWidthBench -C "$work" RegexWidthBench.class
target/debug/unjw wasm --java-version 25 "$work/width.jar" -o "$work/width.wasm"
target/debug/unjw run "$work/width.wasm"
