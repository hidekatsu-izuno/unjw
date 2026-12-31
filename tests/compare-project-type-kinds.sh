#!/usr/bin/env bash
# Compare non-value types, invalid operands and their diagnostic messages.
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
public class Main<T extends Number & Runnable> {
    public <U extends Number> U method(U value) { return value; }
}
JAVA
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
    TypeMirror object;
    Object query(TypeMirror t, int op) {
        switch (op) {
            case 0:
                Element e=types.asElement(t);
                return e==null ? "null" : e.getKind()+" "+e+" "+types.isSameType(t,e.asType());
            case 1: return types.isSameType(t,t);
            case 2: return types.isSubtype(t,object);
            case 3: return types.isSubtype(object,t);
            case 4: return types.isAssignable(t,object);
            case 5: return types.isAssignable(object,t);
            case 6: return types.contains(t,object);
            case 7: return types.contains(object,t);
            case 8: return new ArrayList<>(types.directSupertypes(t));
            case 9: return types.erasure(t);
            case 10: return types.capture(t);
            case 11: return types.getWildcardType(t,null);
            case 12: return types.getWildcardType(null,t);
            case 13: return types.getWildcardType(t,t);
            case 14: return types.getArrayType(t);
            case 15: return types.getNoType(t.getKind());
            case 16: return types.getPrimitiveType(t.getKind());
            default: return types.unboxedType(t);
        }
    }
    void check(TypeMirror t) {
        for (int i=0;i<18;i++) {
            String value;
            try { value=String.valueOf(query(t,i)); }
            // Helpful NPE detail describes javac internals and varies by VM.
            catch (NullPointerException ex) { value=ex.getClass().getSimpleName(); }
            catch (RuntimeException ex) { value=ex.getClass().getSimpleName()+" "+ex.getMessage(); }
            System.out.println("KIND "+t.getKind()+" "+t+" "+i+" "+value);
        }
    }
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        if (env.processingOver()) return true;
        Elements el=processingEnv.getElementUtils();
        types=processingEnv.getTypeUtils();
        object=el.getTypeElement("java.lang.Object").asType();
        TypeElement main=el.getTypeElement("app.Main");
        check(el.getPackageOf(main).asType());
        check(el.getPackageOf(objectElement()).asType());
        if (el.getModuleOf(main)!=null) {
            check(el.getModuleOf(main).asType());
            check(el.getModuleOf(objectElement()).asType());
        }
        for (Element e:main.getEnclosedElements()) if (e.getKind()==ElementKind.METHOD) check(e.asType());
        check(((TypeVariable)main.getTypeParameters().get(0).asType()).getUpperBound());
        check(types.getNoType(TypeKind.VOID));
        check(types.getNoType(TypeKind.NONE));
        check(types.getNullType());
        check(types.getWildcardType(object,null));
        check(types.getPrimitiveType(TypeKind.INT));
        return true;
    }
    Element objectElement() { return types.asElement(object); }
}
JAVA
base=repo/probe/tools/1/tools-1
javac -proc:none --release 25 -d tools Check.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
javac -Xlint:-options --release "$release" -processorpath "$base.jar" -processor probe.Check \
    -d reference src/main/java/app/Main.java >expected
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release"]},
 "processors":["probe.Check"],"buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual || { cat actual; exit 1; }
grep '^KIND ' actual >log
diff -u expected log
echo "PASS type kinds, invalid operands and diagnostics --release $release"
