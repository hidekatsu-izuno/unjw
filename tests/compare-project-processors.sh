#!/usr/bin/env bash
# Use OpenJDK to prepare the processor fixture and check the resulting JAR.
# All unjw steps must work without external Java tools.
set -euo pipefail
cd "$(dirname "$0")/.."
unjw="$PWD/target/debug/unjw"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir empty
embedded() {
    PATH="$work/empty" JAVA_HOME="$work/empty" "$unjw" "$@"
}
mkdir -p src/main/java processor repo/demo/tool/1
cat >Tool.java <<'JAVA'
package demo;
import java.util.Set;
import javax.annotation.processing.*;
import javax.lang.model.element.TypeElement;
import javax.tools.StandardLocation;
@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_17)
public class Tool extends AbstractProcessor {
    @java.lang.annotation.Retention(java.lang.annotation.RetentionPolicy.SOURCE)
    public @interface Marker {}
    private boolean done;
    public boolean process(Set<? extends TypeElement> types, RoundEnvironment round) {
        if (done || round.processingOver()) return false;
        done = true;
        try {
            var filer = processingEnv.getFiler();
            try (var w = filer.createSourceFile("Generated").openWriter()) {
                w.write("class Generated { static String message() { return \"ok\"; } }");
            }
            try (var out = filer.createResource(StandardLocation.CLASS_OUTPUT, "", "generated.txt").openOutputStream()) {
                out.write(77);
            }
        } catch (java.io.IOException ex) { throw new RuntimeException(ex); }
        return true;
    }
}
JAVA
javac --release 17 -proc:none -d processor Tool.java
echo hidden >processor/tool-only.txt
jar cf repo/demo/tool/1/tool-1.jar -C processor .
echo '<project><groupId>demo</groupId><artifactId>tool</artifactId><version>1</version></project>' >repo/demo/tool/1/tool-1.pom
cat >src/main/java/Main.java <<'JAVA'
@demo.Tool.Marker
public class Main {
    public static void main(String[] args) throws Exception {
        if (Main.class.getResource("/tool-only.txt") != null) throw new AssertionError();
        if (Main.class.getResource("/demo/Tool.class") != null) throw new AssertionError();
        try (var in = Main.class.getResourceAsStream("/generated.txt")) {
            System.out.println(Generated.message() + in.read());
        }
    }
}
JAVA
cat >unjw.config.json <<'JSON'
{
  "project": {"name":"app","mainClass":"Main"},
  "processors":["demo.Tool"],
  "buildDependencies":{"demo:tool":{"version":"1","scope":"provided"}},
  "devDependencies":{"demo:not-needed-at-build-time":"1"},
  "compile": {"args": ["--release","17"]},
  "build":{"repositories":["repo"],"targets":["jar","wasm"]}
}
JSON
# Validate selection before resolution. Misspellings must never silently
# disable processing or broaden the path to unrelated test artifacts.
cp unjw.config.json valid.json
for change in 's/demo[.]Tool"/demo.Tool","demo.Tool"/' 's/demo[.]Tool"/bad-name"/' '/"buildDependencies"/d'; do
    sed "$change" valid.json >unjw.config.json
    if embedded build --offline >out 2>err; then exit 1; fi
    grep -qi processor err
    test ! -f unjw.lock
done
cp valid.json unjw.config.json
embedded build --offline
test "$(echo *.lock)" = unjw.lock
grep -q '"processors":' unjw.lock
# A missing processor graph cannot be silently added in locked mode.
cp unjw.lock original
python3 - <<'PY'
import json
lock = json.load(open("original"))
del lock["processors"]
json.dump(lock, open("unjw.lock", "w"))
PY
cp unjw.lock incomplete
if embedded build --offline --locked >out 2>err; then exit 1; fi
cmp incomplete unjw.lock
cp original unjw.lock
embedded build --offline --locked
cmp original unjw.lock
test ! -d build/lib
jar tf build/app.jar >entries
grep '^Generated.class$' entries
grep '^generated.txt$' entries
if grep -E 'demo/Tool|tool-only|Generated.java' entries; then exit 1; fi
java -jar build/app.jar >expected
grep -qx ok77 expected
embedded run --allow-dir "" build/app.wasm >actual
diff -u expected actual
sed -i '/not-needed-at-build-time/d' unjw.config.json
mkdir -p src/test/java
cat >src/test/java/MainTest.java <<'JAVA'
@demo.Tool.Marker
public class MainTest {
    public static void main(String[] args) throws Exception {
        if (MainTest.class.getResource("/tool-only.txt") != null) throw new AssertionError();
        if (MainTest.class.getResource("/demo/Tool.class") != null) throw new AssertionError();
        Main.main(args);
    }
}
JAVA
embedded test --offline --launcher MainTest --allow-dir "" >actual
diff -u expected actual
echo 'PASS annotation processing and runtime isolation'
