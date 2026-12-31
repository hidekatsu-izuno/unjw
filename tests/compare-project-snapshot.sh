#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p src/main/java consumer repo/demo/common
echo 'public class Common {}' >src/main/java/Common.java
echo '{"project":{"name":"common","groupId":"demo","version":"2-SNAPSHOT"}}' >unjw.config.json
echo '{"project":{"name":"consumer"},"build":{"repositories":["../repo"]}}' >consumer/unjw.config.json
echo '<metadata><versioning><release>1</release><versions><version>1</version></versions></versioning></metadata>' >repo/demo/common/maven-metadata.xml
"$cli" publish --offline --repository repo --dry-run >plan
test ! -d repo/demo/common/2-SNAPSHOT
"$cli" publish --offline --repository repo --with-sources >first
"$cli" add --config consumer/unjw.config.json --offline demo:common:2-SNAPSHOT
cp consumer/unjw.lock before
echo 'public class Common { public static int get() { return 1; } }' >src/main/java/Common.java
"$cli" publish --offline --repository repo --locked >second
"$cli" install --config consumer/unjw.config.json --offline --locked
cmp before consumer/unjw.lock
"$cli" update --config consumer/unjw.config.json --offline demo:common
python3 - <<'PY'
from pathlib import Path
from xml.etree import ElementTree as ET
import re, hashlib
base = Path('repo/demo/common')
snap = base/'2-SNAPSHOT'
v = ET.parse(base/'maven-metadata.xml').find('versioning')
assert v.findtext('release') == '1'
assert [e.text for e in v.find('versions')] == ['1','2-SNAPSHOT']
meta = ET.parse(snap/'maven-metadata.xml').find('versioning')
assert meta.findtext('snapshot/buildNumber') == '2'
stamp = meta.findtext('snapshot/timestamp')
assert re.fullmatch(r'\d{8}\.\d{6}', stamp)
entries = {(n.findtext('extension'),n.findtext('classifier')):n.findtext('value') for n in meta.find('snapshotVersions')}
assert entries['jar','sources'].endswith('-1')
assert entries['jar',None] == entries['pom',None] == '2-'+stamp+'-2'
assert len(list(snap.glob('*.jar'))) == 3
assert len(list(snap.glob('*.pom'))) == 2
for path in [*base.rglob('*.xml'),*snap.glob('*.jar'),*snap.glob('*.pom')]:
    for ext in ['md5','sha1','sha256','sha512']:
        assert Path(str(path)+'.'+ext).read_text() == hashlib.new(ext,path.read_bytes()).hexdigest()
assert '-1.jar' in Path('before').read_text()
assert '-2.jar' in Path('consumer/unjw.lock').read_text()
PY
echo 'PASS timestamped snapshots, metadata, checksums, lock pins and updates'
