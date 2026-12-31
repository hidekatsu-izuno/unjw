#!/usr/bin/env bash
# Check source locations for Messager at every depth of an annotation value.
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
@interface Item { String value(); int[] numbers() default {}; }
@interface Mark {
    int[] ids();
    Item one();
    Item[] many();
    String fallback() default "omitted";
    Class<?> target();
}
@Mark(ids={
	1, 2 /* gap */ + 3,
    true ? 5 : 6, (int) 7L, (8+9), -11, java.lang.Integer.MAX_VALUE
}, one=@Item(value="first", numbers={7, 8}),
many={
    @Item("second"),
    @Item(value="third", numbers=9)
}, target=String[] /* class */ .class)
@Item("other")
public class Main {
    java.util.List<@Kind("leaf") String> list;
}
@java.lang.annotation.Target(java.lang.annotation.ElementType.TYPE_USE)
@interface Kind { String value(); }
@java.lang.annotation.Repeatable(Tags.class)
@interface Tag { int value(); }
@interface Tags { Tag[] value(); }
@Tag(1)
@Tag(2)
class Another {}
JAVA
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.tools.Diagnostic;
@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_25)
public class Check extends AbstractProcessor {
    Element root;
    AnnotationMirror top;
    void note(String key,AnnotationMirror a,AnnotationValue v) {
        processingEnv.getMessager().printMessage(Diagnostic.Kind.NOTE,"POS "+key,root,a,v);
    }
    void visit(String key,AnnotationMirror a,AnnotationValue v) {
        note(key,a,v);
        if (a!=top) note(key+" via-top",top,v);
        Object value=v.getValue();
        if (value instanceof AnnotationMirror) {
            inspect(key,(AnnotationMirror)value);
        } else if (value instanceof List) {
            int i=0;
            for (Object item : (List<?>)value) visit(key+"["+(i++)+"]",a,(AnnotationValue)item);
        }
    }
    void inspect(String key,AnnotationMirror a) {
        note(key+" mirror",a,null);
        for (var pair : processingEnv.getElementUtils().getElementValuesWithDefaults(a).entrySet())
            visit(key+"."+pair.getKey().getSimpleName(),a,pair.getValue());
    }
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        if (env.processingOver()) return true;
        root=processingEnv.getElementUtils().getTypeElement("app.Main");
        processingEnv.getMessager().printNote("POS note",root);
        processingEnv.getMessager().printWarning("POS warning",root);
        top=root.getAnnotationMirrors().get(0);
        inspect("mark",top);
        AnnotationMirror second=root.getAnnotationMirrors().get(1);
        AnnotationValue value=top.getElementValues().values().iterator().next();
        note("sibling",second,value);
        note("no-mirror",null,value);
        for (Element e : root.getEnclosedElements()) {
            if (e.getKind()!=ElementKind.FIELD) continue;
            root=e;
            top=((javax.lang.model.type.DeclaredType)e.asType()).getTypeArguments().get(0).getAnnotationMirrors().get(0);
            inspect("type",top);
        }
        root=processingEnv.getElementUtils().getTypeElement("app.Another");
        note("unrelated",top,top.getElementValues().values().iterator().next());
        top=root.getAnnotationMirrors().get(0);
        inspect("tags",top);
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
grep 'POS ' ref.log | sed -E 's/.*Main.java:([0-9]+:[0-9]+): .*POS /\1 /' >expected
grep 'POS ' actual.log | sed -E 's/.*Main.java:([0-9]+:[0-9]+): (NOTE|WARNING): POS /\1 /' >actual
diff -u expected actual
echo "PASS nested annotation diagnostics --release $release"
