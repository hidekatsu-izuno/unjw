#!/usr/bin/env bash
# API jars are used only by javac and the reference JVM.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for namespace in jakarta javax; do
    dir="$work/$namespace"
    mkdir -p "$dir/classes"
    args=()
    if [[ $namespace == jakarta ]]; then
        annotations="$repo/jakarta/annotation/jakarta.annotation-api/3.0.0/jakarta.annotation-api-3.0.0.jar"
        inject="$repo/jakarta/inject/jakarta.inject-api/2.0.1/jakarta.inject-api-2.0.1.jar"
    else
        args=(legacy) # javax.annotation 1.2 predates repeatable Resource.
        annotations="$repo/javax/annotation/javax.annotation-api/1.2/javax.annotation-api-1.2.jar"
        inject="$repo/javax/inject/javax.inject/1/javax.inject-1.jar"
    fi
    if [[ $namespace == javax ]]; then
        # Nonnull and Nullable are absent from javax.annotation-api 1.2.
        sed -e 's/^import jakarta\./import javax./' -e '/jakarta\.annotation\.N.*class.isAnnotation/d' \
            tests/fixtures/JakartaCoreProbe.java >"$dir/JakartaCoreProbe.java"
    else
        cp tests/fixtures/JakartaCoreProbe.java "$dir/"
    fi
    javac --release 17 -cp "$annotations:$inject" -d "$dir/classes" "$dir/JakartaCoreProbe.java"
    jar cfe "$dir/app.jar" JakartaCoreProbe -C "$dir/classes" .
    "$reference" -cp "$dir/app.jar:$annotations:$inject" JakartaCoreProbe "${args[@]}" >"$dir/reference"
    "$cli" wasm --java-version "$version" "$dir/app.jar" -o "$dir/app.wasm"
    "$cli" run "$dir/app.wasm" -- "${args[@]}" >"$dir/actual"
    diff -u "$dir/reference" "$dir/actual"
    echo "PASS JakartaCoreProbe ($namespace, Java $version)"
done
