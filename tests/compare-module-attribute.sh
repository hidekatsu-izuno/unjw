#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/src/demo/api" "$work/src/demo/impl"
cat >"$work/src/module-info.java" <<'JAVA'
module demo.sample {
    requires static transitive java.sql;
    exports demo.api to java.logging, java.sql;
    exports demo.impl;
    opens demo.impl to java.base;
    opens demo.api;
    uses java.lang.Runnable;
    provides java.lang.Runnable with demo.impl.First, demo.impl.Second;
    provides demo.api.Api with demo.impl.Second;
}
JAVA
echo 'package demo.api; public interface Api {}' >"$work/src/demo/api/Api.java"
for name in First Second; do
    echo "package demo.impl; public class $name implements Runnable, demo.api.Api { public void run() {} }" >"$work/src/demo/impl/$name.java"
done
javac --release 25 -d "$work/module" "$work/src/module-info.java" "$work"/src/demo/*/*.java
jar --create --file "$work/mod.jar" --module-version 1.2.3 -C "$work/module" .
javac --release 25 -d "$work/classes" tests/fixtures/ModuleAttributeProbe.java
unzip -p "$work/mod.jar" module-info.class >"$work/classes/module.bin"
mkdir "$work/open"
echo 'open module demo.empty {}' >"$work/open/module-info.java"
javac --release 25 -d "$work/open" "$work/open/module-info.java"
cp "$work/open/module-info.class" "$work/classes/open.bin"
jar cfe "$work/app.jar" ModuleAttributeProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "" "$work/app.wasm" >"$work/actual"
diff -u "$work/ref" "$work/actual"
echo "PASS ModuleAttributeProbe"
