#!/usr/bin/env bash
# Default conversion gate. --redis checks restoration across two AOT server processes.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
tomcat="$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
src=tests/fixtures/session/jnosql
war="$work/app/WEB-INF"
mkdir -p "$war/classes" "$war/lib"
sources=("$src/SessionServlet.java")
profile=()
case ${1:-} in
    --redis|--compare)
        command -v redis-server >/dev/null
        command -v redis-cli >/dev/null
        sources+=("$src/SessionDatabase.java")
        profile=(-Predis)
        ;;
    "") ;;
    *) echo "usage: $0 [--redis|--compare]" >&2; exit 2 ;;
esac
maven=(mvn -q -B -Dmaven.repo.local="$repo" -f "$src/pom.xml" "${profile[@]}" dependency:build-classpath)
"${maven[@]}" -Dmdep.outputFile="$work/cp"
runtime="$work/cp"
if (( ${#profile[@]} )); then
    runtime="$work/runtime"
    "${maven[@]}" -DincludeScope=runtime -Dmdep.outputFile="$runtime"
fi
IFS=: read -r -a jars < <(cat "$runtime"; echo)
cp "${jars[@]}" "$war/lib/"
javac --release 17 -proc:none -cp "$tomcat:$(cat "$work/cp")" -d "$war/classes" "${sources[@]}"
jar cf "$work/app.war" -C "$work/app" .
cache=()
if (( ${#profile[@]} )); then cache=(--with-aot-cache --aot-cache-dir "$work/aot"); fi
"$cli" wasm "${cache[@]}" --java-version 25 --session-store nosql:example "$work/app.war" -o "$work/app.wasm"
test -s "$work/app.wasm"
echo "PASS Eclipse JNoSQL Redis WAR conversion"
run_probe() {
    echo "$1 Wasm bytes $(wc -c < "$2/app.wasm")"
    python3 tests/fixtures/session_store.py "$cli" "$2" jnosql "$1"
}

if [[ ${1:-} == --compare ]]; then
    # Keep the exact same endpoint, only replace the provider and dependencies.
    baseline="$work/direct"
    classes="$baseline/app/WEB-INF/classes"
    mkdir -p "$classes/META-INF"
    sed '/^@WebServlet/d' tests/fixtures/SessionStoreProbe.java >"$baseline/SessionStoreProbe.java"
    javac --release 17 -proc:none -cp "$tomcat:$(cat "$work/cp")" -d "$classes" \
        "$baseline/SessionStoreProbe.java" "$src/SessionServlet.java" tests/fixtures/session/redis/SessionBackend.java
    echo '<beans xmlns="https://jakarta.ee/xml/ns/jakartaee" version="4.0" bean-discovery-mode="annotated"/>' >"$classes/META-INF/beans.xml"
    jar cf "$baseline/app.war" -C "$baseline/app" .
    "$cli" wasm --with-aot-cache --aot-cache-dir "$baseline/aot" --java-version 25 --session-store nosql:example:fixture "$baseline/app.war" -o "$baseline/app.wasm"
    run_probe RESP2 "$baseline"
fi
if (( ${#profile[@]} )); then
    run_probe JNoSQL "$work"
fi
