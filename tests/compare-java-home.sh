#!/usr/bin/env bash
# Guest paths are unjw-specific. No access to the host JDK is required.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/JavaHomeProbe.java
jar cfe "$work/app.jar" JavaHomeProbe -C "$work/classes" .
echo '{"run": {"args": ["-Djava.home=/from-config"]}}' > "$work/unjw.config.json"
export HOME="$work/home"
unset XDG_CONFIG_HOME
guest="$HOME/.config/unjw"
if [[ $(uname) == Darwin ]]; then guest="$HOME/Library/Application Support/unjw"; fi
for version in 8 11 17 21 25; do
    wasm="$work/app.wasm"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$wasm"
    env -u HOME -u XDG_CONFIG_HOME "$cli" run "$wasm" -- no-home
    "$cli" run --allow-dir "" "$wasm" -- "$guest"
    test ! -e "$guest"
    if [[ $(uname) != Darwin ]]; then
        XDG_CONFIG_HOME="$work/custom" "$cli" run --allow-dir "" "$wasm" -- "$work/custom/unjw"
        XDG_CONFIG_HOME=relative "$cli" run --allow-dir "" "$wasm" -- "$guest"
    fi
    "$cli" --config "$work/unjw.config.json" run -- "$wasm" -- /from-config
    "$cli" --config "$work/unjw.config.json" run -- -Djava.home=/explicit "$wasm" -- /explicit
    root="$work/root-$version"
    mkdir -p "$root$guest"
    "$cli" run --allow-dir "$root::/" "$wasm" -- "$guest" original
    grep -q 'key="location" value="original"' "$root/.systemPrefs/prefs.xml"
    test ! -e "$root$guest/.systemPrefs"
    "$cli" run --allow-dir "$root::/" "-Djava.home=$guest" "$wasm" -- "$guest" override
    grep -q 'key="location" value="override"' "$root$guest/.systemPrefs/prefs.xml"
    echo "PASS JavaHomeProbe (Java $version)"
done
