#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
server=
cleanup() {
    if [[ -n "$server" ]]; then kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true; fi
    rm -rf "$work"
}
trap cleanup EXIT
cli=target/debug/unjw
client() {
    : > "$work/port"
    "$@" >"$work/port" &
    server=$!
    for ((i=0;i<1800;i++)); do
        if grep -Eq '^[0-9]+$' "$work/port"; then break; fi
        kill -0 "$server"
        sleep .1
    done
    timeout 35s java -cp "$work/client" OptionalJmxClient "$(head -1 "$work/port")" ${tls:-}
    kill "$server"
    wait "$server" || true
    server=
}
if [[ ${1:-swing} == remote-rmi || ${1:-swing} == all || ${1:-swing} == remote-rmi-disabled ]]; then
    rustc --edition 2024 crates/unjw-remote-rmi/examples/javac-api.rs -o "$work/javac-api"
    "$work/javac-api" "$work/signatures"
    javac --release 11 -cp "$work/signatures" -d "$work/classes" \
        tests/fixtures/{OptionalJmxServer,SslRmiHandshakeProbe}.java
    if [[ $1 == remote-rmi-disabled ]]; then
        jar cfe "$work/app.jar" OptionalJmxServer -C "$work/classes" .
        if "$cli" wasm --java-version 25 "$work/app.jar" -o "$work/server.wasm" 2>"$work/error"; then
            echo "default build accepted RemoteJmxServer" >&2
            exit 1
        fi
        grep -F 'requires a build with --features remote-rmi' "$work/error"
        exit
    fi
    bash tests/rmi-test-keys.sh "$work"
    jar cfe "$work/OptionalJmxServer.jar" OptionalJmxServer -C "$work/classes" .
    javac --release 11 -d "$work/client" tests/fixtures/{OptionalJmxClient,SslRmiHandshakeProbe}.java
    cp "$work/classes/"{client,trust}.p12 "$work/client/"
    "$cli" wasm --java-version 25 "$work/OptionalJmxServer.jar" -o "$work/server.wasm"
    client "$cli" run "$work/server.wasm"
    tls=tls client "$cli" run "$work/server.wasm" -- tls
fi
if [[ ${1:-all} != remote-rmi ]]; then
    bash tests/compile-swing-reference.sh "$work"
    swing="$work/reference.jar"
    jar cf "$swing" -C "$work/models" .
    mkdir "$work/subset"
    bash tests/compile-swing-reference.sh "$work/subset" models
    javac -d "$work/laf" tests/fixtures/{OptionalSwingDependencies,OptionalSwingLaf,OptionalSwingListeners,OptionalSwingDialogs,OptionalSwingKeys,OptionalSwingRegressions}.java
    jdeps -verbose:class -filter:none "$swing" | java -cp "$work/laf" OptionalSwingDependencies "$swing"
    host=(--patch-module java.desktop="$swing:$work/host" -cp "$work/laf" javax.swing.SwingHost)
    java -Djava.awt.headless=true --patch-module "java.desktop=$work/subset/models" \
        -cp "$work/laf" OptionalSwingListeners
    java -Djava.awt.headless=true "${host[@]}" OptionalSwingListeners
    java -Djava.awt.headless=true "${host[@]}" OptionalSwingLaf "$swing"
    java -Djava.awt.headless=true \
        --add-opens java.desktop/javax.swing=ALL-UNNAMED --add-opens java.desktop/javax.swing.text=ALL-UNNAMED \
        --add-opens java.desktop/javax.swing.text.html=ALL-UNNAMED --add-opens java.desktop/javax.swing.plaf.basic=ALL-UNNAMED \
        "${host[@]}" OptionalSwingRegressions
    java -Djava.awt.headless=true -Dfile.encoding=UTF-16 "${host[@]}" OptionalSwingRegressions ascii-css
    if command -v xvfb-run >/dev/null && command -v xauth >/dev/null; then
        timeout 90s xvfb-run -a java -Djava.awt.headless=false "${host[@]}" OptionalSwingDialogs
        timeout 90s xvfb-run -a java -Djava.awt.headless=false "${host[@]}" OptionalSwingKeys
    fi
    javac --release 11 -d "$work/app" tests/fixtures/OptionalSwing.java
    jar cfe "$work/OptionalSwing.jar" OptionalSwing -C "$work/app" .
    java --patch-module "java.desktop=$work/subset/models" -jar "$work/OptionalSwing.jar" >"$work/reference"
    "$cli" wasm --java-version 25 "$work/OptionalSwing.jar" -o "$work/swing.wasm"
    "$cli" run "$work/swing.wasm" >"$work/guest"
    diff -u "$work/reference" "$work/guest"
    echo 'PASS Swing models'
fi
