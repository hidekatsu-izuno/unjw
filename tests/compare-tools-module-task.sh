#!/usr/bin/env bash
set -euo pipefail
trap 'echo "ToolsModuleTaskProbe failed at line $LINENO (side=${side:-}, mode=${mode:-})" >&2' ERR
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/src/example.api/api" "$work/src/example.app/app"
echo 'module example.api { exports api; }' >"$work/src/example.api/module-info.java"
echo 'module example.app { requires example.api; exports app; }' >"$work/src/example.app/module-info.java"
echo 'package api; public class Value { public static int base() { return 40; } }' >"$work/src/example.api/api/Value.java"
echo 'package app; public class Answer { public static int value() { return api.Value.base() + 2; } }' >"$work/src/example.app/app/Answer.java"
mkdir -p "$work/src/not.selected/unused"
echo 'module not.selected {}' >"$work/src/not.selected/module-info.java"
echo 'broken source must not be compiled' >"$work/src/not.selected/unused/Bad.java"
mkdir -p "$work/cycle"/cycle.{a,b,c}
echo 'module cycle.a { requires cycle.b; }' >"$work/cycle/cycle.a/module-info.java"
echo 'module cycle.b { requires cycle.c; }' >"$work/cycle/cycle.b/module-info.java"
echo 'module cycle.c { requires cycle.a; }' >"$work/cycle/cycle.c/module-info.java"
mkdir -p "$work/implicit"/{example.consumer/app,example.bridge/bridge,example.provider/provider,example.unused}
echo 'module example.consumer { requires example.bridge; exports app; }' >"$work/implicit/example.consumer/module-info.java"
echo 'module example.bridge { requires transitive example.provider; exports bridge; }' >"$work/implicit/example.bridge/module-info.java"
echo 'module example.provider { exports provider; }' >"$work/implicit/example.provider/module-info.java"
echo 'module example.unused { requires example.bridge; }' >"$work/implicit/example.unused/module-info.java"
echo 'package app; public class Answer { public static int value() { return bridge.Value.base() + 2; } }' >"$work/implicit/example.consumer/app/Answer.java"
echo 'package bridge; public class Value { public static int base() { return provider.Base.get(); } }' >"$work/implicit/example.bridge/bridge/Value.java"
echo 'package provider; public class Base { public static int get() { return 40; } }' >"$work/implicit/example.provider/provider/Base.java"
echo 'package provider; public class Bad { invalid source }' >"$work/implicit/example.provider/provider/Bad.java"
for side in ref guest; do
    mkdir -p "$work/$side"/{task,forward,command,invalid,selected,short,inline,implicitTask,implicitForward,implicitRun,descriptorOnly}
    cp -r "$work/src" "$work/cycle" "$work/implicit" "$work/$side/"
done
javac --release 25 -d "$work/classes" tests/fixtures/ToolsModuleTaskProbe.java
jar cfe "$work/app.jar" ToolsModuleTaskProbe -C "$work/classes" .
java -jar "$work/app.jar" "$work/ref" >"$work/expected"
target/debug/unjw run --java-version 25 --allow-dir "$work/guest::/work" "$work/app.jar" -- /work >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo 'public class Invoke { public static void main(String[] args) { System.out.println(app.Answer.value()); } }' >"$work/Invoke.java"
javac --release 25 --module-path "$work/ref/task" --add-modules example.app -d "$work/runner" "$work/Invoke.java"
java --module-path "$work/ref/task" --add-modules example.app -cp "$work/runner" Invoke >"$work/expected"
for mode in implicitTask implicitForward implicitRun descriptorOnly; do
    for side in ref guest; do
        (cd "$work/$side/$mode" && find . -name '*.class' | sort) >"$work/$side.list"
    done
    diff -u "$work/ref.list" "$work/guest.list"
    if [[ $mode != descriptorOnly ]]; then
        java --module-path "$work/guest/$mode" --add-modules example.consumer -cp "$work/runner" Invoke >"$work/actual"
        diff -u "$work/expected" "$work/actual"
    fi
done
for mode in task forward command selected short inline; do
    out="$work/guest/$mode"
    test ! -e "$out/not.selected"
    java --module-path "$out" --add-modules example.app -cp "$work/runner" Invoke >"$work/actual"
    diff -u "$work/expected" "$work/actual"
