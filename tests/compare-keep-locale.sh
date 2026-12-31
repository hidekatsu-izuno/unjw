#!/usr/bin/env bash
# Run via tools/low-load --test cli bash tests/compare-keep-locale.sh
set -euo pipefail
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir app lib
cat > Probe.java <<'JAVA'
import java.util.*;
import java.text.*;

public class Probe {
    static boolean exists(String name) {
        return Probe.class.getClassLoader().getResource(name) != null;
    }
    static void locales(Locale[] locales) {
        boolean ja = false, fr = false, en = false, de = false;
        for (Locale l : locales) {
            ja |= l.getLanguage().equals("ja");
            fr |= l.getLanguage().equals("fr");
            en |= l.getLanguage().equals("en");
            de |= l.getLanguage().equals("de");
        }
        System.out.println(ja + " " + fr + " " + en + " " + de);
    }
    public static void main(String[] args) {
        System.out.println(ResourceBundle.getBundle("Messages", Locale.JAPAN).getString("label"));
        System.out.println(ResourceBundle.getBundle("Messages", Locale.FRANCE).getString("label"));
        System.out.println(ResourceBundle.getBundle("Names", Locale.JAPAN).getString("label"));
        System.out.println(exists("Messages.properties") + " " + exists("Messages_ja.properties")
            + " " + exists("Messages_fr.properties") + " " + exists("Messages_en_US.properties")
            + " " + exists("Messages_en_GB.properties"));
        System.out.println(exists("Names_fr.class") + " " + exists("Ordinary_fr.class")
            + " " + exists("Other_fr.properties") + " " + exists("Other_ja.properties")
            + " " + exists("settings_dev.properties"));
        locales(Locale.getAvailableLocales());
        locales(DateFormat.getAvailableLocales());
        locales(BreakIterator.getAvailableLocales());
        locales(Collator.getAvailableLocales());
        System.out.println(Locale.JAPANESE.getDisplayLanguage(Locale.JAPAN));
        System.out.println(DateFormatSymbols.getInstance(Locale.JAPAN).getMonths()[0]);
        System.out.println(NumberFormat.getIntegerInstance(Locale.JAPAN).format(1234));
        System.out.println(Currency.getInstance("JPY").getDisplayName(Locale.JAPAN));
    }
}
class Ordinary_fr {}
JAVA
for lang in ja fr; do
    cat > "Names_$lang.java" <<JAVA
public class Names_$lang extends java.util.ListResourceBundle {
    protected Object[][] getContents() {return new Object[][]{{"label","class-$lang"}};}
}
JAVA
    echo "label=dep-$lang" > "lib/Other_$lang.properties"
done
javac --release 8 -d lib Names_*.java
javac --release 8 -d app Probe.java
for tag in ja fr en_US en_GB; do
    echo "label=$tag" > "app/Messages_$tag.properties"
done
echo "label=root" > app/Messages.properties
echo "x=1" > app/settings_dev.properties
jar cf dep.jar -C lib .
printf 'Main-Class: Probe\nClass-Path: dep.jar\n' > manifest
jar cfm app.jar manifest -C app .
cat > all <<'EXPECTED'
ja
fr
class-ja
true true true true true
true true true true true
true true true true
true true true true
true true true true
true true true true
EXPECTED
cat > selected <<'EXPECTED'
ja
root
class-ja
true true false true false
false true false true true
true false true false
true false true false
true false true false
true false true false
EXPECTED
"$cli" wasm app.jar -o all.wasm
"$cli" run -Duser.language=zz all.wasm > all.out
head -9 all.out | diff -u all -
tail -4 all.out >> selected
"$cli" wasm --keep-locale ja --keep-locale en-US app.jar -o selected.wasm
"$cli" run -Duser.language=zz selected.wasm > selected.out
diff -u selected selected.out
echo '{"wasm":{"args":["--keep-locale","ja,en_US"]}}' > unjw.config.json
"$cli" wasm -- app.jar -o configured.wasm
"$cli" run -Duser.language=zz configured.wasm > configured.out
diff -u selected configured.out
for bad in "" en--US en,,fr; do
    if "$cli" wasm --keep-locale "$bad" app.jar -o invalid.wasm >stdout 2>stderr; then
        echo "accepted invalid locale $bad" >&2
        exit 1
    fi
    grep -Fq -- '--keep-locale' stderr
done
mkdir -p src/main/java src/main/resources
cat > src/main/java/Main.java <<'JAVA'
public class Main {
    public static void main(String[] args) {
        System.out.println(Main.class.getResource("/Messages_ja.properties") != null);
        System.out.println(Main.class.getResource("/Messages_fr.properties") != null);
    }
}
JAVA
cp app/*.properties src/main/resources/
echo '{"project":{"name":"demo","mainClass":"Main"}}' > unjw.config.json
printf 'true\nfalse\n' > project.out
"$cli" build --target wasm --offline --keep-locale ja
"$cli" run build/demo.wasm | diff -u project.out -
"$cli" wasm --offline --keep-locale ja
"$cli" run build/demo.wasm | diff -u project.out -
echo 'PASS locale selection'
