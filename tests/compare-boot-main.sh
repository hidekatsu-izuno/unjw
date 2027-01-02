#!/usr/bin/env bash
# Compare parent-loaded Start-Class selection and reflective launch failures.
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
reference_java=$(command -v "${UNJW_REFERENCE_JAVA:-java}")
version=$("$reference_java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
version=${version#1.}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
(cd "$work" && jar xf "$loader")
prefix=org.springframework.boot.loader
if [[ -f "$work/org/springframework/boot/loader/launch/JarLauncher.class" ]]; then
    prefix+=.launch
fi
javac -Xlint:-options --release "$version" -d "$work/mains" tests/fixtures/boot/BootMainProbe.java
javac -Xlint:-options --release "$version" -d "$work/interfaces" tests/fixtures/boot/BootInterfaceProbe.java
javac -Xlint:-options --release "$version" -d "$work/linkage" tests/fixtures/LaunchLinkageProbe.java
cd "$work"
for main in BootMainProbe 'BootMainProbe$NoArgs' 'BootMainProbe$Instance' 'BootMainProbe$Inherited' 'BootMainProbe$Broken'; do
    printf 'Main-Class: %s.JarLauncher\nStart-Class: %s\n' "$prefix" "$main" >manifest
    jar c0fm app.jar manifest org META-INF -C mains .
    expected=0 actual=0
    "$reference_java" -jar app.jar one two >reference 2>reference.err || expected=$?
    case $main in
        *Instance)
            [[ $expected == 1 ]]
            grep -Fxq 'initialized before receiver check' reference
            grep -Fq 'java.lang.NullPointerException' reference.err
            ;;
        *Broken)
            [[ $expected == 1 && ! -s reference ]]
            grep -Fq 'java.lang.ExceptionInInitializerError' reference.err
            grep -Fq 'java.lang.IllegalStateException: initializer before receiver check' reference.err
            ;;
        *Inherited)
            [[ $expected == 1 && ! -s reference ]]
            grep -Fq 'java.lang.NoSuchMethodException' reference.err
            ;;
        *NoArgs)
            if [[ $expected == 0 ]]; then
                grep -Fxq 'no arguments' reference
            else
                [[ $expected == 1 ]]
                grep -Fq 'java.lang.NoSuchMethodException' reference.err
            fi
            ;;
        *) [[ $expected == 0 ]]; grep -Fxq 'array 2 one' reference ;;
    esac
    "$cli" wasm --java-version "$version" app.jar -o app.wasm
    mv app.jar "$main.jar"
    "$cli" run app.wasm -- one two >actual 2>actual.err || actual=$?
    diff -u reference actual
    diff -u reference.err actual.err
    [[ $expected == "$actual" ]]
    echo "PASS parent loader start class $main (Java $version)"
done

# Exclude the required superclass and interface from the child loader.
mkdir -p BOOT-INF/classes/example
cp 'mains/BootMainProbe$Inherited.class' BOOT-INF/classes/
cp interfaces/example/BootInterfaceProbe.class BOOT-INF/classes/example/
for failure in absent superclass interface; do
    contents=(BOOT-INF)
    case $failure in
        absent) main=absent.Entry; contents=(-C mains .) ;;
        superclass) main='BootMainProbe$Inherited'; dependency='BootMainProbe$Base' ;;
        interface) main=example.BootInterfaceProbe; dependency=example.Required ;;
    esac
    printf 'Main-Class: %s.JarLauncher\nStart-Class: %s\n' "$prefix" "$main" >manifest
    jar c0fm app.jar manifest org META-INF "${contents[@]}"
    expected=0 actual=0
    "$reference_java" -jar app.jar >reference 2>reference.err || expected=$?
    [[ $expected == 1 && ! -s reference ]]
    if [[ $failure != absent ]]; then
        grep -Fq "java.lang.NoClassDefFoundError: ${dependency//.//}" reference.err
        grep -Fq "Caused by: java.lang.ClassNotFoundException: $dependency" reference.err
    else
        grep -Fq 'java.lang.ClassNotFoundException: absent.Entry' reference.err
    fi
    "$cli" wasm --java-version "$version" app.jar -o app.wasm
    mv app.jar "$failure.jar"
    "$cli" run app.wasm -- >actual 2>actual.err || actual=$?
    diff -u reference actual
    diff -u reference.err actual.err
    [[ $actual == "$expected" ]]
    echo "PASS Boot launch class lookup $failure (Java $version)"
done

# getDeclaredMethod resolves all erased method types before initialization.
# The declaring loader determines which ClassNotFoundException is chained.
mkdir -p BOOT-INF/classes/launch
cp linkage/launch/{MissingSignature,MissingArray,MissingThrows,Unused,Declared,SignatureBase,TransitiveSignature,Intermediate,DeepSignature}.class BOOT-INF/classes/launch/
mkdir -p extra/BOOT-INF/classes/launch
cp linkage/launch/MissingParent.class extra/BOOT-INF/classes/launch/
for probe in MissingSignature MissingArray MissingThrows Unused Declared ParentArray \
        Delegated DeepDelegated TransitiveSignature DeepSignature ParentTransitive DeepStart; do
    contents=(BOOT-INF)
    main=launch.$probe
    case $probe in
        ParentArray)
            main=launch.MissingArray
            contents=(-C BOOT-INF/classes launch)
            ;;
        Delegated|DeepDelegated)
            main=launch.TransitiveSignature
            if [[ $probe == DeepDelegated ]]; then main=launch.DeepSignature; fi
            contents=(BOOT-INF -C linkage launch/MissingParent.class)
            ;;
        TransitiveSignature|DeepSignature|DeepStart)
            if [[ $probe == DeepStart ]]; then main=launch.Intermediate; fi
            contents=(BOOT-INF -C extra BOOT-INF/classes/launch/MissingParent.class)
            ;;
        ParentTransitive)
            main=launch.TransitiveSignature
            contents=(-C linkage launch/TransitiveSignature.class -C linkage launch/MissingParent.class)
            ;;
    esac
    printf 'Main-Class: %s.JarLauncher\nStart-Class: %s\n' "$prefix" "$main" >manifest
    jar c0fm app.jar manifest org META-INF "${contents[@]}"
    expected=0 actual=0
    "$reference_java" -jar app.jar >reference 2>reference.err || expected=$?
    if [[ $probe == Declared ]]; then
        [[ $expected == 0 ]]
        grep -Fxq declared reference
    else
        [[ $expected == 1 && ! -s reference ]]
        grep -Fq 'java.lang.NoClassDefFoundError:' reference.err
        grep -Fq 'Caused by: java.lang.ClassNotFoundException: launch.Missing' reference.err
    fi
    "$cli" wasm --java-version "$version" app.jar -o app.wasm
    mv app.jar "$probe.jar"
    "$cli" run app.wasm -- >actual 2>actual.err || actual=$?
    diff -u reference actual
    diff -u reference.err actual.err
    [[ $actual == "$expected" ]]
    echo "PASS Boot declared signature $probe (Java $version)"
done
