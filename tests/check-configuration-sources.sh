#!/usr/bin/env bash
# Run under tools/low-load. Report sources only when a Java API reads them.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/ConfigurationAccessProbe.java
jar cfe "$work/app.jar" ConfigurationAccessProbe -C "$work/classes" .
echo '{"run": {"args": ["--trace-config-sources"]}}' >"$work/trace.json"

probe() {
    local api=$1 expected=$2 trace=$3
    shift 3
    local -a opts=(run --trace-config-sources)
    case $trace in
        off) opts=(run); trace='' ;;
        json) opts=(--config "$work/trace.json" run --); trace='logging.properties user' ;;
    esac
    if ! "$cli" "${opts[@]}" "$@" "$work/app.wasm" -- "$api" >"$work/out" 2>"$work/err"; then
        cat "$work/err" >&2
        return 1
    fi
    [[ $(cut -d' ' -f1 "$work/out") == "$expected" ]] || { cat "$work/out" >&2; return 1; }
    : >"$work/expected"
    if [[ -n $trace ]]; then
        while IFS= read -r line; do echo "unjw config $line"; done <<<"$trace" >"$work/expected"
    fi
    diff -u "$work/expected" "$work/err"
}

if (($# == 0)); then set -- 8 11 17 21 25; fi
for release in "$@"; do
    "$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
    dir=conf
    if [[ $release == 8 ]]; then dir=lib; fi
    export HOME="$work/hidden-home-$release" XDG_CONFIG_HOME="$work/hidden-profile-$release"
    base="$XDG_CONFIG_HOME/unjw"
    if [[ $(uname) == Darwin ]]; then base="$HOME/Library/Application Support/unjw"; fi
    guest="$work/hidden-guest-$release"
    mkdir -p "$base/$dir" "$guest/$dir"
    probe none 0 '' --allow-dir ''
    probe logging 0 'logging.properties runtime' --allow-dir ''
    printf 'test.loaded=yes\nprivate.key=never-display\n' >"$base/$dir/logging.properties"
    echo 'http.proxyHost=private.invalid' >"$base/$dir/net.properties"
    echo 'javax.xml.accessExternalStylesheet=file' >"$base/$dir/jaxp.properties"
    probe logging 1 off --allow-dir ''
    probe logging 1 json --allow-dir ''
    probe net 1 'net.properties user' --allow-dir ''
    probe jaxp 1 'jaxp.properties user' --allow-dir ''
    : >"$guest/$dir/logging.properties"
    probe logging 0 'logging.properties mount' --allow-dir "$guest::$base"
    probe logging 0 'logging.properties java-home' --allow-dir "$guest::/jdk" -Djava.home=/jdk
    probe logging 0 'logging.properties runtime' --allow-dir "$guest::/jdk" -Djava.home=/jdk/absent
    cp "$base/$dir/logging.properties" "$guest/secret.properties"
    probe logging 1 'logging.properties explicit' --allow-dir "$guest::/jdk" -Djava.util.logging.config.file=/jdk/secret.properties
    echo 'keystore.type=hidden' >"$guest/secret.properties"
    probe security 1 $'java.security runtime\njava.security additional' --allow-dir "$guest::/jdk" -Djava.security.properties=/jdk/secret.properties
    probe security 1 $'java.security runtime\njava.security replacement' --allow-dir "$guest::/jdk" -Djava.security.properties==/jdk/secret.properties
    probe security 0 'java.security runtime' --allow-dir '' -Djava.security.properties=/jdk/secret.properties
    if ((release >= 25)); then
        echo 'include secret.properties' >"$guest/parent.properties"
        probe security 1 $'java.security runtime\njava.security additional\njava.security include' --allow-dir "$guest::/jdk" -Djava.security.properties=/jdk/parent.properties
    fi
    if ((release >= 21)); then
        echo 'javax.xml.accessExternalStylesheet=none' >"$guest/secret.properties"
        probe jaxp 0 $'jaxp.properties user\njaxp.properties additional' --allow-dir "$guest::/jdk" -Djava.xml.config.file=/jdk/secret.properties
    fi
    echo "PASS Java configuration sources ($release)"
done
