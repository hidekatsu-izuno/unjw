#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 8 -Xlint:-options -d "$work" tests/fixtures/OpenClassLookupProbe.java
jar cfe "$work/app.jar" OpenClassLookupProbe -C "$work" OpenClassLookupProbe.class
"$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
compare() {
    "$reference" -jar "$work/app.jar" "$@" >"$work/reference"
    "$cli" run "$work/app.wasm" -- "$@" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
}
echo "Wasm bytes $(wc -c <"$work/app.wasm")"
compare java.util.zip.Adler32 java.security.interfaces.RSAPublicKey java.beans.MethodDescriptor \
    java.nio.file.attribute.PosixFilePermission java.util.concurrent.Phaser missing.Foo
names=('[[Ljavax.tools.SimpleJavaFileObject;' java.net.http.HttpClient java.lang.Record java.util.SequencedMap)
if (( version != 21 )); then names+=(java.lang.foreign.MemorySegment java.lang.ScopedValue); fi
compare "${names[@]}" java.lang.Module java.lang.ref.Cleaner java.lang.StackWalker \
    java.lang.ProcessHandle java.lang.invoke.ConstantBootstraps java.lang.constant.ClassDesc \
    java.lang.reflect.AccessFlag java.lang.classfile.ClassFile 'java.lang.Thread$Builder' \
    java.io.Serial java.io.ObjectInputFilter java.util.concurrent.Flow java.util.HexFormat \
    java.util.random.RandomGenerator java.lang.MatchException java.net.spi.InetAddressResolver \
    java.lang.invoke.VarHandle java.util.stream.Gatherer java.util.stream.Gatherers javax.net.ssl.SSLEngineResult \
    'java.util.stream.Gatherer$Integrator' 'java.util.stream.Gatherer$Downstream' 'java.util.stream.Gatherer$Integrator$Greedy' \
    java.security.interfaces.EdECKey java.security.interfaces.XECKey java.nio.file.spi.FileTypeDetector
echo "PASS runtime class names (Java $version)"
