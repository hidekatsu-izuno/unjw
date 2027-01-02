#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
version=$("$java" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ { sub(/^1\./, "", $3); print $3 }')
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
javac --release 8 -Xlint:-options -d "$dir/lib" tests/fixtures/init-chain/Bases.java
jar cf "$dir/base.jar" -C "$dir/lib" .
javac --release 8 -Xlint:-options -cp "$dir/base.jar" -d "$dir/app" tests/fixtures/init-chain/InitChainProbe.java
jar cfe "$dir/plain.jar" InitChainProbe -C "$dir/app" . -C "$dir/lib" .
for layout in WEB-INF BOOT-INF; do
    mkdir -p "$dir/$layout/lib"
    cp -r "$dir/app" "$dir/$layout/classes"
    cp "$dir/base.jar" "$dir/$layout/lib/"
done
jar cf "$dir/app.war" -C "$dir" WEB-INF
printf 'Main-Class: org.springframework.boot.loader.launch.JarLauncher\nStart-Class: InitChainProbe\n' >"$dir/manifest"
jar c0fm "$dir/boot.jar" "$dir/manifest" -C "$dir" BOOT-INF
"$java" -jar "$dir/plain.jar" 64 >"$dir/ref"
for archive in plain.jar app.war boot.jar; do
    "$cli" wasm --java-version "$version" --entry 'InitChainProbe.run(I)I' "$dir/$archive" -o "$dir/$archive.wasm"
    mv "$dir/$archive" "$dir/$archive.saved"
    "$cli" run --invoke InitChainProbe.run "$dir/$archive.wasm" -- 64 >"$dir/out"
    diff -u "$dir/ref" "$dir/out"
    echo "PASS $archive (Java $version, $(wc -c <"$dir/$archive.wasm") bytes)"
done
