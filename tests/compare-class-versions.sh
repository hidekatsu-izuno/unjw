#!/usr/bin/env bash
# A compatible entry point can catch errors from a newer dependency.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/ClassVersionProbe.java
dir=$work/classes/versions
cp "$dir/Future.class" "$dir/original.bin"
printf '\000\106' | dd of="$dir/Future.class" bs=1 seek=6 conv=notrunc status=none
compare() {
    local main=$1 app=$2 layout=$3
    local -a flags=()
    if [[ ${4:-} == --enable-preview ]]; then flags+=(--enable-preview); fi
    local expected=0 actual=0
    "$java" "${flags[@]}" -jar "$app" "$version" versions.Future >"$work/ref" 2>"$work/ref.err" || expected=$?
    "$cli" wasm --java-version "$version" "${flags[@]}" "$app" -o "$work/app.wasm"
    mv "$app" "$work/saved.jar"
    "$cli" run "$work/app.wasm" -- "$version" versions.Future >"$work/out" 2>"$work/out.err" || actual=$?
    if [[ $main == Signature ]]; then
        [[ $expected == 1 && ! -s $work/ref ]]
        grep -q UnsupportedClassVersionError "$work/ref.err"
    else
        [[ $expected == 0 ]]
        "$cli" run "$work/app.wasm" >"$work/unused"
        [[ $(cat "$work/unused") == started ]]
    fi
    diff -u "$work/ref" "$work/out"
    diff -u "$work/ref.err" "$work/out.err"
    [[ $actual == "$expected" ]]
    echo "PASS $layout $main (Java $version${flags[*]:+ ${flags[*]}})"
}

if [[ -z ${1:-} || $1 == --enable-preview ]]; then
    for main in ClassVersionProbe Signature; do
        jar cfe "$work/app.jar" "versions.$main" -C "$work/classes" .
        compare "$main" "$work/app.jar" JAR "${1:-}"
    done
    exit 0
fi

# Keep the newer dependency in a nested library, separate from the entry point.
loader=$(realpath "$1")
(cd "$work" && jar xf "$loader")
jar cf "$work/future.jar" -C "$work/classes" versions/Future.class
mv "$dir/Future.class" "$work/Future.class"
for layout in BOOT-INF WEB-INF; do
    launcher=JarLauncher ext=jar
    if [[ $layout == WEB-INF ]]; then launcher=WarLauncher ext=war; fi
    mkdir -p "$work/$layout/lib"
    cp "$work/future.jar" "$work/$layout/lib/"
    cp -r "$work/classes" "$work/$layout/classes"
    for main in ClassVersionProbe Signature; do
        printf 'Main-Class: org.springframework.boot.loader.launch.%s\nStart-Class: versions.%s\n' "$launcher" "$main" >"$work/manifest"
        jar c0fm "$work/app.$ext" "$work/manifest" -C "$work" org -C "$work" META-INF -C "$work" "$layout"
        compare "$main" "$work/app.$ext" "$launcher"
    done
done
