#!/usr/bin/env bash
# Compile against the old API, then deploy the replacement via manifest Class-Path.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=$(command -v "${UNJW_REFERENCE_JAVA:-java}")
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
main=DefaultDispatchProbe
sources=(tests/fixtures/DefaultDispatchProbe.java)
if [[ ${1:-} == --reflect ]]; then
    main=ReflectDefaultDispatchProbe
    sources+=(tests/fixtures/ReflectDefaultDispatchProbe.java)
fi
javac --release 8 -Xlint:-options -d "$work/classes" "${sources[@]}"
cd "$work"
cat >Replacement.java <<'JAVA'
package app;
interface Right { default String value() { return "right"; } }
interface Old { String value(); }
interface B { default int f(int i) { return 2; } }
interface Re extends A { int f(int i); }
abstract class Foo { public abstract int f(int i); }
class ProtectedBase { protected int f(int i) { return 11; } }
class PackageBase { int f(int i) { return 21; } }
class PrivateBase { private int f(int i) { return 31; } }
class StaticBase { public static int f(int i) { return 41; } }
JAVA
javac --release 8 -Xlint:-options -cp classes -d replacement Replacement.java
jar cf api.jar -C replacement .
printf 'Main-Class: app.%s\nClass-Path: api.jar\n' "$main" >manifest
mkdir -p consumer/app
for file in classes/app/*.class; do
    if [[ ! -e replacement/${file#classes/} ]]; then cp "$file" consumer/app/; fi
done
jar cfm app.jar manifest -C consumer .
# The platform frame line numbers are profiled for JDK 21 and 25.
args=()
if (( version >= 21 )); then args+=(trace); fi
"$java" -jar app.jar "${args[@]}" >expected
"$cli" wasm --java-version "$version" app.jar -o app.wasm
mv api.jar replaced.jar
"$cli" run app.wasm -- "${args[@]}" >actual
diff -u expected actual
echo "PASS $main (Java $version)"
