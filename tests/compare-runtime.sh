#!/usr/bin/env bash
# Use javac from PATH and optionally select a separate reference VM.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
reference_java=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference_java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
release=11
trap 'rm -rf "$work"' EXIT

if [[ ${1:-} == --compact-launch || ${1:-} == --string-templates ]]; then
    probe=CompactLaunchProbe
    if [[ $1 == --string-templates ]]; then
        [[ $version == 21 ]] || { echo "String templates need JDK 21" >&2; exit 1; }
        probe=StringTemplateProbe
    fi
    flags=()
    case $version in
        21) flags=(--enable-preview) ;;
        25) ;;
        *) echo "Compact launch needs JDK 21 or 25" >&2; exit 1 ;;
    esac
    # Preview classfiles require javac from the corresponding JDK.
    compiler=${UNJW_REFERENCE_JAVAC:-$(dirname "$(command -v "$reference_java")")/javac}
    "$compiler" --release "$version" "${flags[@]}" -d "$work/classes" "tests/fixtures/$probe.java"
    jar cfe "$work/app.jar" "$probe" -C "$work/classes" .
    if (( version == 21 )); then
        if "$reference_java" -jar "$work/app.jar" first second >"$work/error" 2>&1; then
            echo "OpenJDK unexpectedly launched preview bytecode" >&2
            exit 1
        fi
        grep -q 'UnsupportedClassVersionError' "$work/error"
        if "$cli" compile --java-version 21 "$work/app.jar" -o "$work/app.wasm" >"$work/error" 2>&1; then
            echo "unjw unexpectedly compiled preview bytecode" >&2
            exit 1
        fi
        grep -q '65.65535 requires a matching release with preview enabled' "$work/error"
    fi
    "$reference_java" "${flags[@]}" -jar "$work/app.jar" first "two words" >"$work/reference"
    "$cli" compile --java-version "$version" "${flags[@]}" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" -- first "two words" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    "$cli" run --java-version "$version" "${flags[@]}" "$work/app.jar" -- first "two words" >"$work/direct"
    diff -u "$work/reference" "$work/direct"
    echo "PASS $probe (Java $version)"
    exit 0
fi

if [[ ${1:-} == --uncaught-launch ]]; then
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/UncaughtLaunchProbe.java
    compiled_name=
    compare_uncaught() {
        local name="UncaughtLaunchProbe$1" mode=$2 expected=0 actual=0
        if [[ $name != "$compiled_name" ]]; then
            jar cfe "$work/app.jar" "$name" -C "$work/classes" .
            "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
            compiled_name=$name
        fi
        "$reference_java" -jar "$work/app.jar" "$mode" >"$work/reference" 2>"$work/reference.err" || expected=$?
        "$cli" run "$work/app.wasm" -- "$mode" >"$work/actual" 2>"$work/actual.err" || actual=$?
        diff -u "$work/reference" "$work/actual"
        diff -u "$work/reference.err" "$work/actual.err"
        [[ $actual == "$expected" ]] || { echo "exit $actual, expected $expected" >&2; exit 1; }
        echo "PASS $name $mode (Java $version)"
    }
    for mode in plain default local secondary worker retry; do
        compare_uncaught '' "$mode"
    done
    compare_uncaught '$Broken' initialization
    compare_uncaught '$EarlyError' trace
    if (( version == 25 )); then
        compare_uncaught '$Instance' constructor
    fi
    exit 0
fi

if [[ ${1:-} == --launch-selection || ${1:-} == --launch-signatures ]]; then
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/LaunchSelectionProbe.java
    javac --release 8 -Xlint:-options -d "$work/linkage" tests/fixtures/LaunchLinkageProbe.java
    mkdir -p "$work/classes/launch"
    cp "$work/linkage/launch/"{MissingParent,MissingInterface,Unused}.class "$work/classes/launch/"
    compare_launch() {
        local name=$1 expected=$2 jdk_status=0 wasm_status=0
        if [[ $name != launch.* ]]; then name="LaunchSelectionProbe\$$name"; fi
        shift 2
        jar cfe "$work/app.jar" "$name" -C "$work/classes" .
        "$reference_java" "$@" -jar "$work/app.jar" first "two words" >"$work/reference" 2>"$work/reference.err" || jdk_status=$?
        if [[ $expected == reject ]]; then
            [[ $jdk_status == 1 && -s $work/reference.err ]]
        else
            [[ $jdk_status == 0 ]]
        fi
        "$cli" compile --java-version "$version" "$@" "$work/app.jar" -o "$work/app.wasm"
        mv "$work/app.jar" "$work/saved.jar"
        "$cli" run "$work/app.wasm" -- first "two words" >"$work/actual" 2>"$work/actual.err" || wasm_status=$?
        diff -u "$work/reference" "$work/actual"
        diff -u "$work/reference.err" "$work/actual.err"
        [[ $wasm_status == "$jdk_status" ]]
        echo "PASS $name $expected (Java $version${*:+ $*})"
    }
    if [[ $1 == --launch-signatures ]]; then
        cp "$work/linkage/launch/"{MissingSignature,MissingArray,MissingThrows,SignatureBase,Declared,Fallback,ConstructorTypes,StaticConstructorTypes,Resolved,PresentSignature,MainBase,BrokenContract,InheritedBeforeContract,OnlyContract,TransitiveSignature,Intermediate,DeepSignature,BrokenParent,InheritedBrokenContract}.class "$work/classes/launch/"
        compare_launch launch.MissingSignature reject
        compare_launch launch.MissingArray reject
        compare_launch launch.MissingThrows reject
        compare_launch launch.OnlyContract reject
        compare_launch launch.TransitiveSignature reject
        compare_launch launch.DeepSignature reject
        compare_launch launch.InheritedBrokenContract reject
        if (( version == 8 )); then
            compare_launch launch.InheritedBeforeContract run
        else
            compare_launch launch.InheritedBeforeContract reject
        fi
        compare_launch launch.Declared run
        compare_launch launch.StaticConstructorTypes run
        compare_launch launch.PresentSignature run
        compare_launch launch.Unused run
        if (( version == 25 )); then
            compare_launch launch.Fallback reject
            compare_launch launch.ConstructorTypes reject
        elif (( version == 21 )); then
            compare_launch launch.Declared reject --enable-preview
            compare_launch launch.Fallback reject --enable-preview
            compare_launch launch.ConstructorTypes reject --enable-preview
        fi
        exit 0
    fi
    compare_launch launch.Absent reject
    compare_launch launch.MissingParent reject
    compare_launch launch.MissingInterface reject
    compare_launch launch.Unused run
    compare_launch AbstractStatic run
    compare_launch WrongReturn reject
    compare_launch InheritedStatic run
    if (( version < 25 )); then
        compare_launch PublicInstance reject
        compare_launch Mixed reject
        compare_launch NonPublic reject
    fi
    if (( version == 21 || version == 25 )); then
        flags=()
        if (( version == 21 )); then
            flags=(--enable-preview)
            compare_launch InheritedStatic reject --enable-preview
            compare_launch ViaInterface reject --enable-preview
            compare_launch ReturnType reject --enable-preview
        else
            compare_launch ViaInterface run
            compare_launch ReturnType run
        fi
        for name in Inherited Local Mixed Overload NonPublic; do
            compare_launch "$name" run "${flags[@]}"
        done
        compare_launch Hidden reject "${flags[@]}"
        compare_launch NeedsArgument reject "${flags[@]}"
        compare_launch AbstractInstance reject "${flags[@]}"
        compare_launch PublicInstance run "${flags[@]}"
    fi
    exit 0
fi

if [[ ${1:-} == --archive-layout ]]; then
    mkdir -p "$work/classes" "$work/WEB-INF/classes" "$work/BOOT-INF/classes" "$work/BOOT-INF/lib"
    javac --release 8 -d "$work/classes" tests/fixtures/ArchiveLayoutProbe.java
    echo W >"$work/WEB-INF/classes/web.txt"
    echo B >"$work/BOOT-INF/classes/boot.txt"
    echo N >"$work/nested.txt"
    echo E >"$work/external.txt"
    jar cf "$work/BOOT-INF/lib/internal.jar" -C "$work" nested.txt
    jar cf "$work/external.jar" -C "$work" external.txt
    printf 'Main-Class:  ArchiveLayoutProbe  \nClass-Path: external.jar\n' >"$work/manifest"
    for layout in WEB-INF BOOT-INF both; do
        paths=("$layout")
        if [[ $layout == both ]]; then paths=(WEB-INF BOOT-INF); fi
        (cd "$work" && jar cfm app.jar manifest -C classes . "${paths[@]}")
        "$reference_java" -jar "$work/app.jar" >"$work/reference"
        "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        "$cli" run "$work/app.wasm" -- >"$work/actual"
        diff -u "$work/reference" "$work/actual"
        echo "PASS ArchiveLayoutProbe ($layout, Java $version)"
    done
    exit 0
fi

if [[ ${1:-} == --inspect-multi-release ]]; then
    # One manifest dependency overrides the same class in the following JAR.
    mkdir "$work/lib"
    cat >"$work/App.java" <<'JAVA'
class App {
    public static void main(String[] args) { System.out.println(lib.Choice.version()); }
}
JAVA
    profiles=(8 11 17 21 25)
    entries=()
    for v in "${profiles[@]}"; do
        printf 'package lib; public class Choice { public static int version() { return %s; } }\n' "$v" >"$work/lib/Choice.java"
        javac -Xlint:-options --release "$v" -d "$work/$v" "$work/lib/Choice.java"
        if (( v > 8 )); then entries+=(--release "$v"); fi
        entries+=(-C "$work/$v" .)
    done
    jar cf "$work/lib.jar" "${entries[@]}"
    jar cf "$work/second.jar" -C "$work/8" .
    javac --release 8 -Xlint:-options -cp "$work/lib.jar" -d "$work/app" "$work/App.java"
    echo 'Class-Path: lib.jar second.jar' >"$work/manifest"
    jar cefm App "$work/app.jar" "$work/manifest" -C "$work/app" .
    for v in "${profiles[@]}"; do
        if (( v > version )); then continue; fi
        "$reference_java" -Djdk.util.jar.version="$v" -jar "$work/app.jar" >"$work/reference"
        "$cli" run --java-version "$v" "$work/app.jar" -- >"$work/actual"
        diff -u "$work/reference" "$work/actual"
        grep -qx "$v" "$work/actual"
        echo "PASS multi-release class selection (profile $v, OpenJDK $version)"
    done
    exit 0
fi

if [[ ${1:-} == --jar-class-resources ]]; then
    mkdir -p "$work/classes" "$work/lib"
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/JarClassResourceProbe.java
    mv "$work/classes/JarClassResourceProbe\$Library.class" "$work/lib/"
    jar cf "$work/lib.jar" -C "$work/lib" .
    dependencies=lib.jar
    flags=()
    if [[ ${2:-} == --signed ]]; then
        keytool -genkeypair -alias test -keyalg RSA -dname CN=Probe -keystore "$work/test.p12" \
            -storepass changeit -validity 1 >/dev/null
        jarsigner -keystore "$work/test.p12" -storepass changeit "$work/lib.jar" test >/dev/null
        cp "$work/lib.jar" "$work/copy.jar"
        dependencies+=" copy.jar"
        flags+=(signed)
    fi
    echo "Class-Path: $dependencies" >"$work/manifest"
    jar c0efm JarClassResourceProbe "$work/app.jar" "$work/manifest" -C "$work/classes" .
    "$reference_java" -jar "$work/app.jar" original "${flags[@]}" >"$work/reference"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mkdir "$work/removed"
    mv "$work/"*.jar "$work/removed/"
    "$cli" run "$work/app.wasm" -- virtual "${flags[@]}" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS JarClassResourceProbe (Java $version ${flags[*]:-unsigned})"
    exit 0
fi

