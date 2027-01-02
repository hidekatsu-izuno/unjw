#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/data" "$work/classes"
javac --release 11 -d "$work/classes" tests/fixtures/AgentSearchProbe.java
printf 'A' >"$work/classes/shared"
printf 'Main-Class: AgentSearchProbe\nLauncher-Agent-Class: AgentSearchProbe\n' >"$work/manifest"
jar cfm "$work/app.jar" "$work/manifest" -C "$work/classes" .
for scope in system boot; do
    name='sys #.jar'
    type=LateType
    if [[ $scope == boot ]]; then name=boot.jar; type=BootType; fi
    printf '%s' "$scope" >"$work/shared"
    printf '%s' "$scope" >"$work/only-$scope"
    javac --release 11 -d "$work/$scope" "tests/fixtures/agentappend/$type.java"
    jar cf "$work/data/$name" -C "$work/$scope" . -C "$work" shared -C "$work" "only-$scope"
done
compare() {
    local app=$1
    "$java" -Xshare:off "-Dbase=$work/data" -jar "$app" >"$work/expected"
    "$cli" wasm --java-version "$version" "$app" -o "$work/app.wasm"
    mv "$app" "$work/removed"
    "$cli" run --allow-dir "$work/data::/data" -Dbase=/data "$work/app.wasm" >"$work/actual" || {
        diff -u "$work/expected" "$work/actual" || true
        exit 1
    }
    diff -u "$work/expected" "$work/actual"
    mv "$work/removed" "$app"
    echo "PASS AgentSearchProbe (${app##*/}, Java $version)"
}
if [[ -n ${UNJW_BOOT_TOOLS:-} ]]; then
    unzip -p "$UNJW_BOOT_TOOLS" META-INF/loader/spring-boot-loader.jar >"$work/loader.jar"
    (cd "$work/classes" && jar xf "$work/loader.jar" org META-INF)
    javac --release 17 -d "$work/nested" tests/fixtures/boot/BootAgentSearchProbe.java
    # The system loader's appended JAR must win over this nested definition.
    printf 'package agentappend; public class LateType { public static int compute(int x) { return -1; } }\n' >"$work/LateType.java"
    javac --release 17 -d "$work/nested" "$work/LateType.java"
    printf 'N' >"$work/nested/shared"
    for ext in jar war; do
        if [[ $ext == jar ]]; then prefix=BOOT-INF launcher=JarLauncher
        else prefix=WEB-INF launcher=WarLauncher
        fi
        mkdir -p "$work/$prefix"
        cp -r "$work/nested" "$work/$prefix/classes"
        printf 'Main-Class: org.springframework.boot.loader.launch.%s\nStart-Class: BootAgentSearchProbe\nLauncher-Agent-Class: AgentSearchProbe\n' "$launcher" >"$work/manifest"
        jar c0fm "$work/boot.$ext" "$work/manifest" -C "$work/classes" . -C "$work" "$prefix"
    done
fi
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {print $3}')
    compare "$work/app.jar"
    if [[ -n ${UNJW_BOOT_TOOLS:-} && $version -ge 17 ]]; then
        compare "$work/boot.jar"
        compare "$work/boot.war"
    fi
done
