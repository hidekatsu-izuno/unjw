#!/usr/bin/env bash
# ErrorType recovery across rounds and dispatch through the three visitor APIs.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p src/main/java/app repo/probe/tools/1 empty
cat >Check.java <<'JAVA'
package probe;
import java.io.*;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.lang.model.type.*;
import javax.lang.model.util.*;

@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_17)
public class Check extends AbstractProcessor {
    static class ElementsProbe extends SimpleElementVisitor14<String,String> {
        protected String defaultAction(Element e,String p) { return p+e.getKind(); }
        public String visitVariable(VariableElement v,String p) { return p+"variable:"+v.getSimpleName(); }
        public String visitType(TypeElement t,String p) { return p+"type:"+t.getQualifiedName(); }
    }
    static class TypesProbe extends SimpleTypeVisitor14<String,String> {
        protected String defaultAction(TypeMirror t,String p) { return p+t.getKind(); }
        public String visitError(ErrorType t,String p) { return p+"error:"+t; }
        public String visitDeclared(DeclaredType t,String p) { return p+"declared:"+t; }
        public String visitArray(ArrayType t,String p) { return t.getComponentType().accept(this,p+"array:"); }
    }
    static class ValuesProbe extends SimpleAnnotationValueVisitor14<String,String> {
        protected String defaultAction(Object v,String p) { return p+v; }
        public String visitArray(List<? extends AnnotationValue> list,String p) {
            String result=p;
            for (AnnotationValue v : list) result+=visit(v,"/");
            return result;
        }
        public String visitType(TypeMirror t,String p) { return p+"type:"+t; }
        public String visitEnumConstant(VariableElement v,String p) { return p+"enum:"+v.getSimpleName(); }
        public String visitAnnotation(AnnotationMirror a,String p) { return p+"annotation:"+a.getAnnotationType(); }
    }
    int round;
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        if (env.processingOver()) return false;
        Elements el=processingEnv.getElementUtils();
        TypeElement app=el.getTypeElement("app.Main");
        TypesProbe types=new TypesProbe();
        ElementsProbe elements=new ElementsProbe();
        System.out.println("VISIT "+(++round)+" "+elements.visit(app,"e:"));
        for (Element member : app.getEnclosedElements()) {
            System.out.println("VISIT "+member.accept(elements,"e:")+" "+types.visit(member.asType(),"t:"));
        }
        if (round==1) {
            TypeElement helper=el.getTypeElement("helper.Support");
            try {
                var input=processingEnv.getFiler().getResource(javax.tools.StandardLocation.SOURCE_PATH,"helper","version.txt");
                System.out.println("VISIT input "+helper.getQualifiedName()+" "+env.getRootElements().contains(helper)
                    +" "+env.getElementsAnnotatedWith(Deprecated.class).contains(helper)
                    +" "+input.getCharContent(false).toString().trim());
            } catch (IOException e) { throw new RuntimeException(e); }
            var tools=processingEnv.getTypeUtils();
            for (Element e : el.getTypeElement("app.Recursive").getEnclosedElements()) {
                if (e.getKind()!=ElementKind.FIELD) continue;
                var site=(DeclaredType)tools.capture(e.asType());
                var first=(TypeVariable)site.getTypeArguments().get(0);
                var second=(TypeVariable)site.getTypeArguments().get(1);
                var one=(DeclaredType)first.getUpperBound();
                var two=(DeclaredType)second.getUpperBound();
                System.out.println("VISIT capture "+tools.isSameType(first,second)+" "+
                    tools.isSameType(second,one.getTypeArguments().get(0))+" "+
                    tools.isSameType(first,two.getTypeArguments().get(0))+" "+tools.erasure(first));
            }
            ValuesProbe values=new ValuesProbe();
            for (AnnotationMirror a : app.getAnnotationMirrors()) {
                for (var entry : a.getElementValues().entrySet())
                    System.out.println("VISIT "+entry.getKey().getSimpleName()+" "+values.visit(entry.getValue(),"v:"));
            }
            try (Writer out=processingEnv.getFiler().createSourceFile("app.Later").openWriter()) {
                out.write("package app; public class Later {}");
            } catch (IOException e) { throw new RuntimeException(e); }
        }
        return true;
    }
}
JAVA
cat >src/main/java/app/Main.java <<'JAVA'
package app;
enum Flag { ONE, TWO }
class Recursive<A extends Comparable<B>, B extends Comparable<A>> {
    Recursive<?,?> site;
}
@interface Nested {}
@interface Note {
    int number();
    String[] words();
    Class<?> type();
    Flag flag();
    Nested nested();
}
@Note(number=2+3, words={"ab","cd"}, type=String.class, flag=Flag.TWO, nested=@Nested)
public class Main {
    helper.Support support;
    Later missing;
    app.Later qualified;
    Later[] array;
    String name;
    int i;
    void use(Later arg) {}
}
JAVA
mkdir -p supplied/helper
echo 'package helper; @Deprecated public class Support {}' >supplied/helper/Support.java
echo 'package helper; public class Unused {}' >supplied/helper/Unused.java
echo 'source resource' >supplied/helper/version.txt
base=repo/probe/tools/1/tools-1
javac -proc:none --release 17 -d tools Check.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
jar cf supplied.jar -C supplied .
for source in supplied supplied.jar; do
javac --release "$release" --source-path "$source" -processorpath "$base.jar" -processor probe.Check -d reference src/main/java/app/Main.java >expected
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release","--source-path","$source"]},
 "processors":["probe.Check"],
  "buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual || { cat actual; exit 1; }
grep '^VISIT ' actual >log
diff -u expected log
jar tf build/app.jar >entries
grep -qx 'helper/Support.class' entries
if grep -qx 'helper/Unused.class' entries; then exit 1; fi
done
echo "PASS element, type and annotation value visitors and generated type recovery --release $release"