if [[ ${1:-} == --jar-runtime-fragment ]]; then
    mkdir -p "$work/classes" "$work/physical" "$work/removed"
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/JarRuntimeFragmentProbe.java
    printf 'Multi-Release: true\n' >"$work/manifest"
    printf M >"$work/classes/marker.txt"
    printf B >"$work/classes/value.txt"
    for v in 11 17 21 25; do
        mkdir -p "$work/classes/META-INF/versions/$v"
        printf '%s' "$v" >"$work/classes/META-INF/versions/$v/value.txt"
    done
    jar cefm JarRuntimeFragmentProbe "$work/app.jar" "$work/manifest" -C "$work/classes" .
    cp "$work/app.jar" "$work/physical/sample.jar"
    "$reference_java" -jar "$work/app.jar" "$work/physical/sample.jar" >"$work/reference"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/removed/"
    cache_args=()
    if [[ ${2:-} == --measure ]]; then
        cache_args=(--aot-cache-dir "$work/cache")
        mkdir -m 700 "$work/cache"
    fi
    "$cli" run "${cache_args[@]}" --allow-dir "$work/physical::/data" "$work/app.wasm" -- /data/sample.jar >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    if [[ ${2:-} == --measure ]]; then
        # This command needs no per-method dispatch images. Reopening the
        # same resources must reuse the single native module across processes.
        files=("$work/cache"/*.cwasm)
        [[ ${#files[@]} == 1 && -s ${files[0]} ]] || {
            echo "Expected one AOT file for the JAR connection probe" >&2
            exit 1
        }
        before=$(stat -c '%i %s %y' "${files[0]}")
        "$cli" run "${cache_args[@]}" --allow-dir "$work/physical::/data" "$work/app.wasm" -- /data/sample.jar >"$work/repeat"
        diff -u "$work/reference" "$work/repeat"
        after=("$work/cache"/*.cwasm)
        [[ ${#after[@]} == 1 && ${files[0]} == "${after[0]}" ]]
        [[ $before == "$(stat -c '%i %s %y' "${after[0]}")" ]]
        echo "AOT files 1 bytes $(stat -c %s "${after[0]}") (reused)"
    fi
    echo "PASS JarRuntimeFragmentProbe (Java $version)"
    exit 0
fi

if [[ ${1:-} == --jar-relative-resources ]]; then
    mkdir -p "$work/classes" "$work/lib/pkg"
    javac --release 8 -d "$work/classes" tests/fixtures/JarRelativeResourceProbe.java
    for lib in first second; do
        for file in pkg/a.txt pkg/b.txt 'pkg/a b.txt' 'pkg/a%20b.txt' 'pkg/a+b.txt' \
                'pkg/日.txt' 'pkg/�.txt' root.txt; do
            printf '%s' "$lib" >"$work/lib/$file"
        done
        jar cf "$work/$lib.jar" -C "$work/lib" .
    done
    echo 'Class-Path: first.jar second.jar first.jar' >"$work/manifest"
    jar cefm JarRelativeResourceProbe "$work/app.jar" "$work/manifest" -C "$work/classes" .
    "$reference_java" -jar "$work/app.jar" >"$work/reference"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mkdir "$work/removed"
    mv "$work/"*.jar "$work/removed/"
    "$cli" run "$work/app.wasm" -- >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS JarRelativeResourceProbe (Java $version)"
    exit 0
fi

if [[ ${1:-} == --manifest-file-names ]]; then
    mkdir -p "$work/"{classes,removed,dir}
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/ManifestClassPathProbe.java
    # On Unix the literal backslash names a different JAR from the path with a slash.
    echo L >"$work/classes/manifest-path.txt"
    echo 'Class-Path: dir/%2E./helper.jar' >"$work/library.mf"
    jar cfm "$work/dir\lib.jar" "$work/library.mf" -C "$work/classes" ArchiveLibrary.class -C "$work/classes" manifest-path.txt
    echo H >"$work/classes/manifest-path.txt"
    jar cf "$work/helper.jar" -C "$work/classes" ArchiveHelper.class -C "$work/classes" manifest-path.txt
    echo D >"$work/classes/manifest-path.txt"
    jar cf "$work/dir/lib.jar" -C "$work/classes" manifest-path.txt
    echo X >"$work/classes/manifest-path.txt"
    jar cf "$work/skip.jar" -C "$work/classes" manifest-path.txt
    echo U >"$work/classes/manifest-path.txt"
    jar cf "$work/日本.jar" -C "$work/classes" manifest-path.txt
    echo P >"$work/classes/manifest-path.txt"
    jar cf "$work/%61.jar" -C "$work/classes" manifest-path.txt
    # A literal .. is resolved before opening files. Encoded dots are decoded later.
    # Distinct spellings of the same local file retain separate search positions.
    paths='dir\lib.jar absent/%2e%2E/skip.jar absent/../dir/lib.jar dir/lib.jar'
    paths+=' dir%5Clib.jar dir%5clib.jar dir\lib.jar 日本.jar %E6%97%A5%E6%9C%AC.jar %2561.jar'
    paths+=" file://localhost$work/dir/lib.jar"
    printf 'Class-Path: %s\n' "$paths" >"$work/app.mf"
    jar cefm ManifestClassPathProbe "$work/app.jar" "$work/app.mf" -C "$work/classes" ManifestClassPathProbe.class
    "$reference_java" -jar "$work/app.jar" >"$work/reference"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/"*.jar "$work/dir" "$work/removed/"
    "$cli" run "$work/app.wasm" -- >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS manifest file names (Java $version)"
    exit 0
fi

if [[ ${1:-} == --manifest-queries ]]; then
    mkdir -p "$work/"{classes,removed}
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/ManifestClassPathProbe.java
    echo 'Class-Path: helper.jar?rev=2' >"$work/library.mf"
    echo L >"$work/classes/manifest-path.txt"
    jar cfm "$work/lib.jar?build=a+b c" "$work/library.mf" -C "$work/classes" ArchiveLibrary.class -C "$work/classes" manifest-path.txt
    echo H >"$work/classes/manifest-path.txt"
    jar cf "$work/helper.jar?rev=2" -C "$work/classes" ArchiveHelper.class -C "$work/classes" manifest-path.txt
    echo D >"$work/classes/manifest-path.txt"
    jar cf "$work/lib.jar" -C "$work/classes" manifest-path.txt
    echo 'Class-Path: lib.jar?build=a+b%20c lib.jar?missing lib.jar' >"$work/app.mf"
    jar cefm ManifestClassPathProbe "$work/app.jar" "$work/app.mf" -C "$work/classes" ManifestClassPathProbe.class
    "$reference_java" -jar "$work/app.jar" >"$work/reference"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/"*.jar* "$work/removed/"
    "$cli" run "$work/app.wasm" -- >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS manifest file queries (Java $version)"
    exit 0
fi

if [[ ${1:-} == --manifest-fragments ]]; then
    mkdir -p "$work/"{classes,files}
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/ManifestFragmentProbe.java
    echo L >"$work/classes/library.txt"
    echo D >"$work/files/directory.txt"
    echo P >"$work/classes/plain.txt"
    jar cf "$work/lib.jar" -C "$work/classes" FragmentLibrary.class -C "$work/classes" library.txt
    jar cf "$work/plain.jar" -C "$work/classes" plain.txt
    # A duplicate URL without the fragment must not replace the original.
    echo 'Class-Path: lib.jar#first lib.jar files/#folder plain.jar plain.jar#last' >"$work/manifest"
    jar cefm ManifestFragmentProbe "$work/app.jar" "$work/manifest" -C "$work/classes" ManifestFragmentProbe.class
    "$reference_java" -jar "$work/app.jar" >"$work/reference"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" -- >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS ManifestFragmentProbe (Java $version)"
    exit 0
fi

if [[ ${1:-} == --manifest-symlinks ]]; then
    mkdir -p "$work/"{classes,alias,real,shared}
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/ManifestClassPathProbe.java
    echo 'Class-Path: bridge.jar' >"$work/manifest"
    jar cefm ManifestClassPathProbe "$work/real/app.jar" "$work/manifest" -C "$work/classes" ManifestClassPathProbe.class
    ln -s ../real/app.jar "$work/alias/app.jar"
    # The launch URL resolves to real/app.jar, but the second URL stays real/bridge.jar.
    echo 'Class-Path: helper.jar app.jar extra.jar' >"$work/manifest"
    echo B >"$work/classes/manifest-path.txt"
    jar cfm "$work/shared/library.jar" "$work/manifest" -C "$work/classes" ArchiveLibrary.class \
        -C "$work/classes" manifest-path.txt
    ln -s ../shared/library.jar "$work/real/bridge.jar"
    for dir in real shared alias; do
        echo "$dir" >"$work/classes/manifest-path.txt"
        jar cf "$work/$dir/helper.jar" -C "$work/classes" ArchiveHelper.class -C "$work/classes" manifest-path.txt
    done
    cp "$work/shared/library.jar" "$work/alias/bridge.jar"
    cp "$work/alias/helper.jar" "$work/alias/extra.jar"
    cp "$work/shared/helper.jar" "$work/shared/extra.jar"
    "$reference_java" -jar "$work/alias/app.jar" >"$work/reference"
    "$cli" compile --java-version "$version" "$work/alias/app.jar" -o "$work/app.wasm"
    mv "$work/real" "$work/removed"
    "$cli" run "$work/app.wasm" -- >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS ManifestClassPathProbe (symbolic links, Java $version)"
    exit 0
fi

if [[ ${1:-} == --manifest-directory-links ]]; then
    root="$work/loose"
    mkdir -p "$work/classes" "$root/data"
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/ManifestDirectoryLinksProbe.java
    mv "$work/classes/LinkedLibrary.class" "$root/library.bin"
    ln -s library.bin "$root/LinkedLibrary.class"
    printf 'linked value' >"$root/data/value.txt"
    ln -s data "$root/alias"
    ln -s "$root/data" "$root/second"
    ln -s alias/value.txt "$root/chain.txt"
    ln -s ../chain.txt "$root/data/next.txt"
    ln -s .. "$root/data/back"
    ln -s nowhere "$root/data/missing"
    printf 'outside-class-path-marker' >"$work/outside.txt"
    ln -s ../outside.txt "$root/external.txt"
    echo 'Class-Path: loose/' >"$work/manifest"
    jar cefm ManifestDirectoryLinksProbe "$work/app.jar" "$work/manifest" -C "$work/classes" .
    "$reference_java" -jar "$work/app.jar" >"$work/reference"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mv "$root" "$work/removed"
    "$cli" run "$work/app.wasm" -- embedded >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS ManifestDirectoryLinksProbe (Java $version)"
    exit 0
fi

if [[ ${1:-} == --manifest-directory ]]; then
    mkdir -p "$work/classes" "$work/first dir/settings/"{empty,nested} "$work/second/settings"
    javac --release 8 -d "$work/classes" tests/fixtures/ManifestDirectoryResourcesProbe.java
    mv "$work/classes/ManifestDirectoryLibrary.class" "$work/second/"
    touch "$work/first dir/settings/"{Alpha,alpha,Beta,cat,café,éclair,space\ name,zoo,åland,ä,ö}
    # A newline in a single file name must survive collation as part of that name.
    touch "$work/first dir/settings/"$'bravo\nzero'
    printf 'outside' >"$work/first dir/outside.txt"
    printf 'first' >"$work/first dir/settings/shared.txt"
    printf 'second' >"$work/second/settings/shared.txt"
    printf 'test' >"$work/first dir/settings/nested/value.txt"
    # The dependency contributes a ZIP directory, a transitive directory and a cycle.
    mkdir -p "$work/lib/settings"
    printf 'library' >"$work/lib/settings/shared.txt"
    printf '%s\n' 'Class-Path: second/ app.jar' >"$work/library-manifest"
    jar cfm "$work/library.jar" "$work/library-manifest" -C "$work/lib" settings
    # A literal ZIP match must appear between the two normalized directory
    # matches. The JAR URL handler also resolves dot segments on open.
    python3 - "$work/library.jar" <<'PYZIP'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1], "a") as jar:
    jar.writestr("settings//shared.txt", "double")
    jar.writestr("settings/./shared.txt", "dot")
PYZIP
    printf '%s\n' 'Class-Path: first%20dir/ library.jar second/ first%20dir/' >"$work/manifest"
    jar cefm ManifestDirectoryResourcesProbe "$work/app.jar" "$work/manifest" -C "$work/classes" .
    "$reference_java" -jar "$work/app.jar" >"$work/reference"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    # The Wasm must still serve the same resources without the class path.
    mv "$work/first dir" "$work/removed-first"
    mv "$work/second" "$work/removed-second"
    mv "$work/library.jar" "$work/removed-library.jar"
    "$cli" run "$work/app.wasm" -- >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS ManifestDirectoryResourcesProbe (Java $version)"
    exit 0
fi

compare_probe() {
    local name=$1
    local dir="$work/$name"
    local -a runner=() vm_options=() compiler_options=()
    mkdir -p "$dir/classes"
    if [[ $name == CustomServerProbe || $name == CustomSocketStreamProbe ]]; then
        javac --release "$release" -d "$dir/classes" -Xlint:-options tests/fixtures/CustomSocketProbe.java "tests/fixtures/$name.java"
    elif [[ $name == VarHandleModeInitializationProbe ]]; then
        java tests/fixtures/GenerateVarHandleModes.java "$dir/$name.java"
        javac --release "$release" -d "$dir/classes" "$dir/$name.java"
    elif [[ $name == ConcatTypeProbe || $name == ConcatRecipeProbe ]]; then
        java "tests/fixtures/Write${name%Probe}s.java" "$dir/classes"
        javac --release "$release" -cp "$dir/classes" -d "$dir/classes" "tests/fixtures/$name.java"
    elif [[ $name == BootstrapHandleProbe ]]; then
        java tests/fixtures/WriteBootstrapHandles.java "$dir/classes" "$site_kind"
        javac --release "$release" -Xlint:-options -cp "$dir/classes" -d "$dir/classes" "tests/fixtures/$name.java"
    elif [[ $name == SparseSwitchProbe ]]; then
        awk '
            /GENERATED_SPARSE_CASES/ {
                for (i = 1; i <= 512; i++)
                    printf "            case %d: return %d;\n", i * 10007, i
                next
            }
            { print }
        ' "tests/fixtures/$name.java" >"$dir/$name.java"
        javac --release "$release" -d "$dir/classes" "$dir/$name.java"
    elif [[ $name == PartialDateFormatProbe ]]; then
        javac --release "$release" -d "$dir/classes" tests/fixtures/{FormatterCustomFieldProbe,PartialDateFormatProbe}.java
    elif [[ $name == ChronoPeriodProbe ]]; then
        javac --release "$release" -d "$dir/classes" tests/fixtures/{ChronoUntilProbe,ChronoPeriodProbe}.java
    elif [[ $name == ChronoZoneMathProbe ]]; then
        javac --release "$release" -d "$dir/classes" tests/fixtures/{ChronoArithmeticProbe,ChronoUntilProbe,ChronoZoneProbe,ChronoZoneMathProbe}.java
    elif [[ $name == ChronoZoneProbe ]]; then
        javac --release "$release" -d "$dir/classes" tests/fixtures/{ChronoUntilProbe,ChronoZoneProbe}.java
    elif [[ $name == ChronoOrderProbe ]]; then
        javac --release "$release" -d "$dir/classes" tests/fixtures/{ChronoUntilProbe,ChronoZonedDefaultsProbe,ChronoOrderProbe}.java
    elif [[ $name == ProviderReresolveProbe ]]; then
        javac --release "$release" -d "$dir/classes" tests/fixtures/{ChronologyDefaultsProbe,FormatterCustomFieldProbe,ProviderParseProbe,ProviderWeekProbe,ProviderWeekResolveProbe,ProviderReresolveProbe}.java
    elif [[ $name == ProviderWeekResolveProbe ]]; then
        javac --release "$release" -d "$dir/classes" tests/fixtures/{ChronologyDefaultsProbe,ProviderParseProbe,ProviderWeekProbe,ProviderWeekResolveProbe}.java
    elif [[ $name == ProviderFormatProbe || $name == ProviderTextProbe || $name == ProviderCallbackProbe || $name == ProviderWeekProbe ]]; then
        javac --release "$release" -d "$dir/classes" tests/fixtures/{ChronologyDefaultsProbe,ProviderParseProbe}.java "tests/fixtures/$name.java"
    elif [[ $name == ProviderParseProbe || $name == OpenJdkNullCalendarType ]]; then
        javac --release "$release" -d "$dir/classes" tests/fixtures/ChronologyDefaultsProbe.java "tests/fixtures/$name.java"
    elif [[ $name == ChronologyEpochProbe ]]; then
        javac --release "$release" -d "$dir/classes" tests/fixtures/{ChronologyDispatchProbe,ChronologyEpochProbe}.java
    elif [[ $name == VirtualInitializationWaitProbe ]]; then
        javac --release "$release" -d "$dir/classes" tests/fixtures/{ClassInitializationThreadsProbe,VirtualInitializationWaitProbe}.java
    elif [[ $name == MapMultiCollectProbe ]]; then
        javac --release "$release" -d "$dir/classes" tests/fixtures/{CollectorOrderProbe,MapMultiCollectProbe}.java
    elif [[ $name == CharsetOutputProbe || $name == CustomWriterProbe ]]; then
        javac --release "$release" -d "$dir/classes" tests/fixtures/CustomCoderProbe.java "tests/fixtures/$name.java"
    elif [[ $name == NullDetailProbe || $name == NullFlowProbe ]]; then
        javac --release "$release" -Xlint:-options "$debug" -d "$dir/classes" "tests/fixtures/$name.java"
    elif [[ $name == GuardRestartProbe ]]; then
        local compiler=javac
        if (( release == 17 )); then
            compiler=${UNJW_REFERENCE_JAVAC:-$(dirname "$(command -v "$reference_java")")/javac}
            vm_options+=(--enable-preview)
            compiler_options+=(--enable-preview)
        fi
        # Exercise both a long run of the same test and more than 128 distinct runs.
        awk '
            /GENERATED_GUARDS/ {
                for (i = 0; i < 140; i++)
                    printf "            case Integer n when matches(n, %d) -> %d;\n", i, i
                next
            }
            /ALTERNATING_GUARDS/ {
                for (i = 0; i < 66; i++) {
                    printf "            case String s when s.length() == %d -> %d;\n", i, i
                    printf "            case Integer n when matches(n, %d) -> %d;\n", i, i
                }
                next
            }
            { print }
        ' "tests/fixtures/$name.java" >"$dir/$name.java"
        if (( release == 17 )); then
            # JEP 406 used && for guards before the introduction of when.
            sed -i 's/ when / \&\& /g' "$dir/$name.java"
        fi
        "$compiler" "${compiler_options[@]}" --release "$release" -d "$dir/classes" "$dir/$name.java"
    elif [[ $name == PatternSwitch17Probe || $name == StructuredScope21*Probe || ( $name == ScopedValue*Probe && $release == 21 ) ]]; then
        local compiler=${UNJW_REFERENCE_JAVAC:-$(dirname "$(command -v "$reference_java")")/javac}
        vm_options+=(--enable-preview)
        compiler_options+=(--enable-preview)
        "$compiler" --enable-preview --release "$release" -d "$dir/classes" "tests/fixtures/$name.java"
    elif [[ $name == PrimitiveSwitchProbe || $name == StructuredScope*Probe || $name == ScopeNestingProbe ]]; then
        vm_options+=(--enable-preview)
        compiler_options+=(--enable-preview)
        javac --enable-preview --release "$release" -d "$dir/classes" "tests/fixtures/$name.java"
    elif [[ $name == ChecksumBufferProbe ]]; then
        javac --release "$release" -d "$dir/classes" tests/fixtures/CheckedStreamProbe.java "tests/fixtures/$name.java"
    elif [[ $name == SpecialPagesProbe ]]; then
        local i
        {
            echo 'class PageBase {'
            for ((i = 0; i < 600; i++)); do
                printf '    public int value%d() { return %d; }\n' "$i" "$i"
            done
            # A large overload set shares one group with distinct names.
            local kinds=(boolean byte char short int long float double String Object)
            for ((i = 0; i < 600; i++)); do
                printf '    public int overloaded(%s a, %s b, %s c) { return %d; }\n' \
                    "${kinds[i / 100]}" "${kinds[i / 10 % 10]}" "${kinds[i % 10]}" "$i"
            done
            echo '}'
            # More owners than the bounded group cache can hold at once.
            for ((i = 0; i < 17; i++)); do
                printf 'interface PageOwner%d { default int marker%d() { return %d; } }\n' "$i" "$i" "$i"
            done
        } >"$dir/PageBase.java"
        javac --release "$release" -d "$dir/classes" "$dir/PageBase.java" "tests/fixtures/$name.java"
    elif [[ $name == HandleInitializationTraceProbe ]]; then
        java tests/fixtures/GenerateHandleConstants.java "$dir/classes" initialization
        javac --release "$release" -Xlint:-options -cp "$dir/classes" -d "$dir/classes" "tests/fixtures/$name.java"
    elif [[ $name == JmxConnectorServerProbe ]]; then
        javac --release "$release" -d "$dir/classes" "tests/fixtures/$name.java" \
            tests/fixtures/jmx/mock/test_protocol/{Client,Server}Provider.java
        mkdir -p "$dir/classes/META-INF/services"
        echo "$name" > "$dir/classes/META-INF/services/javax.management.remote.JMXConnectorServerProvider"
    elif [[ $name == JmxConnectorFactoryProbe ]]; then
        javac --release "$release" -d "$dir/classes" "tests/fixtures/$name.java" \
            tests/fixtures/jmx/*/test_protocol/ClientProvider.java
        mkdir -p "$dir/classes/META-INF/services"
        printf '%s\n' 'JmxConnectorFactoryProbe$First' 'JmxConnectorFactoryProbe$Second' > \
            "$dir/classes/META-INF/services/javax.management.remote.JMXConnectorProvider"
    elif [[ $name == HandleConstantProbe ]]; then
        java tests/fixtures/GenerateHandleConstants.java "$dir/classes"
        javac --release "$release" -cp "$dir/classes" -d "$dir/classes" "tests/fixtures/$name.java"
    else
        javac --release "$release" -d "$dir/classes" "tests/fixtures/$name.java"
    fi
    if [[ $name == BeanFactoryProbe ]]; then
        printf 'oops' >"$dir/classes/BeanFactoryProbe\$Fallback.ser"
        printf 'oops' >"$dir/classes/BeanFactoryProbe\$Broken.ser"
        mkdir -p "$dir/classes/beans"
        printf 'oops' >"$dir/classes/beans/Corrupt.ser"
        printf '\254\355\000\005' >"$dir/classes/beans/Truncated.ser"
        printf '\254\355\000\005\164\000\003jar' >"$dir/classes/beans/Value.ser"
    fi
    if [[ $name == MethodTypeFactoryProbe ]]; then
        java -cp "$dir/classes" WriteMethodTypeFactoryValues "$dir/classes"
        mv "$dir/classes/WriteMethodTypeFactoryValues.class" "$dir/"
    fi
    if [[ $name == ArrayVarHandleProbe ]]; then
        java tests/fixtures/WriteArrayVariables.java "$dir/classes"
    fi
    if [[ $name == DynamicVarHandleProbe ]]; then
        java tests/fixtures/WriteVariables.java "$dir/classes"
    fi
    if [[ $name == ConcatConstantProbe ]]; then
        java tests/fixtures/WriteConcatSites.java "$dir/classes"
    fi
    if [[ $name == ApplicationBootstrapProbe ]]; then
        java -cp "$dir/classes" WriteApplicationValues "$dir/classes"
    fi
    if [[ $name == BootstrapFailureProbe ]]; then
        java tests/fixtures/WriteFailureSites.java "$dir/classes" "$site_kind"
    fi
    if [[ $name == ConstantCycleProbe ]]; then
        java tests/fixtures/WriteConstantCycles.java "$dir/classes"
    fi
    if [[ $name == BootstrapLinkageProbe ]]; then
        java tests/fixtures/WriteLinkageSites.java "$dir/classes"
    fi
    if [[ $name == ComputedFieldProbe ]]; then
        java tests/fixtures/WriteComputedFields.java "$dir/classes"
    fi
    if [[ $name == ComputedHandleProbe ]]; then
        java tests/fixtures/WriteComputedHandles.java "$dir/classes"
    fi
    if [[ $name == InvokeDynamicProbe ]]; then
        java tests/fixtures/WriteInvokeDynamicSites.java "$dir/classes"
    fi
    if [[ $name == DynamicConstantFieldProbe || $name == DynamicConstantSpecialProbe || $name == DynamicConstantExtensionProbe || $name == DynamicConstantVarargsProbe ]]; then
        local generator=${name#DynamicConstant}
        java -cp "$dir/classes" "Write${generator%Probe}Values" "$dir/classes"
    fi
    shift
    while (( $# )); do
        mv "$dir/classes/$1.class" "$dir/classes/$2.bin"
        shift 2
    done
    if [[ $name == BundleControlProviderProbe ]]; then
        mkdir -p "$dir/classes/META-INF/services"
        printf '%s\n' "$name"'$Skip' "$name"'$Select' "$name"'$Last' >"$dir/classes/META-INF/services/java.util.spi.ResourceBundleControlProvider"
        echo 'key=properties' >"$dir/classes/BundleControlProviderProbe\$Words.properties"
        echo 'key=other' >"$dir/classes/Other.properties"
    fi
    if [[ $name == BundleLanguageProbe ]]; then
        mkdir -p "$dir/classes/data"
        local suffix
        for suffix in iw_IL in ji; do
            echo "value=$suffix" >"$dir/classes/Legacy_$suffix.properties"
            echo "value=$suffix" >"$dir/classes/data/Words_$suffix.properties"
        done
        for suffix in he_IL id yi; do
            echo "value=$suffix" >"$dir/classes/Modern_$suffix.properties"
        done
        echo 'value=modern file' >"$dir/classes/BundleLanguageProbe\$Words_he_IL.properties"
        echo 'value=legacy file' >"$dir/classes/BundleLanguageProbe\$Words_in.properties"
    fi
    if [[ $name == FixedPropertiesProbe || $name == MutablePropertiesProbe || $name == IndexedPropertiesProbe || $name == PreparedPropertiesProbe || $name == SharedPropertiesProbe ]]; then
        cat >"$dir/classes/settings.properties" <<'PROPERTIES'
# fixed-properties-marker
limit=3
label=\u65e5\u672c-\
   west
limit=173
offset=-9223372036854775808
enabled=TrUe
=empty key
\u65e5\u672c=non-ASCII key
PROPERTIES
        printf '%s\n' 'limit=3' 'bad=\u00zz' >"$dir/classes/malformed.properties"
    fi
    if [[ $name == PackedBundleProbe ]]; then
        cat >"$dir/classes/PackedWords.properties" <<'PROPERTIES'
# This comment should disappear from the compiled table.
key\ name=first\
    second
dup=old
dup=last
label=\uD800\u3042
empty=
PROPERTIES
        printf 'dup=french\n' >"$dir/classes/PackedWords_fr.properties"
        printf 'name=é\n' >"$dir/classes/LocaleWords.properties"
        printf '%s\n' 'bad=\u00xx' >"$dir/classes/MalformedWords.properties"
    fi
    if [[ $name == JulLoggerProbe ]]; then
        printf 'key=value\n' >"$dir/classes/JulProbeBundle.properties"
    fi
    if [[ $name == BundleCacheProbe ]]; then
        printf 'source=properties\n' >"$dir/classes/BundleCacheProbe\$Words.properties"
    fi
    if [[ $name == BundlePolicyProbe ]]; then
        printf 'base=properties\n' >"$dir/classes/BundlePolicyProbe\$Words.properties"
        printf 'base=english\n' >"$dir/classes/BundlePolicyProbe\$Words_en.properties"
    fi
    if [[ $name == BundleControlProbe ]]; then
        printf 'value=properties\n' >"$dir/classes/BundleControlProbe\$Words_fr.properties"
    fi
    if [[ $name == ResourceBundleLoaderProbe ]]; then
        mkdir -p "$dir/classes/fixtures"
        printf 'base=one\n' >"$dir/classes/fixtures/one.properties"
        printf 'base=two\n' >"$dir/classes/fixtures/two.properties"
        printf 'locale=en\n' >"$dir/classes/fixtures/english.properties"
    fi
    if [[ $name == VersionedClassResourceProbe ]]; then
        mkdir -p "$dir/classes/META-INF/versions/26"
        mv "$dir/classes/VersionedClassResourceProbe\$Payload.class" "$dir/classes/META-INF/versions/26/"
    fi
    if [[ $name == CustomCoderProbe || $name == CustomReaderProbe || $name == CustomWriterProbe ]]; then
        mkdir -p "$dir/classes/META-INF/services"
        local provider=${name/CustomWriterProbe/CustomCoderProbe}
        printf '%s\n' "$provider"'$Provider' >"$dir/classes/META-INF/services/java.nio.charset.spi.CharsetProvider"
    fi
    if [[ $name == CharsetProviderProbe ]]; then
        mkdir -p "$dir/classes/META-INF/services"
        printf '%s\n' 'CharsetProviderProbe$First' 'CharsetProviderProbe$Second' \
            >"$dir/classes/META-INF/services/java.nio.charset.spi.CharsetProvider"
    fi
    if [[ $name == SelfLoaderProbe ]]; then
        printf Z >"$dir/classes/marker.txt"
    fi
    if [[ $name == UrlLoaderPathProbe ]]; then
        for folder in "space + 日本" "space%20" "plus+" "space "; do
            mkdir -p "$dir/classes/$folder"
            printf '%s' "$folder" >"$dir/classes/$folder/item #1+.txt"
        done
        printf 'A' >"$dir/classes/plus+/literal%20.txt"
        printf 'B' >"$dir/classes/plus+/literal .txt"
    fi
    if [[ $name == ChronologyProviderProbe ]]; then
        mkdir -p "$dir/classes/META-INF/services"
        echo 'ChronologyProviderProbe$Provider' >"$dir/classes/META-INF/services/java.time.chrono.Chronology"
    fi
    jar cfe "$dir/app.jar" "$name" -C "$dir/classes" .
    if [[ $name == DirectoryResourceProbe ]]; then
        if [[ ${multi_release:-false} == true ]]; then
            printf 'Multi-Release: true\n' >"$dir/manifest"
            jar ufm "$dir/app.jar" "$dir/manifest"
        fi
        python3 - "$dir/app.jar" <<'PYZIP'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1], "a") as jar:
    for path in ("pkg/", "pkg/sub/", "both/"):
        jar.writestr(path, b"")
    jar.writestr("implicit/file", b"x")
    jar.writestr("both", b"y")
    jar.writestr("same", b"z")
    jar.writestr("choice.txt", b"b")
    jar.writestr("META-INF/versions/9/empty/", b"")
    jar.writestr("META-INF/versions/16/pkg/", b"")
    jar.writestr("META-INF/versions/11/choice.txt", b"v")
    jar.writestr("META-INF/versions/26/choice.txt", b"f")
    jar.writestr("META-INF/versions/011/choice.txt", b"i")
    jar.writestr("META-INF/versions/11/META-INF/hidden", b"h")
    for path in ("only/", "same/", "pkg/", "only/entry"):
        jar.writestr("META-INF/versions/11/" + path, b"")
PYZIP
    fi
    if [[ $name == VirtualWaitProbe || $name == ConditionWaitProbe ]]; then
        runner=(timeout --kill-after=5s 60s)
    elif [[ $name == WebSocketFramesProbe ]]; then
        runner=(python3 tests/fixtures/websocket_frames.py)
    elif [[ $name == HttpRoutePoolProbe ]]; then
        runner=(python3 tests/fixtures/http_route_pool.py)
    elif [[ $name == HttpKeepAliveProbe ]]; then
        runner=(python3 tests/fixtures/http_keep_alive.py)
    elif [[ $name == HttpRedirectFramingProbe || $name == WebSocketTargetProbe || $name == HttpByteUploadProbe || $name == HttpHeaderSizeProbe || $name == HttpTargetProbe || $name == HttpResponseHistoryProbe || $name == HttpContentTypeProbe || $name == UrlStrictPostRedirectProbe || $name == UrlUserAgentProbe || $name == HttpUserAgentProbe || $name == UrlHeaderMapProbe || $name == UrlConditionalRequestProbe || $name == CrossImageHttpProbe || $name == HttpBothProbe || $name == HttpPushPromiseProbe || $name == HttpMethodWireProbe || $name == HttpRedirectFailureProbe || $name == HttpRedirectTargetProbe || $name == UrlRedirectTargetProbe || $name == UrlRedirectAddressProbe || $name == UrlRedirectLimitProbe ]]; then
        runner=(python3 tests/fixtures/cross_image_http.py)
    elif [[ $name == Http2HeaderSizeProbe || $name == Http2TargetProbe || $name == Http2PushProbe || $name == Http2LatePushProbe || $name == Http2PublisherPushProbe ]]; then
        runner=(python3 tests/fixtures/http2_push.py)
    fi
    if [[ ${probe_tls:-false} == true ]]; then
        local identity loopback_names=IP:127.0.0.1
        if [[ $name == Http2TargetProbe ]]; then loopback_names+=,DNS:localhost; fi
        local -a identities=(loopback)
        if [[ $name == Http2PushProbe || $name == WebSocketFramesProbe ]]; then
            identities+=(unrelated)
        fi
        for identity in "${identities[@]}"; do
            openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj "/CN=${identity/loopback/127.0.0.1}" \
                -addext "subjectAltName=$loopback_names" -keyout "$dir/$identity.key" -out "$dir/$identity.pem" \
                2>"$dir/openssl.log" || { cat "$dir/openssl.log" >&2; return 1; }
            keytool -importcert -noprompt -alias "$identity" -file "$dir/$identity.pem" \
                -keystore "$dir/$identity.jks" -storetype JKS -storepass changeit
        done
        vm_options=("-Djavax.net.ssl.trustStore=$dir/loopback.jks"
                    -Djavax.net.ssl.trustStoreType=JKS -Djavax.net.ssl.trustStorePassword=changeit)
        if [[ $name == Http2TargetProbe ]]; then
            runner=(node tests/fixtures/http2_target.mjs "$dir/loopback.pem" "$dir/loopback.key")
        else
            runner+=(--tls "$dir/loopback.pem" "$dir/loopback.key")
            if [[ $name != WebSocketFramesProbe ]]; then
                runner+=("$name")
            fi
        fi
    fi
    if [[ $name == StartupFilterProbe ]]; then
        vm_options+=('-Djdk.serialFilter=maxarray=2;*')
    fi
    if [[ $name == HeadlessAppletProbe ]]; then
        vm_options+=(-Djava.awt.headless=true)
    fi
    local -a reference_args=()
    if [[ $name == JmxModelLogProbe ]]; then
        mkdir -p "$dir/logs" "$dir/mounted"
        reference_args=("$dir/logs")
        vm_options+=(-Duser.timezone=UTC)
    elif [[ $name == DomLoadSaveProbe ]]; then
        mkdir -p "$dir/mounted"
        reference_args=("file:$dir/reference.xml")
    fi
    # Only the reference JVM needs workarounds for known OpenJDK bugs.
    case "$name" in
        CalendarProbe|HttpCookieParseProbe|IdentityHashMapProbe|InstantUntilProbe|LocaleExtensionProbe|RegexAsciiProbe)
            vm_options+=(-Dunjw.reference=true) ;;
    esac
    local file_encoding=UTF-8
    # HTTP text defaults must remain UTF-8 under a different JVM default.
    if [[ $name == HttpContentTypeProbe || $name == HttpByteUploadProbe ]]; then file_encoding=ISO-8859-1; fi
    "${runner[@]}" "$reference_java" "${vm_options[@]}" "-Dfile.encoding=$file_encoding" -jar "$dir/app.jar" "${reference_args[@]}" >"$dir/reference"
    "$cli" wasm --java-version "$version" "${compiler_options[@]}" "$dir/app.jar" -o "$dir/app.wasm"
    case "$name" in
        ArchiveConstructorProbe|ArchiveClassArrayProbe)
            if [[ $name == ArchiveConstructorProbe ]]; then
                python3 - "$dir/app.wasm" <<'PYCTOR'
