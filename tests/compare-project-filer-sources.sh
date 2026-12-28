#!/usr/bin/env bash
# A .java resource is not a compilation unit. Closing a source file is what
# publishes it to the next round, final compilation and source attachment.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 empty src/main/java/app
echo 'package app; public class Main {}' >src/main/java/app/Main.java
cat >Check.java <<'JAVA'
package probe;
import java.io.*;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.tools.*;
@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_25)
public class Check extends AbstractProcessor {
    int round;
    public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment env) {
        Filer f=processingEnv.getFiler();
        System.out.println("SOURCE "+(++round)+" "+env.processingOver()+" "+env.getRootElements());
        try {
            if (round==1) {
                try (Writer w=f.createResource(StandardLocation.SOURCE_OUTPUT,"app","Template.java").openWriter()) {
                    w.write("package app; public class Template {}");
                }
                Writer open=f.createSourceFile("app.Unfinished").openWriter();
                open.write("package app; public class Unfinished {}");
                open.flush();
                try (Writer w=f.createSourceFile("app.First").openWriter()) {
                    w.write("package app; public class First {}");
                }
            }
            if (env.processingOver()) {
                try (Writer w=f.createSourceFile("app.Last").openWriter()) {
                    w.write("package app; public class Last {}");
                }
            }
        } catch (IOException e) { throw new RuntimeException(e); }
        return true;
    }
}
JAVA
base=repo/probe/tools/1/tools-1
javac -proc:none --release 25 -d tools Check.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
javac -J-Duser.language=en -Xlint:-options --release "$release" -processorpath "$base.jar" \
    -processor probe.Check -d reference -s generated src/main/java/app/Main.java >ref.log 2>&1 || { cat ref.log; exit 1; }
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile":["--release","$release"],
 "processors":["probe.Check"],"buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline --with-sources >actual.log 2>&1 || { cat actual.log; exit 1; }
grep '^SOURCE ' ref.log >expected
grep '^SOURCE ' actual.log >actual
diff -u expected actual
(cd reference && find app -name '*.class' | sort) >expected
jar tf build/app.jar | grep '\.class$' | sort >actual
diff -u expected actual
sed 's/\.class$/.java/' expected >expected.sources
jar tf build/app-sources.jar | grep '\.java$' | sort >actual.sources
diff -u expected.sources actual.sources
for unit in First Last; do
    unzip -p build/app-sources.jar "app/$unit.java" | cmp "generated/app/$unit.java" -
done
echo "PASS Filer source selection and source attachment --release $release"
