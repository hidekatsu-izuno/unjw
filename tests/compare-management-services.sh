#!/usr/bin/env bash
# Exercise the optional Rust listener and the OpenTelemetry provider independently.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
src=tests/fixtures/otel-provider
web=$work/war/WEB-INF
mkdir -p "$web/lib" "$work/cache"
chmod 700 "$work/cache"
javac --release 11 -d "$work/api" "$src"/io/opentelemetry/context/*.java
jar cf "$web/lib/provider.jar" -C "$work/api" .
javac --release 11 -cp "$work/api" -d "$web/classes" "$src"/{ProviderProbe,ManagementProbe}.java
java -cp "$web/classes:$work/api" ProviderProbe >"$work/application"
printf '%s\n' true 0 direct true reflective 0 >"$work/runtime"
rustc --edition 2024 crates/unjw-remote-rmi/examples/javac-api.rs -o "$work/javac-api"
"$work/javac-api" "$work/signatures"
javac --release 11 -cp "$work/signatures" -d "$work/endpoint" \
    tests/fixtures/{OptionalJmxServer,SslRmiHandshakeProbe}.java
javac --release 11 -d "$work/client" tests/fixtures/{OptionalJmxClient,SslRmiHandshakeProbe}.java
for listener in local linked; do
    if [[ $listener == linked ]]; then
        jar cf "$web/lib/endpoint.jar" -C "$work/endpoint" .
    fi
    jar cfe "$work/app.war" ManagementProbe -C "$work/war" .
    for provider in application runtime; do
        flags=()
        if [[ $provider == runtime ]]; then flags+=(--enable-opentelemetry); fi
        "$cli" wasm --command --java-version 25 "${flags[@]}" "$work/app.war" \
            -o "$work/$listener-$provider.wasm"
    done
done
python3 tests/fixtures/management_services.py "$cli" "$work"