import pathlib, sys
frames = pathlib.Path(sys.argv[1]).read_bytes().count(b'["ArchiveConstructorProbe$Application","<init>",')
if frames != 1:
    sys.exit(f"Expected only the no-argument Application constructor, found {frames}")
PYCTOR
            fi
            # Neither closed list can construct unrelated request controllers.
            echo "$name Wasm bytes: $(wc -c <"$dir/app.wasm")"
            if LC_ALL=C grep -aFq 'servlet-request-control' "$dir/app.wasm"; then
                echo "A closed constructor list linked the Servlet request controller" >&2
                return 1
            fi ;;
        ArchiveConstructorOpenProbe|ArchiveConstructorParametersProbe)
            echo "$name Wasm bytes: $(wc -c <"$dir/app.wasm")"
            if [[ $name == ArchiveConstructorParametersProbe ]]; then
                python3 - "$dir/app.wasm" <<'PYCTOR'
import pathlib, sys
frames = pathlib.Path(sys.argv[1]).read_bytes().count(b'["ArchiveConstructorParametersProbe$Target","<init>",')
if frames != 2:
    sys.exit(f"Expected only the two requested Target constructors, found {frames}")
PYCTOR
            fi ;;
        MethodParametersLookupProbe)
            echo "$name Wasm bytes: $(wc -c <"$dir/app.wasm")"
            # A return-type bridge and a mutable parameter array both require
            # two entries. The other lookups each have one eligible overload.
            python3 - "$dir/app.wasm" <<'PYMETHOD'
import pathlib, sys
wasm = pathlib.Path(sys.argv[1]).read_bytes()
for owner, method, expected in [
    ("Child", "read", 2), ("Child", "select", 2),
    ("Base", "join", 1), ("Child", "hidden", 1),
]:
    prefix = f'["MethodParametersLookupProbe${owner}","{method}",'.encode()
    count = wasm.count(prefix)
    if count != expected:
        sys.exit(f"Expected {expected} frames for {owner}.{method}, found {count}")
PYMETHOD
            ;;
        JmxStandardProbe)
            # String literals can survive pruning. Count compiled Java frames instead.
            python3 - "$dir/app.wasm" <<'PYJMX'
import pathlib, sys
frames = pathlib.Path(sys.argv[1]).read_bytes().count(b'["JmxStandardProbe$Child","<init>",')
if frames != 1:
    sys.exit(f"Expected only the called Child constructor in the frame table, found {frames}")
PYJMX
            ;;
        JmxDynamicServerProbe)
            if LC_ALL=C grep -aFq 'javax/management/timer/TimerMBean.setSendPastNotifications' "$dir/app.wasm"; then
                echo "Dynamic MBean registration linked the standard timer adapter" >&2
                return 1
            fi ;;
        JmxConnectorFactoryProbe|JmxConnectorServerProbe)
            # Reflective construction is restricted to connector providers.
            if LC_ALL=C grep -aFq 'servlet-request-control' "$dir/app.wasm"; then
                echo "JMX client discovery pulled in the Servlet runtime" >&2
                return 1
            fi ;;
        JmxNotificationProbe)
            # Formatting an exception's simple name needs no hidden-member resolution.
            if LC_ALL=C grep -aFq 'java/lang/Class.getDeclaringClass()Ljava/lang/Class;' "$dir/app.wasm"; then
                echo "Class.getSimpleName pulled in hidden-member resolution" >&2
                return 1
            fi ;;
        SpecialPagesProbe|FindSpecialProbe)
            if grep -aq 'special-method-range' "$dir/app.wasm"; then
                echo "findSpecial still uses the precomputed caller/owner table" >&2
                return 1
            fi
            grep -aq 'query-defined-methods' "$dir/app.wasm"
            ;;
        IntFrequencyProbe)
            grep -aq 'max-int-frequency' "$dir/app.wasm"
            grep -aq 'int-set-scan' "$dir/app.wasm"
            ;;
        StringLineTraversalProbe)
            if grep -aq 'string-lines' "$dir/app.wasm"; then
                echo "String.lines still imports eager array construction" >&2
                return 1
            fi ;;
        CharsetIdProbe)
            grep -aq 'text-encode-known' "$dir/app.wasm"
            grep -aq 'text-decode-known' "$dir/app.wasm"
            ;;
        ConstantDecodingProbe) grep -aq 'text-decode-known' "$dir/app.wasm" ;;
        ConstantEncodingProbe) grep -aq 'text-encode-known' "$dir/app.wasm" ;;
        CharacterLoopProbe) grep -aq "character-loop/$version" "$dir/app.wasm" ;;
        CharacterShortLoopProbe|CharacterPropertiesProbe)
            if grep -aq 'character-loop/' "$dir/app.wasm"; then
                echo "unexpected runtime Character table in $name" >&2
                return 1
            fi ;;
        IteratorStepProbe) grep -aq "array-list-step/$version" "$dir/app.wasm" ;;
        FixedRegexProbe) grep -aq 'regex-compact-match' "$dir/app.wasm" ;;
        RegexDfaProbe)
            grep -aq "regex-dfa-match-v1" "$dir/app.wasm"
            grep -aq "unjw.regex.full-ascii.v1" "$dir/app.wasm"
            # Simulate an unknown custom-section version without touching code.
            LC_ALL=C sed "s/unjw[.]regex[.]full-ascii[.]v1/unjw.regex.full-ascii.v0/g" "$dir/app.wasm" >"$dir/older.wasm"
            "$cli" run "$dir/older.wasm" >"$dir/fallback"
            diff -u "$dir/reference" "$dir/fallback" ;;
        DatePresetProbe) grep -aq 'zoned-pattern-preset' "$dir/app.wasm" ;;
        DateLayoutProbe) grep -aq "zoned-pattern-layout-v1" "$dir/app.wasm" ;;
    esac
    if [[ $name == FloatingRemainderProbe ]] &&
            LC_ALL=C grep -aEq 'float-remainder|double-remainder' "$dir/app.wasm"; then
        echo "Floating-point remainder still needs a host call" >&2
        return 1
    fi
    if [[ $name == FixedPropertiesProbe ]]; then
        if LC_ALL=C grep -aEq 'fixed-properties-marker|property-load-chunk' "$dir/app.wasm"; then
            echo "Fixed property lookup still loads a resource" >&2
            return 1
        fi
        # Rebuild the same path with only the settings changed.
        printf 'limit=21\n' >>"$dir/classes/settings.properties"
        jar uf "$dir/app.jar" -C "$dir/classes" settings.properties
        "$cli" compile --java-version "$version" "$dir/app.jar" -o "$dir/rebuilt.wasm"
        "$reference_java" -jar "$dir/app.jar" >"$dir/changed-reference"
        "$cli" run "$dir/rebuilt.wasm" >"$dir/changed-actual"
        diff -u "$dir/changed-reference" "$dir/changed-actual"
        if cmp -s "$dir/reference" "$dir/changed-reference"; then
            echo "Changed property did not change the output" >&2
            return 1
        fi
    elif [[ $name == SharedPropertiesProbe ]]; then
        grep -aq 'packed-bundle-entries' "$dir/app.wasm"
        grep -aq 'property-load-chunk' "$dir/app.wasm"
    elif [[ $name == PreparedPropertiesProbe ]]; then
        grep -aq 'packed-bundle-entries' "$dir/app.wasm"
        if grep -aq 'property-load-chunk' "$dir/app.wasm"; then
            echo "Prepared property load still reads a stream" >&2
            return 1
        fi
    elif [[ $name == IndexedPropertiesProbe ]]; then
        grep -aq 'property-lookup' "$dir/app.wasm"
        if grep -aq 'property-load-chunk' "$dir/app.wasm"; then
            echo "Indexed property lookup still loads a resource" >&2
            return 1
        fi
    elif [[ $name == MutablePropertiesProbe ]]; then
        grep -aq 'property-load-chunk' "$dir/app.wasm"
    fi
    if [[ $name == SerializedArrayBlocksProbe ]]; then
        grep -aq 'encode-object-array-block' "$dir/app.wasm"
        grep -aq 'decode-object-array-block' "$dir/app.wasm"
    fi
    if [[ $name == BundleSoftProbe ]]; then
        grep -aq 'soft-reference' "$dir/app.wasm"
        "$cli" run "$dir/app.wasm" -- require-pressure >"$dir/pressure"
        diff -u "$dir/reference" "$dir/pressure"
    fi
    if [[ $name == PackedBundleProbe ]]; then
        grep -aq 'packed-bundle-entries' "$dir/app.wasm"
    fi
    if [[ ${probe_tls:-false} == true ]]; then
        if [[ $name == WebSocketFramesProbe ]]; then
            runner[2]=--tls-strict
        fi
        SSL_CERT_FILE="$dir/loopback.pem" "${runner[@]}" "$cli" run "$dir/app.wasm" -- >"$dir/actual"
        if [[ $name == Http2PushProbe || $name == WebSocketFramesProbe ]]; then
            # Repeat with the same ephemeral server certificate outside both trust stores.
            runner[2]=--untrusted
            vm_options[0]="-Djavax.net.ssl.trustStore=$dir/unrelated.jks"
            "${runner[@]}" "$reference_java" "${vm_options[@]}" -jar "$dir/app.jar" >>"$dir/reference"
            SSL_CERT_FILE="$dir/unrelated.pem" "${runner[@]}" "$cli" run "$dir/app.wasm" -- >>"$dir/actual"
        fi
    elif [[ $name == JmxModelLogProbe ]]; then
        "$cli" run "${vm_options[@]}" --allow-dir "$dir/mounted::/data" "$dir/app.wasm" -- /data >"$dir/actual"
        test "$(wc -l <"$dir/logs/main.log")" -eq 2
        test "$(wc -l <"$dir/logs/changes.log")" -eq 1
        diff -ru "$dir/logs" "$dir/mounted"
    elif [[ $name == DomLoadSaveProbe ]]; then
        "$cli" run --allow-dir "$dir/mounted::/data" "$dir/app.wasm" -- file:/data/document.xml >"$dir/actual"
        test -s "$dir/mounted/document.xml"
        test -s "$dir/mounted/document.xml.second"
    elif [[ $name == HttpContentTypeProbe || $name == HttpByteUploadProbe ]]; then
        "${runner[@]}" "$cli" run "-Dfile.encoding=$file_encoding" "$dir/app.wasm" -- >"$dir/actual"
    elif [[ $name == StartupFilterProbe || $name == HeadlessAppletProbe ]]; then
        "$cli" run "${vm_options[@]}" "$dir/app.wasm" -- >"$dir/actual"
    elif [[ $name == CrossImageCallbackProbe || $name == CrossImageDefaultProbe || $name == CrossImageDescriptorsProbe ]]; then
        "$cli" run "$dir/app.wasm" -- check-compilation >"$dir/actual"
    else
        "${runner[@]}" "$cli" run "$dir/app.wasm" -- >"$dir/actual"
    fi
    if [[ $name == UrlRedirectLimitProbe && $version == 25 ]]; then
        local limit
        for limit in 0 -1 0x3 invalid; do
            "${runner[@]}" "$reference_java" -jar "$dir/app.jar" "$limit" >>"$dir/reference"
            "${runner[@]}" "$cli" run "$dir/app.wasm" -- "$limit" >>"$dir/actual"
        done
    fi
    if [[ $name == WebSocketTargetProbe || $name == WebSocketValidationProbe ]]; then
        local allow=-Djdk.httpclient.allowRestrictedHeaders=host,connection
        "${runner[@]}" "$reference_java" "$allow" -Dfile.encoding=UTF-8 -jar "$dir/app.jar" >>"$dir/reference"
        "${runner[@]}" "$cli" run "$allow" "$dir/app.wasm" -- >>"$dir/actual"
    fi
    if [[ $name == DurationInventoryProbe || $name == InstantInventoryProbe || $name == PeriodInventoryProbe || $name == ZonedInventoryProbe || $name == LocalInventoryProbe ]]; then
        # Reflection does not guarantee a declaration order.
        for file in "$dir/reference" "$dir/actual"; do LC_ALL=C sort -o "$file" "$file"; done
    fi
    if [[ $name == CharsetInventoryProbe && $version == 8 ]]; then
        # Only the reference JDK may advertise the excluded X11 codec.
        sed '/^x-COMPOUND_TEXT /d' "$dir/reference" >"$dir/supported"
        mv "$dir/supported" "$dir/reference"
    fi
    diff -u "$dir/reference" "$dir/actual"
    if [[ ${probe_tls:-false} == true ]]; then
        echo "PASS $name (Java $version, TLS)"
    elif [[ $name == NullDetailProbe || $name == NullFlowProbe ]]; then
        echo "PASS $name (Java $version, $debug)"
    elif [[ $name == BootstrapFailureProbe || $name == BootstrapHandleProbe ]]; then
        echo "PASS $name (Java $version, $site_kind)"
    elif [[ $name == DirectoryResourceProbe ]]; then
        echo "PASS $name (Java $version, multi-release=${multi_release:-false})"
    else
        echo "PASS $name (Java $version)"
    fi
}

if [[ ${1:-} == --headless-applet ]]; then
    release=8 compare_probe HeadlessAppletProbe
    exit 0
fi

if [[ ${1:-} == --bean-factory ]]; then
    release=11 compare_probe BeanFactoryProbe
    exit 0
fi

if [[ ${1:-} == --bean-net-file ]]; then
    release=11 compare_probe BeanNetFileProbe
    exit 0
fi

if [[ ${1:-} == --beans-encoder ]]; then
    release=8 compare_probe BeansEncoderProbe
    release=8 compare_probe BeanPersistenceGraphProbe
    release=8 compare_probe BeanDelegateMetadataProbe
    exit 0
fi

if [[ ${1:-} == --package-profile ]]; then
    release=8 compare_probe PackageProfileProbe
    if (( version >= 11 )); then release=11 compare_probe NamedLoaderValidationProbe; fi
    exit 0
fi

if [[ ${1:-} == --builder-slice ]]; then
    release=8 compare_probe BuilderSliceProbe
    release=8 compare_probe StringBuilderSearchProbe
    exit 0
fi

if [[ ${1:-} == --builder-read ]]; then
    release=8 compare_probe BuilderReadProbe
    exit 0
fi

if [[ ${1:-} == --builder-sequence-mutation ]]; then
    release=8 compare_probe BuilderSequenceMutationProbe
    exit 0
fi

if [[ ${1:-} == --unsigned-slice ]]; then
    release=11 compare_probe UnsignedSliceProbe
    exit 0
fi

if [[ ${1:-} == --beans-statement ]]; then
    if [[ $version == 8 ]]; then
        release=8 compare_probe BeansStatementProbe
        exit 0
    fi
    release=11 compare_probe BeansStatementProbe
    exit 0
fi

if [[ ${1:-} == --lang-support ]]; then
    release=11 compare_probe LangSupportProbe
    release=11 compare_probe SystemLoggerProbe
    exit 0
fi

if [[ ${1:-} == --http2-header-size ]]; then
    release=11 compare_probe Http2HeaderSizeProbe
    release=11 probe_tls=true compare_probe Http2HeaderSizeProbe
    exit 0
fi

if [[ ${1:-} == --http-header-size ]]; then
    release=11 compare_probe HttpHeaderSizeProbe
    exit 0
fi

if [[ ${1:-} == --http-content-type ]]; then
    release=11 compare_probe HttpContentTypeProbe
    exit 0
fi

if [[ ${1:-} == --url-strict-post ]]; then
    release=8 compare_probe UrlStrictPostRedirectProbe
    exit 0
fi

if [[ ${1:-} == --http-user-agent ]]; then
    release=8 compare_probe UrlUserAgentProbe
    if (( version >= 11 )); then release=11 compare_probe HttpUserAgentProbe; fi
    exit 0
fi

