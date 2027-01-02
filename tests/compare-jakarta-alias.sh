#!/usr/bin/env bash
# The archive contains a legacy package as well as references to provided APIs.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
repo=${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# External entry names are not stored in the class file constant pool.
for package in javax.ws.rs.example jakarta.example.extension; do
    name=javax.${package#*.}.Start
    mkdir -p "$work/$package"
    cat >"$work/Start.java" <<JAVA
package $package;
public class Start {
    public static int twice(int i) { return i * 2; }
    public static void main(String[] args) { System.out.println(twice(21)); }
}
JAVA
    javac --release 17 -d "$work/$package" "$work/Start.java"
    jar cfe "$work/start.jar" "$name" -C "$work/$package" .
    java -cp "$work/start.jar" "$package.Start" >"$work/expected"
    "$cli" run "$work/start.jar" >"$work/on"
    diff -u "$work/expected" "$work/on"
    "$cli" wasm --entry "$name.twice(I)I" "$work/start.jar" -o "$work/start.wasm"
    "$cli" run --invoke "$name.twice" "$work/start.wasm" -- 21 >"$work/on"
    diff -u "$work/expected" "$work/on"
    mkdir -p "$work/$package-layout"/{BOOT-INF,WEB-INF}
    cp -r "$work/$package" "$work/$package-layout/BOOT-INF/classes"
    cp -r "$work/$package" "$work/$package-layout/WEB-INF/classes"
    printf 'Main-Class: org.springframework.boot.loader.launch.JarLauncher\nStart-Class: %s\n' "$name" >"$work/manifest"
    jar c0fm "$work/boot.jar" "$work/manifest" -C "$work/$package-layout" BOOT-INF
    "$cli" run "$work/boot.jar" >"$work/on"
    diff -u "$work/expected" "$work/on"
    jar cf "$work/start.war" -C "$work/$package-layout" WEB-INF
    "$cli" wasm --entry "$name.twice(I)I" "$work/start.war" -o "$work/war.wasm"
    "$cli" run --invoke "$name.twice" "$work/war.wasm" -- 21 >"$work/on"
    diff -u "$work/expected" "$work/on"
    echo "PASS $name (Main-Class, Start-Class and --entry)"
done
if [[ ${1:-} == --entry ]]; then exit 0; fi

cat >"$work/Widget.java" <<'JAVA'
package javax.ws.rs.example;
public class Widget {
    public String message() { return "javax.ws.rs.example.Widget"; }
}
JAVA
api="$repo/jakarta/annotation/jakarta.annotation-api/3.0.0/jakarta.annotation-api-3.0.0.jar"
api+=":$repo/jakarta/inject/jakarta.inject-api/2.0.1/jakarta.inject-api-2.0.1.jar"
api+=":$repo/jakarta/json/jakarta.json-api/2.1.3/jakarta.json-api-2.1.3.jar"
api+=":$repo/org/apache/tomcat/embed/tomcat-embed-core/11.0.27/tomcat-embed-core-11.0.27.jar"
javac --release 17 -cp "$api" -d "$work/classes" "$work/Widget.java" tests/fixtures/JakartaAliasProbe.java
name=javax.ws.rs.example.Widget
mkdir -p "$work/classes/META-INF/services"
service="$work/classes/META-INF/services/$name"
echo "$name" >"$service"
jar cfe "$work/app.jar" JakartaAliasProbe -C "$work/classes" .
java -jar "$work/app.jar" "$name" >"$work/original"
"$cli" run --disable-javax-to-jakarta "$work/app.jar" -- "$name" >"$work/off"
diff -u "$work/original" "$work/off"
# Only the class name changes, the literal returned by message() stays intact.
sed '1s/^javax\./jakarta./' "$work/original" >"$work/expected"
printf '%s\n' true true true true true true true true >>"$work/expected"
"$cli" run "$work/app.jar" -- "$name" aliases >"$work/on"
diff -u "$work/expected" "$work/on"
# Both spellings denote one provider after namespace translation.
echo "jakarta.ws.rs.example.Widget" >>"$service"
cp "$service" "$work/classes/META-INF/services/jakarta.ws.rs.example.Widget"
jar cfe "$work/mixed.jar" JakartaAliasProbe -C "$work/classes" .
"$cli" run "$work/mixed.jar" -- "$name" aliases >"$work/mixed"
diff -u "$work/expected" "$work/mixed"
echo 'PASS JakartaAliasProbe (default and --disable-javax-to-jakarta)'

# Compile against an unknown legacy API. Deploy only its Jakarta implementation.
mkdir -p "$work/extra/META-INF/services" "$work/modern"
sed 's/javax[.]ws[.]rs[.]example/javax.example.extension/g' "$work/Widget.java" >"$work/extra/Widget.java"
sed -e 's/javax[.]ws[.]rs[.]example/javax.example.extension/g' \
    -e 's|javax/ws/rs/example|javax/example/extension|g' \
    tests/fixtures/JakartaAliasProbe.java >"$work/extra/JakartaAliasProbe.java"
javac --release 17 -cp "$api" -d "$work/old" "$work/extra/"*.java
sed 's/^package javax/package jakarta/' "$work/extra/Widget.java" >"$work/modern/Widget.java"
# A matching Jakarta class must never redirect a Java SE reference.
echo 'package jakarta.xml.parsers; public class DocumentBuilder {}' >"$work/modern/DocumentBuilder.java"
javac --release 17 -d "$work/modern" "$work/modern/"*.java
name=javax.example.extension.Widget
echo "$name" >"$work/extra/META-INF/services/$name"
java -cp "$work/old:$work/extra" JakartaAliasProbe "$name" >"$work/legacy"
sed '1s/^javax\./jakarta./' "$work/legacy" >"$work/expected"
jar cfe "$work/extension.jar" JakartaAliasProbe -C "$work/old" JakartaAliasProbe.class \
    -C "$work/modern" jakarta -C "$work/extra" META-INF
"$cli" wasm "$work/extension.jar" -o "$work/extension.wasm"
"$cli" run "$work/extension.wasm" -- "$name" >"$work/actual"
diff -u "$work/expected" "$work/actual"
# A distinct, deployed javax class must still win over an inferred alias.
jar uf "$work/extension.jar" -C "$work/old" javax
"$cli" run "$work/extension.jar" -- "$name" >"$work/both"
diff -u "$work/legacy" "$work/both"
echo 'PASS JakartaAliasProbe (deployment aliases and collisions)'

# Named and automatic modules must expose the package of the translated class.
mkdir -p "$work/modsrc" "$work/appsrc"
cat >"$work/modsrc/module-info.java" <<'JAVA'
module widgets {
    exports javax.ws.rs.example;
    opens javax.ws.rs.example to consumer;
}
JAVA
cat >"$work/appsrc/module-info.java" <<'JAVA'
module consumer { requires widgets; }
JAVA
cat >"$work/appsrc/Main.java" <<'JAVA'
package app;
import javax.ws.rs.example.Widget;
public class Main {
    public static void main(String[] args) throws Exception {
        Class<?> type = Widget.class;
        Module owner = type.getModule();
        String pkg = type.getPackageName();
        System.out.println(new Widget().message());
        System.out.println(owner.getName());
        System.out.println(pkg);
        System.out.println(owner.getPackages().contains(pkg));
        System.out.println(owner.isExported(pkg, Main.class.getModule()));
        System.out.println(owner.isOpen(pkg, Main.class.getModule()));
        String old = "javax.ws.rs.example";
        System.out.println(owner.isExported(old, Main.class.getModule()));
        System.out.println(owner.isOpen(old, Main.class.getModule()));
        System.out.println(owner.isExported(old));
        System.out.println(owner.isOpen(old));
        System.out.println(type.getClassLoader().getDefinedPackage(old) == type.getPackage());
        System.out.println(Class.forName("javax.ws.rs.example.Widget") == type);
    }
}
JAVA
javac --release 17 -Xlint:-module -d "$work/widgets" "$work/modsrc/module-info.java" "$work/Widget.java"
jar cf "$work/widgets.jar" -C "$work/widgets" .
javac --release 17 --module-path "$work/widgets.jar" -d "$work/app" "$work/appsrc/"*.java
jar cfe "$work/consumer.jar" app.Main -C "$work/app" .
for kind in named automatic; do
    if [[ $kind == automatic ]]; then
        jar cf "$work/widgets.jar" -C "$work/widgets" javax
    fi
    java --module-path "$work/widgets.jar:$work/consumer.jar" -m consumer >"$work/original"
    sed 's/^javax\.ws\.rs\.example$/jakarta.ws.rs.example/' "$work/original" >"$work/expected"
    "$cli" run --module-path "$work/widgets.jar" "$work/consumer.jar" >"$work/on"
    diff -u "$work/expected" "$work/on"
    "$cli" run --disable-javax-to-jakarta --module-path "$work/widgets.jar" "$work/consumer.jar" >"$work/off"
    diff -u "$work/original" "$work/off"
    echo "PASS JakartaAliasProbe ($kind module)"
done

# Compile the caller with both spellings, then ship just the Jakarta class.
# Compare with a caller compiled entirely against the modern namespace.
mkdir -p "$work/mixed-src" "$work/reference"
cat >"$work/mixed-src/Mixed.java" <<'JAVA'
import javax.example.extension.Widget;

public class Mixed {
    static Widget identity(Widget w) { return w; }
    public static void main(String[] args) throws Exception {
        Object modern = new jakarta.example.extension.Widget();
        Widget legacy = (Widget) modern;
        System.out.println(identity(legacy) == modern);
        System.out.println(legacy.message());
        System.out.println(Widget.class.equals(jakarta.example.extension.Widget.class));
        Object array = new Widget[] {legacy};
        System.out.println(((jakarta.example.extension.Widget[]) array)[0] == modern);
        System.out.println(Mixed.class.getDeclaredMethod("identity",
            jakarta.example.extension.Widget.class).getReturnType() == Widget.class);
    }
}
JAVA
javac --release 17 -cp "$work/old:$work/modern" -d "$work/mixed-src" "$work/mixed-src/Mixed.java"
sed 's/import javax\./import jakarta./' "$work/mixed-src/Mixed.java" >"$work/reference/Mixed.java"
javac --release 17 -cp "$work/modern" -d "$work/reference" "$work/reference/Mixed.java"
java -cp "$work/reference:$work/modern" Mixed >"$work/expected"
jar cfe "$work/mixed-types.jar" Mixed -C "$work/mixed-src" Mixed.class -C "$work/modern" jakarta
"$cli" run "$work/mixed-types.jar" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo 'PASS mixed javax and jakarta class identity, casts, arrays and method descriptors'
