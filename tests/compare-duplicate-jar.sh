#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/DuplicateJarProbe.java
cd "$work"
mkdir data
python3 - <<'PY'
from zipfile import ZipFile, ZipInfo, ZIP_STORED, ZIP_DEFLATED
import warnings
warnings.filterwarnings('ignore', message='Duplicate name:')
for jar in ['a', 'b']:
    with ZipFile('data/' + jar + '.jar', 'w') as z:
        for i, name in enumerate(['shared.txt', 'other', 'shared.txt', 'tail']):
            entry = ZipInfo(name)
            entry.comment = ('entry-' + str(i)).encode()
            z.writestr(entry, (jar.upper() if i == 0 else jar) * (i + 1),
                       ZIP_DEFLATED if i == 0 else ZIP_STORED)
PY
echo 'Class-Path: data/a.jar data/b.jar' > manifest
jar cfme app.jar manifest DuplicateJarProbe -C classes .
"$java" -jar app.jar data/a.jar > expected
"$cli" wasm --java-version "$version" app.jar -o app.wasm
mv data originals
"$cli" run --allow-dir "$work/originals::/data" app.wasm -- /data/a.jar > actual
diff -u expected actual
echo "PASS DuplicateJarProbe (Java $version)"
