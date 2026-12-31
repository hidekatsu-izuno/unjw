#!/usr/bin/env bash
# Compare compiler-model results from the same processor and binary dependency.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
case "$release" in 8|11|17|21|25) ;; *) exit 2 ;; esac
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 src/main/java/demo empty
cat >Options.java <<'JAVA'
package probe;
public @interface Options {
    int count() default 3;
    Class<?> target() default String.class;
    String[] names() default {"a,b", "c"};
    Level level() default Level.HIGH;
    enum Level { LOW, HIGH }
}
JAVA
cat >Tag.java <<'JAVA'
package probe;
import java.lang.annotation.*;
@Inherited @Repeatable(Tag.List.class)
public @interface Tag {
    String value();
    @Inherited @interface List { Tag[] value(); }
}
JAVA
cat >Parent.java <<'JAVA'
package probe;
import java.util.List;
import java.lang.annotation.*;
@Retention(RetentionPolicy.CLASS)
@Target({ElementType.TYPE,ElementType.PARAMETER,ElementType.FIELD,ElementType.METHOD})
@interface Hidden {}
@Retention(RetentionPolicy.CLASS) @Target(ElementType.TYPE_USE)
@interface TypeMark { String value(); }
class Enclosing<X> { class Member<Y> {} }
@Hidden public abstract class Parent<T> {
    public @TypeMark("outside") Enclosing<@TypeMark("x") String>.@TypeMark("inside") Member<@TypeMark("y") Integer> complex;
    @Hidden public List<@TypeMark("item") String> names;
    @Hidden public abstract @TypeMark("result") T convert(@TypeMark("self") Parent<T> this, @Hidden @TypeMark("param") T value);
    public static final int ANSWER=42;
    @Deprecated public abstract List<T> values(T... args) throws java.io.IOException;
}
JAVA
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.lang.model.type.*;
import javax.lang.model.util.*;

