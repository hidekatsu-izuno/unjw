#!/usr/bin/env bash
# Exercise the entire source build without a JDK or external Java utilities.
set -euo pipefail
cd "$(dirname "$0")/.."
# Standard library and compiler helpers must be implemented in Rust.
java_source=$(find src -type f -name '*.java' -print -quit)
if [[ -n $java_source ]]; then
    echo "Unexpected Java implementation in src: $java_source" >&2
    exit 1
fi
cli=$PWD/target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p empty cache src/main/java/demo src/test/java/demo src/main/resources
embedded() {
    PATH="$work/empty" JAVA_HOME="$work/empty" XDG_CACHE_HOME="$work/cache" "$cli" "$@"
}
cat >src/main/java/demo/App.java <<'JAVA'
package demo;
/** A project built entirely by unjw. */
public class App {
    public static int answer() { return 42; }
    public static void main(String[] args) { System.out.println(answer()); }
}
JAVA
cat >src/test/java/demo/Check.java <<'JAVA'
package demo;
public class Check {
    public static void main(String[] args) {
        if (App.answer() != 42) throw new AssertionError();
        System.out.println("passed");
    }
}
JAVA
echo resource >src/main/resources/example.txt
cat >unjw.config.json <<'JSON'
{"project":{"name":"sample","mainClass":"demo.App"},"compile": {"args": ["--release","17"]}}
JSON
embedded compile --release 17 -d direct src/main/java/demo/App.java
test -s direct/demo/App.class
embedded build --offline --target wasm --with-javadoc --with-sources
embedded run --allow-dir "" build/sample.wasm >result
grep -qx 42 result
cp build/sample.jar first
embedded jar --offline --locked >log
grep -q 'Reusing compiled classes' log
cmp first build/sample.jar
embedded test --offline --locked --launcher demo.Check --allow-dir "" >test-result
grep -qx passed test-result
python3 - <<'PY'
import zipfile
with zipfile.ZipFile('build/sample.jar') as app:
    assert app.read('example.txt') == b'resource\n'
    assert app.read('demo/App.class')[6:8] == bytes([0, 61])
with zipfile.ZipFile('build/sample-sources.jar') as sources:
    assert sources.read('demo/App.java') == open('src/main/java/demo/App.java','rb').read()
with zipfile.ZipFile('build/sample-javadoc.jar') as docs:
    assert b'A project built entirely by unjw.' in docs.read('demo/App.html')
PY
echo 'PASS source build, JARs, documentation, Wasm, cache and tests without a JDK'

# Build the processor itself with unjw, then resolve it from a local repository.
mkdir -p tool/src/main/java/demo repo/demo/tool/1
cat >tool/unjw.config.json <<'JSON'
{"project":{"name":"tool"},"compile": {"args": ["--release","17"]}}
JSON
cat >tool/src/main/java/demo/Generator.java <<'JAVA'
package demo;

import java.util.Set;
import javax.annotation.processing.*;
import javax.lang.model.SourceVersion;
import javax.lang.model.element.TypeElement;
import javax.tools.StandardLocation;

@SupportedAnnotationTypes("*")
@SupportedSourceVersion(SourceVersion.RELEASE_17)
public class Generator extends AbstractProcessor {
    private boolean done;
    public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment round) {
        if (done || round.processingOver()) return false;
        done = true;
        if (processingEnv.getSourceVersion() != SourceVersion.RELEASE_17)
            throw new IllegalStateException("source version");
        Filer filer = processingEnv.getFiler();
        try (var in = filer.getResource(StandardLocation.ANNOTATION_PROCESSOR_PATH,
                                        "demo", "Generator.class").openInputStream()) {
            if (in.read() != 202) throw new IllegalStateException("missing processor class");
        } catch (java.io.IOException e) { throw new RuntimeException(e); }
        try {
            filer.getResource(StandardLocation.CLASS_PATH, "demo", "Generator.class");
            throw new IllegalStateException("processor leaked onto application class path");
        } catch (java.io.FileNotFoundException expected) {
            // Only the processor path contains this build dependency.
        } catch (java.io.IOException e) { throw new RuntimeException(e); }
        try (var writer = processingEnv.getFiler().createSourceFile("demo.Generated").openWriter()) {
            writer.write("package demo; class Generated { static int answer() { return "
                + processingEnv.getOptions().get("value") + "; } }");
        } catch (java.io.IOException e) { throw new RuntimeException(e); }
        return true;
    }
}
JAVA
embedded --config tool/unjw.config.json jar --offline
cp tool/build/tool.jar repo/demo/tool/1/tool-1.jar
echo '<project><groupId>demo</groupId><artifactId>tool</artifactId><version>1</version></project>' >repo/demo/tool/1/tool-1.pom
cat >unjw.config.json <<'JSON'
{"project":{"name":"sample","mainClass":"demo.App"},
 "compile": {"args": ["--release","17","-Avalue=43"]},
 "processors":["demo.Generator"],
  "buildDependencies":{"demo:tool":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
sed -i 's/return 42;/return Generated.answer();/' src/main/java/demo/App.java
embedded install --offline
embedded wasm --offline --locked
embedded run --allow-dir "" build/sample.wasm >result
grep -qx 43 result
test "$(echo *.lock)" = unjw.lock
echo 'PASS local annotation processor built and run without a JDK'
