#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/src/app/demo/spi" "$work/src/translations/impl"
cat >"$work/src/app/module-info.java" <<'JAVA'
module app {
    exports demo.spi;
    uses demo.spi.MessagesProvider;
    uses demo.spi.LocalProvider;
    provides java.util.spi.ResourceBundleControlProvider with demo.Ignore;
    provides demo.spi.LocalProvider with demo.Local;
    provides demo.spi.OtherProvider with demo.Local;
}
JAVA
cat >"$work/src/app/demo/spi/MessagesProvider.java" <<'JAVA'
package demo.spi;
public interface MessagesProvider extends java.util.spi.ResourceBundleProvider {}
JAVA
for kind in Local Other; do
    cat >"$work/src/app/demo/spi/${kind}Provider.java" <<JAVA
package demo.spi;
public interface ${kind}Provider extends java.util.spi.ResourceBundleProvider {}
JAVA
done
cat >"$work/src/app/demo/Ignore.java" <<'JAVA'
package demo;
public class Ignore implements java.util.spi.ResourceBundleControlProvider {
    public Ignore() { throw new AssertionError("Named lookups must not initialize control providers"); }
    public java.util.ResourceBundle.Control getControl(String name) { throw new AssertionError(); }
}
JAVA
cat >"$work/src/app/demo/Local.java" <<'JAVA'
package demo;
import java.util.*;
public class Local implements demo.spi.LocalProvider, demo.spi.OtherProvider {
    public ResourceBundle getBundle(String name, Locale locale) {
        System.out.println("local " + name + " " + locale);
        return null;
    }
}
JAVA
cat >"$work/src/translations/module-info.java" <<'JAVA'
module translations {
    requires app;
    provides demo.spi.MessagesProvider with impl.Factory, impl.French;
}
JAVA
cat >"$work/src/translations/impl/Factory.java" <<'JAVA'
package impl;
import demo.spi.MessagesProvider;
import java.util.*;
public class Factory {
    public static MessagesProvider provider() {
        System.out.println("factory");
        return new MessagesProvider() {
            public ResourceBundle getBundle(String name, Locale locale) {
                return null;
            }
        };
    }
}
JAVA
cat >"$work/src/translations/impl/French.java" <<'JAVA'
package impl;
import demo.spi.MessagesProvider;
import java.util.*;
public class French implements MessagesProvider {
    private int calls;
    public French() { System.out.println("constructor"); }
    public ResourceBundle getBundle(String name, Locale locale) {
        System.out.println(name + "/" + locale + " " + (++calls));
        if (!locale.equals(Locale.FRENCH)) return null;
        return new ListResourceBundle() {
            protected Object[][] getContents() {
                return new Object[][] {{"label", "bonjour"}};
            }
        };
    }
}
JAVA
cat >"$work/src/app/demo/Main.java" <<'JAVA'
package demo;
import java.util.*;
public class Main {
    public static void main(String[] args) {
        Locale.setDefault(Locale.ROOT);
        System.out.println("file " + ResourceBundle.getBundle("demo.Other", Locale.ROOT).getBaseBundleName());
        try {
            System.out.println(ResourceBundle.getBundle("demo.Local", Locale.ROOT).getString("key"));
        } catch (MissingResourceException expected) {
            System.out.println("no local fallback");
        }
        String name = "demo.Messages";
        ResourceBundle a = ResourceBundle.getBundle(name, Locale.CANADA_FRENCH);
        System.out.println(a.getLocale() + " " + a.getBaseBundleName() + " "
                + a.getString("label") + " " + a.getString("parent"));
        System.out.println(a == ResourceBundle.getBundle(name, Locale.FRENCH, Main.class.getModule()));
        System.out.println(a == ResourceBundle.getBundle(name, Locale.CANADA_FRENCH));
        ResourceBundle.clearCache();
        ResourceBundle b = ResourceBundle.getBundle(name, Locale.FRENCH, Main.class.getClassLoader());
        System.out.println((a == b) + " " + b.getString("label"));
    }
}
JAVA
javac --release 11 --module-source-path "$work/src" -d "$work/classes" -m app,translations
echo 'key=hidden' >"$work/classes/app/demo/Local.properties"
echo 'key=value' >"$work/classes/app/demo/Other.properties"
echo 'parent=root' >"$work/classes/app/demo/Messages.properties"
echo 'label=file' >"$work/classes/app/demo/Messages_fr.properties"
jar cf "$work/translations.jar" -C "$work/classes/translations" .
jar cfe "$work/app.jar" demo.Main -C "$work/classes/app" .
"$java" --module-path "$work/translations.jar:$work/app.jar" -m app >"$work/reference"
"$cli" wasm --java-version "$version" --module-path "$work/translations.jar" "$work/app.jar" -o "$work/app.wasm"
mv "$work/translations.jar" "$work/translations.hidden"
mv "$work/app.jar" "$work/app.hidden"
"$cli" run "$work/app.wasm" >"$work/actual"
diff -u "$work/reference" "$work/actual"
echo "PASS BundleProviderProbe (Java $version)"