if [[ ${1:-} == --url-conditional ]]; then
    release=8 compare_probe UrlConditionalRequestProbe
    exit 0
fi

if [[ ${1:-} == --multicast-options ]]; then
    release=8 compare_probe MulticastSendProbe
    if [[ -r /proc/net/if_inet6 ]] && grep -Eq '^0{31}1 .* lo$' /proc/net/if_inet6; then
        release=8 compare_probe MulticastSourceProbe
    fi
    if (( version >= 11 )); then release=11 compare_probe MulticastInterfaceProbe; fi
    exit 0
fi

if [[ ${1:-} == --inet-address-factories ]]; then
    release=8 compare_probe ScopedAddressProbe
    if (( version >= 25 )); then release=25 compare_probe AddressLiteralProbe; fi
    exit 0
fi

if [[ ${1:-} == --inet-reachability ]]; then
    release=8 compare_probe InetReachabilityProbe
    exit 0
fi

if [[ ${1:-} == --map-storage ]]; then
    release=8 compare_probe ConcurrentHashMapProbe
    release=8 compare_probe ConcurrentMapRemapProbe
    release=8 compare_probe ConcurrentMapViewProbe
    release=8 compare_probe IdentityHashMapProbe
    exit 0
fi

if [[ ${1:-} == --util-constructors ]]; then
    release=8 compare_probe UtilConstructorProbe
    if (( version >= 17 )); then release=17 compare_probe NoSuchElementCauseProbe; fi
    exit 0
fi

if [[ ${1:-} == --format-errors ]]; then
    release=8 compare_probe FormatExceptionProbe
    release=8 compare_probe FormatterFieldRangeProbe
    release=8 compare_probe FormatterTemporalProbe
    exit 0
fi

if [[ ${1:-} == --map-traversal ]]; then
    release=8 compare_probe MapTraversalProbe
    release=8 compare_probe HashMapProbe
    release=8 compare_probe LinkedHashMapProbe
    release=8 compare_probe EnumMapProbe
    if (( version >= 21 )); then release=21 compare_probe SequencedMapProbe; fi
    exit 0
fi

if [[ ${1:-} == --vector-bulk ]]; then
    release=8 compare_probe VectorBulkProbe
    release=8 compare_probe VectorStackProbe
    release=8 compare_probe ArrayListBulkProbe
    release=8 compare_probe ArrayListSpliteratorProbe
    exit 0
fi

if [[ ${1:-} == --abstract-maps ]]; then
    release=8 compare_probe AbstractMapProbe
    release=8 compare_probe AbstractCollectionsProbe
    release=8 compare_probe ConcurrentMapDefaultsProbe
    if (( version >= 21 )); then release=21 compare_probe SortedMapReversedProbe; fi
    exit 0
fi

if [[ ${1:-} == --tree-updates ]]; then
    release=8 compare_probe TreeMapUpdateProbe
    if (( version >= 11 )); then release=11 compare_probe TreeMapHeaderProbe; fi
    if (( version >= 21 )); then release=21 compare_probe TreeMapSequencedProbe; fi
    exit 0
fi

if [[ ${1:-} == --custom-sockets ]]; then
    release=8 compare_probe CustomSocketProbe
    release=8 compare_probe CustomSocketStreamProbe
    if (( version >= 17 )); then release=17 compare_probe CustomServerProbe; fi
    exit 0
fi

if [[ ${1:-} == --datagram-impl ]]; then
    release=8 compare_probe DatagramImplProbe
    exit 0
fi

if [[ ${1:-} == --legacy-sockets ]]; then
    release=8 compare_probe LegacySocketProbe
    exit 0
fi

if [[ ${1:-} == --urgent-data ]]; then
    release=8 compare_probe SocketUrgentProbe
    exit 0
fi

if [[ ${1:-} == --socket-factories ]]; then
    release=8 compare_probe PlainSocketFactoryProbe
    exit 0
fi

if [[ ${1:-} == --listener-options ]]; then
    release=8 compare_probe SocketTrafficProbe
    release=8 compare_probe SocketBindProbe
    release=8 compare_probe SocketImplAcceptProbe
    if (( version >= 11 )); then release=11 compare_probe ServerSocketOptionsProbe; fi
    exit 0
fi

if [[ ${1:-} == --network-endpoint-values ]]; then
    release=8 compare_probe NetworkEndpointValuesProbe
    if (( version >= 21 )); then release=21 compare_probe UrlOfProbe; fi
    exit 0
fi

if [[ ${1:-} == --url-connection-state ]]; then
    release=8 compare_probe UrlHeaderValuesProbe
    release=8 compare_probe UrlConnectionStateProbe
    release=8 compare_probe HttpUrlDefaultsProbe
    release=8 compare_probe UrlConnectionCacheDefaultsProbe
    release=8 compare_probe JarConnectionFieldsProbe
    exit 0
fi

if [[ ${1:-} == --handle-invoker ]]; then
    release=8 compare_probe MethodHandleInvokerProbe
    release=8 compare_probe PolymorphicLookupProbe
    exit 0
fi

if [[ ${1:-} == --handle-table-switch ]]; then
    release=17 compare_probe HandleTableSwitchProbe
    exit 0
fi

if [[ ${1:-} == --switch-point ]]; then
    release=8 compare_probe SwitchPointThreadsProbe
    exit 0
fi

if [[ ${1:-} == --call-site ]]; then
    release=8 compare_probe CallSiteProbe
    exit 0
fi

if [[ ${1:-} == --declared-exceptions ]]; then
    release=8 compare_probe DeclaredExceptionProbe
    exit 0
fi

if [[ ${1:-} == --scoped-value-metadata ]]; then
    release=8 compare_probe ScopedValueMetadataProbe
    exit 0
fi

if [[ ${1:-} == --properties-load ]]; then
    release=8 compare_probe PropertiesProbe
    release=8 compare_probe FixedPropertiesProbe
    release=8 compare_probe MutablePropertiesProbe
    release=8 compare_probe IndexedPropertiesProbe
    release=8 compare_probe PreparedPropertiesProbe
    release=8 compare_probe SharedPropertiesProbe
    exit 0
fi

if [[ ${1:-} == --structured-scope-metadata ]]; then
    if [[ $version == 21 ]]; then
        release=21 compare_probe StructuredScope21MetadataProbe
    else
        release=25 compare_probe StructuredScopeMetadataProbe
    fi
    exit 0
fi

if [[ ${1:-} == --scope-nesting ]]; then
    release=25 compare_probe ScopeNestingProbe
    exit 0
fi

if [[ ${1:-} == --structured-scope ]]; then
    if [[ $version == 21 ]]; then
        release=21 compare_probe StructuredScope21Probe
    else
        release=25 compare_probe StructuredScopeProbe
    fi
    exit 0
fi

if [[ ${1:-} == --scoped-value ]]; then
    case $version in
        21) release=21 compare_probe ScopedValuePreviewProbe ;;
        25) ;;
        *) echo "ScopedValue needs JDK 21 or 25" >&2; exit 1 ;;
    esac
    release=$version compare_probe ScopedValueProbe
    exit 0
fi

if [[ ${1:-} == --class-value-metadata ]]; then
    release=8 compare_probe ClassValueMetadataProbe
    exit 0
fi

if [[ ${1:-} == --class-value ]]; then
    release=8 compare_probe ClassValueProbe ClassValueTarget ClassValueTarget
    release=8 compare_probe ClassValueThreadsProbe
    exit 0
fi

if [[ ${1:-} == --array-identity ]]; then
    release=8 compare_probe ArrayIdentityProbe
    exit 0
fi

if [[ ${1:-} == --identity-text ]]; then
    release=21 compare_probe IdentityTextProbe
    exit 0
fi

if [[ ${1:-} == --concat-recipes ]]; then
    release=11 compare_probe ConcatRecipeProbe
    exit 0
fi

if [[ ${1:-} == --concat-types ]]; then
    release=11 compare_probe ConcatTypeProbe
    exit 0
fi

if [[ ${1:-} == --concat-constants ]]; then
    release=11 compare_probe ConcatConstantProbe
    exit 0
fi

if [[ ${1:-} == --cast-failure ]]; then
    release=8 compare_probe CastFailureProbe
    exit 0
fi

if [[ ${1:-} == --bootstrap-handles ]]; then
    site_kind=invoke release=8 compare_probe BootstrapHandleProbe
    if (( version >= 11 )); then
        site_kind=constant release=11 compare_probe BootstrapHandleProbe
    fi
    exit 0
fi

if [[ ${1:-} == --bootstrap-failures ]]; then
    site_kind=invoke release=8 compare_probe BootstrapFailureProbe
    if (( version >= 11 )); then
        site_kind=constant release=11 compare_probe BootstrapFailureProbe
    fi
    exit 0
fi

if [[ ${1:-} == --invoke-dynamic ]]; then
    release=8 compare_probe InvokeDynamicProbe
    exit 0
fi

if [[ ${1:-} == --lambda-metadata ]]; then
    release=8
    compare_probe LambdaMetadataProbe
    exit 0
fi

if [[ ${1:-} == --enum-values ]]; then
    release=8 compare_probe EnumValuesProbe
    exit 0
fi

if [[ ${1:-} == --enum-name-index ]]; then
    release=8 compare_probe EnumNameIndexProbe
    exit 0
fi

if [[ ${1:-} == --constant-division ]]; then
    release=8 compare_probe ConstantDivisionProbe
    release=8 compare_probe GuardedDivisionProbe
    exit 0
fi

if [[ ${1:-} == --sparse-switch ]]; then
    release=8 compare_probe SparseSwitchProbe
    exit 0
fi

if [[ ${1:-} == --builder-join ]]; then
    release=8 compare_probe BuilderJoinProbe
    exit 0
fi

if [[ ${1:-} == --character-loop ]]; then
    release=8 compare_probe CharacterLoopProbe
    release=8 compare_probe CharacterShortLoopProbe
    release=8 compare_probe CharacterPropertiesProbe
    exit 0
fi

if [[ ${1:-} == --iterator-step ]]; then
    release=8 compare_probe IteratorStepProbe
    exit 0
fi

if [[ ${1:-} == --value-array ]]; then
    release=8 compare_probe ValueArrayProbe
    release=8 compare_probe EnumArrayProbe
    exit 0
fi

if [[ ${1:-} == --immediate-unboxing ]]; then
    release=8 compare_probe ImmediateUnboxingProbe
    exit 0
fi

if [[ ${1:-} == --serialized-array-blocks ]]; then
    release=8 compare_probe SerializedArrayBlocksProbe
    exit 0
fi

if [[ ${1:-} == --serialized-text ]]; then
    release=8 compare_probe SerializedTextProbe
    exit 0
fi

if [[ ${1:-} == --serialized-lambda ]]; then
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/SerializedLambdaProbe.java
    jar cfe "$work/app.jar" SerializedLambdaProbe -C "$work/classes" .
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$reference_java" -jar "$work/app.jar" >"$work/jdk.stream"
    "$cli" run "$work/app.wasm" -- >"$work/wasm.stream"
    "$reference_java" -jar "$work/app.jar" "$(cat "$work/jdk.stream")" >"$work/reference"
    # Both runtimes must accept each other's stream, including shared handles.
    "$reference_java" -jar "$work/app.jar" "$(cat "$work/wasm.stream")" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    for producer in jdk wasm; do
        "$cli" run "$work/app.wasm" -- "$(cat "$work/$producer.stream")" >"$work/actual"
        diff -u "$work/reference" "$work/actual"
    done
    echo "PASS SerializedLambdaProbe (Java $version, both directions)"
    exit 0
fi

if [[ ${1:-} == --functional-composition ]]; then
    release=8
    compare_probe FunctionalCompositionProbe
    exit 0
fi

if [[ ${1:-} == --pattern-switch ]]; then
    release=$version
    case $release in
        17) compare_probe PatternSwitch17Probe ;;
        21|25) compare_probe PatternSwitchProbe ;;
        *) echo "Pattern switches need JDK 17, 21 or 25" >&2; exit 1 ;;
    esac
    compare_probe GuardRestartProbe
    if (( version == 25 )); then compare_probe PrimitiveSwitchProbe; fi
    exit 0
fi

if [[ ${1:-} == --resource-streams ]]; then
    release=8 compare_probe SuppliedStreamProbe
    if (( version >= 11 )); then
        release=11 compare_probe ResourceStreamProbe
        release=11 compare_probe ResourceSplitProbe
    fi
    exit 0
fi

if [[ ${1:-} == --random-streams ]]; then
    release="$version" compare_probe RandomSerializationProbe
    release=8 compare_probe RandomStreamProbe
    release=8 compare_probe RandomSplitProbe
    release=8 compare_probe RandomActionProbe
    if (( version >= 17 )); then release=17 compare_probe GeneratorStreamProbe; fi
    exit 0
fi

if [[ ${1:-} == --random-ranges ]]; then
    if (( version < 17 )); then echo "RandomGenerator needs Java 17 or later" >&2; exit 1; fi
    release=17 compare_probe RandomRangeProbe
    exit 0
fi

if [[ ${1:-} == --copies-list ]]; then
    release=8 compare_probe CopiesListProbe
    release=8 compare_probe PrimitiveSplitFlagsProbe
    exit 0
fi

if [[ ${1:-} == --queue-views ]]; then
    release=8 compare_probe QueueViewProbe
    if (( version >= 11 )); then release=11 compare_probe QueueArrayProbe; fi
    exit 0
fi

if [[ ${1:-} == --synchronized-map ]]; then
    release=8 compare_probe SynchronizedMapProbe
    release=8 compare_probe SynchronizedSortedProbe
    exit 0
fi

if [[ ${1:-} == --synchronized-list ]]; then
    release=8 compare_probe SynchronizedListProbe
    if (( version >= 21 )); then release=21 compare_probe SynchronizedReverseProbe; fi
    exit 0
fi

if [[ ${1:-} == --shuffle ]]; then
    release=8 compare_probe ShuffleProbe
    if (( version >= 17 )); then release=17 compare_probe RandomGeneratorProbe; fi
    if (( version >= 21 )); then release=21 compare_probe ShuffleGeneratorProbe; fi
    exit 0
fi

if [[ ${1:-} == --sublist-search ]]; then
    release=8 compare_probe SubListSearchProbe
    exit 0
fi

if [[ ${1:-} == --http-cross-image ]]; then
    compare_probe CrossImageHttpProbe RemoteClientFactory factory
    exit 0
fi

if [[ ${1:-} == --cross-image-default ]]; then
    release=17 compare_probe CrossImageDefaultProbe RootOperator root MoreSpecific more DynamicOperators impl
    exit 0
fi

if [[ ${1:-} == --cross-image-callback ]]; then
    release=17 compare_probe CrossImageCallbackProbe CallbackBase base ImageCallback callback
    exit 0
fi

if [[ ${1:-} == --http-cross-image-override ]]; then
    release=17 compare_probe CrossImageHttpOverridesProbe ImageRequest request ImageResponse response
    exit 0
fi

if [[ ${1:-} == --http2-publisher-push ]]; then
    compare_probe Http2PublisherPushProbe
    exit 0
fi

if [[ ${1:-} == --http2-late-push ]]; then
    compare_probe Http2LatePushProbe
    compare_probe Http2PublisherPushProbe
    exit 0
fi

if [[ ${1:-} == --http2-target ]]; then
    probe_tls=true compare_probe Http2TargetProbe
    exit 0
fi

if [[ ${1:-} == --http2-tls-push ]]; then
    probe_tls=true compare_probe Http2PushProbe
    probe_tls=true compare_probe Http2LatePushProbe
    probe_tls=true compare_probe Http2PublisherPushProbe
    exit 0
fi

if [[ ${1:-} == --http2-push ]]; then
    compare_probe Http2PushProbe
    exit 0
fi

if [[ ${1:-} == --http-push ]]; then
    compare_probe HttpPushPromiseProbe
    exit 0
fi

if [[ ${1:-} == --varargs-handle ]]; then
    release=8
    compare_probe VarargsHandleProbe
    compare_probe VarargsAdapterProbe
    compare_probe VarargsConstructorProbe
    if (( version >= 11 )); then
        release=11
        compare_probe WithVarargsProbe
    fi
    exit 0
fi

if [[ ${1:-} == --platform-management ]]; then
    release=8
    compare_probe PlatformManagementProbe
    compare_probe PlatformLoggingMXBeanProbe
    compare_probe PlatformProxyProbe
    compare_probe PlatformConnectionProbe
    compare_probe PlatformQueriesProbe
    compare_probe JmxServerSignaturesProbe
    compare_probe JmxGenericSignaturesProbe
    compare_probe JmxOpenSignaturesProbe
    compare_probe PlatformMappingProbe
    compare_probe JmxMemoryProxyProbe
    exit 0
fi

if [[ ${1:-} == --management-permission ]]; then
    release=8
    compare_probe ManagementPermissionProbe
    exit 0
fi

if [[ ${1:-} == --memory-composite ]]; then
    release=8
    compare_probe MemoryCompositeProbe
    compare_probe LockCompositeProbe
    compare_probe MonitorCompositeProbe
    compare_probe ThreadCompositeProbe
    exit 0
fi

if [[ ${1:-} == --constructor-literal ]]; then
    release=8
    compare_probe ConstructorHandleLiteralProbe
    exit 0
fi

if [[ ${1:-} == --constructor-handle ]]; then
    release=8
    compare_probe ConstructorHandleProbe
    compare_probe MemberLookupWrapperProbe
    exit 0
fi

# Unknown Class arguments retain the full dynamic constructor table.
if [[ ${1:-} == --constructor-targets ]]; then
    release=8
    compare_probe ConstructorHandleTargetsProbe
    exit 0
fi

if [[ ${1:-} == --lookup-in ]]; then
    release="$version"
    compare_probe LookupInProbe
    exit 0
fi

if [[ ${1:-} == --lookup-drop ]]; then
    compare_probe LookupDropProbe
    exit 0
fi

if [[ ${1:-} == --lookup-class ]]; then
    release=8 compare_probe LookupClassDeclarationProbe
    if (( version >= 11 )); then
        compare_probe LookupClassProbe
    fi
    if (( version >= 17 )); then
        release=17
        compare_probe LookupInitializationProbe
        compare_probe LookupInitializationTraceProbe
    fi
    exit 0
fi

if [[ ${1:-} == --isolated-class ]]; then
    release=8 compare_probe Isolated
    exit 0
fi

if [[ ${1:-} == --url-loader-close ]]; then
    release=8 compare_probe UrlLoaderCloseProbe
    release=8 compare_probe UrlLoaderOverrideProbe
    exit 0
fi

if [[ ${1:-} == --url-loader-initializer ]]; then
    release=8 compare_probe SelfLoaderProbe
    exit 0
fi

if [[ ${1:-} == --url-loader-class-handler ]]; then
    release=8 compare_probe UrlLoaderClassHandlerProbe
    exit 0
fi

if [[ ${1:-} == --url-loader-handler ]]; then
    release=8 compare_probe UrlLoaderHandlerProbe
    if (( version >= 11 )); then release=11 compare_probe NamedUrlLoaderHandlerProbe; fi
    exit 0
fi

if [[ ${1:-} == --url-loader-factory ]]; then
    release=8 compare_probe UrlLoaderFactoryProbe
    release=8 compare_probe UrlLoaderPathProbe
    exit 0
fi

if [[ ${1:-} == --member-names ]]; then
    release=8 compare_probe MemberNameSelectionProbe
    release=8 compare_probe MemberNameEscapeProbe
    exit 0
fi

if [[ ${1:-} == --class-types ]]; then
    release=8 compare_probe ClassTypeProbe
    if (( version >= 17 )); then
        javac --release 17 -d "$work/cross" tests/fixtures/CrossImageTypeProbe.java
        cp "$work/cross/imagetypes/CrossImageTypeProbe\$Body.class" "$work/cross/image-types.bin"
        cp "$work/cross/imagetypes/CrossImageTypeProbe\$Payload.class" "$work/cross/image-payload.bin"
        jar cfe "$work/cross.jar" imagetypes.CrossImageTypeProbe -C "$work/cross" .
        "$reference_java" -jar "$work/cross.jar" >"$work/expected"
        "$cli" run --java-version "$version" "$work/cross.jar" >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS CrossImageTypeProbe (Java $version)"
    fi
    exit 0
fi

if [[ ${1:-} == --archive-constructors ]]; then
    release=8 compare_probe ArchiveConstructorProbe
    release=8 compare_probe ArchiveClassArrayProbe
    release=8 compare_probe ArchiveConstructorOpenProbe
    release=8 compare_probe ArchiveConstructorParametersProbe
    exit 0
fi

if [[ ${1:-} == --branch-reflection ]]; then
    release=8 compare_probe BranchReflectionProbe
    release=8 compare_probe BranchReflectionFallbackProbe
    release=8 compare_probe MethodParametersLookupProbe
    exit 0
fi

if [[ ${1:-} == --reflection-cache ]]; then
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/Reflection{CacheProbe,LinkageLoader}.java
    for name in Late Owner Argument; do
        mv "$work/classes/reflectlink/ReflectionCacheProbe\$$name.class" "$work/classes/$name.classdata"
    done
    jar cfe "$work/app.jar" reflectlink.ReflectionCacheProbe -C "$work/classes" .
    "$reference_java" -jar "$work/app.jar" >"$work/expected"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/saved.jar"
    "$cli" run "$work/app.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS ReflectionCacheProbe (Java $version)"
    exit 0
