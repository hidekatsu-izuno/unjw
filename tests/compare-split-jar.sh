#!/usr/bin/env bash
# Exercise shared Java state, callbacks, exceptions, resources and split loading.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p lib classes web/WEB-INF/{classes,lib}
cat > Lib.java <<'JAVA'
public class Lib {
  public interface Callback { int call(int x); }
  public static boolean accepts(Object value) { return value instanceof Callback; }
  static int state=11;
  public static int invoke(Callback c) { return Helper.dispatch(c, ++state); }
  public static String msg() { return "libraryOnlyX928563"; }
  public static String shared() { return "sharedAcrossModules"; }
  public static void fail(int n) {
      int value = Helper.dispatch(new Main(), n);
      if (value < 0) throw new IllegalStateException();
      throw new IllegalArgumentException();
  }
}
JAVA
cat > Helper.java <<'JAVA'
public class Helper extends Main {
    static String shared() { return "sharedAcrossModules"; }
    static int dispatch(Lib.Callback c, int x) {
        return c.call(x) + Lib.state;
    }
}
JAVA
cat > Main.java <<'JAVA'
public class Main implements Lib.Callback {
 public int call(int x){return x*3;}
 public static void main(String[] args)throws Exception {
  System.out.println(Lib.invoke(new Main()));
  System.out.println(Lib.accepts(new Helper()));
  System.out.println(Lib.accepts(null));
  System.out.println(Lib.accepts(new Object()));
  System.out.println(Lib.msg());
  System.out.println("mainOnlyX15498");
  System.out.println(Lib.shared() == Helper.shared());
  System.out.println(Lib.shared() == "sharedAcrossModules");
  try { Lib.fail(args.length); } catch(IllegalArgumentException e) { System.out.println(e.getStackTrace()[0].toString()); }
  System.out.println(Lib.class.getResourceAsStream("/marker.txt").read());
  try (var input = Helper.class.getResourceAsStream("/blocks.bin")) {
      System.out.println(java.util.Arrays.hashCode(input.readAllBytes()));
  }
 }
}
JAVA
javac --release 11 -d classes *.java
echo secretMarker5q984 > classes/marker.txt
jar cf lib/foo.jar -C classes Lib.class -C classes 'Lib$Callback.class' -C classes marker.txt
# Cover more than two resource blocks after dropping the library input buffers.
python3 -c 'import sys; sys.stdout.buffer.write(bytes(range(256)) * 2049 + b"tail")' > classes/blocks.bin
jar cf lib/helper.jar -C classes Helper.class -C classes blocks.bin
printf 'Main-Class: Main\nClass-Path: lib/foo.jar lib/helper.jar\n' > manifest
jar cfm app.jar manifest -C classes Main.class
java -jar app.jar >expected
"$cli" wasm app.jar -o plain.wasm
"$cli" run plain.wasm >actual
diff -u expected actual
"$cli" wasm app.jar --split-jar foo.jar --split-report deps.json -o app.wasm
"$cli" run app.wasm >actual
diff -u expected actual
python3 - <<'PY'
import hashlib, json, pathlib
read = lambda name: pathlib.Path(name).read_bytes()
part, = json.loads(read("deps.json"))["modules"]
main, lib = read("app.wasm"), read("app.libs/foo.wasm")
assert part["name"] == "foo" and part["functions"] > 0
assert part["sha256"] == hashlib.sha256(lib).hexdigest()
assert part["sources"][0]["sha256"] == hashlib.sha256(read("lib/foo.jar")).hexdigest()
for marker in [b"secretMarker5q984", "libraryOnlyX928563".encode("utf-16le")]:
    assert marker in lib and marker not in main, marker
PY
reject() {
    if "$@" >out 2>err; then
        echo "unexpected success: $*" >&2
        exit 1
    fi
}
"$cli" wasm app.jar --split-jar foo.jar --split-jar other=helper.jar -o separate.wasm
test -s separate.libs/foo.wasm
test -s separate.libs/other.wasm
python3 - <<'PY'
from pathlib import Path
images = [Path(f).read_bytes() for f in ("separate.wasm", "separate.libs/foo.wasm", "separate.libs/other.wasm")]
def locations(s):
    return [s.encode("utf-16le") in image for image in images]
assert locations("mainOnlyX15498") == [True, False, False]
assert locations("libraryOnlyX928563") == [False, True, False]
shared = locations("sharedAcrossModules")
assert not shared[0] and sum(shared) == 1
PY
"$cli" run --allow-dir "" --aot-cache-dir "$work/cache" separate.wasm >actual
if [[ $(uname -s) == Linux ]]; then
    files=("$work"/cache/*.cwasm)
    test "${#files[@]}" -eq 3
fi
diff -u expected actual
"$cli" wasm app.jar --split-jar 'both=lib/*.jar' -o grouped.wasm
test -s grouped.libs/both.wasm
"$cli" run grouped.wasm >actual
diff -u expected actual
mv app.libs/foo.wasm relocated.wasm
reject "$cli" run app.wasm
grep -q 'loading split module foo' err
reject "$cli" run --module foo=plain.wasm app.wasm
grep -q 'SHA-256 mismatch' err
"$cli" run --module foo=relocated.wasm app.wasm >actual
diff -u expected actual
reject "$cli" wasm app.jar --split-jar missing.jar
reject "$cli" wasm app.jar --split-jar foo.jar --split-jar 'other=*.jar'
reject "$cli" wasm app.jar --split-jar '../foo=foo.jar'
cp classes/Main.class web/WEB-INF/classes
cp lib/*.jar web/WEB-INF/lib
jar cf app.war -C web .
"$cli" wasm app.war --split-jar 'vendor=WEB-INF/lib/fo*.jar' --split-report web.json -o web.wasm
test -s web.libs/vendor.wasm
grep -q 'WEB-INF/lib/foo.jar' web.json
python3 - <<'PY'
from pathlib import Path
assert b"Lib.class" not in Path("web.wasm").read_bytes()
assert b"Lib.class" in Path("web.libs/vendor.wasm").read_bytes()
PY

reject "$cli" run --module vendor=plain.wasm web.wasm
grep -q 'SHA-256 mismatch' err
reject "$cli" wasm app.jar --split-jar foo.jar --split-report "$PWD/app.jar"
grep -q 'conflicting split destination' err
echo 'PASS split JAR and WAR'
