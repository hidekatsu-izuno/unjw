#!/usr/bin/env bash
# A sparse launcher prefix changes the input size without changing any resource.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work" tests/fixtures/JarClassResourceProbe.java
cd "$work"
python3 - "${1:-}" <<'PY'
import sys, warnings, zipfile
warnings.filterwarnings("ignore", message="Duplicate name:")
with zipfile.ZipFile("base.jar", "w") as jar:
    jar.writestr("META-INF/MANIFEST.MF", "Manifest-Version: 1.0\nMain-Class: JarClassResourceProbe\n\n")
    jar.write("JarClassResourceProbe.class")
    for i in range(2):
        jar.write("JarClassResourceProbe$Local.class")
    jar.write("JarClassResourceProbe$Library.class")
if sys.argv[1] == "--payload":
    # Repeated blocks exercise the root ZIP view without growing the
    # deduplicated Wasm payload by the same amount.
    for path in ["unique.jar", "duplicate.jar"]:
        with zipfile.ZipFile("base.jar") as src, zipfile.ZipFile(path, "w") as out:
            for name in dict.fromkeys(src.namelist()):
                out.writestr(name, src.read(name))
            block = bytes(256 * 1024)
            for i in range(256):
                out.writestr(f"data/{i}.bin", block)
            if path == "duplicate.jar":
                name = "JarClassResourceProbe$Local.class"
                out.writestr(name, src.read(name))
    sys.exit()
with open("prefixed.jar", "wb") as out, open("base.jar", "rb") as src:
    out.seek(64 * 1024 * 1024)
    out.write(src.read())
PY
inputs=(base prefixed)
if [[ ${1:-} == --payload ]]; then inputs=(unique duplicate); fi
for input in "${inputs[@]}"; do
    /usr/bin/time -f "$input peak RSS %M KiB" "$cli" wasm --java-version 25 "$input.jar" -o "$input.wasm"
done
