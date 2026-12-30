#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}/jakarta
extra=()
source tests/jakarta-extension-jars.sh
classpath=$(IFS=:; echo "${extra[*]}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
probes=(JakartaExtensionsProbe JakartaWebSocketProbe JakartaMessagePolicyProbe JakartaAuthModuleProbe JakartaAuthFactoryProbe JakartaRestProbe)
if [[ ${1:-} == --rest ]]; then probes=(JakartaRestProbe); fi
if [[ ${1:-} == --websocket ]]; then probes=(JakartaWebSocketProbe); fi
for probe in "${probes[@]}"; do
    javac --release 17 -cp "$classpath" -d "$work/$probe" "tests/fixtures/$probe.java"
    jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
    java -cp "$work/app.jar:$classpath" "$probe" >"$work/expected"
    args=()
    if [[ $probe == JakartaRestProbe ]]; then args=(-- javax.ws.rs.Path); fi
    target/debug/unjw run --java-version 25 "$work/app.jar" "${args[@]}" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS $probe"
    if [[ $probe == JakartaWebSocketProbe ]]; then
        mkdir -p "$work/$probe/META-INF/services"
        echo 'JakartaWebSocketProbe$NullProvider' >"$work/$probe/META-INF/services/jakarta.websocket.ContainerProvider"
        jar uf "$work/app.jar" -C "$work/$probe" META-INF/services
        java -cp "$work/app.jar:$classpath" "$probe" provider >"$work/expected"
        target/debug/unjw run --java-version 25 "$work/app.jar" -- provider >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (service provider)"
    fi
done