fi

if [[ ${1:-} == --reflect-linkage || ${1:-} == --defined-reflect-linkage ]]; then
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/ReflectionLinkageProbe.java
    # Package only the probe and its nested types, omitting the unresolved dependencies.
    if [[ $1 == --defined-reflect-linkage ]]; then
        # Keep the same lookup expressions, with mirrors from defineClass.
        mkdir "$work/dynamic"
        source="$work/ReflectionLinkageProbe.java"
        sed '/public static class Methods/,/public static void main/{ /public static void main/!d; }' tests/fixtures/ReflectionLinkageProbe.java >"$source"
        declarations="$work/definitions"
        echo '        ReflectionLinkageLoader loader = new ReflectionLinkageLoader();' >"$declarations"
        # Define superclasses and interfaces before their dependants.
        types=(Methods Child Hidden Exceptions Constructors Fields NamedOnly
            Contract Implementor Generic FieldChild MissingThrows Overloads
            Healthy SecondContract Parent Combined Reversed Split DefaultParent InheritedDefault)
        for type in "${types[@]}"; do
            cp "$work/classes/reflectlink/ReflectionLinkageProbe\$$type.class" "$work/dynamic/$type.classdata"
            echo "        Class<?> $type = loader.define(\"$type\");" >>"$declarations"
        done
        sed -i -e "/public static void main/r $declarations" -e 's/[.]class[.]get/.get/g' "$source"
        javac --release 8 -Xlint:-options -d "$work/dynamic" "$source" tests/fixtures/ReflectionLinkageLoader.java
        (cd "$work/dynamic" && jar cfe ../app.jar reflectlink.ReflectionLinkageProbe reflectlink/Reflection*.class *.classdata)
    else
        (cd "$work/classes" && jar cfe ../app.jar reflectlink.ReflectionLinkageProbe reflectlink/Reflection*.class)
    fi
    "$reference_java" -jar "$work/app.jar" >"$work/expected"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/saved.jar"
    "$cli" run "$work/app.wasm" >"$work/actual"
    diff -u "$work/expected" "$work/actual"
    echo "PASS ReflectionLinkageProbe $1 (Java $version)"
    exit 0
fi

if [[ ${1:-} == --var-handle-invoker ]]; then
    release=11 compare_probe VarHandleInvokerProbe
    release=11 compare_probe VarHandleLookupInvokerProbe
    if (( version >= 17 )); then
        release=17 compare_probe ExactVarHandleInvokerProbe
    fi
    exit 0
fi

if [[ ${1:-} == --var-handle-method ]]; then
    release=11 compare_probe VarHandleToMethodProbe
    if (( version >= 17 )); then
        release=17 compare_probe ExactVarHandleToMethodProbe
    fi
    exit 0
fi

if [[ ${1:-} == --var-handle-fence ]]; then
    release=11 compare_probe VarHandleFenceProbe
    exit 0
fi

if [[ ${1:-} == --var-handle-initialization ]]; then
    if (( version < 11 )); then
        echo "VarHandle requires Java 11 or later among the supported profiles" >&2
        exit 1
    fi
    release=11 compare_probe VarHandleInitializationProbe
    release=11 compare_probe VarHandleDeniedProbe
    if (( version == 25 )); then
        release=25 compare_probe VarHandleModeInitializationProbe
    fi
    exit 0
fi

if [[ ${1:-} == --handle-initialization ]]; then
    release=8 compare_probe HandleInitializationTraceProbe
    exit 0
fi

if [[ ${1:-} == --reflect-validation ]]; then
    release=8 compare_probe ReflectValidationProbe
    exit 0
fi

if [[ ${1:-} == --reflect-initialization ]]; then
    release=8 compare_probe ReflectInitializationProbe
    release=8 compare_probe ReflectInitializationTraceProbe
    release=8 compare_probe ReflectConstructorTraceProbe
    release=8 compare_probe MemberLiteralLookupProbe 'MemberLiteralLookupProbe$Missing' missing
    exit 0
fi

if [[ ${1:-} == --null-detail || ${1:-} == --null-flow ]]; then
    release=8
    probe=NullDetailProbe
    if [[ $1 == --null-flow ]]; then probe=NullFlowProbe; fi
    for debug in -g:none -g; do
        compare_probe "$probe"
    done
    exit 0
fi

if [[ ${1:-} == --platform-signatures ]]; then
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/PlatformSignatureProbe.java
    javac -d "$work/reader" tests/fixtures/ReadPlatformSignatures.java
    jar cfe "$work/app.jar" PlatformSignatureProbe -C "$work/classes" .
    "$reference_java" -jar "$work/app.jar" >"$work/reference.bytes"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run "$work/app.wasm" >"$work/actual.bytes"
    for side in reference actual; do
        java -cp "$work/reader" ReadPlatformSignatures "$work/$side.bytes" >"$work/$side"
    done
    diff -u "$work/reference" "$work/actual"
    echo "PASS PlatformSignatureProbe (Java $version)"
    exit 0
fi

if [[ ${1:-} == --loader-api ]]; then
    release=8 compare_probe LoaderApiProbe
    exit 0
fi

if [[ ${1:-} == --bundle-encoding ]]; then
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/BundleEncodingProbe.java
    jar cfe "$work/app.jar" BundleEncodingProbe -C "$work/classes" .
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    for mode in default reader initialize load; do
        "$reference_java" -jar "$work/app.jar" "$mode" >"$work/reference"
        "$cli" run "$work/app.wasm" -- "$mode" >"$work/actual"
        diff -u "$work/reference" "$work/actual"
        echo "PASS BundleEncodingProbe (Java $version, $mode)"
    done
    exit 0
fi

if [[ ${1:-} == --bundle-control-provider ]]; then
    release=8 compare_probe BundleControlProviderProbe
    exit 0
fi

if [[ ${1:-} == --bundle-language ]]; then
    release=8 compare_probe BundleLanguageProbe
    exit 0
fi

if [[ ${1:-} == --bundle-cache ]]; then
    release=8 compare_probe BundleCacheProbe
    release=8 compare_probe BundleSoftProbe
    release=8 compare_probe BundleInitProbe
    release=8 compare_probe PackedBundleProbe
    exit 0
fi

if [[ ${1:-} == --bundle-control ]]; then
    release=8 compare_probe BundleControlProbe
    release=8 compare_probe BundlePolicyProbe
    exit 0
fi

if [[ ${1:-} == --bundle-loader ]]; then
    release=8 compare_probe ResourceBundleLoaderProbe
    exit 0
fi

if [[ ${1:-} == --loader-hooks ]]; then
    release=8 compare_probe LoaderLibraryProbe
    if (( version >= 11 )); then release=11 compare_probe LoaderModuleProbe; fi
    exit 0
fi

if [[ ${1:-} == --module-lookup ]]; then
    release=11 compare_probe ModuleClassLookupProbe
    release=11 compare_probe ModuleLoaderProbe
    exit 0
fi

if [[ ${1:-} == --loader-names ]]; then
    release=8 compare_probe LoaderNamesProbe
    release=8 compare_probe ClassForNameProbe
    release=8 compare_probe ClassLoaderLockProbe
    exit 0
fi

if [[ ${1:-} == --loader-delegation ]]; then
    release=8 compare_probe LoaderDelegationProbe
    release=8 compare_probe LoaderTraceProbe
    exit 0
fi

if [[ ${1:-} == --initialization-traces ]]; then
    release=8 compare_probe InitializationTraceProbe
    if (( version >= 11 )); then release=11 compare_probe PlatformFrameProbe; fi
    exit 0
fi

if [[ ${1:-} == --condition-waits ]]; then
    release=8 compare_probe ConditionWaitProbe
    exit 0
fi

if [[ ${1:-} == --virtual-waits ]]; then
    if (( version >= 21 )); then
        release=21 compare_probe VirtualWaitProbe
    fi
    exit 0
fi

if [[ ${1:-} == --initialization-wait ]]; then
    release=8 compare_probe ClassInitializationThreadsProbe
    release=8 compare_probe InitializationCycleProbe
    if (( version >= 21 )); then
        release=21 compare_probe VirtualInitializationWaitProbe
    fi
    release=8 compare_probe ThreadInfoProbe
    exit 0
fi

if [[ ${1:-} == --thread-text ]]; then
    release=8 compare_probe ThreadTextProbe
    if (( version >= 21 )); then
        release=21 compare_probe VirtualInitializationProbe
    fi
    exit 0
fi

if [[ ${1:-} == --initialization-reentry ]]; then
    release=8 compare_probe InitializationReentryProbe
    exit 0
fi

if [[ ${1:-} == --initialization-failure ]]; then
    release=8
    compare_probe InitializationFailureProbe
    compare_probe InitializationReentryProbe
    compare_probe WrapperCauseProbe
    compare_probe ThrowableMutationProbe
    compare_probe ThrowablePrintProbe
    compare_probe PrintStreamMonitorProbe
    compare_probe ThrowableCauseProbe
    if (( version >= 11 )); then
        release=11
        compare_probe InterfaceInitializationProbe
    fi
    exit 0
fi

if [[ ${1:-} == --versioned-class-resource ]]; then
    release=8
    compare_probe VersionedClassResourceProbe
    exit 0
fi

if [[ ${1:-} == --directory-resources ]]; then
    release=8
    compare_probe DirectoryResourceProbe
    multi_release=true compare_probe DirectoryResourceProbe
    exit 0
fi

if [[ ${1:-} == --meta-annotations ]]; then
    release=8
    compare_probe MetaAnnotationProbe
    exit 0
fi

if [[ ${1:-} == --constable ]]; then
    release=8
    compare_probe ConstableReleaseProbe
    exit 0
fi

if [[ ${1:-} == --edit-descriptors ]]; then
    release="$version" compare_probe EditDescriptorsProbe
    if (( version >= 21 )); then
        release="$version" compare_probe DescriptorListProbe
    fi
    exit 0
fi

if [[ ${1:-} == --type-descriptor ]]; then
    release="$version" compare_probe TypeDescriptorProbe
    exit 0
fi

if [[ ${1:-} == --linked-queue-serialization ]]; then
    release="$version" compare_probe LinkedQueueSerializationProbe
    release="$version" compare_probe PriorityBlockingQueueStreamProbe
    release="$version" compare_probe SynchronousQueueStreamProbe
    release="$version" compare_probe SemaphoreStreamProbe
    release="$version" compare_probe AtomicStreamProbe
    release="$version" compare_probe SkipListStreamProbe
    release="$version" compare_probe TreeMapRangeStreamProbe
    release="$version" compare_probe ArrayBlockingQueueStreamProbe
    release="$version" compare_probe SynchronizedListStreamProbe
    release="$version" compare_probe StampedLockStreamProbe
    if (( version >= 25 )); then release="$version" compare_probe ReadWriteLockStreamProbe; fi
    release="$version" compare_probe CopyOnWriteViewsProbe
    release="$version" compare_probe LinkedQueueIteratorProbe
    exit 0
fi

if [[ ${1:-} == --cross-image-completion ]]; then
    release="$version" compare_probe CrossImageCompletionProbe CompletionInitializer complete
    release="$version" compare_probe CrossImageAsyncProbe AsyncInitializer async
    if (( version >= 25 )); then
        release="$version" compare_probe ScheduledDelayLimitProbe
        release="$version" compare_probe FutureFailureMessageProbe
    fi
    exit 0
fi

if [[ ${1:-} == --cross-image-descriptors ]]; then
    release="$version" compare_probe CrossImageDescriptorsProbe DescriptorInitializer hidden
    exit 0
fi

if [[ ${1:-} == --method-type-descriptor ]]; then
    release="$version" compare_probe MethodTypeDescriptorProbe MethodTypeDescriptorPayload MethodTypeDescriptorPayload
    exit 0
fi

if [[ ${1:-} == --method-type-factory ]]; then
    release=25 compare_probe MethodTypeFactoryProbe MethodTypeLoaderPayload MethodTypeLoaderPayload
    exit 0
fi

if [[ ${1:-} == --constant-descs ]]; then
    release="$version" compare_probe ConstantDescsProbe
    release="$version" compare_probe ConstantBootstrapFieldsProbe
    release="$version" compare_probe ConstantBootstrapResolveProbe
    if (( version >= 21 )); then
        release="$version" compare_probe ConstantDescs21Probe
    fi
    exit 0
fi

if [[ ${1:-} == --constant-values ]]; then
    release="$version" compare_probe ConstantValuesProbe
    exit 0
fi

if [[ ${1:-} == --resolve-descriptors ]]; then
    release="$version" compare_probe ResolveDescriptorsProbe DescriptorHidden hidden
    exit 0
fi

if [[ ${1:-} == --symbolic-descriptors ]]; then
    release=17
    compare_probe SymbolicDescriptorProbe
    exit 0
fi

if [[ ${1:-} == --class-elements ]]; then
    release=25
    compare_probe ClassElementsProbe 'ClassElementsProbe$Sample' sample
    compare_probe ClassAnnotationsProbe 'ClassAnnotationsProbe$Sample' annotated 'ClassAnnotationsProbe$Defaults' defaults
    compare_probe ClassFileApiProbe
    exit 0
fi

if [[ ${1:-} == --files-lines ]]; then
    mkdir -p "$work/classes/META-INF/services" "$work/tree"
    printf '%s\n' 'CustomReaderProbe$Provider' >"$work/classes/META-INF/services/java.nio.charset.spi.CharsetProvider"
    printf 'a\r\nb\n\rc\r日本😀\n' >"$work/tree/first.txt"
    printf '\305\344\nnext' >"$work/tree/latin"
    printf '\0A\0B\0\r\0\n\0C\0\n' >"$work/tree/pairs"
    printf '\0X\0' >"$work/tree/broken"
    touch "$work/tree/empty"
    javac --release 8 -d "$work/classes" tests/fixtures/{FilesLines,FilesList,CustomReader,FilesLinesClose,FileSystems}Probe.java
    for main in FilesLinesCloseProbe FilesLinesProbe FilesListProbe; do
        jar cfe "$work/app.jar" "$main" -C "$work/classes" .
        "$reference_java" -Dfile.encoding=UTF-8 -jar "$work/app.jar" "$work/tree" >"$work/reference"
        "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        "$cli" run --allow-dir "$work/tree::/tree" "$work/app.wasm" -- /tree >"$work/actual"
        diff -u "$work/reference" "$work/actual"
        echo "PASS $main (Java $version)"
    done
    exit 0
fi

if [[ ${1:-} == --walk-file-tree ]]; then
    mkdir -p "$work/classes" "$work/data/root/sub" "$work/data/cycle" "$work/data/siblings"
    touch "$work/data/root/sub/item" "$work/data/siblings/one" "$work/data/siblings/two"
    ln -s . "$work/data/cycle/loop"
    javac --release 8 -d "$work/classes" tests/fixtures/WalkFileTreeProbe.java
    jar cfe "$work/app.jar" WalkFileTreeProbe -C "$work/classes" .
    "$reference_java" -jar "$work/app.jar" "$work/data/root" >"$work/reference"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run --allow-dir "$work/data::/data" "$work/app.wasm" -- /data/root >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS WalkFileTreeProbe (Java $version)"
    exit 0
fi

if [[ ${1:-} == --files-walk ]]; then
    mkdir -p "$work/classes" "$work/tree/branch/sub" "$work/tree/cycle"
    touch "$work/tree/plain" "$work/tree/branch/sub/leaf"
    ln -s branch "$work/tree/alias"
    ln -s missing "$work/tree/broken"
    ln -s . "$work/tree/cycle/loop"
    javac --release 8 -d "$work/classes" tests/fixtures/Files{Walk,Find}Probe.java
    for main in FilesWalkProbe FilesFindProbe; do
        jar cfe "$work/app.jar" "$main" -C "$work/classes" .
        "$reference_java" -jar "$work/app.jar" "$work/tree" >"$work/reference"
        "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        "$cli" run --allow-dir "$work::/" "$work/app.wasm" -- /tree >"$work/actual"
        diff -u "$work/reference" "$work/actual"
        echo "PASS $main (Java $version)"
    done
    exit 0
fi

if [[ ${1:-} == --locale-ranges ]]; then
    release=8
    compare_probe LocaleRangeProbe
    compare_probe LocaleMatchingProbe
    compare_probe LocaleEquivalentProbe
    exit 0
fi

if [[ ${1:-} == --locale-iso ]]; then
    release=8
    compare_probe LocaleIsoProbe
    if (( version >= 11 )); then
        release=11
        compare_probe LocaleIsoCountriesProbe
    fi
    exit 0
fi

if [[ ${1:-} == --locale-builder ]]; then
    release=8
    compare_probe LocaleBuilderProbe
    exit 0
fi

if [[ ${1:-} == --locale-case-fold ]]; then
    release=8
    compare_probe LocaleErrorProbe
    if (( version >= 21 )); then
        release=21
        compare_probe LocaleCaseFoldProbe
    fi
    exit 0
fi

if [[ ${1:-} == --locale-extensions ]]; then
    release=8
    compare_probe LocaleExtensionProbe
    exit 0
fi

if [[ ${1:-} == --message-format ]]; then
    release=8
    compare_probe MessageFormatProbe
    compare_probe MessageSlotsProbe
    compare_probe MessageChoiceProbe
    compare_probe MessageAttributeProbe
    compare_probe MessageCustomAttributeProbe
    compare_probe MessageDateProbe
    if (( version >= 25 )); then
        compare_probe MessageCompactProbe
        release=25 compare_probe MessageTemporalProbe
        release=25 compare_probe MessageListProbe
        release=25 compare_probe MessageAdapterProbe
    fi
    if (( version >= 17 )); then
        release=17 compare_probe CompactNumberProbe
        release=17 compare_probe CompactPatternProbe
    fi
    exit 0
fi

if [[ ${1:-} == --break-iterator ]]; then
    release=8
    compare_probe BreakIteratorProbe
    exit 0
fi

if [[ ${1:-} == --available-locales ]]; then
    release=8
    compare_probe AvailableLocalesProbe
    exit 0
fi

if [[ ${1:-} == --proxy-private ]]; then
    release=8
    compare_probe ProxyPrivateMembersProbe
    exit 0
fi

if [[ ${1:-} == --instrumentation-proxy ]]; then
    release=8
    compare_probe InstrumentationProxyProbe
    exit 0
fi

if [[ ${1:-} == --instrumentation ]]; then
    release=8
    compare_probe InstrumentationProbe
    exit 0
fi

if [[ ${1:-} == --optional-streams ]]; then
    release=11 compare_probe PrimitiveOptionalStreamProbe
    exit 0
fi

if [[ ${1:-} == --buffer-alignment ]]; then
    release=8 compare_probe BitSetLongBufferProbe
    if (( version >= 11 )); then
        release=11 compare_probe BufferAlignmentProbe
    fi
    exit 0
fi

if [[ ${1:-} == --foreign-linker ]]; then
    release=25 compare_probe ForeignLinkerProbe
    exit 0
fi

if [[ ${1:-} == --processing ]]; then
    release=21 compare_probe ProcessingProbe
    exit 0
fi

if [[ ${1:-} == --zone-rule ]]; then
    release=8 compare_probe ZoneRuleProbe
    exit 0
fi

if [[ ${1:-} == --instant-formatter ]]; then
    release=8 compare_probe InstantFormatterProbe
    exit 0
fi

if [[ ${1:-} == --decimal-style ]]; then
    release=8 compare_probe DecimalStyleProbe
    exit 0
fi

if [[ ${1:-} == --sign-style ]]; then
    release=8 compare_probe SignStyleProbe
    release=8 compare_probe FormatToProbe
    exit 0
fi

if [[ ${1:-} == --iso-fields ]]; then
    release=8 compare_probe IsoFieldsProbe
    release=8 compare_probe IsoFieldFormatterProbe
    exit 0
fi

if [[ ${1:-} == --temporal-fields ]]; then
    release=8 compare_probe JulianFieldProbe
    release=8 compare_probe TemporalOperatorProbe
    exit 0
fi

if [[ ${1:-} == --calendar-enums ]]; then
    release=8 compare_probe CalendarEnumProbe
    release=8 compare_probe OffsetBoundsProbe
    exit 0
fi

if [[ ${1:-} == --available-streams ]]; then
    release=8 compare_probe TimeZoneIdsProbe
    if (( version >= 21 )); then release=21 compare_probe LocaleStreamProbe; fi
    if (( version >= 25 )); then release=25 compare_probe AvailableStreamsProbe; fi
    exit 0
fi

if [[ ${1:-} == --primitive-sources ]]; then
    release=8 compare_probe IntSourcesProbe
    if (( version >= 11 )); then
        release=11 compare_probe PrimitiveOptionalStreamProbe
    fi
    exit 0
fi

if [[ ${1:-} == --stream-extremes ]]; then
    release=8 compare_probe StreamExtremesProbe
    exit 0
fi

if [[ ${1:-} == --gatherer-concurrent ]]; then
    release=25 compare_probe GathererConcurrentProbe
    exit 0
fi

if [[ ${1:-} == --gatherer ]]; then
    release=25 compare_probe GathererProbe
    release=25 compare_probe GathererCompositionProbe
    exit 0
fi

if [[ ${1:-} == --string-offset ]]; then
    release=8 compare_probe StringOffsetProbe
    exit 0
