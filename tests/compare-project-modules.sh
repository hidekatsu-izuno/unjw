#!/usr/bin/env bash
# A processor must distinguish equal package, annotation and class names
# across two independent modules, including in the generated round.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$PWD/target/debug/unjw
release=${1:-17}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p repo/probe/tools/1 empty
cat >Check.java <<'JAVA'
package probe;
import java.util.*;
import javax.annotation.processing.*;
import javax.lang.model.element.*;
import javax.lang.model.util.*;
import javax.tools.StandardLocation;
import java.io.*;

@SupportedAnnotationTypes("left/shared.Mark")
@SupportedSourceVersion(javax.lang.model.SourceVersion.RELEASE_17)
public class Check extends AbstractProcessor {
    int round;
    public boolean process(Set<? extends TypeElement> annotations,RoundEnvironment env) {
        Elements el=processingEnv.getElementUtils();
        System.out.println("MOD round "+(++round)+" "+env.processingOver()+" "+annotations.size());
        for (String site : new String[]{"left","right"}) {
            ModuleElement module=el.getModuleElement(site);
            TypeElement app=el.getTypeElement(module,"shared.App");
            TypeElement late=el.getTypeElement(module,"shared.Late");
            System.out.println("MOD late "+site+" "+late);
            for (AnnotationMirror a : app.getAnnotationMirrors()) {
                var type=a.getAnnotationType();
                if (type.toString().equals("shared.Mark")) continue;
                System.out.println("MOD annotation "+site+" "+type+" "+type.getKind()+" "+
                    (late!=null && late.equals(type.asElement())));
            }
        }
        if (env.processingOver()) return true;
        if (round==1) {
            Set<String> names=new TreeSet<>();
            for (ModuleElement m : el.getAllModuleElements())
                names.add(m.isUnnamed() ? "<unnamed>" : m.getQualifiedName().toString());
            System.out.println("MOD resolved "+names);
            for (String target : List.of("left/Unpackaged","missing/p.X","java.base/p.X","unknown.X","left/shared.App","right/shared.App","right/gated.Token")) {
                try {
                    processingEnv.getFiler().createSourceFile(target);
                    System.out.println("MOD created "+target);
                } catch (FilerException ex) {
                    System.out.println("MOD rejected "+target+" "+ex.getMessage());
                } catch (IOException ex) { throw new RuntimeException(ex); }
            }
            for (Element e : env.getRootElements())
                if (e.getKind()==ElementKind.PACKAGE) System.out.println("MOD package "+el.getModuleOf(e)+"/"+e);
            ModuleElement base=el.getModuleElement("java.base");
            boolean exported=false;
            for (ModuleElement.Directive directive : base.getDirectives()) {
                if (directive.getKind()!=ModuleElement.DirectiveKind.EXPORTS) continue;
                ModuleElement.ExportsDirective ex=(ModuleElement.ExportsDirective)directive;
                if (ex.getPackage().getQualifiedName().contentEquals("java.lang") && ex.getTargetModules()==null) exported=true;
            }
            System.out.println("MOD base "+exported+" "+el.isAutomaticModule(base));
            System.out.println("MOD count "+el.getAllTypeElements("shared.App").size()+" "+
                el.getAllPackageElements("shared").size()+" "+(el.getTypeElement("shared.App")==null));
            for (String name : new String[]{"left","right"}) {
                ModuleElement module=el.getModuleElement(name);
                for (ModuleElement.Directive directive : module.getDirectives())
                    System.out.println("MOD directive "+directive.getKind()+" "+el.getOrigin(module,directive));
                StringWriter printed=new StringWriter();
                el.printElements(printed,module);
                System.out.println("MOD printed "+printed.toString().replace("\n","|"));
                System.out.println("MOD lookup java.base "+el.getTypeElement(module,"java.lang.String")+" "+el.getPackageElement(module,"java.lang"));
                System.out.println("MOD readable "+name+" "+el.getTypeElement(module,"gated.Token")
                    +" "+el.getPackageElement(module,"gated")+" "+el.getTypeElement(module,"hidden.Internal"));
                TypeElement app=el.getTypeElement(module,"shared.App");
                TypeElement mark=el.getTypeElement(module,"shared.Mark");
                System.out.println("MOD lookup "+el.getModuleOf(app).getQualifiedName()+" "+
                    el.getModuleOf(el.getPackageElement(module,"shared")).getQualifiedName()+" "+
                    env.getElementsAnnotatedWith(mark).size()+" "+annotations.contains(mark));
                try {
                    Filer filer=processingEnv.getFiler();
                    var input=filer.getResource(StandardLocation.MODULE_SOURCE_PATH,name+"/shared","input.txt");
                    System.out.println("MOD input "+input.getCharContent(false).toString().trim());
                    try (Writer w=filer.createSourceFile(name+"/shared.Late",app).openWriter()) {
                        w.write("package shared; public @interface Late {}");
                    } catch (FilerException ex) {
                        System.out.println("MOD collision "+name+" "+ex.getMessage());
                    }
                    try (Writer w=filer.createSourceFile(name+"/shared.Generated",app).openWriter()) {
                        w.write("package shared; class Generated {}");
                    }
                    try (Writer w=filer.createResource(StandardLocation.CLASS_OUTPUT,name+"/shared","data.txt",app).openWriter()) {
                        w.write(name);
                    }
                } catch (IOException ex) { throw new RuntimeException(ex); }
            }
        } else {
            TreeSet<String> found=new TreeSet<>();
            for (Element root : env.getRootElements()) found.add(el.getModuleOf(root).getQualifiedName()+"/"+root);
            for (String name : found) System.out.println("MOD generated "+name);
        }
        return true;
    }
}
JAVA
for module in left right; do
    dir=src/main/java/$module
    mkdir -p "$dir/shared"
    echo "$module" >"$dir/shared/input.txt"
    requires=""
    if [[ $module == right ]]; then requires="requires java.base;"; fi
    echo "module $module { $requires requires middle; }" >"$dir/module-info.java"
    echo 'package shared; public @interface Mark {}' >"$dir/shared/Mark.java"
    echo 'package shared; @Mark @Late public class App {}' >"$dir/shared/App.java"
