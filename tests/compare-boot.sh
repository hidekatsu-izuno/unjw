#!/usr/bin/env bash
# Pass the Spring Boot loader JAR (META-INF/loader/spring-boot-loader.jar
# inside spring-boot-loader-tools) to exercise the actual OpenJDK launcher.
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
reference_java=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference_java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for key in A B C; do
    mkdir -p "$work/$key/scanned/pkg"
    cat >"$work/Choice.java" <<JAVA
public class Choice {
    public static class Missing extends RuntimeException {
        Missing() { super("$key"); }
    }
    public static String require(java.net.URL url) {
        if (url == null) throw new Missing();
        return "$key-found";
    }
    public static int marker() { return '$key'; }
    public static String value() { return "$key"; }
    public String source() { return "$key"; }
    public static String decorate(String input) { return "$key[" + input + "]"; }
}
JAVA
    javac --release 17 -d "$work/$key" "$work/Choice.java"
    echo "$key" >"$work/$key/choice.txt"
    jar cf "$work/$key.jar" -C "$work/$key" .
done
# The system loader follows the outer manifest, including transitive entries.
mkdir -p "$work/external" "$work/parent dir"
cat >"$work/ExternalBridge.java" <<'JAVA'
public class ExternalBridge {
    public static String origin() { return "external"; }
}
JAVA
javac --release 17 -d "$work/external" "$work/ExternalBridge.java"
echo E >"$work/external/order.txt"
echo D >"$work/parent dir/order.txt"
# An unusable parent JAR would otherwise shadow the nested Choice class.
printf 'Class-Path: jar:file:missing-separator.jar\n' >"$work/invalid-manifest"
jar cfm "$work/invalid.jar" "$work/invalid-manifest" -C "$work/A" .
printf 'Class-Path: parent%%20dir/ external.jar\n' >"$work/external-manifest"
jar cfm "$work/external.jar" "$work/external-manifest" -C "$work/external" .
javac --release 17 -cp "$work/A.jar" -d "$work/parent" tests/fixtures/boot/ParentBridge.java
javac --release 17 -cp "$work/A.jar:$work/parent:$work/external.jar" -d "$work/app" tests/fixtures/boot/BootProbe.java
# This class must lose to the copy in the parent loader.
sed 's/return "outer"/return "inner"/' tests/fixtures/boot/ParentBridge.java >"$work/ParentBridge.java"
javac --release 17 -cp "$work/A.jar" -d "$work/app" "$work/ParentBridge.java"
sed 's/return "outer"/return "outer-21"/' tests/fixtures/boot/ParentBridge.java >"$work/ParentBridge.java"
javac --release 17 -cp "$work/A.jar" -d "$work/versioned" "$work/ParentBridge.java"
mkdir -p "$work/app/scanned/pkg"
echo X >"$work/app/choice.txt"
echo A >"$work/app/order.txt"
sed -i 's/"external"/"inner"/' "$work/ExternalBridge.java"
javac --release 17 -d "$work/app" "$work/ExternalBridge.java"

