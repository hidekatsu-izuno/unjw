#!/usr/bin/env bash
# Package discovery must include declarations that the processor has not requested.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/{tools,lib}/1 empty src/main/java/app lib
echo '@Deprecated package app;' >src/main/java/app/package-info.java
cat >src/main/java/app/Main.java <<'JAVA'
package app;
/** @deprecated use Companion */
public class Main {
    /** Not a tag: @deprecated */ public int ordinary;
    /** @deprecated */ public void previous() {}
    @Deprecated public void marked() {}
    /** @deprecatedSuffix */ public int current;
}
class Companion {}
class Child extends lib.Outer {
    public int field;
    public static int select(int x) { return x; }
    public static class Member {}
    public String value() { return ""; }
}
JAVA
echo '@Deprecated package lib;' >lib/package-info.java
cat >lib/Outer.java <<'JAVA'
package lib;
public class Outer {
    public int field;
    private int secret;
    int localField;
    protected int visible;
    public static int select(int x) { return x; }
    public interface Member {}
    public Object value() { return null; }
    public static class Nested {}
    private interface Hidden {}
    void local() { class Local {} new Runnable() { public void run() {} }; }
}
/** @deprecated legacy */
class Other {
    /** @deprecated */ public int old;
    /** @deprecated */ public void previous() {}
    @Deprecated public void marked() {}
}
interface Marker {}
JAVA
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.lang.model.util.*;
@SupportedAnnotationTypes("*")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_25)
public class Check extends AbstractProcessor {
    void members(Element e) {
        Set<String> names=new TreeSet<>();
        for (Element child:e.getEnclosedElements()) {
            if (child instanceof TypeElement) {
                TypeElement type=(TypeElement)child;
                names.add(type.getQualifiedName()+" "+type.getKind()+" "+type.getNestingKind());
                if (!type.getEnclosingElement().equals(e)) throw new AssertionError(type);
            }
        }
        System.out.println("MEMBERS "+e+" "+names);
    }
    public boolean process(Set<? extends TypeElement> annotations, RoundEnvironment env) {
        if (env.processingOver()) return true;
        Elements el=processingEnv.getElementUtils();
        members(el.getPackageElement("app"));
        System.out.println("MEMBERS source package "+el.isDeprecated(el.getPackageElement("app")));
        PackageElement p=el.getPackageElement("lib");
        System.out.println("MEMBERS annotations "+p.getAnnotationMirrors().size()+" "+el.isDeprecated(p));
        for (AnnotationMirror a:p.getAnnotationMirrors()) System.out.println("MEMBERS annotation "+a);
        members(p);
        members(el.getTypeElement("lib.Outer"));
        TypeElement nested=el.getTypeElement("lib.Outer.Nested");
        TypeElement childType=el.getTypeElement("app.Child");
        System.out.println("MEMBERS outermost "+el.getOutermostTypeElement(nested)+" "+el.getOutermostTypeElement(p));
        List<String> all=new ArrayList<>();
        for (Element member:el.getAllMembers(childType)) {
            if (member.getEnclosingElement().toString().equals("java.lang.Object")) continue;
            all.add(member.getEnclosingElement()+"."+member.getSimpleName()+" "+member.getKind());
        }
        Collections.sort(all);
        System.out.println("MEMBERS inherited "+all);
        for (Element sub:childType.getEnclosedElements()) {
            if (sub.getKind()==ElementKind.CONSTRUCTOR) continue;
            for (Element sup:el.getTypeElement("lib.Outer").getEnclosedElements()) {
                if (!sup.getSimpleName().equals(sub.getSimpleName())) continue;
                System.out.println("MEMBERS hides "+sub.getSimpleName()+" "+el.hides(sub,sup)+" "+el.hides(sup,sub));
                if (sub instanceof ExecutableElement)
                    System.out.println("MEMBERS bridge "+sub+" "+el.isBridge((ExecutableElement)sub));
            }
        }
        System.out.println("MEMBERS nested "+nested+" "+el.getPackageOf(nested).equals(p));
        members(p);
        members(el.getTypeElement("lib.Outer"));
        for (String name:List.of("app.Main","lib.Other")) {
            TypeElement t=el.getTypeElement(name);
            Set<String> flags=new TreeSet<>();
            for (Element child:t.getEnclosedElements())
                flags.add(child.getSimpleName()+"="+el.isDeprecated(child));
            System.out.println("MEMBERS deprecated "+name+" "+el.isDeprecated(t)+" "+flags);
        }
        return true;
    }
}
JAVA
javac -proc:none --release 25 -d tools Check.java
javac -proc:none -Xlint:-options,-dep-ann --release "$release" -d binary lib/*.java
for a in lib tools; do
    base=repo/probe/$a/1/$a-1
    dir=tools
    if [[ $a == lib ]]; then dir=binary; fi
    jar cf "$base.jar" -C "$dir" .
    echo "<project><groupId>probe</groupId><artifactId>$a</artifactId><version>1</version></project>" >"$base.pom"
done
javac -Xlint:-options,-dep-ann --release "$release" -processorpath repo/probe/tools/1/tools-1.jar -processor probe.Check \
    -cp repo/probe/lib/1/lib-1.jar -d reference src/main/java/app/*.java >expected
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release"]},
 "processors":["probe.Check"],"buildDependencies":{"probe:tools":{"version":"1"}},
 "dependencies":{"probe:lib":{"version":"1"}},"build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual || { cat actual; exit 1; }
grep '^MEMBERS ' actual >log
diff -u expected log
echo "PASS package and binary member discovery --release $release"