done
echo 'package shared;' >src/main/java/left/shared/package-info.java
mkdir -p src/main/java/{middle,api/gated,privateapi/hidden}
echo 'module middle { requires transitive api; requires privateapi; }' >src/main/java/middle/module-info.java
echo 'module api { exports gated to left; }' >src/main/java/api/module-info.java
echo 'package gated; public class Token {}' >src/main/java/api/gated/Token.java
echo 'module privateapi { exports hidden; }' >src/main/java/privateapi/module-info.java
echo 'package hidden; public class Internal {}' >src/main/java/privateapi/hidden/Internal.java
base=repo/probe/tools/1/tools-1
javac -proc:none --release 17 -d tools Check.java
jar cf "$base.jar" -C tools .
echo '<project><groupId>probe</groupId><artifactId>tools</artifactId><version>1</version></project>' >"$base.pom"
javac --release "$release" --module-source-path src/main/java -processorpath "$base.jar" -processor probe.Check -d reference src/main/java/*/module-info.java src/main/java/*/*/*.java >expected
cat >unjw.config.json <<JSON
{"project":{"name":"app"},"compile": {"args": ["--release","$release","--module-source-path","src/main/java"]},
 "processors":["probe.Check"],
  "buildDependencies":{"probe:tools":{"version":"1"}},
 "build":{"repositories":["repo"]}}
JSON
PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual || { cat actual; exit 1; }
grep '^MOD ' actual >log
diff -u expected log
jar tf build/app.jar >entries
grep -qx left/shared/Late.class entries
grep -qx right/shared/Late.class entries
for module in left right; do
    grep -qx "$module/shared/Generated.class" entries
    unzip -p build/app.jar "$module/shared/data.txt" | cmp "reference/$module/shared/data.txt" -
done
# Unique initial source names are reserved globally, even when the other
# module is unreadable and cannot supply the unresolved annotation.
echo 'package shared; public @interface Late {}' >src/main/java/right/shared/Late.java
if javac -J-Duser.language=en --release "$release" --module-source-path src/main/java -processorpath "$base.jar" \
    -processor probe.Check -d conflict src/main/java/*/module-info.java src/main/java/*/*/*.java >expected 2>ref.err; then
    exit 1
fi
grep -q 'cannot find symbol' ref.err || { cat ref.err; exit 1; }
if PATH="$work/empty" JAVA_HOME="$work/empty" "$cli" jar --offline >actual 2>actual.err; then
    cat actual
    exit 1
fi
grep '^MOD ' actual >log || { cat actual.err; exit 1; }
diff -u expected log || { cat actual.err; exit 1; }
grep -q 'cannot find symbol' actual.err
echo "PASS module-scoped lookup, processor selection, generation and resources --release $release"
