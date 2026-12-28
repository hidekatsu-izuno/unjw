#!/usr/bin/env bash
# Compare unresolved annotation types before and after source generation.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 empty src/main/java/app
cat >src/main/java/app/Main.java <<'JAVA'
package app;
@app.Later @Deprecated
public class Main {
    @app.Later int field;
    java.util.List<@Other String> list;
    java.util.List<@Other Integer> unread;
    @Simple long count;
}
JAVA
cat >Check.java <<'JAVA'
package probe;
import java.io.*;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.*;
import javax.lang.model.element.*;
@SupportedAnnotationTypes("*")
@SupportedOptions("skip")
public class Check extends AbstractProcessor {
    int round;
    public SourceVersion getSupportedSourceVersion() { return SourceVersion.latestSupported(); }
    public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment env) {
        javax.lang.model.util.Elements el=processingEnv.getElementUtils();
        TypeElement app=el.getTypeElement("app.Main");
        TypeElement ann=el.getTypeElement("app.Later");
        List<String> names=new ArrayList<>();
        for (TypeElement a : annotations) names.add(a.toString());
        Collections.sort(names);
        System.out.println("TRACE "+(++round)+" "+env.processingOver()+" "+env.errorRaised()+" annotations="+names+" Later="+ann);
        System.out.println("TRACE mirrors "+app.getAnnotationMirrors().size());
        for (AnnotationMirror a : app.getAnnotationMirrors())
            System.out.println("TRACE use "+a.getAnnotationType()+" "+a.getAnnotationType().getKind());
        System.out.println("TRACE other "+el.getTypeElement("app.Other"));
        for (Element field : app.getEnclosedElements()) {
            if (!field.getSimpleName().contentEquals("list")) continue;
            javax.lang.model.type.TypeMirror t=((javax.lang.model.type.DeclaredType)field.asType()).getTypeArguments().get(0);
            System.out.println("TRACE type "+t+" "+t.getAnnotationMirrors().size());
            for (AnnotationMirror a : t.getAnnotationMirrors())
                System.out.println("TRACE arg "+a.getAnnotationType()+" "+a.getAnnotationType().getKind());
        }
        System.out.println("TRACE after "+el.getTypeElement("app.Other"));
        if (ann!=null) System.out.println("TRACE marked "+env.getElementsAnnotatedWith(ann).size());
        if (round==1 && !processingEnv.getOptions().containsKey("skip")) {
            try (Writer w=processingEnv.getFiler().createSourceFile("app.Simple").openWriter()) {
                w.write("package app; public @interface Simple {}");
            } catch (IOException ex) { throw new RuntimeException(ex); }
            try (Writer w=processingEnv.getFiler().createSourceFile("app.Other").openWriter()) {
                w.write("package app; @java.lang.annotation.Target(java.lang.annotation.ElementType.TYPE_USE) public @interface Other {}");
            } catch (IOException ex) { throw new RuntimeException(ex); }
            try (Writer w=processingEnv.getFiler().createSourceFile("app.Later").openWriter()) {
                w.write("package app; public @interface Later {}");
            } catch (IOException ex) { throw new RuntimeException(ex); }
        }
        return true;
    }
}
JAVA
base=repo/probe/tools/1/tools-1
javac -proc:none --release 8 -d tools Check.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
release=${1:-17}
for label in gen skip; do
    args=()
    options=
    if [[ $label == skip ]]; then args+=("-Askip"); options=',"-Askip"'; fi
    ref=0 result=0
    javac -J-Duser.language=en --release "$release" -processorpath "$base.jar" -processor probe.Check \
        -d "$label" "${args[@]}" src/main/java/app/Main.java >ref.log 2>&1 || ref=$?
    cat >unjw.config.json <<JSON
{"project":{"name":"$label"},"compile":["--release","$release"$options],
 "processors":["probe.Check"],
  "buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
    PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual.log 2>&1 || result=$?
    grep '^TRACE ' ref.log >expected || { cat ref.log; exit 1; }
    grep '^TRACE ' actual.log >actual || { cat actual.log; exit 1; }
    diff -u expected actual && test "$ref" = "$result" || { cat ref.log actual.log; exit 1; }
    if [[ $label == skip ]]; then
        test "$ref" = 1
        test ! -e build/skip.jar
        awk -F: '/error: cannot find symbol/ {line=$2; getline; getline; print line ":" index($0,"^")}' ref.log >ref.pos
        sed -nE 's/.*Main.java:([0-9]+:[0-9]+): ERROR: cannot find symbol.*/\1/p' actual.log >actual.pos
        test "$(wc -l <ref.pos)" = 5
        grep -E '^  (symbol|location):' ref.log >ref.details
        grep -E '^  (symbol|location):' actual.log >actual.details || { cat actual.log; exit 1; }
        diff -u ref.details actual.details || { cat actual.log; exit 1; }
        diff -u ref.pos actual.pos || { cat actual.log; exit 1; }
    else
        test "$ref" = 0
        jar tf build/gen.jar | grep -x app/Later.class
    fi
done
echo "PASS deferred annotation resolution --release $release"
