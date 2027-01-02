#!/usr/bin/env bash
# PropertiesLauncher keeps distinct file URLs even when their storage is shared.
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=$(realpath "${UNJW_CLI:-target/debug/unjw}")
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/root/BOOT-INF/classes"
mkdir -p "$app" "$work/home/plugins" "$work/home/other"
(cd "$work/root" && jar xf "$loader")
for key in A B; do
    echo "public class Source { public static String value() { return \"$key\"; } }" >"$work/Source.java"
    javac --release 17 -d "$work/$key" "$work/Source.java"
    echo "$key" >"$work/$key/choice.txt"
done
javac --release 17 -cp "$work/A" -d "$app" tests/fixtures/boot/DirectoryPathProbe.java
cd "$work"
echo P >home/plugins/choice.txt
echo R >"$app/choice.txt"
jar cf home/plugins/lib.jar -C A .
jar cf home/other/lib.jar -C B .
ln -s plugins home/alias
ln -s plugins/lib.jar home/link.jar
mkdir -p root/extras
cp home/plugins/lib.jar root/extras/a.jar
cp home/other/lib.jar root/extras/a.jar.backup.jar
cat >manifest <<'MANIFEST'
Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher
Start-Class: DirectoryPathProbe
MANIFEST
echo 'loader.path=alias,other,plugins,alias' >root/loader.properties
jar c0fm app.jar manifest -C root .
compare() {
    local paths=$1
    (cd home && "$reference" "-Dloader.path=$paths" -jar ../app.jar) >expected
    "$cli" run --java-version "$version" -Dloader.home=home "-Dloader.path=$paths" app.jar >actual
    diff -u expected actual
    echo "PASS PropertiesLauncher $paths (Java $version)"
}
# A missing external archive selects an embedded prefix, including
# longer archive names. An existing external file shadows that prefix.
compare 'extras/a.jar'
mkdir home/extras
cp home/other/lib.jar home/extras/a.jar
compare 'extras/a.jar'
compare 'extras/a.jar,extras'
compare 'plugins,alias,plugins'
compare 'other,link.jar,plugins/lib.jar,link.jar'
compare 'plugins/./,plugins,plugins/../plugins'
# The link and target see different siblings through the same manifest.
mkdir -p home/real home/view
printf 'Class-Path: sibling.jar\n' >entry.mf
jar cfm home/real/entry.jar entry.mf
ln -s ../real/entry.jar home/view/entry.jar
cp home/plugins/lib.jar home/real/sibling.jar
cp home/other/lib.jar home/view/sibling.jar
compare 'view/entry.jar,real/entry.jar'
compare 'real/entry.jar,view/entry.jar'
# One stored ZIP, distinct nested URL spellings and overlapping prefixes.
mkdir -p home/store bundle/lib
echo T >bundle/choice.txt
echo L >bundle/lib/choice.txt
cp home/plugins/lib.jar bundle/lib/a.jar
jar c0f home/store/pack.jar -C bundle .
ln -s store home/linked
compare 'store/pack.jar!/lib,store/./pack.jar!/lib,store/pack.jar!/lib'
compare 'store/pack.jar!/,store/./pack.jar!/,store/./pack.jar!/lib'
compare 'store/pack.jar,store/./pack.jar,store/pack.jar'
compare 'store/pack.jar!/lib/a.jar,linked/pack.jar!/lib,store/pack.jar!/lib'
compare 'store/pack.jar!/lib,store/../store/pack.jar!/lib'
(cd home && "$reference" -jar ../app.jar >../expected &&
    "$cli" wasm --java-version "$version" ../app.jar -o ../app.wasm)
mv home removed
mv app.jar removed/
"$cli" run app.wasm >actual
diff -u expected actual
echo "PASS standalone PropertiesLauncher aliases (Java $version)"

# Compile a second deployment with nested views and no launch-time overrides.
echo 'loader.path=store/pack.jar!/lib,other,store/./pack.jar!/lib' >root/loader.properties
jar c0fm nested.jar manifest -C root .
(cd removed && "$reference" -jar ../nested.jar >../expected &&
    "$cli" wasm --java-version "$version" ../nested.jar -o ../nested.wasm)
mv removed/store relocated
mv nested.jar relocated/
"$cli" run nested.wasm >actual
diff -u expected actual
echo "PASS standalone PropertiesLauncher nested aliases (Java $version)"
