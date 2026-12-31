#!/usr/bin/env bash
# Compare diagnostic positions for declarations and their type parameters.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 empty src/main/java/app
cat >src/main/java/app/Main.java <<'JAVA'
package app;
@java.lang.annotation.Target(java.lang.annotation.ElementType.TYPE_PARAMETER)
@interface Label { int value(); }
public class Main<@Label(1) T extends Number, U> {
    enum State {
        OPEN,
        CLOSED
    }
    static class Inner<Q> {}
    int a, b;
    public <C extends T> Main(C input) {}
    public <@Label(2) V, W extends V> W apply(V value, W other) { return other; }
}
JAVA
if (( release >= 17 )); then
    echo 'record Pair<R>(R first, int second) {} record Compact(int count) { Compact {} }' >>src/main/java/app/Main.java
fi
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.tools.Diagnostic;
@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_25)
public class Check extends AbstractProcessor {
    void note(Element e) {
        String key=e.getKind()+" "+e.getSimpleName();
        Messager m=processingEnv.getMessager();
        m.printMessage(Diagnostic.Kind.NOTE,"POS "+key,e);
        for (AnnotationMirror a : e.getAnnotationMirrors()) {
            m.printMessage(Diagnostic.Kind.NOTE,"POS "+key+" annotation",e,a);
            for (AnnotationValue v : a.getElementValues().values())
                m.printMessage(Diagnostic.Kind.NOTE,"POS "+key+" value",e,a,v);
        }
        if (e instanceof Parameterizable)
            for (Element p : ((Parameterizable)e).getTypeParameters()) note(p);
        if (e instanceof ExecutableElement)
            for (Element p : ((ExecutableElement)e).getParameters()) note(p);
        if (e instanceof TypeElement)
            for (Element member : e.getEnclosedElements()) {
                note(member);
            }
    }
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        if (env.processingOver()) return true;
        for (Element root : env.getRootElements())
            if (root.getKind().isClass()) note(root);
        return true;
    }
}
JAVA
base=repo/probe/tools/1/tools-1
javac -proc:none --release 25 -d tools Check.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
javac -XDrawDiagnostics -Xlint:-options --release "$release" -processorpath "$base.jar" -processor probe.Check \
    -d reference src/main/java/app/Main.java 2>ref.log || { cat ref.log; exit 1; }
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release"]},
 "processors":["probe.Check"],"buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual.log 2>&1 || { cat actual.log; exit 1; }
grep 'POS ' ref.log | sed -E 's/^- compiler.note.proc.messager: POS /none /;s/^NOTE: POS /none /;s/.*Main.java:([0-9]+:[0-9]+): .*POS /\1 /' >expected
grep 'POS ' actual.log | sed -E 's/^- compiler.note.proc.messager: POS /none /;s/^NOTE: POS /none /;s/.*Main.java:([0-9]+:[0-9]+): NOTE: POS /\1 /' >actual
diff -u expected actual
echo "PASS declaration diagnostics --release $release"
