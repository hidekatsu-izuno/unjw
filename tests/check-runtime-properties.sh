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
python3 tests/fixtures/configuration_blocks.py "$cli" "$work/settings.wasm"
# No profile is created and no Java installation is visible during guest execution.
env -u HOME -u XDG_CONFIG_HOME "$cli" run --allow-dir "" --allow-outgoing "" "$work/settings.wasm" >"$work/result"
printf 'INFO\n[DIRECT]\ntrue\ntrue\n' >"$work/expected"
diff -u "$work/expected" "$work/result"