fi

if [[ ${1:-} == --string-text ]]; then
    release=8 compare_probe StringOffsetProbe
    if (( version >= 11 )); then
        release=11 compare_probe StringLinesProbe
        release=11 compare_probe StringLineTraversalProbe
    fi
    if (( version >= 17 )); then
        release=17 compare_probe StringTextProbe
    fi
    exit 0
fi

if [[ ${1:-} == --string-strip ]]; then
    compare_probe StringStripProbe
    exit 0
fi

if [[ ${1:-} == --unreflect ]]; then
    release=8 compare_probe UnreflectProbe
    if (( version >= 11 )); then
        release=11 compare_probe UnreflectVarHandleProbe
    fi
    exit 0
fi

if [[ ${1:-} == --array-handle ]]; then
    release=8 compare_probe ArrayHandleProbe
    if (( version >= 11 )); then
        release=11 compare_probe ArrayHandlePositionProbe
    fi
    exit 0
fi

if [[ ${1:-} == --print-writer ]]; then
    release=8 compare_probe PrintWriterProbe
    release=8 compare_probe PrintWriterIdentityProbe
    release=8 compare_probe PrintWriterFormatProbe
    exit 0
fi

if [[ ${1:-} == --print-files ]]; then
    main=PrintFileProbe
    sources=(tests/fixtures/{CustomCoder,PrintFile}Probe.java)
    release=8
    if (( version >= 11 )); then
        main=PrintCharsetProbe
        sources+=(tests/fixtures/PrintCharsetProbe.java)
        release=11
    fi
    mkdir -p "$work/classes/META-INF/services" "$work/java" "$work/wasm"
    printf '%s\n' 'CustomCoderProbe$Provider' >"$work/classes/META-INF/services/java.nio.charset.spi.CharsetProvider"
    javac --release "$release" -d "$work/classes" "${sources[@]}"
    jar cfe "$work/app.jar" "$main" -C "$work/classes" .
    "$reference_java" -Dfile.encoding=UTF-8 -jar "$work/app.jar" "$work/java/out" >"$work/reference"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run --allow-dir "$work/wasm::/" "$work/app.wasm" -- /out >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    cmp "$work/java/out" "$work/wasm/out"
    echo "PASS $main (Java $version, file and stream output)"
    exit 0
fi

if [[ ${1:-} == --custom-writer ]]; then
    release=8 compare_probe CustomWriterProbe
    exit 0
fi

if [[ ${1:-} == --input-reader ]]; then
    release=8 compare_probe CustomReaderProbe
    release=8 compare_probe InputStreamReaderProbe
    exit 0
fi

if [[ ${1:-} == --charset-coders ]]; then
    release=8 compare_probe CharsetEncoderProbe
    release=8 compare_probe CharsetDecoderProbe
    release=8 compare_probe IncrementalCharsetDecoderProbe
    exit 0
fi

if [[ ${1:-} == --sax-api ]]; then
    for probe in SaxLegacyProbe SaxExtensionProbe SaxHelpersProbe SaxFilterProbe SaxExternalEntityProbe SaxAttributeTypesProbe SaxNamespaceDefaultsProbe SaxEntityEventsProbe SaxNestedEntityProbe SaxEntityLocationProbe; do
        release=8 compare_probe "$probe"
    done
    exit 0
fi

if [[ ${1:-} == --dom-api ]]; then
    for probe in DomLevel3Probe DomDtdProbe DomLoadSaveProbe DomRangeEditProbe; do
        release=8 compare_probe "$probe"
    done
    exit 0
fi

if [[ ${1:-} == --builder-replace ]]; then
    release=8 compare_probe BuilderReplaceProbe
    release=8 compare_probe StringBuilderDeleteProbe
    exit 0
fi

if [[ ${1:-} == --url-header-map ]]; then
    release=8 compare_probe UrlHeaderMapProbe
    exit 0
fi

if [[ ${1:-} == --url-properties ]]; then
    release=8 compare_probe UrlPropertiesProbe
    exit 0
fi

if [[ ${1:-} == --simple-zone ]]; then
    release=8 compare_probe SimpleTimeZoneProbe
    exit 0
fi

if [[ ${1:-} == --util-descriptions ]]; then
    release=8 compare_probe UtilDescriptionsProbe
    exit 0
fi

if [[ ${1:-} == --calendar-protected ]]; then
    release=8 compare_probe CalendarProtectedProbe
    exit 0
fi

if [[ ${1:-} == --calendar-display ]]; then
    release=8 compare_probe CalendarDisplayProbe
    exit 0
fi

if [[ ${1:-} == --locale-display ]]; then
    release=8 compare_probe LocaleQualifiersProbe
    release=8 compare_probe LocaleDisplayNamesProbe
    exit 0
fi

if [[ ${1:-} == --zone-names ]]; then
    release=8 compare_probe ZoneNameProbe
    if (( version >= 25 )); then
        release=8 compare_probe ZoneTextLabelsProbe
    fi
    exit 0
fi

if [[ ${1:-} == --zone-display ]]; then
    release=8 compare_probe TimeZoneDisplayProbe
    exit 0
fi

if [[ ${1:-} == --abstract-split ]]; then
    release=8 compare_probe AbstractSplitProbe
    release=8 compare_probe PrimitiveAbstractSplitProbe
    exit 0
fi

if [[ ${1:-} == --sequence-streams ]]; then
    release=8 compare_probe IntStreamUnicodeProbe
    exit 0
fi

if [[ ${1:-} == --xml-streams ]]; then
    release=8 compare_probe SaxStreamingProbe
    release=8 compare_probe StaxStreamProbe
    release=8 compare_probe StaxMetadataProbe
    release=8 compare_probe QNameValueOfProbe
    release=8 compare_probe PropertiesXmlStreamProbe
    exit 0
fi

if [[ ${1:-} == --utf32 ]]; then
    release=8 compare_probe Utf32Probe
    release=8 compare_probe Utf32XmlProbe
    if (( version >= 25 )); then
        release=25 compare_probe Utf32ConstantsProbe
    fi
    exit 0
fi

if [[ ${1:-} == --charset-conversion ]]; then
    release=8 compare_probe CharsetConversionProbe
    release=8 compare_probe CharsetBoundaryProbe
    release=8 compare_probe CharsetStreamSweep
    exit 0
fi

if [[ ${1:-} == --charset-id ]]; then
    release=8 compare_probe CharsetIdProbe
    release=8 compare_probe ConstantDecodingProbe
    exit 0
fi

if [[ ${1:-} == --charset-strings ]]; then
    release=8 compare_probe CharsetStringProbe
    release=8 compare_probe CharsetBulkUtf8Probe
    release=8 compare_probe ConstantEncodingProbe
    if (( version >= 11 )); then
        release=11 compare_probe CharsetOutputProbe
    fi
    exit 0
fi

if [[ ${1:-} == --custom-coder ]]; then
    release=8 compare_probe CustomCoderProbe
    exit 0
fi

if [[ ${1:-} == --charset-provider ]]; then
    release=8 compare_probe CharsetProviderProbe
    dir="$work/CharsetProviderProbe"
    mkdir "$dir/provider"
    mv "$dir/classes/META-INF" "$dir/classes/CharsetProviderProbe"{\$First,\$Second}.class "$dir/provider/"
    jar cf "$dir/provider.jar" -C "$dir/provider" .
    printf 'Class-Path: provider.jar\n' >"$dir/manifest"
    jar cefm CharsetProviderProbe "$dir/app.jar" "$dir/manifest" -C "$dir/classes" .
    "$reference_java" -Dfile.encoding=UTF-8 -jar "$dir/app.jar" >"$dir/reference"
    "$cli" compile --java-version "$version" "$dir/app.jar" -o "$dir/app.wasm"
    mv "$dir/provider.jar" "$dir/provider.removed"
    "$cli" run "$dir/app.wasm" -- >"$dir/actual"
    diff -u "$dir/reference" "$dir/actual"
    echo "PASS CharsetProviderProbe (Java $version, manifest dependency)"
    if (( version >= 11 )); then
        mkdir "$dir/src"
        { echo 'package charsetprobe;'; cat tests/fixtures/CharsetProviderProbe.java; } >"$dir/src/CharsetProviderProbe.java"
        cat >"$dir/src/module-info.java" <<'MODULE'
module charset.probe {
    provides java.nio.charset.spi.CharsetProvider with
        charsetprobe.CharsetProviderProbe.First, charsetprobe.CharsetProviderProbe.Second;
}
MODULE
        javac --release 11 -d "$dir/module" "$dir/src/"*.java
        jar --create --file "$dir/module.jar" --main-class charsetprobe.CharsetProviderProbe -C "$dir/module" .
        "$reference_java" -Dfile.encoding=UTF-8 --module-path "$dir/module.jar" -m charset.probe >"$dir/reference"
        "$cli" compile --java-version "$version" --module-path "" "$dir/module.jar" -o "$dir/module.wasm"
        "$cli" run "$dir/module.wasm" -- >"$dir/actual"
        diff -u "$dir/reference" "$dir/actual"
        echo "PASS CharsetProviderProbe (Java $version, named module)"
    fi
    exit 0
fi

if [[ ${1:-} == --gb18030 ]]; then
    release=8 compare_probe Gb18030Probe
    exit 0
fi

if [[ ${1:-} == --charset-bom ]]; then
    release=8 compare_probe CharsetBomProbe
    exit 0
fi

if [[ ${1:-} == --charset-host ]]; then
    release=8 compare_probe HostCharsetProbe
    exit 0
fi

if [[ ${1:-} == --jis0213 ]]; then
    release=8 compare_probe Jis0213Probe
    exit 0
fi

if [[ ${1:-} == --iscii ]]; then
    release=8 compare_probe IsciiProbe
    exit 0
fi

if [[ ${1:-} == --iso2022 ]]; then
    release=8 compare_probe Iso2022Probe
    exit 0
fi

if [[ ${1:-} == --charset-tables ]]; then
    release=8 compare_probe JisAutoDetectProbe
    release=8 compare_probe Iso2022CnProbe
    release=8 compare_probe TaiwanCharsetProbe
    release=8 compare_probe Iso2022Probe
    release=8 compare_probe IsciiProbe
    release=8 compare_probe Jis0213Probe
    release=8 compare_probe HostCharsetProbe
    release=8 compare_probe CharsetBomProbe
    release=8 compare_probe Gb18030Probe
    release=8 compare_probe SingleByteProbe
    release=8 compare_probe DoubleByteProbe
    exit 0
fi

if [[ ${1:-} == --double-byte ]]; then
    release=8 compare_probe DoubleByteProbe
    exit 0
fi

if [[ ${1:-} == --charset-containment ]]; then
    release=8 compare_probe CharsetContainmentProbe
    exit 0
fi

if [[ ${1:-} == --charset-registry ]]; then
    release=8 compare_probe UnmodifiableSortedMapProbe
    release=8 compare_probe CharsetRegistryProbe
    release=8 compare_probe CharsetInventoryProbe
    release=8 compare_probe CharsetAliasesProbe
    release=8 compare_probe SingleByteProbe
    exit 0
fi

if [[ ${1:-} == --standard-io ]]; then
    release=8 compare_probe CharsetLookupProbe
    if (( version >= 21 )); then
        release=18 compare_probe CharsetFallbackProbe
    fi
    if (( version >= 25 )); then
        javac --release 25 -d "$work/classes" tests/fixtures/StandardIoProbe.java
        jar cfe "$work/app.jar" StandardIoProbe -C "$work/classes" .
        "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        python3 -c 'import sys; sys.stdout.buffer.write(("一" * 8191 + "\r\n\n🍃\rlast").encode())' >"$work/input"
        for mode in error latin stdin; do
            args=()
            if [[ $mode != error ]]; then args=("$mode"); fi
            "$reference_java" -jar "$work/app.jar" "${args[@]}" <"$work/input" >"$work/reference"
            "$cli" run "$work/app.wasm" -- "${args[@]}" <"$work/input" >"$work/actual"
            diff -u "$work/reference" "$work/actual"
            echo "PASS StandardIoProbe ($mode, Java $version)"
        done
    fi
    exit 0
fi

if [[ ${1:-} == --linked-set-sequence ]]; then
    release=21 compare_probe LinkedHashSetSequenceProbe
    exit 0
fi

if [[ ${1:-} == --collection-signatures ]]; then
    release=8 compare_probe CollectionSignatureProbe
    exit 0
fi

if [[ ${1:-} == --http-byte-upload ]]; then
    release=11 compare_probe HttpByteUploadProbe
    exit 0
fi

if [[ ${1:-} == --sorted-minimum ]]; then
    release=8 compare_probe SortedMinimumProbe
    exit 0
fi

if [[ ${1:-} == --literal-hash ]]; then
    release=8 compare_probe LiteralHashProbe
    release=8 compare_probe LiteralHashInternProbe
    exit 0
fi

if [[ ${1:-} == --archive-basics ]]; then
    release=8 compare_probe BasicArchiveProbe
    release=8 compare_probe FloatingRemainderProbe
    exit 0
fi

if [[ ${1:-} == --print-packets ]]; then
    release=8 compare_probe PrintPacketsProbe
    exit 0
fi

if [[ ${1:-} == --repeated-work ]]; then
    release=8 compare_probe RepeatedWorkProbe
    exit 0
fi

if [[ ${1:-} == --loop-field ]]; then
    release=8 compare_probe LoopFieldProbe
    exit 0
fi

if [[ ${1:-} == --catch-edges ]]; then
    release=8 compare_probe CatchEdgesProbe
    release=8 compare_probe CatchTypesProbe
    exit 0
fi

if [[ ${1:-} == --internal-signature ]]; then
    release=8 compare_probe InternalSignatureProbe
    exit 0
fi

if [[ ${1:-} == --array-update ]]; then
    release=8 compare_probe ArrayLoopProbe
    release=8 compare_probe ArrayDimensionsProbe
    release=8 compare_probe ScalarArrayProbe
    release=8 compare_probe IndexedHelperProbe
    release=8 compare_probe ArrayStoreProofProbe
    release=8 compare_probe ArrayHelperReflectionProbe
    release=8 compare_probe ArrayUpdateProbe
    exit 0
fi

if [[ ${1:-} == --local-slots ]]; then
    release=8 compare_probe LocalSlotsProbe
    release=8 compare_probe ScalarPairProbe
    exit 0
fi

if [[ ${1:-} == --http-line-separator ]]; then
    release=11 compare_probe HttpLineSeparatorProbe
    exit 0
fi

if [[ ${1:-} == --http-byte-publisher ]]; then
    release=11 compare_probe HttpBytePublisherProbe
    exit 0
fi

if [[ ${1:-} == --http-api ]]; then
    if (( version < 11 )); then
        release=8 compare_probe HttpApiAvailabilityProbe
    else
        release=11 compare_probe HttpApiProbe
    fi
    exit 0
fi

if [[ ${1:-} == --websocket-tls ]]; then
    release=11 probe_tls=true compare_probe WebSocketFramesProbe
    exit 0
fi

if [[ ${1:-} == --websocket-frames ]]; then
    release=11 compare_probe WebSocketFramesProbe
    exit 0
fi

if [[ ${1:-} == --websocket-opening ]]; then
    release=11 compare_probe WebSocketValidationProbe
    release=11 compare_probe WebSocketTargetProbe
    exit 0
fi

if [[ ${1:-} == --uri-escapes ]]; then
    release=8 compare_probe UriEscapeProbe
    exit 0
fi

if [[ ${1:-} == --uri-authority ]]; then
    release=8 compare_probe UriAuthorityProbe
    release=8 compare_probe UriServerPartsProbe
    exit 0
fi

if [[ ${1:-} == --uri-ordering ]]; then
    release=8 compare_probe UriOrderingProbe
    release=8 compare_probe UriResolutionProbe
    exit 0
fi

if [[ ${1:-} == --http-route-pool ]]; then
    release=11 probe_tls=true compare_probe HttpRoutePoolProbe
    exit 0
fi

if [[ ${1:-} == --http-keep-alive ]]; then
    release=11 compare_probe HttpKeepAliveProbe
    exit 0
fi

if [[ ${1:-} == --http-target ]]; then
    release=11 compare_probe HttpTargetProbe
    exit 0
fi

if [[ ${1:-} == --http-redirect-framing ]]; then
    release=11 compare_probe HttpRedirectFramingProbe
    exit 0
fi

if [[ ${1:-} == --http-response-history ]]; then
    release=11 compare_probe HttpResponseHistoryProbe
    exit 0
fi

if [[ ${1:-} == --http-port ]]; then
    release=11 compare_probe HttpPortProbe
    exit 0
fi

if [[ ${1:-} == --final-override ]]; then
    release=8 compare_probe FinalOverrideProbe
    exit 0
fi

if [[ ${1:-} == --url-redirect-limit ]]; then
    release=8 compare_probe UrlRedirectLimitProbe
    exit 0
fi

if [[ ${1:-} == --url-redirect-address ]]; then
    release=8 compare_probe UrlRedirectAddressProbe
    exit 0
fi

if [[ ${1:-} == --http-redirect-target ]]; then
    release=8 compare_probe UrlRedirectTargetProbe
    if (( version >= 11 )); then release=11 compare_probe HttpRedirectTargetProbe; fi
    exit 0
fi

if [[ ${1:-} == --http-redirect-failure ]]; then
    release=11 compare_probe HttpRedirectFailureProbe
    exit 0
fi

if [[ ${1:-} == --http-method-wire ]]; then
    release=11 compare_probe HttpMethodWireProbe
    exit 0
fi

if [[ ${1:-} == --http-method ]]; then
    release=11 compare_probe HttpRequestMethodProbe
    if (( version >= 18 )); then release=18 compare_probe HttpHeadProbe; fi
    release=11 compare_probe HttpRequestSubclassProbe
    exit 0
fi

if [[ ${1:-} == --handle-exception ]]; then
    release=8 compare_probe HandleExceptionProbe
    if (( version >= 11 )); then
        release=11 compare_probe HandleFinallyProbe
        release=11 compare_probe HandleCleanupOnlyProbe
    fi
    exit 0
fi

if [[ ${1:-} == --handle-combination ]]; then
    release=8 compare_probe HandleCombinationProbe
    if (( version >= 11 )); then
        release=11 compare_probe FoldPositionProbe
    fi
    exit 0
fi

if [[ ${1:-} == --handle-routing ]]; then
    release=8 compare_probe HandleRoutingProbe
    release=8 compare_probe ReflectiveHandleFactoryProbe
    exit 0
fi

if [[ ${1:-} == --general-loop ]]; then
    if (( version >= 11 )); then release=11 compare_probe GeneralLoopProbe; fi
    exit 0
fi

if [[ ${1:-} == --handle-loops ]]; then
    if (( version >= 11 )); then
        release=11 compare_probe WhileLoopProbe
        release=11 compare_probe CountedLoopProbe
        release=11 compare_probe IteratedLoopProbe
        release=11 compare_probe GeneralLoopProbe
    fi
    exit 0
fi

if [[ ${1:-} == --drop-arguments ]]; then
    release=8 compare_probe DropArgumentsProbe
    if (( version >= 11 )); then release=11 compare_probe DropArgumentsToMatchProbe; fi
    if (( version >= 17 )); then release=17 compare_probe DropReturnProbe; fi
    exit 0
fi

if [[ ${1:-} == --explicit-cast ]]; then
    release=8 compare_probe ExplicitCastHandleProbe
    exit 0
fi

if [[ ${1:-} == --as-type ]]; then
    release=8 compare_probe AsTypeProbe
    exit 0
fi

if [[ ${1:-} == --bind-handle ]]; then
    release=8 compare_probe BindHandleProbe
    exit 0
fi

if [[ ${1:-} == --posix-view ]]; then
    mkdir -p "$work/etc" "$work/data"
    printf '%s:x:%s:%s::/:/bin/sh\n' "$(id -un)" "$(id -u)" "$(id -g)" >"$work/etc/passwd"
    printf '%s:x:%s:\n' "$(id -gn)" "$(id -g)" >"$work/etc/group"
    printf 'test' >"$work/data/file"
    ln -s file "$work/data/link"
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/PosixViewProbe.java
    jar cfe "$work/app.jar" PosixViewProbe -C "$work/classes" .
    chmod 750 "$work/data/file"
    "$reference_java" -jar "$work/app.jar" "$work/data" >"$work/reference"
    chmod 750 "$work/data/file"
    touch "$work/data/file"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run --allow-dir "$work/data::/data" --allow-dir "$work/etc::/etc" "$work/app.wasm" -- /data >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    test "$(stat -c %a "$work/data/file")" = 640
    echo "PASS PosixViewProbe (Java $version)"
    javac --release 8 -Xlint:-options -d "$work/custom" tests/fixtures/{CustomPosix,FileSystems,FilesLinesClose}Probe.java
    jar cfe "$work/custom.jar" CustomPosixProbe -C "$work/custom" .
    "$reference_java" -jar "$work/custom.jar" >"$work/reference"
    "$cli" run --java-version "$version" "$work/custom.jar" -- >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS CustomPosixProbe (Java $version)"
    exit 0
fi

