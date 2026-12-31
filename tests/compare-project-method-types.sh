#!/usr/bin/env bash
# Method bounds must be substituted for each site without changing the declaration.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/{tools,lib}/1 empty src/main/java/app
cat >src/main/java/app/Outer.java <<'JAVA'
package app;
public class Outer<T extends Number,E extends Exception> {
    public <X extends T,Y extends X> Y chain(Outer<T,E> this,X x,Y y) throws E { return y; }
    public <X extends Comparable<X>> X self(X x,T t) { return x; }
    public <X extends Comparable<? super T>> X nested(java.util.List<X> xs) { return null; }
    public <X extends E> T convert(T t) throws X { return t; }
    public int constant(Outer<T,E> this) { return 1; }
    public T withReceiver(Outer<T,E> this) { return null; }
    public <P extends T, Q extends Comparable<Q>> P pair(P p,Q q) { return p; }
    public static <S> S identity(S s) { return s; }
}
JAVA
sed 's/package app;/package lib;/' src/main/java/app/Outer.java >Outer.java
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.lang.model.type.*;
import javax.lang.model.util.*;
@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_25)
public class Check extends AbstractProcessor {
    Types types;
    Elements elements;
    void show(String label, ExecutableElement method, ExecutableType t) {
        TypeMirror receiver=t.getReceiverType();
        System.out.println("METHOD "+label+" "+method.getSimpleName()+" "+t+" receiver="+receiver
            +" throws="+t.getThrownTypes()+" erased="+types.erasure(t));
        int i=0;
        for (TypeVariable var : t.getTypeVariables()) {
            TypeParameterElement original=method.getTypeParameters().get(i++);
            System.out.println("VAR "+var+" upper="+var.getUpperBound()+" erased="+types.erasure(var)
                +" element="+(original==var.asElement())+" same="+types.isSameType(original.asType(),var));
        }
        for (TypeMirror p : t.getParameterTypes())
            if (p instanceof TypeVariable)
                System.out.println("PARAM "+p+" upper="+((TypeVariable)p).getUpperBound());
        for (TypeMirror p : t.getThrownTypes())
            if (p instanceof TypeVariable)
                System.out.println("THROWN "+p+" upper="+((TypeVariable)p).getUpperBound());
    }
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        if (env.processingOver()) return true;
        types=processingEnv.getTypeUtils();
        elements=processingEnv.getElementUtils();
        TypeMirror num=elements.getTypeElement("java.lang.Integer").asType();
        TypeMirror ex=elements.getTypeElement("java.io.IOException").asType();
        for (String name : List.of("app.Outer","lib.Outer")) {
            TypeElement outer=elements.getTypeElement(name);
            DeclaredType raw=types.getDeclaredType(outer);
            DeclaredType typed=types.getDeclaredType(outer,num,ex);
            for (Element e : outer.getEnclosedElements()) {
                if (e.getKind()!=ElementKind.METHOD) continue;
                ExecutableElement method=(ExecutableElement)e;
                ExecutableType as=(ExecutableType)types.asMemberOf(typed,method);
                ExecutableType again=(ExecutableType)types.asMemberOf(typed,method);
                for(int k=0;k<as.getTypeVariables().size();k++)
                    System.out.println("VAR repeat "+k+" "+types.isSameType(as.getTypeVariables().get(k),again.getTypeVariables().get(k)));
                show(name+" typed",method,as);
                show(name+" raw",method,(ExecutableType)types.asMemberOf(raw,method));
                show(name+" original",method,(ExecutableType)method.asType());
            }
        }
        return true;
    }
}
JAVA
for id in tools lib; do
    base=repo/probe/$id/1/$id-1
    if [[ $id == tools ]]; then
        javac -proc:none --release 25 -d tools Check.java
    else
        javac -proc:none -Xlint:-options --release "$release" -d lib Outer.java
    fi
    jar cf "$base.jar" -C "$id" .
    echo "<project><groupId>probe</groupId><artifactId>$id</artifactId><version>1</version></project>" >"$base.pom"
done
javac -Xlint:-options --release "$release" -processorpath repo/probe/tools/1/tools-1.jar -processor probe.Check \
    -classpath repo/probe/lib/1/lib-1.jar -d reference src/main/java/app/Outer.java >expected
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release"]},
 "dependencies":{"probe:lib":{"version":"1"}},
 "processors":["probe.Check"],"buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual || { cat actual; exit 1; }
grep -E '^(METHOD|VAR|PARAM|THROWN) ' actual >log
diff -u expected log
echo "PASS generic method substitution from source and classpath --release $release"