@SupportedAnnotationTypes("probe.Options")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_17)
public class Check extends AbstractProcessor {
    String label(TypeMirror t) {
        AnnotationMirror a=t.getAnnotationMirrors().get(0);
        return a.getAnnotationType()+"="+a.getElementValues().values().iterator().next().getValue();
    }
    public boolean process(Set<? extends TypeElement> a,RoundEnvironment round) {
        if (round.processingOver()) return true;
        Elements el=processingEnv.getElementUtils();
        Types types=processingEnv.getTypeUtils();
        TypeElement app=el.getTypeElement("demo.App");
        if (processingEnv.getSourceVersion().compareTo(javax.lang.model.SourceVersion.RELEASE_8)>0)
            System.out.println("CHECK module "+el.getModuleOf(app).isUnnamed()+" "+
                el.getModuleOf(el.getTypeElement("java.lang.String")).getQualifiedName());
        AnnotationMirror use=app.getAnnotationMirrors().get(0);
        System.out.println("CHECK explicit "+use.getElementValues().size());
        TreeMap<String,String> values=new TreeMap<>();
        for (Map.Entry<? extends ExecutableElement,? extends AnnotationValue> entry : el.getElementValuesWithDefaults(use).entrySet()) {
            Object v=entry.getValue().getValue();
            if (v instanceof List) {
                StringBuilder result=new StringBuilder();
                for (Object item : (List<?>)v) result.append(((AnnotationValue)item).getValue()).append("/");
                v=result.toString();
            }
            values.put(entry.getKey().getSimpleName().toString(),v.toString());
        }
        for (String key : values.keySet()) System.out.println("CHECK default "+key+"="+values.get(key));
        TypeElement tagged=el.getTypeElement("demo.TaggedChild");
        for (AnnotationMirror outer : el.getAllAnnotationMirrors(tagged)) {
            System.out.println("CHECK container "+outer.getAnnotationType());
            for (AnnotationValue list : outer.getElementValues().values()) {
                for (Object item : (List<?>)list.getValue()) {
                    AnnotationMirror annotation=(AnnotationMirror)((AnnotationValue)item).getValue();
                    for (AnnotationValue v : annotation.getElementValues().values())
                        System.out.println("CHECK nested "+annotation.getAnnotationType()+" "+v.getValue());
                }
            }
        }
        processingEnv.getMessager().printMessage(javax.tools.Diagnostic.Kind.NOTE,"processor location",app);
        processingEnv.getMessager().printMessage(javax.tools.Diagnostic.Kind.NOTE,"annotation location",app,use);
        processingEnv.getMessager().printMessage(javax.tools.Diagnostic.Kind.NOTE,"value location",app,use,use.getElementValues().values().iterator().next());
        try {
            javax.tools.FileObject resource=processingEnv.getFiler().getResource(javax.tools.StandardLocation.CLASS_PATH,"probe","config.txt");
            System.out.println("CHECK resource "+resource.getCharContent(false).toString().trim());
        } catch (java.io.IOException ex) { throw new AssertionError(ex); }
        TypeElement parent=el.getTypeElement("probe.Parent");
        javax.tools.JavaFileObject classfile=el.getFileObjectOf(parent);
        try (java.io.InputStream data=classfile.openInputStream()) {
            System.out.println("CHECK classfile "+classfile.getKind()+" "+classfile.getName().endsWith("(/probe/Parent.class)")+" "+data.read());
        } catch (java.io.IOException ex) { throw new AssertionError(ex); }
        System.out.println("CHECK retained "+parent.getAnnotationMirrors().get(0).getAnnotationType());
        for (Element e : parent.getEnclosedElements()) {
            if (e.getSimpleName().contentEquals("complex")) {
                DeclaredType member=(DeclaredType)e.asType();
                DeclaredType outer=(DeclaredType)member.getEnclosingType();
                System.out.println("CHECK binary-inner "+label(outer)+" "+label(outer.getTypeArguments().get(0))
                    +" "+label(member)+" "+label(member.getTypeArguments().get(0)));
            }
            if (e.getSimpleName().contentEquals("names")) {
                TypeMirror arg=((DeclaredType)e.asType()).getTypeArguments().get(0);
                System.out.println("CHECK binary-field "+e.getAnnotationMirrors().get(0).getAnnotationType()+" "+label(arg));
            }
            if (e.getSimpleName().contentEquals("convert")) {
                ExecutableElement m=(ExecutableElement)e;
                VariableElement arg=m.getParameters().get(0);
                TypeMirror receiver=m.getReceiverType();
                System.out.println("CHECK binary-receiver "+receiver.getKind()+" "+receiver.getAnnotationMirrors().size());
                System.out.println("CHECK binary-method "+m.getAnnotationMirrors().get(0).getAnnotationType()+" "+
                    label(m.getReturnType())+" "+arg.getAnnotationMirrors().get(0).getAnnotationType()+" "+label(arg.asType()));
            }
            if (e.getSimpleName().contentEquals("values")) {
                ExecutableElement m=(ExecutableElement)e;
                System.out.println("CHECK metadata "+m.getParameters().get(0).getSimpleName()+" "+m.getAnnotationMirrors().get(0).getAnnotationType());
                ExecutableType f=(ExecutableType)types.asMemberOf((DeclaredType)app.asType(),m);
                System.out.println("CHECK method "+m.isVarArgs()+" "+f.getReturnType()+" "+f.getParameterTypes().get(0)+" "+f.getThrownTypes().get(0));
            }
            if (e.getSimpleName().contentEquals("ANSWER"))
                System.out.println("CHECK binary "+((VariableElement)e).getConstantValue());
        }
        for (Element e : app.getEnclosedElements()) {
            if (e.getSimpleName().contentEquals("N"))
                System.out.println("CHECK source "+((VariableElement)e).getConstantValue()+" "+el.getDocComment(e).trim());
            if (e.getSimpleName().contentEquals("nested")) {
                DeclaredType site=(DeclaredType)e.asType();
                TypeElement inner=el.getTypeElement("demo.Outer.Inner");
                DeclaredType owner=types.getDeclaredType(el.getTypeElement("demo.Outer"),el.getTypeElement("java.lang.String").asType());
                DeclaredType made=types.getDeclaredType(owner,inner,el.getTypeElement("java.lang.Integer").asType());
                System.out.println("CHECK outer "+site+" "+site.getEnclosingType()+" "+types.isSameType(site,made));
                for (Element member : inner.getEnclosedElements()) if (member.getKind()==ElementKind.FIELD)
                    System.out.println("CHECK member "+member.getSimpleName()+" "+types.asMemberOf(site,member));
            }
            if (e.getSimpleName().contentEquals("labels")) {
                TypeMirror label=((DeclaredType)e.asType()).getTypeArguments().get(0);
                System.out.println("CHECK type-use "+label.getAnnotationMirrors().get(0).getAnnotationType());
            }
            if (e.getSimpleName().contentEquals("items")) {
                DeclaredType captured=(DeclaredType)types.capture(e.asType());
                TypeVariable v=(TypeVariable)captured.getTypeArguments().get(0);
                System.out.println("CHECK capture "+v.getUpperBound()+" "+v.getLowerBound().getKind());
            }
        }
        TypeElement local=el.getTypeElement("demo.Local");
        for (Element e : local.getEnclosedElements())
            if (e instanceof ExecutableElement) System.out.println("CHECK local "+((ExecutableElement)e).getDefaultValue().getValue());
        try {
            processingEnv.getFiler().createSourceFile("demo.App");
            throw new AssertionError("recreated initial input");
        } catch (FilerException expected) {
            System.out.println("CHECK filer");
        } catch (java.io.IOException unexpected) { throw new AssertionError(unexpected); }
        return true;
    }
}
JAVA
cat >src/main/java/demo/App.java <<'JAVA'
package demo;
@java.lang.annotation.Target(java.lang.annotation.ElementType.TYPE_USE) @interface Label {}
@probe.Tag("one") @probe.Tag("two") class Tagged {}
class TaggedChild extends Tagged {}
class Outer<T> { class Inner<U> { T outer; U inner; } }
@interface Local { int value() default 2+3; }
@probe.Options(count=probe.Parent.ANSWER-34)
abstract class App extends probe.Parent<String> {
    Outer<String>.Inner<Integer> nested;
    java.util.List<@Label String> labels;
    static final int BASE=probe.Parent.ANSWER/7;
    /** the answer */
    static final int N=BASE*7;
    probe.Parent<? extends Number> items;
}
JAVA
base=repo/probe/tools/1/tools-1
javac -proc:none -parameters --release "$release" -d tools Options.java Tag.java Parent.java
# The processor runs on the build host. Keep its class version compatible
# with the same JAR being used as a provided dependency for older targets.
javac -proc:none -source 8 -target 8 -Xlint:-options -d tools Check.java
echo 'classpath resource' >tools/probe/config.txt
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
javac -J-Duser.language=en --release "$release" -cp "$base.jar" -processor probe.Check -d reference src/main/java/demo/App.java >expected 2>reference-diagnostics || { cat reference-diagnostics; exit 1; }
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release"]},
 "processors":["probe.Check"],
  "buildDependencies":{"probe:tools":{"version":"1","scope":"provided"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual 2>diagnostics || { cat actual diagnostics; exit 1; }
# Compare the exact line and caret column reported by javac.
awk '/App.java:[0-9]+: Note: .* location$/ {
    sub(/^.*App.java:/, ""); split($0, fields, ": Note: ")
    getline; getline
    print "App.java:" fields[1] ":" index($0, "^") ": NOTE: " fields[2]
}' reference-diagnostics >positions
test "$(wc -l <positions)" = 3
sed -n 's/^.*App.java:\([0-9]*:[0-9]*: NOTE: .* location\)$/App.java:\1/p' diagnostics >actual-positions
diff -u positions actual-positions
grep '^CHECK ' actual >log
diff -u expected log
# Verify the signature emitted after processing, including owner arguments.
javap -p -classpath reference demo.App | grep ' nested;' >ref-signature
javap -p -classpath build/app.jar demo.App | grep ' nested;' >actual-signature
diff -u ref-signature actual-signature
echo "PASS Java $release processor model, annotation values, generic types, diagnostics and filer"