if [[ ${1:-} == --file-owner ]]; then
    mkdir -p "$work/data" "$work/etc"
    touch "$work/data/file"
    ln -s missing "$work/data/dangling"
    printf '%s:x:%s:%s::/:/bin/sh\n' "$(id -un)" "$(id -u)" "$(id -g)" >"$work/etc/passwd"
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/FileOwnerProbe.java
    jar cfe "$work/app.jar" FileOwnerProbe -C "$work/classes" .
    "$reference_java" -jar "$work/app.jar" "$work/data" >"$work/reference"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run --allow-dir "$work/data::/data" --allow-dir "$work/etc::/etc" "$work/app.wasm" -- /data >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    "$cli" run --allow-dir "$work/data::/data" "$work/app.wasm" -- /data numeric >"$work/actual"
    printf 'true\n' >"$work/expected"
    diff -u "$work/expected" "$work/actual"
    echo "PASS FileOwnerProbe (Java $version)"
    javac --release 8 -Xlint:-options -d "$work/custom" tests/fixtures/{CustomOwner,FileSystems,FilesLinesClose}Probe.java
    jar cfe "$work/custom.jar" CustomOwnerProbe -C "$work/custom" .
    "$reference_java" -jar "$work/custom.jar" >"$work/reference"
    "$cli" run --java-version "$version" "$work/custom.jar" -- >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS CustomOwnerProbe (Java $version)"
    exit 0
fi

if [[ ${1:-} == --principal-lookup ]]; then
    mkdir -p "$work/etc"
    printf 'root:x:0:0:root:/root:/bin/sh\n' >"$work/etc/passwd"
    printf 'root:x:0:\n' >"$work/etc/group"
    javac --release 8 -Xlint:-options -d "$work/classes" tests/fixtures/PrincipalLookupProbe.java
    jar cfe "$work/app.jar" PrincipalLookupProbe -C "$work/classes" .
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    args=()
    # Some JDK 8 installations report an NSS I/O error for unknown groups.
    if (( version == 8 )); then args=(group-io); fi
    for property in '' userInfo; do
        opts=()
        if [[ -n $property ]]; then opts=("-Djdk.includeInExceptions=$property"); fi
        "$reference_java" "${opts[@]}" -jar "$work/app.jar" "${args[@]}" >"$work/reference"
        "$cli" run "${opts[@]}" --allow-dir "$work/etc::/etc" "$work/app.wasm" -- "${args[@]}" >"$work/actual"
        diff -u "$work/reference" "$work/actual"
    done
    "$cli" run "$work/app.wasm" -- isolated >"$work/actual"
    printf 'true\n123\n' >"$work/expected"
    diff -u "$work/expected" "$work/actual"
    echo "PASS PrincipalLookupProbe (Java $version)"
    exit 0
fi

if [[ ${1:-} == --special-pages ]]; then
    release=8 compare_probe SpecialPagesProbe
    exit 0
fi

if [[ ${1:-} == --find-special ]]; then
    release=8 compare_probe FindSpecialProbe
    exit 0
fi

if [[ ${1:-} == --platform-constants ]]; then
    release=8 compare_probe PlatformConstantsProbe
    exit 0
fi

if [[ ${1:-} == --field-handle ]]; then
    release=8 compare_probe FieldHandleProbe
    exit 0
fi

if [[ ${1:-} == --array-accessors ]]; then
    release=8 compare_probe ArrayAccessorProbe
    if (( version >= 11 )); then
        release=11 compare_probe ArrayConstructionHandleProbe
    fi
    exit 0
fi

if [[ ${1:-} == --buffer-var-handle ]]; then
    mkdir -p "$work/data"
    javac --release 11 -d "$work/classes" tests/fixtures/ByteBufferVarHandleProbe.java
    jar cfe "$work/app.jar" ByteBufferVarHandleProbe -C "$work/classes" .
    "$reference_java" -jar "$work/app.jar" "$work/reference.bin" >"$work/reference"
    "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    "$cli" run --allow-dir "$work/data::/data" "$work/app.wasm" -- /data/buffer.bin >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    cmp "$work/reference.bin" "$work/data/buffer.bin"
    echo "PASS ByteBufferVarHandleProbe (Java $version)"
    exit 0
fi

if [[ ${1:-} == --var-handle-modes ]]; then
    release=11 compare_probe VarHandleModeProbe
    exit 0
fi

if [[ ${1:-} == --var-handle-update ]]; then
    release=11 compare_probe VarHandleUpdateProbe
    exit 0
fi

if [[ ${1:-} == --var-handle-compare ]]; then
    release=11 compare_probe VarHandleCompareProbe
    exit 0
fi

if [[ ${1:-} == --var-handle ]]; then
    release=11 compare_probe ByteArrayVarHandleProbe
    release=11 compare_probe FieldVarHandleProbe
    exit 0
fi

if [[ ${1:-} == --array-var-handle ]]; then
    release=11 compare_probe ArrayVarHandleProbe
    if (( version >= 17 )); then
        release=17 compare_probe ArrayVarHandleExactProbe
    fi
    exit 0
fi

if [[ ${1:-} == --dynamic-var-handle ]]; then
    release=11 compare_probe DynamicVarHandleProbe
    exit 0
fi

if [[ ${1:-} == --bootstrap-arguments ]]; then
    release=25
    compare_probe DynamicConstantVarargsProbe
    compare_probe ApplicationBootstrapProbe
    exit 0
fi

if [[ ${1:-} == --constant-cycles ]]; then
    release=11 compare_probe ConstantCycleProbe
    exit 0
fi

if [[ ${1:-} == --bootstrap-linkage ]]; then
    release=11 compare_probe BootstrapLinkageProbe
    exit 0
fi

if [[ ${1:-} == --computed-field ]]; then
    release=11 compare_probe ComputedFieldProbe
    exit 0
fi

if [[ ${1:-} == --computed-handle ]]; then
    release=11 compare_probe ComputedHandleProbe
    exit 0
fi

if [[ ${1:-} == --dynamic-handle ]]; then
    release=25
    compare_probe DynamicConstantFieldProbe
    compare_probe DynamicConstantSpecialProbe
    compare_probe DynamicConstantExtensionProbe
    exit 0
fi

if [[ ${1:-} == --headless-awt ]]; then
    for probe in AwtSizeProbe HeadlessEnvironmentProbe HeadlessColorProbe HeadlessImageProbe HeadlessColorSpaceProbe DesktopTypesProbe DesktopBanksProbe DesktopGeometryProbe RasterBufferProbe RasterCopyProbe RasterBandProbe ColorRasterProbe GlyphMetricsProbe RectangleGeometryProbe CompatibleRasterProbe TransformAttributeProbe LineGeometryProbe SampleAccessProbe GraphicAttributeProbe EllipseGeometryProbe SampleTransferProbe ShapeGraphicAttributeProbe FlatteningPathProbe LookupTableProbe TextCaretProbe RoundRectangleProbe; do
        javac --release "$version" -Xlint:-options -d "$work/$probe" "tests/fixtures/$probe.java"
        jar cfe "$work/app.jar" "$probe" -C "$work/$probe" .
        "$reference_java" -Djava.awt.headless=true -jar "$work/app.jar" true >"$work/expected"
        "$cli" compile --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
        "$cli" run "$work/app.wasm" -- true >"$work/actual"
        diff -u "$work/expected" "$work/actual"
        echo "PASS $probe (Java $version)"
    done
    exit 0
fi

if [[ ${1:-} == --constant-bootstraps ]]; then
    release=8 compare_probe BootstrapReleaseProbe
    if (( version >= 11 )); then
        release=11 compare_probe ConstantBootstrapsProbe
    fi
    if (( version >= 17 )); then
        release=17 compare_probe ConstantCastProbe
    fi
    exit 0
fi

if [[ ${1:-} == --reveal-direct ]]; then
    release=8 compare_probe RevealDirectProbe
    exit 0
fi

if [[ ${1:-} == --reflect-handles ]]; then
    release=8 compare_probe ReflectHandlesProbe
    exit 0
fi

if [[ ${1:-} == --handle-constant ]]; then
    release=8 compare_probe HandleConstantProbe
    exit 0
fi

if [[ ${1:-} == --handle-conversion ]]; then
    release=8 compare_probe HandleConversionProbe
    exit 0
fi

if [[ ${1:-} == --method-handle ]]; then
    if (( version >= 11 )); then
        compare_probe MethodHandleEmptyProbe
        compare_probe FieldVarHandleProbe
    fi
    release=8
    compare_probe MethodHandleProbe
    compare_probe HandleConversionProbe
    compare_probe MethodHandleLookupProbe
    compare_probe InheritedLookupProbe
    compare_probe InterfaceObjectLookupProbe
    compare_probe ArrayCloneLookupProbe
    compare_probe DirectLookupProbe
    compare_probe DirectLookupArgumentsProbe
    compare_probe DirectLookupReuseProbe
    compare_probe DirectLookupReferenceProbe
    compare_probe DirectLookupExpressionProbe
    compare_probe DirectLookupOwnersProbe
    compare_probe DirectLookupVirtualProbe
    compare_probe DirectLookupForwardProbe
    compare_probe DirectLookupPositionsProbe
    exit 0
fi

if [[ ${1:-} == --decimal-sum ]]; then
    release=8
    compare_probe DecimalSumProbe
    exit 0
fi

if [[ ${1:-} == --empty-stream-fields ]]; then
    release=8 compare_probe EmptyStreamFieldsProbe
    exit 0
fi

if [[ ${1:-} == --io-exceptions ]]; then
    release=8 compare_probe IoExceptionProbe
    if (( version >= 21 )); then release=21 compare_probe IoExceptionCauseProbe; fi
    exit 0
fi

if [[ ${1:-} == --input-fields ]]; then
    release=8 compare_probe InputFieldsProbe
    exit 0
fi

if [[ ${1:-} == --byte-input ]]; then
    release=8 compare_probe ByteInputMethodsProbe
    if (( version >= 11 )); then release=11 compare_probe ByteInputBulkProbe; fi
    exit 0
fi

if [[ ${1:-} == --big-integer-arithmetic ]]; then
    release=8 compare_probe BigIntegerArithmeticProbe
    exit 0
fi

if [[ ${1:-} == --integer-prime ]]; then
    release=8 compare_probe IntegerPrimeProbe
    exit 0
fi

if [[ ${1:-} == --decimal-context ]]; then
    release=8 compare_probe DecimalContextProbe
    if (( version >= 11 )); then
        release=11 compare_probe DecimalSqrtProbe
    fi
    if (( version >= 21 )); then
        release=21 compare_probe IntegerParallelProductProbe
    fi
    exit 0
fi

if [[ ${1:-} == --decimal-pow ]]; then
    release=8
    compare_probe BigDecimalPowProbe
    exit 0
fi

if [[ ${1:-} == --time-unit-chrono ]]; then
    compare_probe TimeUnitChronoProbe
    exit 0
fi

if [[ ${1:-} == --http-both ]]; then
    compare_probe HttpBothProbe
    exit 0
fi

if [[ ${1:-} == --future-version ]]; then
    release=8 compare_probe FutureVersionProbe
    exit 0
fi

if [[ ${1:-} == --future-async ]]; then
    if (( version >= 11 )); then
        compare_probe FutureAsyncProbe
        compare_probe FutureDeadlineProbe
    fi
    release=8
    compare_probe FutureFactoryProbe
    compare_probe FutureAllProbe
    compare_probe FutureBothProbe
    compare_probe FutureEitherProbe
    compare_probe FutureAnyProbe
    compare_probe FutureStageExecutorProbe
    if (( version >= 17 )); then
        release=17 compare_probe FutureRecoveryExecutorProbe
    fi
    if (( version >= 21 )); then
        release=21 compare_probe FutureStateProbe
    fi
    exit 0
fi

if [[ ${1:-} == --collection-clone ]]; then
    release=8 compare_probe CollectionCloneProbe
    release=8 compare_probe TreeMapCloneProbe
    exit 0
fi

if [[ ${1:-} == --map-clone ]]; then
    release=8
    compare_probe HashMapCloneProbe
    compare_probe HashMapCopyProbe
    exit 0
fi

if [[ ${1:-} == --bean-inherited ]]; then
    release=8 compare_probe BeanInheritedProbe
    exit 0
fi

if [[ ${1:-} == --bean-indexed-discovery ]]; then
    release=8 compare_probe BeanIndexedDiscoveryProbe
    exit 0
fi

if [[ ${1:-} == --bean-indexed-merge ]]; then
    release=8 compare_probe BeanIndexedMergeProbe
    exit 0
fi

if [[ ${1:-} == --bean-accessors ]]; then
    release=8 compare_probe BeanAccessorProbe
    exit 0
fi

if [[ ${1:-} == --bean-additional ]]; then
    release=8 compare_probe BeanAdditionalProbe
    exit 0
fi

if [[ ${1:-} == --bean-methods ]]; then
    release=8 compare_probe BeanMethodsProbe
    exit 0
fi

if [[ ${1:-} == --bean-descriptor ]]; then
    release=8
    compare_probe BeanDescriptorProbe
    compare_probe SimpleBeanInfoProbe
    compare_probe ConstructorPropertiesProbe
    compare_probe BeanInfoProbe
    compare_probe BeanMethodsProbe
    compare_probe BeanAdditionalProbe
    compare_probe BeanAccessorProbe
    compare_probe BeanIndexedMergeProbe
    compare_probe BeanIndexedDiscoveryProbe
    compare_probe BeanInheritedProbe
    compare_probe BeanEventsProbe
    exit 0
fi

if [[ ${1:-} == --null-input ]]; then
    compare_probe NullInputProbe
    exit 0
fi

if [[ ${1:-} == --module-finder ]]; then
    compare_probe ModuleFinderProbe
    exit 0
fi

if [[ ${1:-} == --date-zone-names ]]; then
    release=8
    compare_probe DateFormatParseProbe
    compare_probe HttpCookieParseProbe
    exit 0
fi

if [[ ${1:-} == --date-fields ]]; then
    release=8
    compare_probe LegacyDateFieldsProbe
    compare_probe LegacyDateParseProbe
    compare_probe LegacyZonePreferenceProbe
    compare_probe SqlDateTimeProbe
    exit 0
fi

if [[ ${1:-} == --date-styles ]]; then
    release=8
    compare_probe DateStyleProbe
    compare_probe DateFormatParseProbe
    compare_probe LegacyDateParseProbe
    compare_probe LegacyZonePreferenceProbe
    compare_probe FormatterLocaleProbe
    compare_probe FormatterChronologyProbe
    compare_probe OffsetParseProbe
    compare_probe LocalParseProbe
    compare_probe ResolverStyleProbe
    compare_probe OptionalOffsetProbe
    compare_probe LocalizedStyleProbe
    if (( version >= 21 )); then
        compare_probe ChronologyStyleProbe
    fi
    exit 0
fi

if [[ ${1:-} == --chrono-zone-math ]]; then
    release=8
    compare_probe ChronoZoneMathProbe
    compare_probe ChronoZoneCallbackProbe
    exit 0
fi

if [[ ${1:-} == --chrono-zone ]]; then
    release=8
    compare_probe ChronoZoneProbe
    exit 0
fi

if [[ ${1:-} == --chrono-order ]]; then
    release=8
    compare_probe ChronoOrderProbe
    exit 0
fi

if [[ ${1:-} == --chrono-until ]]; then
    release=8
    compare_probe ChronoUntilProbe
    exit 0
fi

if [[ ${1:-} == --chrono-arithmetic ]]; then
    release=8
    compare_probe ChronoArithmeticProbe
    exit 0
fi

if [[ ${1:-} == --chrono-at-time ]]; then
    release=8
    compare_probe ChronoAtTimeProbe
    exit 0
fi

if [[ ${1:-} == --local-access ]]; then
    release=8
    compare_probe LocalInventoryProbe
    compare_probe LocalAccessProbe
    compare_probe ChronoLocalQueryProbe
    exit 0
fi

if [[ ${1:-} == --dates-until ]]; then
    release=8
    compare_probe DatesUntilApiProbe
    if (( version >= 11 )); then
        release=11
        compare_probe DatesUntilProbe
    fi
    exit 0
fi

if [[ ${1:-} == --local-epoch ]]; then
    release=8
    compare_probe LocalEpochApiProbe
    if (( version >= 11 )); then
        release=11
        compare_probe LocalEpochProbe
    fi
    exit 0
fi

if [[ ${1:-} == --local-zone-composition ]]; then
    release=8
    compare_probe LocalZoneCompositionProbe
    exit 0
fi

if [[ ${1:-} == --int-frequency ]]; then
    release=8 compare_probe IntFrequencyProbe
    exit 0
fi

if [[ ${1:-} == --fixed-regex ]]; then
    release=8
    compare_probe FixedRegexProbe
    compare_probe RegexDfaProbe
    exit 0
fi

if [[ ${1:-} == --date-presets ]]; then
    release=8
    compare_probe DatePresetProbe
    compare_probe DateLayoutProbe
    exit 0
fi

if [[ ${1:-} == --optional-date-parts ]]; then
    release=8
    compare_probe OptionalDatePartsProbe
    compare_probe BuilderOptionalProbe
    exit 0
fi

if [[ ${1:-} == --day-periods ]]; then
    release=8
    compare_probe DayPeriodProbe
    compare_probe TemporalTextRangeProbe
    exit 0
fi

if [[ ${1:-} == --formatter-custom-fields ]]; then
    release=8
    compare_probe FormatterCustomFieldProbe
    exit 0
fi

if [[ ${1:-} == --formatter-text-map ]]; then
    release=8
    compare_probe FormatterTextMapProbe
    exit 0
fi

if [[ ${1:-} == --hijrah-days ]]; then
    release=8
    compare_probe HijrahDaysProbe
    exit 0
fi

if [[ ${1:-} == --hijrah-calendar ]]; then
    release=8
    compare_probe HijrahCalendarProbe
    compare_probe HijrahFormatProbe
    exit 0
fi

if [[ ${1:-} == --japanese-days ]]; then
    release=8
    compare_probe JapaneseDaysProbe
    exit 0
fi

if [[ ${1:-} == --japanese-calendar ]]; then
    release=8
    compare_probe JapaneseCalendarProbe
    compare_probe JapaneseFormatProbe
    exit 0
fi

if [[ ${1:-} == --partial-date-format ]]; then
    release=8
    compare_probe PartialDateFormatProbe
    compare_probe DateNumberWidthProbe
    compare_probe DateIntegerBoundaryProbe
    exit 0
fi

if [[ ${1:-} == --offset-values ]]; then
    release="$version" compare_probe OffsetValuesProbe
    exit 0
fi

if [[ ${1:-} == --zone-rules-serialization ]]; then
    release="$version" compare_probe ZoneRulesStreamProbe
    exit 0
fi

if [[ ${1:-} == --value-range-serialization ]]; then
    release="$version" compare_probe ValueRangeStreamProbe
    exit 0
fi

if [[ ${1:-} == --calendar-week ]]; then
    release=8
    compare_probe CalendarWeekProbe
    compare_probe PartialWeekProbe
    compare_probe ComputedWeekFieldsProbe
    exit 0
fi

if [[ ${1:-} == --provider-week ]]; then
    release=8
    compare_probe ProviderWeekProbe
    compare_probe ProviderWeekResolveProbe
    compare_probe ProviderReresolveProbe
    exit 0
fi

if [[ ${1:-} == --provider-parse ]]; then
    release=8
    compare_probe ProviderParseProbe
    compare_probe ProviderFormatProbe
    compare_probe ProviderTextProbe
    compare_probe ProviderCallbackProbe
    # Keep the guest profile, but compare this parse failure to JDK 21+.
    if (( version < 21 )); then
        reference_java=${UNJW_REFERENCE_JAVA21:-$(dirname "$(command -v javac)")/java}
    fi
    compare_probe OpenJdkNullCalendarType
    exit 0
fi

if [[ ${1:-} == --calendar-parse ]]; then
    release=8
    compare_probe CalendarParseProbe
    exit 0
fi

if [[ ${1:-} == --calendar-builder ]]; then
    release=8 compare_probe CalendarBuilderProbe
    release=8 compare_probe CalendarProbe
    exit 0
fi

if [[ ${1:-} == --calendar-factories ]]; then
    release=8 compare_probe CalendarFactoryProbe
    exit 0
fi

if [[ ${1:-} == --chronology-resolve ]]; then
    release=8
    compare_probe ChronologyResolveProbe
    exit 0
fi

if [[ ${1:-} == --chronology-lookup ]]; then
    release=8
    compare_probe ChronologyLookupProbe
    compare_probe ChronologyProviderProbe
    exit 0
fi

if [[ ${1:-} == --shifted-calendars ]]; then
    release=8
    compare_probe ShiftedCalendarProbe
    compare_probe ShiftedFormatProbe
    exit 0
fi