compare_boot() {
    local ext=$1 path=$2 launcher=$3
    local root="$work/$ext" archive="$work/app.$ext"
    mkdir -p "$root/$path/lib/sub"
    (cd "$root" && jar xf "$loader")
    cp "$work/parent/ParentBridge.class" "$root/"
    echo R >"$root/order.txt"
    mkdir -p "$root/META-INF/versions/21"
    cp "$work/versioned/ParentBridge.class" "$root/META-INF/versions/21/"
    cp -r "$work/app" "$root/$path/classes"
    local last="$path/lib/C"
    if [[ $ext == war ]]; then
        last="$path/lib-provided/C"
        mkdir -p "$root/$path/lib-provided"
    fi
    cp "$work/A.jar" "$root/$path/lib/"
    cp "$work/B.jar" "$root/$path/lib/sub/B.zip"
    cp "$work/C.jar" "$root/$last"
    echo note >"$root/$path/lib/README"
    echo invalid >"$root/$path/lib/broken.jar"
    # Make ZIP order disagree with both lexical order and the exploded index.
    printf -- '- "%s/lib/A.jar"\n- "%s/lib/sub/B.zip"\n' "$path" "$path" >"$root/$path/classpath.idx"
    cat >"$work/manifest" <<MANIFEST
Main-Class: org.springframework.boot.loader.launch.$launcher
Start-Class: BootProbe
Class-Path: invalid.jar external.jar external.jar
Multi-Release: true
Spring-Boot-Classpath-Index: $path/classpath.idx
MANIFEST
    local entries=("$path/classes" "$path/lib/sub/B.zip" "$path/lib/A.jar")
    if [[ $ext == war ]]; then
        # Also shadow the application's own class with an earlier dependency.
        cp "$work/A/Choice.class" "$root/$path/classes/"
        entries=("$path/lib/sub/B.zip" "$path/classes" "$path/lib/A.jar")
    fi
    entries=("$path/lib/README" "$path/lib/broken.jar" "${entries[@]}" "$last")
    # The other layout is an ordinary outer resource, not a class path root.
    local other=WEB-INF
    if [[ $ext == war ]]; then other=BOOT-INF; fi
    mkdir -p "$root/$other/classes"
    echo unrelated >"$root/$other/classes/order.txt"
    entries+=("$other/classes")
    (cd "$root" && jar c0fm "$archive" "$work/manifest" org META-INF ParentBridge.class order.txt "$path/classpath.idx" "${entries[@]}")
    "$reference_java" -jar "$archive" >"$work/reference"
    local options=()
    if [[ $ext == war ]]; then options=(--command); fi
    "$cli" wasm --java-version "$version" "${options[@]}" "$archive" -o "$archive.wasm"
    # Only the Wasm artifact is available at its original path during execution.
    mkdir "$work/hidden"
    mv "$work/invalid.jar" "$work/external.jar" "$work/parent dir" "$archive" "$work/hidden/"
    "$cli" run "$archive.wasm" -- >"$work/actual"
    mv "$work/hidden/"* "$work/"
    rmdir "$work/hidden"
    diff -u "$work/reference" "$work/actual"
    "$cli" run --java-version "$version" "${options[@]}" "$archive" -- >"$work/direct"
    diff -u "$work/reference" "$work/direct"
    echo "PASS $launcher (Java $version)"
}

compare_boot jar BOOT-INF JarLauncher
compare_boot war WEB-INF WarLauncher
if [[ ${2:-} == --manifest-only ]]; then exit 0; fi

# A WAR deployed without the Boot launcher only uses WEB-INF/lib/*.jar.
(cd "$work/war" && jar c0f "$work/plain.war" BOOT-INF/classes WEB-INF/classes WEB-INF/lib/A.jar \
    WEB-INF/lib/sub/B.zip WEB-INF/lib-provided/C)
"$cli" wasm --java-version "$version" --entry 'Choice.marker()I' "$work/plain.war" -o "$work/entry.wasm"
"$cli" run --invoke Choice.marker "$work/entry.wasm" -- >"$work/actual"
diff -u <(echo 65) "$work/actual"
echo "PASS ordinary WAR library selection (Java $version)"

# A directory implied by file paths is not a class path root. A deflated
# nested JAR is a URL candidate but cannot supply classes to the Boot loader.
javac --release 17 -cp "$work/B.jar" -d "$work/B" tests/fixtures/boot/BootPathProbe.java
echo C >"$work/C/only-compressed.txt"
jar cf "$work/compressed.jar" -C "$work/C" .
jar cf "$work/stored.jar" -C "$work/B" .
compare_boot_path() {
    local ext=$1 path=$2 launcher=$3
    local root="$work/$ext" archive="$work/path.$ext"
    cp "$work/A/Choice.class" "$root/$path/classes/"
    echo A >"$root/$path/classes/only-app.txt"
    cp "$work/compressed.jar" "$work/stored.jar" "$root/$path/lib/"
    printf 'Main-Class: org.springframework.boot.loader.launch.%s\nStart-Class: BootPathProbe\n' \
        "$launcher" >"$work/path-manifest"
    (
        cd "$root"
        jar cfm "$archive" "$work/path-manifest" org META-INF \
            "$path/classes/Choice.class" "$path/classes/only-app.txt" "$path/lib/compressed.jar"
        jar u0f "$archive" "$path/lib/stored.jar"
    )
    "$reference_java" -jar "$archive" "$path" >"$work/reference"
    local options=()
    if [[ $ext == war ]]; then options=(--command); fi
    "$cli" wasm --java-version "$version" "${options[@]}" "$archive" -o "$archive.wasm"
    mv "$archive" "$archive.hidden"
    "$cli" run "$archive.wasm" -- "$path" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS $launcher implicit directory and deflated library (Java $version)"
}
compare_boot_path jar BOOT-INF JarLauncher
compare_boot_path war WEB-INF WarLauncher

bash tests/compare-boot-main.sh "$loader"
