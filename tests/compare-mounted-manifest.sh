#!/usr/bin/env bash
# Resolve dependencies supplied after compilation, without a deployment index.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
release=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/MountedManifestProbe.java
jar cfe "$work/app.jar" MountedManifestProbe -C "$work/classes" .
"$cli" wasm --java-version "$release" "$work/app.jar" -o "$work/app.wasm"
echo 'package plugin; public class Message { static { System.out.println("transitive"); } }' >"$work/Message.java"
echo 'package loose; public class Entry { static { System.out.println("directory"); } }' >"$work/Entry.java"
echo 'package plugin; public class Versioned { static { System.out.println("query"); } }' >"$work/Versioned.java"
javac --release 8 -Xlint:-options -d "$work" "$work/Message.java" "$work/Entry.java" "$work/Versioned.java"
python3 - "$work" <<'PY'
from pathlib import Path
import sys, zipfile
work = Path(sys.argv[1])
root = work / 'plugins'
(root / 'lib').mkdir(parents=True)
directory = root / 'loose classes'
(directory / 'loose').mkdir(parents=True)
(directory / 'loose/Entry.class').write_bytes((work / 'loose/Entry.class').read_bytes())
(directory / 'shared.txt').write_text('D')
(directory / 'data %20#?.txt').write_text('F')
(root / 'outside.txt').write_text('X')
(root / 'plain.txt').write_text('F')
(root / 'plain.txt?v=1').write_text('W')
def make(name, marker, deps=None):
    with zipfile.ZipFile(root / name, 'w') as jar:
        if deps:
            jar.writestr('META-INF/MANIFEST.MF', 'Manifest-Version: 1.0\r\nClass-Path: '+deps+'\r\n\r\n')
        jar.writestr('shared.txt', marker)
        if marker == 'T':
            jar.write(work / 'plugin/Message.class', 'plugin/Message.class')
            jar.writestr('unique.txt', 'T')
        if marker == 'V':
            jar.write(work / 'plugin/Versioned.class', 'plugin/Versioned.class')
make('app.jar', 'A', 'lib/b.jar bad.jar lib/\r\n c.jar lib/b.jar')
make('lib/b.jar', 'B', 'missing.jar dep%20one.jar ../loose%20classes/ ?query.jar rev.jar?v=1+2%20a')
make('lib/?query.jar', 'Q')
make('lib/b.jar?query.jar', 'W')
make('lib/rev.jar?v=1+2 a', 'V')
make('lib/rev.jar', 'R')
make('lib/dep one.jar', 'T', '../app.jar')
make('bad.jar', 'X', 'ignored.jar unknown-handler:item')
make('ignored.jar', 'Y')
make('lib/c.jar', 'C')
make('last.jar', 'L')
PY
"$java" -jar "$work/app.jar" "file:$work/plugins/" >"$work/ref"
"$cli" run --allow-dir "$work/plugins::/plugins" "$work/app.wasm" -- file:/plugins/ >"$work/out" || { cat "$work/ref" "$work/out"; exit 1; }
diff -u "$work/ref" "$work/out"
echo "PASS MountedManifestProbe (Java $release)"
