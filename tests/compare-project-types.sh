#!/usr/bin/env bash
# Compare type relations whose results depend on method or owner substitutions.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 empty src/main/java/app
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.lang.model.type.*;
import javax.lang.model.util.*;

@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_17)
public class Check extends AbstractProcessor {
    TypeElement type(String name) { return processingEnv.getElementUtils().getTypeElement("app."+name); }
    ExecutableElement method(String name) {
        for (Element e : type(name).getEnclosedElements())
            if (e.getKind()==ElementKind.METHOD) return (ExecutableElement)e;
        throw new AssertionError(name);
    }
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        if (env.processingOver()) return true;
        Elements el=processingEnv.getElementUtils();
        Types types=processingEnv.getTypeUtils();
        for (String name : List.of("Left","Right","Joined","Different","NoMethod","Single")) {
            System.out.println("TYPE functional "+name+" "+el.isFunctionalInterface(type(name)));
        }
        ExecutableType first=(ExecutableType)method("First").asType();
        for (String name : List.of("First","Second","Bound","Erased","Result")) {
            ExecutableType other=(ExecutableType)method(name).asType();
            System.out.println("TYPE signature "+name+" "+other+" "+types.isSameType(first,other)
                +" "+types.isSubsignature(first,other)+" "+types.isSubsignature(other,first));
        }
        System.out.println("TYPE override "+el.overrides(method("Replacement"),method("First"),type("Replacement")));
        for (Element field : type("Arrays").getEnclosedElements()) {
            if (field.getKind()!=ElementKind.FIELD) continue;
            var parents=types.directSupertypes(field.asType());
            System.out.println("TYPE array "+field.getSimpleName()+" "+parents.size());
            for (TypeMirror parent : parents) System.out.println("TYPE parent "+parent.getKind()+" "+parent);
        }
        List<TypeMirror> conversions=new ArrayList<>();
        for (Element field : type("Conversions").getEnclosedElements())
            if (field.getKind()==ElementKind.FIELD) conversions.add(field.asType());
        conversions.add(types.getNullType());
        for (TypeMirror from : conversions) {
            String unboxed;
            try { unboxed=types.unboxedType(from).toString(); }
            catch (IllegalArgumentException ex) { unboxed="-"; }
            System.out.println("TYPE unbox "+from+" "+unboxed+" parents "+types.directSupertypes(from));
            StringBuilder relations=new StringBuilder();
            for (TypeMirror to : conversions) {
                relations.append(types.isSubtype(from,to) ? "S" : "-");
                relations.append(types.isAssignable(from,to) ? "A" : "-");
                relations.append(types.contains(from,to) ? "C" : "-");
                relations.append(" ");
            }
            System.out.println("TYPE conversions "+from+" "+relations.toString().trim());
        }
        return false;
    }
}
JAVA
cat >src/main/java/app/Types.java <<'JAVA'
package app;
interface Left<T> { Number apply(T t); }
interface Right { Integer apply(String t); }
interface Joined extends Left<String>, Right {}
interface Different extends Left<Integer>, Right {}
interface NoMethod { boolean equals(Object arg); }
interface Single extends NoMethod { int count(); }
interface First { <T> T call(java.util.List<T> t); }
interface Second { <U> U call(java.util.List<U> t); }
interface Bound { <U extends Number> U call(java.util.List<U> t); }
interface Erased { Object call(java.util.List t); }
interface Result { <T> String call(java.util.List<T> t); }
interface Replacement extends First { <R> R call(java.util.List<R> t); }
class Conversions<T extends Integer, U extends T, V extends Number> {
    boolean bool; byte b; short s; char c; int i; long l; float f; double d;
    Integer boxed; Number number; Object obj;
    T t; U u; V v;
    java.util.List raw;
    java.util.List<Integer> ints;
    java.util.List<? extends Number> upper;
    java.util.List<? super Integer> lower;
    java.util.List<?> any;
}
class Arrays {
    int[] ints;
    Object[] objects;
    String[] strings;
    Number[][] matrix;
}
JAVA
base=repo/probe/tools/1/tools-1
javac -proc:none --release 17 -d tools Check.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
javac --release "$release" -processorpath "$base.jar" -processor probe.Check -d reference src/main/java/app/Types.java >expected
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release"]},
 "processors":["probe.Check"],
  "buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual || { cat actual; exit 1; }
grep '^TYPE ' actual >log
diff -u expected log
echo "PASS method subsignatures, functional interfaces array supertypes and type conversions --release $release"
