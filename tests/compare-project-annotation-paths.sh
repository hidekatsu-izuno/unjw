#!/usr/bin/env bash
# Compare type paths for source declarations and dependency class files.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 empty src/main/java/app
release=${1:-17}
cat >src/main/java/app/Main.java <<'JAVA'
package app;
import java.lang.annotation.*;
@Target(ElementType.TYPE_USE) @interface A {}
@Target(ElementType.TYPE_USE) @interface B {}
class Plain {
    class Inner { class Leaf {} }
    static class Static {}
}
class Bounds<X extends @A Runnable & java.io.@B Serializable,
             Y extends @B Number & @A Runnable, Z extends Comparable<@B Z>> {
    <U extends @B Runnable & @A Comparable<@B U>, V extends @A Number & @B Runnable> void inspect() {}
}
class Box<T> { class Entry<U> {} }
public class Main<T> {
    app.@A Plain.@B Inner nested;
    app.@B Plain.@A Inner.@B Leaf deep;
    Plain.@A Static shared;
    app.@A Box<@B String>.@B Entry<@A Integer> member;
    java.util.List<@A ? extends @B Number> upper;
    java.util.List<@B ? super @A T> lower;
    java.util.List<@A String @B []> array;
    java.lang.@A String @A [] @B [] multi;
    @B int primitive;
    @A T value;
    java.util.@A List<@B T> items;
    @A T @B [] copies;
}
JAVA
sed 's/package app;/package dep;/;s/app\.@/dep.@/g' src/main/java/app/Main.java >Main.java
cat >Check.java <<'JAVA'
package probe;
import java.io.*;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.*;
import javax.lang.model.element.*;
import javax.lang.model.type.*;
@SupportedAnnotationTypes("*")
public class Check extends AbstractProcessor {
    private void trace(String label,TypeMirror t) {
        StringBuilder uses=new StringBuilder();
        for (AnnotationMirror a : t.getAnnotationMirrors())
            uses.append(" ").append(a.getAnnotationType()).append("=").append(a.getAnnotationType().getKind());
        System.out.println("TRACE path "+label+" "+t+" "+t.getKind()+uses);
        if (t instanceof DeclaredType) {
            DeclaredType d=(DeclaredType)t;
            if (d.getEnclosingType().getKind()!=TypeKind.NONE) trace(label+".outer",d.getEnclosingType());
            for (TypeMirror arg : d.getTypeArguments()) trace(label+".arg",arg);
        }
        if (t instanceof WildcardType) {
            WildcardType w=(WildcardType)t;
            if (w.getExtendsBound()!=null) trace(label+".upper",w.getExtendsBound());
            if (w.getSuperBound()!=null) trace(label+".lower",w.getSuperBound());
        }
        if (t instanceof ArrayType) trace(label+".component",((ArrayType)t).getComponentType());
    }
    public SourceVersion getSupportedSourceVersion() { return SourceVersion.latestSupported(); }
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        if (env.processingOver()) return false;
        for (String name : Arrays.asList("app.Main","dep.Main")) {
            TypeElement t=processingEnv.getElementUtils().getTypeElement(name);
            javax.lang.model.util.Types types=processingEnv.getTypeUtils();
            TypeMirror str=processingEnv.getElementUtils().getTypeElement("java.lang.String").asType();
            DeclaredType site=types.getDeclaredType(t,str);
            for (Element e : t.getEnclosedElements()) {
                if (e.getKind()!=ElementKind.FIELD) continue;
                String label=name+"."+e.getSimpleName();
                TypeMirror original=e.asType();
                trace(label,original);
                TypeMirror adapted=types.asMemberOf(site,e);
                System.out.println("TRACE adapt "+label+" "+adapted+" erasure="+types.erasure(original)
                    +" same="+types.isSameType(original,adapted));
            }
        }
        for (String name : Arrays.asList("app.Bounds","dep.Bounds")) {
            TypeElement decl=processingEnv.getElementUtils().getTypeElement(name);
            bounds(name,decl);
            for (Element e : decl.getEnclosedElements())
                if (e.getKind()==ElementKind.METHOD) bounds(name+"."+e.getSimpleName(),(ExecutableElement)e);
        }
        return true;
    }
    private void bounds(String name,Parameterizable decl) {
        for (TypeParameterElement param : decl.getTypeParameters())
            for (TypeMirror bound : param.getBounds()) trace(name+"."+param.getSimpleName(),bound);
    }
}
JAVA
base=repo/probe/tools/1/tools-1
javac -proc:none --release 8 -d tools Check.java
javac -proc:none --release "$release" -d tools Main.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
javac --release "$release" -cp "$base.jar" -processorpath "$base.jar" -processor probe.Check -d reference src/main/java/app/Main.java >expected
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release"]},
 "processors":["probe.Check"],
 "buildDependencies":{"probe:tools":{"version":"1","scope":"provided"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual || { cat actual; exit 1; }
grep '^TRACE ' actual >log
diff -u expected log
echo "PASS source and binary annotation paths --release $release"
