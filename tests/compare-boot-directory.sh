#!/usr/bin/env bash
# Compare directory traversal and overlapping archive roots in PropertiesLauncher.
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/root/BOOT-INF/classes" "$work/home/plugins" "$work/bundle/lib"
(cd "$work/root" && jar xf "$loader")
for key in A B C; do
    echo "public class Source { public static String value() { return \"$key\"; } }" >"$work/Source.java"
    javac --release 17 -d "$work/$key" "$work/Source.java"
    echo "$key" >"$work/$key/choice.txt"
done
javac --release 17 -cp "$work/A" -d "$work/root/BOOT-INF/classes" tests/fixtures/boot/DirectoryPathProbe.java
cd "$work"
echo P >bundle/choice.txt
echo L >bundle/lib/choice.txt
echo R >root/BOOT-INF/classes/choice.txt
jar cf bundle/lib/a.jar -C A .
jar cf bundle/lib/b.jar -C B .
jar c0f home/plugins/pack.jar -C bundle .
cat >manifest <<'MANIFEST'
Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher
Start-Class: DirectoryPathProbe
MANIFEST
echo 'loader.path=plugins,plugins/pack.jar' >root/loader.properties
jar c0fm app.jar manifest -C root .
compare() {
    local scenario=$1 paths=$2
    (cd home && "$reference" "-Dloader.path=$paths" -jar ../app.jar) >reference
    "$cli" run --java-version "$version" -Dloader.home=home "-Dloader.path=$paths" app.jar >actual
    diff -u reference actual
    echo "PASS PropertiesLauncher directory $scenario (Java $version)"
}
compare overlap 'plugins,plugins/pack.jar'
compare reverse 'plugins/pack.jar,plugins'
compare partial 'plugins,plugins/pack.jar!/lib/b.jar,plugins/pack.jar,plugins/pack.jar'
compare loose-after-root 'plugins,plugins/pack.jar,plugins/pack.jar!/lib'
compare nested-first 'plugins/pack.jar!/,plugins,plugins/pack.jar'
compare root-aliases 'plugins/pack.jar,plugins/pack.jar!/,plugins/pack.jar!/,plugins/pack.jar'
# Java compares siblings by UTF-16 units. U+10000 sorts before U+E000.
mkdir -p "home/order/"$'\U00010000' "home/order/"$'\ue000'
jar cf "home/order/"$'\U00010000'"/z.jar" -C A .
jar cf "home/order/"$'\ue000'"/a.zip" -C B .
jar cf "home/order/"$'\U00010000'".jar" -C C .
compare unicode order
# A loose resource and a library can both be aliases within loader.path.
mkdir -p home/links/store
cp A/choice.txt home/links/store/value.txt
jar cf home/links/store/content.bin -C B .
ln -s store/value.txt home/links/choice.txt
ln -s store/content.bin home/links/library.jar
compare internal-links links
(cd home && "$reference" -jar ../app.jar >../reference &&
    "$cli" wasm --java-version "$version" ../app.jar -o ../app.wasm)
mv home removed
mv app.jar removed/
"$cli" run app.wasm >actual
diff -u reference actual
echo "PASS PropertiesLauncher standalone directory overlap (Java $version)"
