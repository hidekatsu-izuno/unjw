#!/usr/bin/env bash
# Exercise recent javax.lang.model APIs and compiler-generated record members.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-25}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 src/main/java/demo empty
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.lang.model.type.*;

@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_25)
public class Check extends AbstractProcessor {
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        if (env.processingOver()) return false;
        var el=processingEnv.getElementUtils();
        var types=processingEnv.getTypeUtils();
        for (Element e : List.of(el.getTypeElement("java.lang.String"),el.getModuleElement("java.base"))) {
            var file=el.getFileObjectOf(e);
            try (var input=file.openInputStream()) {
                System.out.println("API platform "+e+" "+file.getKind()+" "+input.read());
            } catch (java.io.IOException ex) { throw new RuntimeException(ex); }
        }
        var sample=el.getTypeElement("demo.Sample");
        var printed=new java.io.StringWriter();
        el.printElements(printed,sample,el.getTypeElement("demo.Point"),
            el.getTypeElement("demo.Pair"),el.getTypeElement("demo.Option"));
        System.out.println("API printed "+printed.toString().replace("\n","|"));
        for (Element member : sample.getEnclosedElements())
            System.out.println("API text "+member);
        for (Object value : new Object[]{"a\t\n\r\b\f'\"\\\u0001あ",'"','\'',(byte)-1,(byte)3,(short)2,
                1,1L,1.25f,Double.NaN,Double.POSITIVE_INFINITY,Float.NEGATIVE_INFINITY,Float.NaN,true}) {
            System.out.println("API expr "+el.getConstantExpression(value));
        }
        try { el.getConstantExpression(new Object()); }
        catch (IllegalArgumentException e) { System.out.println("API invalid constant"); }
        TypeElement option=el.getTypeElement("demo.Option");
        for (Element e : option.getEnclosedElements()) {
            if (e.getKind()!=ElementKind.ENUM_CONSTANT) {
                System.out.println("API enum member "+e.getSimpleName()+" "+el.getOrigin(e));
                continue;
            }
            TypeElement body=el.getEnumConstantBody((VariableElement)e);
            System.out.println("API enum "+e.getSimpleName()+" "+(body!=null));
            if (body!=null) {
                System.out.println("API body "+body.getNestingKind()+" "+body.getQualifiedName().length()+" "
                    +el.getBinaryName(body)+" "+body.getSuperclass()+" "+body.getEnclosingElement().getKind());
                for (Element child : body.getEnclosedElements())
                    if (child.getKind()==ElementKind.METHOD) System.out.println("API method "+child.getSimpleName());
            }
        }
        for (Element e : el.getTypeElement("probe.Mode").getEnclosedElements()) {
            if (e.getKind()!=ElementKind.ENUM_CONSTANT) continue;
            var body=el.getEnumConstantBody((VariableElement)e);
            System.out.println("API binary enum "+e.getSimpleName()+" "+(body!=null));
        }
        var bounded=el.getTypeElement("demo.Bounded");
        for (Element e : bounded.getEnclosedElements()) {
            if (e.getKind()!=ElementKind.FIELD) continue;
            var declared=(DeclaredType)types.capture(e.asType());
            var arg=(TypeVariable)declared.getTypeArguments().get(0);
            var upper=arg.getUpperBound();
            System.out.println("API bounds "+e.getSimpleName()+" "+upper.getKind()+" "
                +types.directSupertypes(arg).size()+" "+types.erasure(upper));
            if (upper instanceof IntersectionType intersection)
                for (TypeMirror bound : intersection.getBounds()) System.out.println("API boundary "+bound);
        }
        var list=el.getTypeElement("java.util.List");
        var str=el.getTypeElement("java.lang.String").asType();
        var raw=types.getDeclaredType(list);
        var typed=types.getDeclaredType(list,str);
        var num=types.getPrimitiveType(TypeKind.INT);
        System.out.println("API raw "+types.isAssignable(raw,typed)+" "+types.isSubtype(raw,typed));
        try { types.getDeclaredType(list,num); } catch (IllegalArgumentException e) { System.out.println("API primitive arg"); }
        try { types.getDeclaredType(list,str,str); } catch (IllegalArgumentException e) { System.out.println("API arity"); }
        try { types.getArrayType(types.getNoType(TypeKind.VOID)); } catch (IllegalArgumentException e) { System.out.println("API void array"); }
        try { types.getWildcardType(num,null); } catch (IllegalArgumentException e) { System.out.println("API primitive wildcard"); }
        for (String name : List.of("demo.Point","demo.Pair","demo.App")) {
            TypeElement t=el.getTypeElement(name);
            var file=el.getFileObjectOf(t);
            try {
                System.out.println("API file "+file.getKind()+" "+file.getName().endsWith("App.java")
                    +" "+file.getCharContent(false).toString().contains("record Pair"));
            } catch (java.io.IOException e) { throw new RuntimeException(e); }
            System.out.println("API doc "+name+" "+el.getDocCommentKind(t));
            for (RecordComponentElement c : t.getRecordComponents()) {
                ExecutableElement m=c.getAccessor();
                System.out.println("API accessor "+m.getSimpleName()+" "+m.getReturnType()+" "+(el.recordComponentFor(m)==c));
            }
            TreeSet<String> members=new TreeSet<>();
            for (Element e : t.getEnclosedElements()) {
                if (e.getKind()==ElementKind.CONSTRUCTOR) {
                    ExecutableElement ctor=(ExecutableElement)e;
                    System.out.println("API ctor "+el.getOrigin(ctor)+" "+el.isCanonicalConstructor(ctor)
                        +" "+el.isCompactConstructor(ctor)+" "+ctor.getParameters().size());
                }
                if (e.getKind()==ElementKind.FIELD || e.getKind()==ElementKind.METHOD)
                    members.add(e.getKind()+" "+e.getSimpleName());
                if (e.getSimpleName().contentEquals("inspect")) {
                    var method=(ExecutableElement)e;
                    TypeMirror receiver=method.getReceiverType();
                    System.out.println("API receiver "+receiver.getKind()+" "+receiver.getAnnotationMirrors().size()
                        +" "+method.getParameters().size()+" "+((ExecutableType)method.asType()).getReceiverType().getKind());
                }
                if (e.getSimpleName().contentEquals("names")) {
                    DeclaredType before=(DeclaredType)e.asType();
                    DeclaredType after=(DeclaredType)types.stripAnnotations(before);
                    System.out.println("API strip "+before.getTypeArguments().get(0).getAnnotationMirrors().size()
                        +" "+after.getTypeArguments().get(0).getAnnotationMirrors().size()+" "+types.isSameType(before,after));
                }
            }
            for (String m : members) System.out.println("API member "+m);
        }
        return true;
    }
}
JAVA
cat >src/main/java/demo/App.java <<'JAVA'
package demo;
import java.lang.annotation.*;
@Target(ElementType.TYPE_USE) @interface Label {}
/** Coordinates. */
record Point(int x, int y) {}
/// Keys and values.
record Pair(String key, int value) {
    Pair { }
}
enum Option { FIRST, SECOND { public int number() { return 2; } } }
abstract class Sample<T extends Number> {
    public static final int SIZE=2;
    protected T data;
    abstract <U> T find(U key, String... names) throws java.io.IOException;
}
class Bounded<T extends Number & Runnable> {
    Bounded<?> any;
    Bounded<? extends Number> numeric;
}
class App {
    void inspect(@Label App this) {}
    java.util.List<@Label String> names;
}
JAVA
base=repo/probe/tools/1/tools-1
echo 'package probe; public enum Mode { BASIC, CUSTOM { public int id() { return 1; } } }' >Mode.java
javac --release 25 -proc:none -d tools Check.java Mode.java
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
echo "PASS records, element origins, source files, documentation and type annotation removal --release $release"
