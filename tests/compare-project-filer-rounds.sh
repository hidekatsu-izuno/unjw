#!/usr/bin/env bash
# Track open files across rounds and compare the actual class bytes left on disk.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 empty src/main/java/shared
echo 'package shared; public class Main {}' >src/main/java/shared/Main.java
echo 'package shared; public class Binary {}' >Binary.java
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import java.io.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.tools.*;
@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_25)
@SupportedOptions({"close","modules"})
public class Check extends AbstractProcessor {
    int round;
    Writer delayed;
    OutputStream binary;
    public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment env) {
        boolean modules=processingEnv.getOptions().containsKey("modules");
        boolean close=processingEnv.getOptions().containsKey("close");
        Filer f=processingEnv.getFiler();
        System.out.println("ROUND "+(++round)+" "+env.processingOver()+" "+env.errorRaised());
        SortedSet<String> names=new TreeSet<>();
        for (Element e:env.getRootElements()) names.add(e.toString());
        System.out.println("ROOTS "+names);
        try {
            if (modules) {
                if (round==1) {
                    JavaFileObject first=f.createSourceFile("left/shared.A");
                    f.createSourceFile("right/shared.A");
                    f.createClassFile("left/shared.B");
                    if (close) try (Writer w=first.openWriter()) {
                        w.write("package shared; public class A {}");
                    }
                }
                if (env.processingOver()) {
                    f.createClassFile("left/shared.C");
                    f.createClassFile("right/shared.C");
                }
            } else if (round==1) {
                delayed=f.createSourceFile("shared.Delayed").openWriter();
                delayed.write("package shared; public class Delayed {}");
                delayed.flush();
                binary=f.createClassFile("shared.Binary").openOutputStream();
                try (InputStream in=f.getResource(StandardLocation.CLASS_PATH,"probe","payload.bin").openInputStream()) {
                    binary.write(in.readAllBytes());
                    binary.flush();
                }
                try (Writer w=f.createSourceFile("shared.Next").openWriter()) {
                    w.write("package shared; public class Next {}");
                }
            } else if (round==2) {
                delayed.close();
                if (close) binary.close();
            }
        } catch (IOException e) { throw new RuntimeException(e); }
        return true;
    }
}
JAVA
base=repo/probe/tools/1/tools-1
javac -proc:none --release 25 -d tools Check.java
javac -proc:none -Xlint:-options --release "$release" -d payload Binary.java
cp payload/shared/Binary.class tools/probe/payload.bin
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
summarize() {
    grep -E '^(ROOTS|ROUND) ' "$1"
    sed -E 's/^unjw\.config\.json: //;s/^WARNING:/warning:/' "$1" | grep '^warning:' || :
}
compare() {
    local label=$1 options= option
    shift
    for option in "$@"; do options+=",\"$option\""; done
    javac -J-Duser.language=en -Xlint:-options --release "$release" -classpath "$base.jar" \
        -processor probe.Check -d "reference/$label" "$@" "${sources[@]}" >ref.log 2>&1 || { cat ref.log; exit 1; }
    cat >unjw.config.json <<JSON
{"project":{"name":"$label"},"compile": {"args": ["--release","$release"$options]},
 "processors":["probe.Check"],"buildDependencies":{"probe:tools":{"version":"1","scope":"provided"}},
 "build":{"repositories":["repo"]}}
JSON
    PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual.log 2>&1 || { cat actual.log; exit 1; }
    summarize ref.log >expected
    summarize actual.log >actual
    diff -u expected actual || { echo "$label"; exit 1; }
    (cd "reference/$label" && find . -name '*.class' | sed 's|^./||' | sort) >expected
    jar tf "build/$label.jar" | grep '\.class$' | sort >actual
    diff -u expected actual
    if [[ -f reference/$label/shared/Binary.class ]]; then
        unzip -p "build/$label.jar" shared/Binary.class | cmp "reference/$label/shared/Binary.class" -
    fi
    echo "PASS Filer $label --release $release"
}
sources=(src/main/java/shared/Main.java)
compare written
compare delayed -Aclose
if (( release >= 11 )); then
    mkdir -p src/main/java/{left,right}
    mv src/main/java/shared src/main/java/left/
    cp -r src/main/java/left/shared src/main/java/right/
    for m in left right; do echo "module $m {}" >"src/main/java/$m/module-info.java"; done
    sources=(src/main/java/*/module-info.java src/main/java/*/shared/Main.java)
    compare both --module-source-path src/main/java -Amodules
    compare one --module-source-path src/main/java -Amodules -Aclose
fi
