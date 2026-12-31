#!/usr/bin/env bash
# User overrides are API inputs only. No host profile is preopened.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=target/debug/unjw
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/UserConfigurationProbe.java
jar cfe "$work/probe.jar" UserConfigurationProbe -C "$work/classes" .
printf 'user\nuser.invalid\nfile\n' >"$work/user"
mkdir "$work/empty"
echo '{"run": {"args": ["-Djava.home=/jdk"]}}' >"$work/unjw.config.json"
check() {
    local expected=$1
    shift
    HOME="$home" XDG_CONFIG_HOME="$xdg" "$cli" run --allow-dir "$work/other::/other" "$@" \
        "$work/probe.wasm" -- "$dir" "$root" >"$work/result"
    diff -u "$work/$expected" "$work/result"
}
if (($# == 0)); then set -- 8 11 17 21 25; fi
for version in "$@"; do
    dir=conf
    if [[ $version == 8 ]]; then dir=lib; fi
    home="$work/home-$version"
    xdg="$work/xdg-$version"
    base=$xdg
    if [[ $(uname) == Darwin ]]; then base="$home/Library/Application Support"; fi
    root="$base/unjw"
    mkdir -p "$work/other/$dir"
    printf 'custom=other\n' >"$work/other/$dir/logging.properties"
    "$cli" wasm --java-version "$version" "$work/probe.jar" -o "$work/probe.wasm"
    HOME="$home" XDG_CONFIG_HOME="$xdg" "$cli" run --allow-dir "" "$work/probe.wasm" -- "$dir" "$root" >"$work/default"
    grep -qx null "$work/default"
    grep -qx direct "$work/default"
    test ! -e "$root"
    mkdir -p "$root/$dir"
    printf 'custom=user\n' >"$root/$dir/logging.properties"
    printf 'http.proxyHost=user.invalid\n' >"$root/$dir/net.properties"
    printf 'javax.xml.accessExternalStylesheet=file\n' >"$root/$dir/jaxp.properties"
    check user
    HOME="$home" XDG_CONFIG_HOME="$xdg" "$cli" run "$work/probe.wasm" -- "$dir" /unmapped visible >"$work/result"
    diff -u "$work/user" "$work/result"
    HOME="$home" XDG_CONFIG_HOME="$xdg" "$cli" --config "$work/unjw.config.json" run -- --allow-dir "" \
        "$work/probe.wasm" -- "$dir" "$root" >"$work/result"
    diff -u "$work/default" "$work/result"
    check default "-Djava.home=$root"
    check default --allow-dir "$work/empty::$root"
    mv "$root/$dir/net.properties" "$work/net-$version"
    ln -s "$work/net-$version" "$root/$dir/net.properties"
    printf 'user\ndirect\nfile\n' >"$work/partial"
    check partial
    unlink "$root/$dir/net.properties"
    ln "$work/net-$version" "$root/$dir/net.properties"
    check partial
    unlink "$root/$dir/net.properties"
    mv "$work/net-$version" "$root/$dir/net.properties"
    mv "$root/$dir" "$work/dir-$version"
    ln -s "$work/dir-$version" "$root/$dir"
    if HOME="$home" XDG_CONFIG_HOME="$xdg" "$cli" run --allow-dir "" "$work/probe.wasm" -- "$dir" "$root" >"$work/result" 2>"$work/error"; then
        echo "accepted linked settings directory" >&2
        exit 1
    fi
    grep -q FileNotFoundException "$work/error"
    unlink "$root/$dir"
    mkdir "$root/$dir"
    mkfifo "$root/$dir/net.properties"
    check default
    unlink "$root/$dir/net.properties"
    rmdir "$root/$dir"
    mv "$work/dir-$version" "$root/$dir"
    if [[ $(uname) != Darwin ]]; then
        mkdir -p "$home/.config"
        mv "$root" "$home/.config/"
        check default
        xdg=relative
        root="$home/.config/unjw"
        check user
    fi
    echo "PASS UserConfigurationProbe Java $version"
done
