#!/usr/bin/env bash
# Build the application against a separately compiled library.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {sub(/^1\./, "", $3); print $3}')
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
javac -Xlint:-options --release 8 -d "$dir/lib" tests/fixtures/dispatch/Cell.java
jar cf "$dir/cell.jar" -C "$dir/lib" .
javac -Xlint:-options --release 8 -cp "$dir/cell.jar" -d "$dir/app" tests/fixtures/dispatch/DispatchProbe.java
jar cfe "$dir/plain.jar" DispatchProbe -C "$dir/app" . -C "$dir/lib" .
for layout in WEB-INF BOOT-INF; do
    mkdir -p "$dir/$layout/lib"
    cp -r "$dir/app" "$dir/$layout/classes"
    cp "$dir/cell.jar" "$dir/$layout/lib/"
done
jar cf "$dir/app.war" -C "$dir" WEB-INF
printf 'Main-Class: org.springframework.boot.loader.launch.JarLauncher\nStart-Class: DispatchProbe\n' >"$dir/manifest"
jar c0fm "$dir/boot.jar" "$dir/manifest" -C "$dir" BOOT-INF
inputs=(-2147483648 -129 -1 0 127 256 2147483647)
for n in "${inputs[@]}"; do
    "$reference" -jar "$dir/plain.jar" "$n"
done >"$dir/ref"
for archive in plain.jar app.war boot.jar; do
    "$cli" wasm --java-version "$version" --entry 'DispatchProbe.run(I)I' "$dir/$archive" -o "$dir/$archive.wasm"
    for n in "${inputs[@]}"; do
        "$cli" run --invoke DispatchProbe.run "$dir/$archive.wasm" -- "$n"
    done >"$dir/result"
    diff -u "$dir/ref" "$dir/result"
    echo "PASS $archive (Java $version, $(wc -c <"$dir/$archive.wasm") bytes)"
done

# Exercise IEEE signed zeros, saturating conversion and integer division traps.
javac -Xlint:-options --release 8 -d "$dir/numeric" tests/fixtures/dispatch/NumericDispatchProbe.java
jar cfe "$dir/numeric.jar" NumericDispatchProbe -C "$dir/numeric" .
"$cli" wasm --java-version "$version" --entry 'NumericDispatchProbe.run(I)I' "$dir/numeric.jar" -o "$dir/numeric.wasm"
for n in "${inputs[@]}"; do
    "$reference" -jar "$dir/numeric.jar" "$n"
done >"$dir/ref"
for n in "${inputs[@]}"; do
    "$cli" run --invoke NumericDispatchProbe.run "$dir/numeric.wasm" -- "$n"
done >"$dir/result"
diff -u "$dir/ref" "$dir/result"
echo "PASS NumericDispatchProbe (Java $version)"
