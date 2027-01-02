#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/src/app/demo/spi" "$work/src/translations/impl" "$work/src/translations/text"
cat >"$work/src/app/module-info.java" <<'JAVA'
module app { exports demo.spi; uses demo.spi.LabelsProvider; }
JAVA
cat >"$work/src/app/demo/spi/LabelsProvider.java" <<'JAVA'
package demo.spi;
public interface LabelsProvider extends java.util.spi.ResourceBundleProvider {}
JAVA
cat >"$work/src/translations/module-info.java" <<'JAVA'
module translations {
    requires app;
    provides demo.spi.LabelsProvider with impl.Labels;
    opens text to java.base;
}
JAVA
cat >"$work/src/translations/impl/Labels.java" <<'JAVA'
package impl;
import java.util.*;
public class Labels extends java.util.spi.AbstractResourceBundleProvider implements demo.spi.LabelsProvider {
    public Labels() { super("java.class", "java.properties"); }
    protected String toBundleName(String name, Locale locale) {
        return super.toBundleName("text.Words", locale);
    }
}
JAVA
cat >"$work/src/translations/text/Words_fr.java" <<'JAVA'
package text;
public class Words_fr extends java.util.ListResourceBundle {
    protected Object[][] getContents() { return new Object[][]{{"value","french class"}}; }
}
JAVA
cat >"$work/src/app/demo/Main.java" <<'JAVA'
package demo;
import java.util.*;
import java.util.spi.AbstractResourceBundleProvider;
public class Main {
    public static class Words extends ListResourceBundle {
        protected Object[][] getContents() { return new Object[][]{{"value","class"}}; }
    }
    static class Local extends AbstractResourceBundleProvider {
        Local() { super(); }
        Local(String... formats) { super(formats); }
    }
    public static void main(String[] args) {
        Locale.setDefault(Locale.ROOT);
        for (String name : new String[]{"demo.Modern", "demo.Legacy"}) {
            ResourceBundle b = new Local().getBundle(name, Locale.forLanguageTag("he-IL"));
            System.out.println(name + " " + (b == null ? "missing" : b.getString("value")));
        }
        String[] order = {"java.properties", "java.class"};
        Local copy = new Local(order);
        order[0] = "java.class";
        for (Local provider : new Local[]{new Local(), new Local("java.class"), copy,
                new Local("java.class", "java.properties")}) {
            for (String name : new String[]{"demo.Main$Words", "demo.Hidden", "text.Words", "demo.Missing"}) {
                ResourceBundle b = provider.getBundle(name, Locale.ROOT);
                System.out.println(name + " " + (b == null ? "missing" :
                        b.getString("value") + " " + b.getLocale() + " " + b.getBaseBundleName()));
            }
        }
        for (String[] bad : new String[][]{new String[0], {"oops"}, {null}, null}) {
            try {
                new Local(bad);
                throw new AssertionError();
            } catch (IllegalArgumentException e) { System.out.println("bad " + e.getMessage()); }
              catch (NullPointerException e) { System.out.println("null"); }
        }
        for (Locale locale : new Locale[]{Locale.FRANCE, Locale.ITALIAN, Locale.ROOT}) {
            ResourceBundle b = ResourceBundle.getBundle("demo.Labels", locale);
            System.out.println(b.getLocale() + " " + b.getString("value") + " " + b.getString("parent"));
        }
    }
}
JAVA
javac --release 11 --module-source-path "$work/src" -d "$work/classes" -m app,translations
echo 'value=properties' >"$work/classes/app/demo/Main\$Words.properties"
echo 'value=he' >"$work/classes/app/demo/Modern_he_IL.properties"
echo 'value=iw' >"$work/classes/app/demo/Legacy_iw_IL.properties"
echo 'value=hidden' >"$work/classes/app/demo/Hidden.properties"
printf 'value=root\nparent=inherited\n' >"$work/classes/translations/text/Words.properties"
echo 'value=french file' >"$work/classes/translations/text/Words_fr.properties"
echo 'value=italian file' >"$work/classes/translations/text/Words_it.properties"
jar cf "$work/translations.jar" -C "$work/classes/translations" .
jar cfe "$work/app.jar" demo.Main -C "$work/classes/app" .
"$java" --module-path "$work/translations.jar:$work/app.jar" -m app >"$work/reference"
"$cli" wasm --java-version "$version" --module-path "$work/translations.jar" "$work/app.jar" -o "$work/app.wasm"
mv "$work/translations.jar" "$work/translations.hidden"
mv "$work/app.jar" "$work/app.hidden"
"$cli" run "$work/app.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS AbstractBundleProbe (Java $version)"