if [[ ${1:-} == --calendar-eras || ${1:-} == --provider-eras ]]; then
    release=8
    probe=CalendarEraProbe
    if [[ $1 == --provider-eras ]]; then probe=ProviderTextProbe; fi
    compare_probe "$probe"
    dir="$work/$probe"
    mapfile -t tags < <(python3 -c '
import sys, zipfile
rel = int(sys.argv[1])
bit = 1 << [8, 11, 17, 21, 25].index(rel)
with zipfile.ZipFile("src/runtime_data/date-format.zip") as zf:
    for line in zf.read("date-format-releases.tsv").decode("utf-8").splitlines():
        mask, rest = line.split("\t", 1)
        if int(mask, 16) & bit:
            print(rest.split("\t", 1)[0])
' "$version")
    "$reference_java" -Dfile.encoding=UTF-8 -jar "$dir/app.jar" "${tags[@]}" >"$dir/names-reference"
    "$cli" run "$dir/app.wasm" -- "${tags[@]}" >"$dir/names-actual"
    diff -u "$dir/names-reference" "$dir/names-actual"
    echo "PASS $probe (${#tags[@]} locales, Java $version)"
    exit 0
fi

if [[ ${1:-} == --era-patterns ]]; then
    release=8
    compare_probe EraPatternProbe
    compare_probe EraBuilderProbe
    compare_probe CalendarEraDateProbe
    exit 0
fi

if [[ ${1:-} == --time-display-names ]]; then
    release=8
    compare_probe TimeDisplayNameProbe
    compare_probe NarrowDateTextProbe
    exit 0
fi

if [[ ${1:-} == --iso-era ]]; then
    release=8
    compare_probe IsoEraProbe
    if (( version >= 9 )); then
        release=9
        compare_probe IsoEraEpochProbe
    fi
    exit 0
fi

if [[ ${1:-} == --iso-chronology ]]; then
    release=8
    compare_probe IsoChronologyProbe
    compare_probe ChronologyDispatchProbe
    compare_probe ChronologyDefaultsProbe
    if (( version >= 9 )); then
        release=9
        compare_probe ChronologyEpochProbe
    fi
    exit 0
fi

if [[ ${1:-} == --chrono-zoned-defaults ]]; then
    release=8
    compare_probe ChronoZonedDefaultsProbe
    exit 0
fi

if [[ ${1:-} == --zoned-order ]]; then
    release=8
    compare_probe ZonedInventoryProbe
    compare_probe ZonedOrderProbe
    if (( version >= 9 )); then
        release=9
        compare_probe OffsetTimeEpochProbe
    fi
    exit 0
fi

if [[ ${1:-} == --zoned-adjust ]]; then
    release=8
    compare_probe ZonedAdjustProbe
    compare_probe LocalTruncateProbe
    exit 0
fi

if [[ ${1:-} == --zoned-arithmetic ]]; then
    release=8
    compare_probe ZonedArithmeticProbe
    compare_probe ZonedOverlapProbe
    exit 0
fi

if [[ ${1:-} == --zoned-from ]]; then
    release=8
    compare_probe ZonedFromProbe
    compare_probe ZonedAccessProbe
    exit 0
fi

if [[ ${1:-} == --temporal-queries ]]; then
    release=8
    compare_probe TemporalQueriesProbe
    compare_probe LocalTemporalFromProbe
    compare_probe TemporalFormatterParseProbe
    compare_probe FormatterDiagnosticsProbe
    exit 0
fi

if [[ ${1:-} == --temporal-defaults ]]; then
    release=8
    compare_probe TemporalDefaultsProbe
    exit 0
fi

if [[ ${1:-} == --chrono-period ]]; then
    release=8
    compare_probe ChronoPeriodProbe
    exit 0
fi

if [[ ${1:-} == --period-amount ]]; then
    release=8
    compare_probe PeriodAmountProbe
    compare_probe PeriodInventoryProbe
    compare_probe PeriodProbe
    exit 0
fi

if [[ ${1:-} == --instant-fields ]]; then
    release=8
    compare_probe InstantFieldsProbe
    compare_probe InstantInventoryProbe
    exit 0
fi

if [[ ${1:-} == --instant-until ]]; then
    release=8
    compare_probe InstantUntilProbe
    exit 0
fi

if [[ ${1:-} == --duration-shift ]]; then
    release=8
    compare_probe DurationInventoryProbe
    compare_probe DurationShiftProbe
    compare_probe DurationAmountProbe
    compare_probe InstantUnitShiftProbe
    if (( version >= 9 )); then
        release=9
        compare_probe DurationTruncateProbe
    fi
    if (( version >= 18 )); then
        release=18
        compare_probe DurationPositiveProbe
    fi
    exit 0
fi

if [[ ${1:-} == --duration-scale ]]; then
    release=8
    compare_probe DurationScaleProbe
    if (( version >= 9 )); then
        release=9
        compare_probe DurationRatioProbe
    fi
    exit 0
fi

if [[ ${1:-} == --duration-arithmetic ]]; then
    release=8
    compare_probe DurationArithmeticProbe
    compare_probe PeriodParseProbe
    compare_probe DurationOfUnitProbe
    release=17
    compare_probe DurationUnitsProbe
    compare_probe DurationBetweenProbe
    exit 0
fi

if [[ ${1:-} == --year-month ]]; then
    release=8
    compare_probe YearMonthProbe
    compare_probe PartialDateProbe
    compare_probe PartialFieldsProbe
    compare_probe PartialQueryProbe
    compare_probe PartialAdjustProbe
    compare_probe PartialArithmeticProbe
    compare_probe LocalDateProbe
    exit 0
fi

if [[ ${1:-} == --decimal-symbols ]]; then
    release=8 compare_probe DecimalSymbolsProbe
    exit 0
fi

if [[ ${1:-} == --decimal-digits ]]; then
    release=8 compare_probe DecimalDigitProbe
    exit 0
fi

if [[ ${1:-} == --number-format ]]; then
    release=8
    compare_probe NumberFormatProbe
    compare_probe DecimalParseProbe
    compare_probe DecimalSettingsProbe
    compare_probe DecimalRoundingProbe
    compare_probe DecimalExactProbe
    compare_probe DecimalPositionProbe
    compare_probe DecimalFormatProbe
    compare_probe DecimalDigitProbe
    if (( version >= 17 )); then
        release=17 compare_probe CompactNumberProbe
        release=17 compare_probe CompactPatternProbe
    fi
    exit 0
fi

if [[ ${1:-} == --property-editor ]]; then
    release=8
    compare_probe PropertyEditorProbe
    exit 0
fi

if [[ ${1:-} == --crypto-ranges ]]; then
    release=8
    compare_probe CryptoRangeProbe
    exit 0
fi

if [[ ${1:-} == --checksums ]]; then
    release=8
    compare_probe CheckedStreamProbe
    if (( version >= 11 )); then
        release=11
        compare_probe ChecksumBufferProbe
    fi
    exit 0
fi

if [[ ${1:-} == --zip-entry ]]; then
    release=8
    compare_probe ZipEntryCopyProbe
    exit 0
fi

if [[ ${1:-} == --deep-array ]]; then
    release=8
    compare_probe DeepArrayTextProbe
    exit 0
fi

if [[ ${1:-} == --object-input-stream ]]; then
    release=8 compare_probe ObjectInputStreamProbe
    exit 0
fi

compare_composed_filters() {
    local release=17
    compare_probe ComposedFilterProbe
    compare_probe SerialFactoryProbe
    compare_probe SerialFactoryLockProbe
}

if [[ ${1:-} == --composed-filter ]]; then
    compare_composed_filters
    exit 0
fi

if [[ ${1:-} == --object-filter ]]; then
    compare_probe ObjectInputFilterProbe
    compare_probe CollectionFilterProbe
    compare_probe GlobalFilterProbe
    compare_probe PatternFilterProbe
    compare_probe StartupFilterProbe
    if (( version >= 17 )); then compare_composed_filters; fi
    exit 0
fi

if [[ ${1:-} == --rmi-invoke ]]; then
    release=8
    compare_probe RmiInvocationProbe
    compare_probe RmiReferenceProbe
    exit 0
fi

if [[ ${1:-} == --rmi-wire || ${1:-} == --jmx-wire || ${1:-} == --jmx-open-wire || ${1:-} == --ssl-rmi-wire ]]; then
    release=8
    probe=RmiMarshalledProbe
    if [[ $1 == --jmx-wire ]]; then
        probe=JmxWireProbe
    elif [[ $1 == --jmx-open-wire ]]; then
        probe=JmxOpenWireProbe
    elif [[ $1 == --ssl-rmi-wire ]]; then
        probe=SslRmiWireProbe
    fi
    compare_probe "$probe"
    dir="$work/$probe"
    # Exchange real object streams, independent of each runtime's local round trip.
    jvm_bytes=$("$reference_java" -jar "$dir/app.jar" write)
    guest_bytes=$("$cli" run "$dir/app.wasm" -- write)
    "$reference_java" -jar "$dir/app.jar" "$jvm_bytes" >"$dir/expected"
    "$reference_java" -jar "$dir/app.jar" "$guest_bytes" >"$dir/from-guest"
    "$cli" run "$dir/app.wasm" -- "$jvm_bytes" >"$dir/from-jvm"
    diff -u "$dir/expected" "$dir/from-guest"
    diff -u "$dir/expected" "$dir/from-jvm"
    echo "PASS $probe object stream exchange (Java $version)"
    if [[ $1 == --jmx-open-wire ]]; then
        javac --release 8 -Xlint:-options -d "$work/writer" tests/fixtures/JmxLegacyInfoWriter.java
        opens=()
        if ((version >= 9)); then
            opens=(--add-opens java.management/javax.management=ALL-UNNAMED)
        fi
        for form in empty legacy; do
            bytes=$("$reference_java" "${opens[@]}" -cp "$work/writer" JmxLegacyInfoWriter "$form")
            "$reference_java" -jar "$dir/app.jar" legacy "$bytes" >"$dir/expected"
            "$cli" run "$dir/app.wasm" -- legacy "$bytes" >"$dir/from-jvm"
            diff -u "$dir/expected" "$dir/from-jvm"
            echo "PASS $probe $form descriptor (Java $version)"
        done
    fi
    if [[ $1 == --rmi-wire ]] && ((version >= 11)); then
        release=11
        compare_probe RmiMarshalledFilterProbe
    fi
    exit 0
fi

if [[ ${1:-} == --standard-streams ]]; then
    release=8
    compare_probe StandardStreamBufferProbe
    compare_probe JulErrorManagerProbe
    exit 0
fi

if [[ ${1:-} == --jul ]]; then
    release=8
    compare_probe JulErrorManagerProbe
    compare_probe JulLoggerProbe
    compare_probe JulFormatterProbe
    compare_probe JulResetProbe
    compare_probe JulConfigurationProbe
    exit 0
fi

if [[ ${1:-} == --jmx-open ]]; then
    release=17 compare_probe JmxOpenProbe
    exit 0
fi

if [[ ${1:-} == --jmx || ${1:-} == --jmx-model || ${1:-} == --jmx-monitor || ${1:-} == --jmx-notifications || ${1:-} == --jmx-relation ]]; then
    release=17
    if ((version < 17)); then release=8; fi
    case $1 in
        --jmx-model)
            compare_probe JmxModelProbe
            compare_probe JmxModelLogProbe
            compare_probe JmxModelOperationProbe
            compare_probe JmxModelAttributeProbe
            exit 0 ;;
        --jmx-monitor) compare_probe JmxMonitorProbe; exit 0 ;;
        --jmx-relation) compare_probe JmxRelationProbe; exit 0 ;;
    esac
    compare_probe JmxServerListenerProbe
    compare_probe JmxNotificationProbe
    compare_probe JmxNotificationFilterProbe
    if [[ $1 == --jmx-notifications ]]; then exit 0; fi
    compare_probe JmxDynamicServerProbe
    compare_probe JmxStandardProbe
    compare_probe JmxReflectionProbe
    compare_probe JmxDescriptorProbe
    compare_probe JmxDescriptorValueProbe
    compare_probe JmxOpenProbe
    compare_probe JmxMonitorProbe
    compare_probe JmxRelationProbe
    compare_probe JmxModelProbe
    compare_probe JmxModelLogProbe
    compare_probe JmxModelOperationProbe
    compare_probe JmxModelAttributeProbe
    compare_probe JmxRmiContractProbe
    compare_probe JmxFactoryProbe
    compare_probe JmxMemoryUsageProbe
    compare_probe JmxPlatformAttributesProbe
    compare_probe JmxPlatformDescriptorProbe
    compare_probe JmxPlatformOperationsProbe
    compare_probe JmxOperationDescriptorProbe
    compare_probe JmxThreadSnapshotProbe
    compare_probe JmxLoggingProxyProbe
    compare_probe JmxSystemPropertiesProbe
    compare_probe JmxPoolsProbe
    compare_probe JmxPoolThresholdProbe
    compare_probe JmxLoadingProbe
    compare_probe JmxTimerProbe
    compare_probe JmxServiceURLProbe
    compare_probe JmxNumericHostProbe
    compare_probe JmxRemoteProbe
    compare_probe JmxConnectorProbe
    compare_probe JmxConnectorFactoryProbe
    compare_probe JmxConnectorServerProbe
    if (( version >= 23 )); then release=23 compare_probe JmxDelegationProbe; fi
    compare_probe RmiIdentityProbe
    compare_probe RmiExceptionProbe
    compare_probe RmiContractProbe
    compare_probe RmiReferenceProbe
    compare_probe RmiLogStreamProbe
    compare_probe RmiServerProbe
    compare_probe RmiServerLogPropertyProbe
    exit 0
fi

if [[ ${1:-} == --fork-join ]]; then
    release=8
    compare_probe ForkJoinPoolProbe
    compare_probe ForkJoinWorkerFailureProbe
    compare_probe ForkJoinExceptionProbe
    if (( version >= 25 )); then
        release=25
        compare_probe ForkJoinScheduleProbe
    fi
    exit 0
fi

if [[ ${1:-} == --base64-ranges ]]; then
    release=8
    compare_probe Base64RangeProbe
    compare_probe Base64Probe
    exit 0
fi

if [[ ${1:-} == --text-scan ]]; then
    release=8
    compare_probe StringTokenizerProbe
    compare_probe StringReplaceProbe
    exit 0
fi

if [[ ${1:-} == --map-multi ]]; then
    release=8 compare_probe StreamCombinerProbe
    release=8 compare_probe CollectorOrderProbe
    release=8 compare_probe StreamSortProbe
    release=8 compare_probe StreamPrimitiveSplitProbe
    release=8 compare_probe StringStreamSplitProbe
    release=8 compare_probe StreamGenerateSplitProbe
    release=8 compare_probe StreamIterateProbe
    if (( version >= 11 )); then
        release=11 compare_probe StreamGuardedIterateProbe
    fi
    release=8 compare_probe StreamPipelineSplitProbe
    release=8 compare_probe StreamFlatMapSplitProbe
    release=8 compare_probe StreamSupportSplitProbe
    release=8 compare_probe StreamSliceSplitProbe
    release=8 compare_probe StreamSortedSplitProbe
    release=8 compare_probe StreamDistinctSplitProbe
    release=8 compare_probe StreamFilteredSliceProbe
    release=8 compare_probe StreamUnorderedSliceProbe
    if (( version >= 11 )); then
        release=11 compare_probe StreamWhileSplitProbe
        release=11 compare_probe StreamUnorderedWhileProbe
    fi
    if (( version >= 17 )); then
        release=17 compare_probe MapMultiProbe
        release=17 compare_probe MapMultiStepsProbe
        release=17 compare_probe MapMultiReduceProbe
        release=17 compare_probe MapMultiCollectProbe
        release=17 compare_probe MapMultiDistinctProbe
        release=17 compare_probe MapMultiArrayProbe
        release=17 compare_probe MapMultiChainProbe
        release=17 compare_probe MapMultiSortProbe
        release=17 compare_probe MapMultiFlatProbe
        release=17 compare_probe MapMultiIteratorProbe
        release=17 compare_probe MapMultiSplitProbe
        release=17 compare_probe LongMapMultiProbe
    else
        release=8 compare_probe MapMultiAvailabilityProbe
    fi
    exit 0
fi

if [[ ${1:-} == --stream-builders ]]; then
    release=8 compare_probe StreamBuildersProbe
    release=8 compare_probe LongStreamBuilderProbe
    exit 0
fi

if [[ ${1:-} == --primitive-flat-map ]]; then
    release=8 compare_probe PrimitiveFlatMapProbe
    exit 0
fi

if [[ ${1:-} == --primitive-reductions ]]; then
    release=8 compare_probe PrimitiveReductionProbe
    if (( version >= 11 )); then
        release=11 compare_probe IntegralStatisticsProbe
    fi
    exit 0
fi

if [[ ${1:-} == --primitive-generation ]]; then
    release=8 compare_probe PrimitiveGenerationProbe
    if (( version >= 11 )); then
        release=11 compare_probe PrimitiveWhileProbe
    fi
    exit 0
fi

if [[ ${1:-} == --primitive-conversions ]]; then
    release=8 compare_probe PrimitiveConversionProbe
    exit 0
fi

if [[ ${1:-} == --primitive-support ]]; then
    release=8 compare_probe PrimitiveSupportProbe
    release=8 compare_probe PrimitiveConcatProbe
    release=8 compare_probe MappedConcatProbe
    exit 0
fi

if [[ ${1:-} == --iterator-split ]]; then
    release=8 compare_probe IteratorSplitProbe
    exit 0
fi

if [[ ${1:-} == --primitive-iterator ]]; then
    release=8
    compare_probe PrimitiveIteratorProbe
    compare_probe LongSpliteratorIteratorProbe
    exit 0
fi

if [[ ${1:-} == --array-split ]]; then
    release=8 compare_probe ArraySplitProbe
    release=8 compare_probe PrimitiveSplitDefaultsProbe
    release=8 compare_probe ArraysPublicMethodsProbe
    exit 0
fi

if [[ ${1:-} == --array-generate ]]; then
    release=8 compare_probe ArrayGenerateProbe
    exit 0
fi

if [[ ${1:-} == --array-sort ]]; then
    release=8
    compare_probe ArraySortProbe
    compare_probe ArraysOrderProbe
    exit 0
fi

if [[ ${1:-} == --regex-predicates ]]; then
    release=8
    compare_probe RegexPredicateProbe
    if (( version >= 11 )); then
        release=11
        compare_probe RegexMatchPredicateProbe
    fi
    exit 0
fi

if [[ ${1:-} == --parsed-day-period-range ]]; then
    release=17
    compare_probe ParsedDayPeriodRangeProbe
    compare_probe ParsedFractionRangeProbe
    exit 0
fi

if [[ ${1:-} == --parsed-weekday-range ]]; then
    release=8
    compare_probe ParsedWeekdayRangeProbe
    compare_probe ParsedQuarterRangeProbe
    compare_probe ReducedEpochProbe
    compare_probe ReducedNumberRangeProbe
    compare_probe TemporalEraRangeProbe
    exit 0
fi

if [[ ${1:-} == --parsed-offset-range ]]; then
    release=8
    compare_probe ParsedOffsetRangeProbe
    compare_probe ParsedOffsetFormatProbe
    compare_probe ParsedLongOffsetProbe
    exit 0
fi

if [[ ${1:-} == --regex-split-utf16 ]]; then
    release=8
    compare_probe RegexSplitUtf16Probe
    exit 0
fi

if [[ ${1:-} == --regex-character ]]; then
    release=8
    compare_probe RegexCharacterProbe
    compare_probe RegexCanonicalProbe
    compare_probe RegexCanonicalSyntaxProbe
    exit 0
fi

if [[ ${1:-} == --regex-behind ]]; then
    release=8
    compare_probe RegexBehindProbe
    exit 0
fi

if [[ ${1:-} == --regex-width ]]; then
    release=8
    compare_probe RegexWidthProbe
    compare_probe RegexAppendProbe
    compare_probe RegexSplitWidthProbe
    compare_probe RegexBulkProbe
    compare_probe RegexCompactStringsProbe
    if (( version >= 21 )); then
        release=21
        compare_probe RegexJava21Probe
    fi
    exit 0
fi

if [[ ${1:-} == --regex-linear ]]; then
    release=8
    compare_probe RegexLinearProbe
    if (( version >= 17 )); then compare_probe RegexRegionPairProbe; fi
    compare_probe RegexDfaProbe
    exit 0
fi

if [[ ${1:-} == --regex-ascii ]]; then
    release=8
    compare_probe RegexAsciiProbe
    compare_probe RegexSearchProbe
    exit 0
fi

if [[ ${1:-} == --regex-unicode-escapes ]]; then
    release=8 compare_probe RegexUnicodeEscapeProbe
    exit 0
fi

if [[ ${1:-} == --regex-matcher-text ]]; then
    release=8 compare_probe RegexMatcherTextProbe
    exit 0
fi

if [[ ${1:-} == --regex-search ]]; then
    release=8
    compare_probe RegexSearchProbe
    exit 0
fi

if [[ ${1:-} == --metadata ]]; then
    release=8
    compare_probe SyntheticClassProbe
    release=17
    compare_probe OptionalLambdaRegistrationProbe
    compare_probe RecordLinkageProbe
    compare_probe HexFormatProbe
    compare_probe HexDigitsProbe
    exit 0
fi

compare_probe DurationUnitsProbe
compare_probe DurationBetweenProbe
compare_probe MathRandomProbe
compare_probe TransferredContainerProbe ContainerFactory container
if [[ ${1:-} == --http ]]; then
    compare_probe CrossImageHttpProbe RemoteClientFactory factory
    compare_probe Http2PushProbe
    probe_tls=true compare_probe Http2PushProbe
    probe_tls=true compare_probe Http2LatePushProbe
    probe_tls=true compare_probe Http2PublisherPushProbe
    compare_probe Http2LatePushProbe
    compare_probe Http2PublisherPushProbe
    compare_probe HttpPushPromiseProbe
fi
