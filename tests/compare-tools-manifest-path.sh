#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work"/{ref/{task,command,lib},empty}
probe=ToolsManifestPathProbe
modes=(command task)
if [[ $version == 8 ]]; then
    probe=ToolsManifestPath8Probe
    mkdir "$work/ref/cached"
    modes+=(cached)
fi
javac -Xlint:-options --release "$version" -d "$work/probe" "tests/fixtures/$probe.java"
jar cfe "$work/probe.jar" "$probe" -C "$work/probe" .
echo 'package api; public class Value { public static int base() { return 40; } }' >"$work/Value.java"
javac -Xlint:-options --release "$version" -d "$work/provider" "$work/Value.java"
echo 'package api; public class Value { public static int other() { return 99; } }' >"$work/Value.java"
javac -Xlint:-options --release "$version" -d "$work/shadow" "$work/Value.java"
jar cf "$work/ref/shadow.jar" -C "$work/shadow" .
echo 'package extra; public class More { public static int add() { return 2; } }' >"$work/More.java"
javac -Xlint:-options --release "$version" -d "$work/ref/classes" "$work/More.java"
# Follow the cycle once. The transitive provider must win over both later roots.
echo 'Class-Path: missing.jar lib/middle.jar shadow.jar' >"$work/first.mf"
echo 'Class-Path: ../first.jar value%20api.jar ../classes/' >"$work/middle.mf"
jar cfm "$work/ref/first.jar" "$work/first.mf" -C "$work/empty" .
jar cfm "$work/ref/lib/middle.jar" "$work/middle.mf" -C "$work/empty" .
printf 'M' >"$work/provider/api/marker"
jar cf "$work/ref/lib/value api.jar" -C "$work/provider" .
# Java 8 javac treats %20 as literal text. The launcher decodes it on every release.
echo 'package api; public class Value { public static int base() { return 90; } public static int legacy() { return 1; } }' >"$work/Value.java"
javac -Xlint:-options --release "$version" -d "$work/legacy" "$work/Value.java"
printf 'L' >"$work/legacy/api/marker"
jar cf "$work/ref/lib/value%20api.jar" -C "$work/legacy" .
echo 'public class Answer { public static int value() { return api.Value.base() + extra.More.add(); } }' >"$work/ref/Answer.java"
if [[ $version == 8 ]]; then
    # The compiler must see the literal archive, but the launcher must see the decoded one.
    echo 'class CompileOnly { int check() { return api.Value.legacy(); } }' >>"$work/ref/Answer.java"
fi
cp -r "$work/ref" "$work/guest"
"$java" -jar "$work/probe.jar" "$work/ref" >"$work/expected"
target/debug/unjw run --java-version "$version" --allow-dir "$work/guest::/work" "$work/probe.jar" -- /work >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo 'public class Main { public static void main(String[] args) { System.out.println(Answer.value()); } }' >"$work/Main.java"
javac -Xlint:-options --release "$version" -cp "$work/ref/task" -d "$work/main" "$work/Main.java"
printf 'Main-Class: Main\nClass-Path: first.jar shadow.jar\n' >"$work/app.mf"
for mode in "${modes[@]}"; do
    for side in ref guest; do
        jar cfm "$work/$side/app.jar" "$work/app.mf" -C "$work/$side/$mode" . -C "$work/main" .
    done
    "$java" -jar "$work/ref/app.jar" >"$work/expected"
    grep -Fxq 42 "$work/expected"
    target/debug/unjw wasm --java-version "$version" "$work/guest/app.jar" -o "$work/$mode.wasm"
done
mv "$work/guest" "$work/moved"
for mode in "${modes[@]}"; do
    target/debug/unjw run --allow-dir "" "$work/$mode.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
done
echo "PASS $probe (Java $version)"
