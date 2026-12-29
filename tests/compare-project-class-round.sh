#!/usr/bin/env bash
# Generated class bytes must be entered even if no source was generated.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-25}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 empty src/main/java/app
echo 'package app; public class Main { Generated value; }' >src/main/java/app/Main.java
echo 'package app; @Deprecated public class Generated { public static final int VALUE=19; }' >Generated.java
flags=()
options=
if [[ $release == 25 ]]; then
    flags+=(--enable-preview)
    options=',"--enable-preview"'
    # A primitive type pattern makes javac emit a preview class (minor 65535).
    echo 'package app; @Deprecated public class Generated { public static final int VALUE=19; public boolean fits(int n) { return n instanceof byte; } }' >Generated.java
fi
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import java.io.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.tools.*;

@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_25)
public class Check extends AbstractProcessor {
    int round;
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        System.out.println("CLS preview "+processingEnv.isPreviewEnabled());
        System.out.println("CLS round "+(++round)+" "+env.processingOver()+" "+env.getRootElements().size());
        if (env.processingOver()) return true;
        try {
            if (round==1) {
                Filer f=processingEnv.getFiler();
                try (InputStream in=f.getResource(StandardLocation.CLASS_PATH,"probe","payload.bin").openInputStream();
                     OutputStream out=f.createClassFile("app.Generated").openOutputStream()) {
                    out.write(in.readAllBytes());
                }
            } else {
                var el=processingEnv.getElementUtils();
                var t=el.getTypeElement("app.Generated");
                System.out.println("CLS root "+env.getRootElements().contains(t)+" "+annotations.size()+" "+
                    env.getElementsAnnotatedWith(Deprecated.class).size());
                try (InputStream in=el.getFileObjectOf(t).openInputStream()) {
                    System.out.println("CLS bytes "+in.read());
                }
                for (Element e : t.getEnclosedElements())
                    if (e.getKind()==ElementKind.FIELD) System.out.println("CLS field "+((VariableElement)e).getConstantValue());
            }
        } catch (IOException e) { throw new RuntimeException(e); }
        return true;
    }
}
JAVA
base=repo/probe/tools/1/tools-1
javac -proc:none --release 25 -d tools Check.java
javac -proc:none --release "$release" "${flags[@]}" -d payload Generated.java
cp payload/app/Generated.class tools/probe/payload.bin
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
javac --release "$release" "${flags[@]}" -classpath "$base.jar" -processor probe.Check -d reference src/main/java/app/Main.java >expected
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile":["--release","$release"$options],
 "processors":["probe.Check"],
  "buildDependencies":{"probe:tools":{"version":"1","scope":"provided"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual || { cat actual; exit 1; }
grep '^CLS ' actual >log
diff -u expected log
unzip -p build/app.jar app/Generated.class | cmp reference/app/Generated.class -
echo "PASS generated class round, binary file content and packaged class --release $release"
