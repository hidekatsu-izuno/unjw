#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}/jakarta
extra=()
source tests/jakarta-extension-jars.sh
classpath=$(IFS=:; echo "${extra[*]}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 17 -cp "$classpath" -d "$work/classes" tests/fixtures/TransactionProbe.java
jar cfe "$work/app.jar" TransactionProbe -C "$work/classes" .
# The API jar alone has no JNDI transaction manager. Exercise unjw's coordinator.
target/debug/unjw wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
target/debug/unjw run "$work/app.wasm" >"$work/actual"
diff -u <(echo "transactions ok") "$work/actual"
echo "PASS TransactionProbe"
