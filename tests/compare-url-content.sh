#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/classes/data"
printf '\000\377\101' >"$work/classes/data/probe.bin"
probe=UrlContentProbe
if [[ ${1:-} == --mime ]]; then
    shift
    probe=JarMimeProbe
    printf '\211PNG\r\n\032\n' >"$work/classes/data/image.bin"
    printf '<html>probe</html>' >"$work/classes/data/page.bin"
    printf 'abcdef' >"$work/classes/data/unknown.xyzabc"
elif [[ ${1:-} == --audio ]]; then
    shift
    probe=AudioContentProbe
    python3 - "$work/classes/data/silence.wav" <<'WAV'
import sys, wave
with wave.open(sys.argv[1], "wb") as out:
    out.setparams((1, 2, 8000, 0, "NONE", "not compressed"))
    out.writeframes(bytes(1600))
WAV
elif [[ ${1:-} == --image ]]; then
    shift
    probe=ImageContentProbe
    # Two RGBA pixels, opaque red and half-transparent green.
    echo 'iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAYAAAD0In+KAAAAD0lEQVR4nGP4z8DwHwgbABB5A359Y87XAAAAAElFTkSuQmCC' | base64 -d >"$work/classes/data/pixels.png"
elif [[ ${1:-} == --plain ]]; then
    shift
    probe=PlainContentProbe
    printf "hi" >"$work/classes/data/message.txt"
elif [[ ${1:-} == --flashpix ]]; then
    shift
    probe=FlashPixProbe
elif [[ ${1:-} == --factory ]]; then
    shift
    probe=ContentFactoryProbe
    printf '\052' >"$work/classes/data/sample.bin"
fi
javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
compare() {
    local archive=$1 layout=$2
    "$java" -Djava.awt.headless=true -Djavax.accessibility.assistive_technologies= -jar "$archive" >"$work/ref"
    local options=()
    if [[ $archive == *.war ]]; then options=(--command); fi
    "$cli" wasm --java-version "$version" "${options[@]}" "$archive" -o "$work/app.wasm"
    mv "$archive" "$archive.saved"
    "$cli" run "$work/app.wasm" -- virtual >"$work/out"
    diff -u "$work/ref" "$work/out"
    echo "PASS $probe ($layout, Java $version)"
}

if [[ -z ${1:-} ]]; then
    jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
    compare "$work/app.jar" JAR
    exit 0
fi

loader=$(realpath "$1")
(cd "$work" && jar xf "$loader" org META-INF)
jar cf "$work/content.jar" -C "$work/classes" data
for layout in BOOT-INF WEB-INF; do
    launcher=JarLauncher ext=jar
    if [[ $layout == WEB-INF ]]; then launcher=WarLauncher ext=war; fi
    mkdir -p "$work/$layout/lib" "$work/$layout/classes"
    cp "$work/content.jar" "$work/$layout/lib/"
    cp "$work/classes/"*.class "$work/$layout/classes/"
    printf 'Main-Class: org.springframework.boot.loader.launch.%s\nStart-Class: %s\n' "$launcher" "$probe" >"$work/manifest"
    jar c0fm "$work/app.$ext" "$work/manifest" -C "$work" org -C "$work" META-INF -C "$work" "$layout"
    compare "$work/app.$ext" "$launcher"
done
