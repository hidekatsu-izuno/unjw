#!/usr/bin/env bash
# Compare the lifecycle of the launcher-provided URLClassLoader.
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
java=$(command -v "${UNJW_REFERENCE_JAVA:-java}")
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
jar xf "$loader"
cat >Probe.java <<'JAVA'
import java.io.InputStream;
import java.net.JarURLConnection;
import java.util.jar.JarFile;
import org.springframework.boot.loader.net.protocol.jar.JarUrlClassLoader;

public class Probe {
    static JarFile library(JarUrlClassLoader loader) throws Exception {
        return ((JarURLConnection) loader.findResource("library.bin").openConnection()).getJarFile();
    }
    static JarFile outer(JarUrlClassLoader loader) throws Exception {
        return ((JarURLConnection) loader.getResource("parent.bin").openConnection()).getJarFile();
    }
    static void status(JarFile file) {
        try {
            System.out.println(file.size() > 0 ? "open" : "empty");
        } catch (IllegalStateException ex) {
            System.out.println("closed");
        }
    }
    static void inspect(JarUrlClassLoader loader) throws Exception {
        System.out.println(loader.findResource("child.bin") != null);
        System.out.println(loader.findResources("child.bin").hasMoreElements());
        System.out.println(loader.getResource("child.bin") != null);
        System.out.println(loader.getResources("child.bin").hasMoreElements());
        try (InputStream child = loader.getResourceAsStream("child.bin");
             InputStream parent = loader.getResourceAsStream("parent.bin")) {
            System.out.println(child == null ? -1 : child.read());
            System.out.println(parent == null ? -1 : parent.read());
        }
        System.out.println(loader.loadClass("Probe") == Probe.class);
        System.out.println(loader.getURLs().length);
        try (InputStream input = loader.getResourceAsStream("library.bin")) {
            System.out.println(input == null ? -1 : input.read());
        }
    }
    public static void main(String[] args) throws Exception {
        JarUrlClassLoader loader = (JarUrlClassLoader) Probe.class.getClassLoader();
        inspect(loader);
        JarFile before = library(loader);
        JarFile parent = outer(loader);
        System.out.println(before == library(loader));
        loader.clearCache();
        System.out.println(parent == outer(loader));
        status(before);
        JarFile current = library(loader);
        System.out.println(before == current);
        System.out.println(current == library(loader));
        inspect(loader);
        loader.close();
        status(before);
        status(current);
        System.out.println(current == library(loader));
        inspect(loader);
        loader.clearCache();
        loader.close();
        inspect(loader);
    }
}
JAVA
javac --release 17 -cp "$loader" -d BOOT-INF/classes Probe.java
printf C > BOOT-INF/classes/child.bin
printf P > parent.bin
printf L > library.bin
mkdir -p BOOT-INF/lib
jar cf BOOT-INF/lib/library.jar library.bin
printf 'Main-Class: org.springframework.boot.loader.launch.JarLauncher\nStart-Class: Probe\n' > manifest
jar c0fm app.jar manifest org META-INF BOOT-INF parent.bin
"$java" -jar app.jar >reference
"$cli" wasm --java-version "$version" app.jar -o app.wasm
mv app.jar original.jar
"$cli" run app.wasm >actual
diff -u reference actual
echo "PASS Boot class loader cache and close (Java $version)"
