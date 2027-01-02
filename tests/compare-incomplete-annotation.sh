#!/usr/bin/env bash
# Compile an annotation user against a previous version with fewer members.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/classes"
cat > "$work/OldClient.java" <<'JAVA'
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
@Retention(RetentionPolicy.RUNTIME)
@interface EvolvingAnnotation { String stable(); }
@EvolvingAnnotation(stable = "visible")
class OldClient {}
JAVA
javac --release 8 -Xlint:-options -d "$work/classes" "$work/OldClient.java"
javac --release 8 -Xlint:-options -cp "$work/classes" -d "$work/classes" tests/fixtures/IncompleteAnnotationProbe.java
jar cfe "$work/app.jar" IncompleteAnnotationProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/ref"
if (( $# == 0 )); then set -- 25; fi
for version in "$@"; do
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" >"$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS incomplete annotation (Java $version)"
done
