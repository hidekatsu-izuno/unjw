#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/src/app/test" "$work/src/lib/api"
echo 'module app { requires lib; }' >"$work/src/app/module-info.java"
echo 'module lib { exports api; opens shared to app; opens opened; }' >"$work/src/lib/module-info.java"
for pkg in secret api shared opened; do
    mkdir -p "$work/src/lib/$pkg"
    cat >"$work/src/lib/$pkg/Words.java" <<JAVA
package $pkg;
public class Words extends java.util.ListResourceBundle {
    protected Object[][] getContents() { return new Object[][] {{"base", "$pkg-class"}}; }
}
JAVA
done
cat >"$work/src/lib/api/Access.java" <<'JAVA'
package api;
import java.util.*;
public class Access {
    public static ResourceBundle own(String base) {
        return ResourceBundle.getBundle(base, Locale.FRANCE);
    }
    public static void clear() { ResourceBundle.clearCache(); }
}
JAVA
cp tests/fixtures/ModuleBundleProbe.java "$work/src/app/test/"
javac --release 11 --module-source-path "$work/src" -d "$work/classes" -m app,lib
for pkg in secret api shared opened; do
    echo "base=$pkg-properties" >"$work/classes/lib/$pkg/Text.properties"
    for bundle in Text Words; do
        echo "lang=fr" >"$work/classes/lib/$pkg/${bundle}_fr.properties"
    done
done
echo 'base=application' >"$work/classes/app/test/Text.properties"
jar cf "$work/lib.jar" -C "$work/classes/lib" .
jar cfe "$work/app.jar" test.ModuleBundleProbe -C "$work/classes/app" .
"$java" --module-path "$work/lib.jar:$work/app.jar" -m app >"$work/reference"
"$cli" wasm --java-version "$version" --module-path "$work/lib.jar" "$work/app.jar" -o "$work/app.wasm"
mv "$work/lib.jar" "$work/lib.hidden"
mv "$work/app.jar" "$work/app.hidden"
"$cli" run "$work/app.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS ModuleBundleProbe (Java $version)"
