#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat >"$work/reference" <<'REF'
#!/usr/bin/env bash
exec java -cp "$REFERENCE_CP" ServletReferenceServer "$BASE" "$4" --listeners
REF
chmod +x "$work/reference"
for ns in jakarta javax; do
    version=11.0.27
    if [[ $ns == javax ]]; then version=9.0.118; fi
    cp="$repo/org/apache/tomcat/embed/tomcat-embed-core/$version/tomcat-embed-core-$version.jar"
    if [[ $ns == javax ]]; then
        cp="${UNJW_TOMCAT9:-$cp}:$repo/javax/annotation/javax.annotation-api/1.2/javax.annotation-api-1.2.jar"
    else
        cp+=":$repo/jakarta/annotation/jakarta.annotation-api/3.0.0/jakarta.annotation-api-3.0.0.jar"
    fi
    root="$work/$ns"
    app="$root/app"
    mkdir -p "$app/WEB-INF/classes"
    sed "s/^import jakarta\\./import $ns./" tests/fixtures/ServletResourceProbe.java >"$root/ServletResourceProbe.java"
    javac --release 17 -cp "$cp" -d "$app/WEB-INF/classes" "$root/ServletResourceProbe.java"
    javac --release 17 -cp "$cp" -d "$root/ref" tests/fixtures/ServletReferenceServer.java
    cat >"$app/WEB-INF/web.xml" <<'XML'
<web-app>
  <env-entry><env-entry-name>title</env-entry-name><env-entry-type>java.lang.String</env-entry-type><env-entry-value>a&amp;b</env-entry-value></env-entry>
  <env-entry><env-entry-name>probe.ServletResourceProbe/limit</env-entry-name><env-entry-type>java.lang.Integer</env-entry-type><env-entry-value>17</env-entry-value></env-entry>
  <env-entry><env-entry-name>enabled</env-entry-name><env-entry-type>java.lang.Boolean</env-entry-type><env-entry-value>true</env-entry-value></env-entry>
  <env-entry><env-entry-name>count</env-entry-name><env-entry-type>java.lang.Long</env-entry-type><env-entry-value>4294967298</env-entry-value></env-entry>
  <env-entry><env-entry-name>mark</env-entry-name><env-entry-type>java.lang.Character</env-entry-type><env-entry-value>!</env-entry-value></env-entry>
  <env-entry><env-entry-name>suffix</env-entry-name><env-entry-type>java.lang.String</env-entry-type><env-entry-value>end</env-entry-value></env-entry>
</web-app>
XML
    jar cf "$root/app.war" -C "$app" .
    BASE="$root/tomcat" REFERENCE_CP="$root/ref:$cp" python3 tests/fixtures/serve_injection.py "$work/reference" "$root/app.war" >"$root/expected"
    grep -Fxq 'a&b/17/true/!/4294967298/end/1' "$root/expected" || { cat "$root/expected"; exit 1; }
    "$cli" wasm "$root/app.war" -o "$root/app.wasm"
    python3 tests/fixtures/serve_injection.py "$cli" "$root/app.wasm" >"$root/actual"
    diff -au "$root/expected" "$root/actual"
    echo "PASS ServletResourceProbe ($ns)"

    # Tomcat 11 fails injection of the String alias on the parent class.
    alias_app="$root/aliases"
    mkdir -p "$alias_app/WEB-INF/classes"
    cp "$app/WEB-INF/web.xml" "$alias_app/WEB-INF/"
    sed "s/^import jakarta\\./import $ns./" tests/fixtures/ServletResourceAlias.java >"$root/ServletResourceAlias.java"
    javac --release 17 -cp "$cp" -d "$alias_app/WEB-INF/classes" "$root/ServletResourceAlias.java"
    jar cf "$root/aliases.war" -C "$alias_app" .
    "$cli" wasm "$root/aliases.war" -o "$root/aliases.wasm"
    python3 tests/fixtures/serve_injection.py "$cli" "$root/aliases.wasm" / >"$root/aliases.actual"
    echo 'a&b/a&b/end/a&b/end' | diff -au - "$root/aliases.actual"
    echo "PASS ServletResourceAlias ($ns)"
done

# Exercise XML-only injection targets separately from the annotation comparison.
sed -i '/<\/web-app>/d' "$app/WEB-INF/web.xml"
cat >>"$app/WEB-INF/web.xml" <<'XML'
  <env-entry><env-entry-name>deferred/lazy</env-entry-name><env-entry-type>probe.ServletResourceProbe$Lazy</env-entry-type><env-entry-value>VALUE</env-entry-value></env-entry>
  <env-entry>
    <env-entry-name>theme</env-entry-name><env-entry-type>probe.ServletResourceProbe$Mode</env-entry-type><env-entry-value>DARK</env-entry-value>
    <injection-target><injection-target-class>probe.ServletResourceProbe</injection-target-class><injection-target-name>mode</injection-target-name></injection-target>
  </env-entry>
  <env-entry>
    <env-entry-name>kind</env-entry-name><env-entry-type>java.lang.Class</env-entry-type><env-entry-value>java.lang.String</env-entry-value>
    <injection-target><injection-target-class>probe.ServletResourceProbe</injection-target-class><injection-target-name>kind</injection-target-name></injection-target>
  </env-entry>
  <env-entry>
    <env-entry-name>redirect</env-entry-name><env-entry-type>java.lang.String</env-entry-type>
    <injection-target><injection-target-class>probe.ServletResourceProbe</injection-target-class><injection-target-name>alias</injection-target-name></injection-target>
    <lookup-name>java:comp/env/title</lookup-name>
  </env-entry>
</web-app>
XML
jar cf "$root/xml.war" -C "$app" .
"$cli" wasm "$root/xml.war" -o "$root/xml.wasm"
python3 tests/fixtures/serve_injection.py "$cli" "$root/xml.wasm" '/?key=redirect' '/?key=title' >"$root/xml.actual"
sed 's|$|/DARK/java.lang.String/setter:a\&b|' "$root/expected" | diff -au - "$root/xml.actual"
echo "PASS XML env-entry targets"

for mode in cycle mismatch; do
    cp "$app/WEB-INF/web.xml" "$root/original"
    if [[ $mode == cycle ]]; then
        sed -i 's|java:comp/env/title|java:comp/env/redirect|' "$app/WEB-INF/web.xml"
        error='cyclic env-entry lookup'
    else
        sed -i 's|java.lang.Long|java.lang.Integer|' "$app/WEB-INF/web.xml"
        error='incompatible env-entry count'
    fi
    jar cf "$root/invalid.war" -C "$app" .
    if "$cli" wasm "$root/invalid.war" -o "$root/invalid.wasm" >"$root/error" 2>&1; then
        echo "Accepted invalid env-entry ($mode)" >&2
        exit 1
    fi
    grep -Fq "$error" "$root/error" || { cat "$root/error"; exit 1; }
    mv "$root/original" "$app/WEB-INF/web.xml"
    echo "PASS env-entry rejection ($mode)"
done
