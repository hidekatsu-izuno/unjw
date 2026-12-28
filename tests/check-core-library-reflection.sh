#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cli=${UNJW_CLI:-target/debug/unjw}
out=$work/classes
cat >"$work/Old.java" <<'END'
public class Old { public static strictfp void strict() {} }
END
javac --release 8 -Xlint:-options -d "$out" "$work/Old.java"
javac --release 25 -d "$out" tests/fixtures/CoreLibraryReflectionProbe.java
# Keep the member flags but change the class file version. Break the outer
# method and record accessor without changing their referring attributes.
python3 - "$out" <<'PY'
import sys,struct
from pathlib import Path
p=Path(sys.argv[1])
o=p/'Old.class'
b=o.read_bytes()
assert b'\x08\x09' in b
o.write_bytes(b[:4]+struct.pack('>HH',3,45)+b[8:])
o=p/'Outer.class'
b=o.read_bytes()
assert b.count(b'hostMethod')==1
o.write_bytes(b.replace(b'hostMethod',b'goneMethod'))
o=p/'Broken.class'
b=bytearray(o.read_bytes())
i=10;j=1
u=lambda at:struct.unpack_from('>H',b,at)[0]
names={}
while j<u(8):
 t=b[i];i+=1
 if t==1:
  n=u(i);names[bytes(b[i+2:i+2+n])]=j;i+=2+n
 else:
  i+={3:4,4:4,5:8,6:8,7:2,8:2,9:4,10:4,11:4,12:4,15:3,16:2,17:4,18:4,19:2,20:2}[t]
  if t in (5,6):j+=1
 j+=1
key=struct.pack('>HHH',1,names[b'value'],names[b'()I'])
assert b.count(key)==1
i=b.index(key)
struct.pack_into('>H',b,i+2,names[b'Broken'])
o.write_bytes(b)
PY
jar cfe "$work/app.jar" CoreLibraryReflectionProbe -C "$out" .
"$cli" run --java-version 25 "$work/app.jar"
cat >"$work/B.java" <<'END'
package access;
class A {
    static int calls;
    public static void hello() { calls++; }
}
public class B extends A {
    public static int count() { return calls; }
}
END
javac --release 8 -Xlint:-options -d "$work/handles" "$work/B.java" tests/fixtures/CoreLibraryHandleProbe.java
jar cfe "$work/handles.jar" CoreLibraryHandleProbe -C "$work/handles" .
"$cli" run --java-version 25 "$work/handles.jar"