done
# Only Answer changes. Neither descriptor nor the class defining its dependency
# should be rewritten. Check both the timestamps and the new return value.
for side in ref guest; do
    base="$work/$side"
    # Make source < output < edited source independent of clock resolution.
    find "$base/src" -name '*.java' -exec touch -d 2020-01-01 {} +
    for mode in selected short inline; do
        find "$base/$mode" -name '*.class' -exec touch -d 2020-01-02 {} +
        stat -c '%y' "$base/$mode"/{example.app/module-info,example.api/module-info,example.api/api/Value}.class >"$base/$mode.before"
    done
    sed -i 's/base() + 2/base() + 3/' "$base/src/example.app/app/Answer.java"
    touch -d 2020-01-03 "$base/src/example.app/app/Answer.java"
done
java -jar "$work/app.jar" "$work/ref" update >"$work/expected"
target/debug/unjw run --java-version 25 --allow-dir "$work/guest::/work" "$work/app.jar" -- /work update >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo 43 >"$work/expected"
for side in ref guest; do
    base="$work/$side"
    for mode in selected short inline; do
        stat -c '%y' "$base/$mode"/{example.app/module-info,example.api/module-info,example.api/api/Value}.class >"$base/$mode.after"
        diff -u "$base/$mode.before" "$base/$mode.after"
        java --module-path "$base/$mode" --add-modules example.app -cp "$work/runner" Invoke >"$work/actual"
        diff -u "$work/expected" "$work/actual"
    done
done
# Re-emit a descriptor using the package from the existing binary output.
for side in ref guest; do
    base="$work/$side"
    for mode in selected short inline; do
        stat -c '%y' "$base/$mode"/{example.app/module-info,example.app/app/Answer,example.api/api/Value}.class >"$base/$mode.before"
    done
    echo 'module example.api { exports api; opens api; }' >"$base/src/example.api/module-info.java"
    touch -d 2020-01-03 "$base/src/example.api/module-info.java"
done
java -jar "$work/app.jar" "$work/ref" update >"$work/expected"
target/debug/unjw run --java-version 25 --allow-dir "$work/guest::/work" "$work/app.jar" -- /work update >"$work/actual"
diff -u "$work/expected" "$work/actual"
for side in ref guest; do
    base="$work/$side"
    for mode in selected short inline; do
        stat -c '%y' "$base/$mode"/{example.app/module-info,example.app/app/Answer,example.api/api/Value}.class >"$base/$mode.after"
        diff -u "$base/$mode.before" "$base/$mode.after"
        java --module-path "$base/$mode" --describe-module example.api >"$work/description"
        grep -Fxq 'opens api' "$work/description"
    done
done
echo 43 >"$work/expected"
# Keep both compiler-generated module descriptors in the deployed JARs.
echo 'package app; public class Main { public static void main(String[] args) { System.out.println(Answer.value()); } }' >"$work/Main.java"
javac --release 25 -cp "$work/ref/task/example.app" -d "$work/main" "$work/Main.java"
jar --create --file "$work/api.jar" -C "$work/guest/selected/example.api" .
jar --create --file "$work/app-module.jar" --main-class app.Main -C "$work/guest/selected/example.app" . -C "$work/main" app/Main.class
java --module-path "$work/api.jar:$work/app-module.jar" -m example.app >"$work/actual"
diff -u "$work/expected" "$work/actual"
target/debug/unjw wasm --java-version 25 --module-path "$work/api.jar" "$work/app-module.jar" -o "$work/app.wasm"
target/debug/unjw run "$work/app.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
# Run the transitive dependency graph emitted by the forwarding manager.
implicit="$work/guest/implicitForward"
mkdir -p "$work/deps"
for module in example.provider example.bridge; do
    jar --create --file "$work/deps/$module.jar" -C "$implicit/$module" .
done
jar --create --file "$work/consumer.jar" --main-class app.Main -C "$implicit/example.consumer" . -C "$work/main" app/Main.class
java --module-path "$work/deps:$work/consumer.jar" -m example.consumer >"$work/expected"
target/debug/unjw wasm --java-version 25 --module-path "$work/deps" "$work/consumer.jar" -o "$work/consumer.wasm"
target/debug/unjw run "$work/consumer.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo 'PASS ToolsModuleTaskProbe'
