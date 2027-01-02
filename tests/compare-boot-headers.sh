#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
loader=$(realpath "${1:?specify spring-boot-loader.jar}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/lib"
printf 'from dependency' > "$work/lib/dependency.txt"
javac --release 17 -d "$work/classes" tests/fixtures/BootHeaderProbe.java
printf 'from app' > "$work/classes/app.txt"
(cd "$work" && jar xf "$loader" org META-INF)
for layout in BOOT-INF WEB-INF; do
    launcher=JarLauncher ext=jar
    if [[ $layout == WEB-INF ]]; then launcher=WarLauncher ext=war; fi
    mkdir -p "$work/$layout/lib"
    cp -r "$work/classes" "$work/$layout/"
    jar --create --date=2020-02-04T06:08:10Z --file "$work/$layout/lib/dep.jar" -C "$work/lib" .
    printf 'Main-Class: org.springframework.boot.loader.launch.%s\nStart-Class: BootHeaderProbe\n' "$launcher" >"$work/manifest"
    app="$work/app.$ext"
    jar --create --no-compress --date=2021-02-04T06:08:10Z --file "$app" --manifest "$work/manifest" -C "$work" org -C "$work" META-INF -C "$work" "$layout"
    options=()
    if [[ $layout == WEB-INF ]]; then options=(--command); fi
    mv "$app" "$work/base.zip"
    for mode in stored stream zip64; do
        if [[ $mode == stored ]]; then
            cp "$work/base.zip" "$app"
        else
            python3 - "$work/base.zip" "$app" "$layout" "$mode" <<'PYZIP'
import io
import sys
import zipfile

source, app, layout, mode = sys.argv[1:]

# A non-seekable destination makes ZipFile emit trailing data descriptors.
class Stream(io.BytesIO):
    def seek(self, *args):
        raise io.UnsupportedOperation

buffer = Stream() if mode == "stream" else io.BytesIO()
with zipfile.ZipFile(source) as src, zipfile.ZipFile(buffer, "w") as dst:
    for entry in src.infolist():
        data = src.read(entry)
        if entry.filename.startswith(layout + "/classes/") and not entry.is_dir():
            entry.compress_type = zipfile.ZIP_DEFLATED
            entry.comment = b"member"
            entry.extra = bytes.fromhex("ef be 03 00 61 62 63")
            # force_zip64 adds a local extra field even for a small file.
            with dst.open(entry, "w", force_zip64=mode == "zip64") as member:
                member.write(data)
        else:
            dst.writestr(entry, data)
with open(app, "wb") as output:
    output.write(buffer.getvalue())
PYZIP
        fi
        touch -d @1700000000.654 "$app"
        java -jar "$app" >"$work/ref"
        target/debug/unjw wasm --java-version 25 "${options[@]}" "$app" -o "$work/app.wasm"
        mv "$app" "$app.saved"
        target/debug/unjw run "$work/app.wasm" -- >"$work/out"
        diff -u "$work/ref" "$work/out"
        echo "PASS BootHeaderProbe ($layout, $mode, OpenJDK $launcher)"
    done
done
