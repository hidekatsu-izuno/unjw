#!/usr/bin/env bash
# Compare record component annotations and their propagation to generated members.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 src/main/java/demo empty
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.lang.model.AnnotatedConstruct;
import javax.lang.model.type.*;

@SupportedAnnotationTypes("*")

public class Check extends AbstractProcessor {
    public javax.lang.model.SourceVersion getSupportedSourceVersion() { return javax.lang.model.SourceVersion.latestSupported(); }
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        System.out.println("API final "+env.processingOver());
        var el=processingEnv.getElementUtils();
        for (String name : List.of("Implicit","Compact","Explicit")) {
            var t=el.getTypeElement("demo."+name);
            var component=t.getRecordComponents().get(0);
            show(name,component,component.asType());
            for (Element e : t.getEnclosedElements()) {
                if (e.getKind()==ElementKind.FIELD) show(name,e,e.asType());
                if (e.getKind()==ElementKind.CONSTRUCTOR) {
                    var param=((ExecutableElement)e).getParameters().get(0);
                    show(name,param,param.asType());
                }
            }
            var accessor=component.getAccessor();
            show(name,accessor,accessor.getReturnType());
        }
        for (String name : List.of("Any","Part","Field","Read","Input","Label","Both")) {
            var t=el.getTypeElement("demo."+name);
            System.out.println("API round "+name+" "+annotations.contains(t)+" "+env.getElementsAnnotatedWith(t).size());
        }
        TypeElement later=el.getTypeElement("demo.Later");
        if (later==null && !env.processingOver()) {
            try (var w=processingEnv.getFiler().createSourceFile("demo.Later").openWriter()) {
                w.write("package demo; import java.lang.annotation.*; "
                    +"@Target({ElementType.PARAMETER,ElementType.METHOD,ElementType.TYPE_USE}) public @interface Later {}");
            } catch (java.io.IOException e) { throw new RuntimeException(e); }
        } else if (later!=null) {
            System.out.println("API late "+env.getElementsAnnotatedWith(later).size());
        }
        return true;
    }
    String annotations(AnnotatedConstruct target) {
        StringBuilder text=new StringBuilder();
        for (AnnotationMirror a : target.getAnnotationMirrors()) text.append(a).append(',');
        return text.toString();
    }
    void show(String record,Element e,TypeMirror type) {
        System.out.println("API "+record+" "+e.getKind()+" ["+annotations(e)+"] ["+annotations(type)+"]");
    }
}
JAVA
cat >src/main/java/demo/App.java <<'JAVA'
package demo;
import java.lang.annotation.*;
@interface Any {}
@Target(ElementType.RECORD_COMPONENT) @interface Part {}
@Target(ElementType.FIELD) @interface Field {}
@Target(ElementType.METHOD) @interface Read {}
@Target(ElementType.PARAMETER) @interface Input {}
@Target(ElementType.TYPE_USE) @interface Label {}
@Target({ElementType.TYPE_USE,ElementType.METHOD,ElementType.FIELD}) @interface Both {}
record Implicit(@Any @Part @Field @Read @Input @Later @Label @Both String key) {}
record Compact(@Any @Part @Field @Read @Input @Later @Label @Both String key) {
    Compact {}
}
record Explicit(@Any @Part @Field @Read @Input @Later @Label @Both String key) {
    Explicit(String key) { this.key=key; }
    public String key() { return key; }
}
JAVA
release=${1:-17}
base=repo/probe/tools/1/tools-1
javac --release 17 -proc:none -d tools Check.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
javac --release "$release" -cp "$base.jar" -processorpath "$base.jar" -processor probe.Check -d reference src/main/java/demo/App.java >expected
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release"]},
 "processors":["probe.Check"],
  "buildDependencies":{"probe:tools":{"version":"1","scope":"provided"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual || { cat actual; exit 1; }
grep '^API ' actual >log
diff -u expected log
echo "PASS record annotation propagation --release $release"
