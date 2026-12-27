#!/usr/bin/env bash
# Inspect the linked CLI and an application that uses every bundled settings file.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat > "$work/Settings.java" <<'JAVA'
import java.net.ProxySelector;
import java.net.URI;
import java.util.logging.LogManager;
import javax.xml.XMLConstants;
import javax.xml.transform.TransformerFactory;
import javax.xml.validation.SchemaFactory;

public final class Settings {
    public static void main(String[] args) {
        System.out.println(LogManager.getLogManager().getProperty(".level"));
        System.out.println(ProxySelector.getDefault().select(URI.create("http://localhost/")));
        System.out.println(TransformerFactory.newInstance() != null);
        System.out.println(SchemaFactory.newInstance(XMLConstants.W3C_XML_SCHEMA_NS_URI) != null);
    }
}
JAVA
javac --release 8 -Xlint:-options -d "$work" "$work/Settings.java"
jar cfe "$work/settings.jar" Settings -C "$work" Settings.class
"$cli" wasm --java-version 25 "$work/settings.jar" -o "$work/settings.wasm"
python3 - "$cli" "$work/settings.wasm" <<'PY'
import mmap
from pathlib import Path
import sys

blocks = Path("src/runtime_data/configuration")
for path, copies in zip(sys.argv[1:], (1, 0)):
    with open(path, "rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as data:
        for name in ("logging", "net", "jaxp"):
            block = (blocks / (name + ".properties.lz4")).read_bytes()
            pos = data.find(block)
            if (pos >= 0) != bool(copies) or (pos >= 0 and data.find(block, pos + 1) >= 0):
                raise SystemExit(f"{path} expected {copies} copies of {name}")
            print(f"PASS {Path(path).name} {name} {len(block)} bytes x {copies}")
PY
# No profile is created and no Java installation is visible during guest execution.
env -u HOME -u XDG_CONFIG_HOME "$cli" run --allow-dir "" --allow-outgoing "" "$work/settings.wasm" >"$work/result"
printf 'INFO\n[DIRECT]\ntrue\ntrue\n' >"$work/expected"
diff -u "$work/expected" "$work/result"
