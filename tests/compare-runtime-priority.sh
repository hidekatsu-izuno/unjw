#!/usr/bin/env bash
# A class supplied by the selected runtime wins even when its JAR is split.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -m 700 "$work/cache"
api=${UNJW_SERVLET_API:-$HOME/.m2/repository/jakarta/servlet/jakarta.servlet-api/5.0.0/jakarta.servlet-api-5.0.0.jar}
test -s "$api" || { echo "Set UNJW_SERVLET_API to jakarta.servlet-api 5.0.0" >&2; exit 1; }
mkdir -p "$work"/{classes,lib,web/WEB-INF/lib}
cat >"$work/Sibling.java" <<'JAVA'
package jakarta.servlet.http;
public final class Sibling {
    public static int calls;
    public static int initialize() { return ++calls; }
    public static String call() { return new Cookie("sibling", "123").getName(); }
}
JAVA
cat >"$work/Cookie.java" <<'JAVA'
package jakarta.servlet.http;
public class Cookie {
    static final int INIT = Sibling.initialize();
    public Cookie(String name, String value) {}
    public String getName() { return "shadow-cookie"; }
}
JAVA
cat >"$work/ObjectName.java" <<'JAVA'
package javax.management;
public class ObjectName {
    static final int INIT = jakarta.servlet.http.Sibling.initialize();
    public ObjectName(String name) {}
    public String getDomain() { return "shadow-jmx"; }
}
JAVA
cat >"$work/Objects.java" <<'JAVA'
package java.util;
public final class Objects {
    static final int INIT = jakarta.servlet.http.Sibling.initialize();
    public static String toString(Object o) { return "shadow-objects"; }
}
JAVA
cat >"$work/CatalogFeatures.java" <<'JAVA'
package javax.xml.catalog;
public final class CatalogFeatures {
    static final int INIT = jakarta.servlet.http.Sibling.initialize();
    public static CatalogFeatures defaults() { return null; }
}
JAVA
cat >"$work/PriorityProbe.java" <<'JAVA'
import jakarta.servlet.http.*;
import javax.management.ObjectName;
import javax.xml.catalog.CatalogFeatures;
import java.util.Objects;
public class PriorityProbe {
    public static void main(String[] args) throws Exception {
        System.out.println(Sibling.calls);
        System.out.println(Sibling.call());
        Cookie cookie = new Cookie("direct", "abc");
        System.out.println(cookie.getName());
        ObjectName name = new ObjectName("domain:type=test");
        System.out.println(name.getDomain());
        System.out.println(Objects.toString("standard"));
        System.out.println(Class.forName("jakarta.servlet.http.Cookie").getMethod("getName").invoke(cookie));
        System.out.println(Class.forName("javax.management.ObjectName").getMethod("getDomain").invoke(name));
        System.out.println(Class.forName("java.util.Objects").getMethod("toString", Object.class).invoke(null, "reflective"));
        System.out.println(Sibling.calls);
        System.out.println(CatalogFeatures.defaults() == null);
        Class<?> type = Class.forName("javax.xml.catalog.CatalogFeatures");
        System.out.println(type == CatalogFeatures.class);
        System.out.println(type.getMethod("defaults").invoke(null) == null);
        System.out.println(Sibling.calls);
    }
}
JAVA
javac --release 8 -Xlint:-options -d "$work/lib" "$work"/{Sibling,Cookie,Objects,ObjectName,CatalogFeatures}.java
javac --release 8 -Xlint:-options -cp "$api:$work/lib" -d "$work/classes" "$work/PriorityProbe.java"
jar cfe "$work/app.jar" PriorityProbe -C "$work/classes" . -C "$work/lib" .
cp -r "$work/classes" "$work/web/WEB-INF/classes"
jar cf "$work/provider.jar" -C "$work/lib" .
cp "$work/provider.jar" "$work/web/WEB-INF/lib/"
jar cfe "$work/lib.war" PriorityProbe -C "$work/web" .
mkdir -p "$work/direct/WEB-INF/classes"
cp -r "$work/classes/." "$work/lib/." "$work/direct/WEB-INF/classes/"
jar cfe "$work/classes.war" PriorityProbe -C "$work/direct" .
printf 'Main-Class: PriorityProbe\nClass-Path: provider.jar\n' >"$work/manifest"
jar cfm "$work/external.jar" "$work/manifest" -C "$work/classes" .
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 |
        awk '/java.specification.version =/ {sub(/^1\./, "", $3); print $3}')
    "$java" -cp "$api:$work/app.jar" PriorityProbe >"$work/expected"
    for layout in app.jar classes.war lib.war external.jar; do
        "$cli" run --aot-cache-dir "$work/cache" --java-version "$version" "$work/$layout" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS PriorityProbe ($layout Java $version)"
        if [[ $layout == lib.war || $layout == external.jar ]]; then
            "$cli" wasm --java-version "$version" --split-jar provider.jar "$work/$layout" -o "$work/split.wasm"
            test -s "$work/split.libs/provider.wasm"
            "$cli" run --aot-cache-dir "$work/cache" "$work/split.wasm" >"$work/actual"
            diff -u "$work/expected" "$work/actual"
            echo "PASS PriorityProbe (split $layout Java $version)"
        fi
    done
done
