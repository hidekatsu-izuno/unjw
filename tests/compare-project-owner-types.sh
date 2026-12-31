#!/usr/bin/env bash
# Compare declared member types for generic, raw, static and unrelated owners.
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
public class Outer<T extends Number> {
    public class Inner<U> { public T first; public U second; }
    public class Plain { public T value; public class Deep<V> { public T first; public V second; } }
    public static class Nested<S> { public S value; }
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
    void check(String label, DeclaredType owner, TypeElement member, TypeMirror... args) {
        String key="OWNER "+member+" "+label+" "+args.length;
        DeclaredType t;
        try {
            t=owner==null ? types.getDeclaredType(member,args) : types.getDeclaredType(owner,member,args);
        } catch (IllegalArgumentException e) {
            System.out.println(key+" rejected");
            return;
        }
        System.out.println(key+" "+t+" enclosing="+t.getEnclosingType()+" erased="+types.erasure(t));
        for (Element field : member.getEnclosedElements())
            if (field.getKind()==ElementKind.FIELD)
                System.out.println("FIELD "+field+" "+types.asMemberOf(t,field));
    }
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        if (env.processingOver()) return true;
        types=processingEnv.getTypeUtils();
        elements=processingEnv.getElementUtils();
        TypeMirror str=elements.getTypeElement("java.lang.String").asType();
        TypeMirror num=elements.getTypeElement("java.lang.Integer").asType();
        for (String name : List.of("app.Outer","lib.Outer")) {
            TypeElement outer=elements.getTypeElement(name);
            DeclaredType raw=types.getDeclaredType(outer);
            DeclaredType typed=types.getDeclaredType(outer,num);
            for (String nested : List.of("Inner","Plain","Nested","Plain.Deep")) {
                TypeElement member=elements.getTypeElement(name+"."+nested);
                DeclaredType a=raw,b=typed;
                if (nested.equals("Plain.Deep")) {
                    TypeElement plain=elements.getTypeElement(name+".Plain");
                    a=types.getDeclaredType(raw,plain);
                    b=types.getDeclaredType(typed,plain);
                }
                check("implicit",null,member);
                check("implicit",null,member,str);
                check("raw",a,member);
                check("raw",a,member,str);
                check("typed",b,member);
                check("typed",b,member,str);
                check("wrong",(DeclaredType)str,member,str);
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
grep -E '^(OWNER|FIELD) ' actual >log
diff -u expected log
echo "PASS declared member types from source and classpath --release $release"
