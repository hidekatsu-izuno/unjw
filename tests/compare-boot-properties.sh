#!/usr/bin/env bash
set -euo pipefail
loader=$(realpath "${1:?supply the path to spring-boot-loader.jar}")
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
reference=${UNJW_REFERENCE_JAVA:-java}
version=$("$reference" -XshowSettings:properties -version 2>&1 |
    awk '/java.specification.version =/ {print $3}')
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
root="$work/root"
classes="$root/BOOT-INF/classes"
mkdir -p "$classes"
(cd "$root" && jar xf "$loader")
javac --release 17 -d "$classes" tests/fixtures/boot/PropertiesProbe.java

compare() {
    local scenario=$1
    shift
    jar c0fm "$work/app.jar" "$work/manifest" -C "$root" .
    (cd "$work" && "$reference" -jar app.jar "$@") >"$work/reference"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/$scenario.jar"
    "$cli" run "$work/app.wasm" -- "$@" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS PropertiesLauncher $scenario (Java $version)"
}
cat >"$work/manifest" <<'MANIFEST'
Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher
Start-Class: PropertiesProbe
Loader-Args: manifest   args
MANIFEST
compare manifest "two words" ""
cat >"$classes/loader.properties" <<'PROPERTIES'
# Continuations and escapes are interpreted by Properties.load
unjw.probe=PropertiesProbe
loader.main=${unjw.probe}$Override
loader.args = replaced
loader.args : hello  ${unjw.probe} \
       \u65e5\u672c\t${unjw.missing:fallback}
PROPERTIES
compare classes arg "two words"
# Reuse one Wasm artifact for each launch. The runtime must not retain
# environment values or exported properties from an earlier invocation.
compare_overrides() {
    local scenario=$1
    shift
    local -a vm=() guest=() vars=()
    for item in "$@"; do
        if [[ $item == -D* ]]; then
            vm+=("$item")
        else
            guest+=(--allow-env "$item")
            vars+=("$item")
        fi
    done
    (cd "$work" && env "${vars[@]}" "$reference" "${vm[@]}" -jar classes.jar tail "two words") >"$work/reference"
    "$cli" run "${guest[@]}" "${vm[@]}" "$work/app.wasm" -- tail "two words" >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS PropertiesLauncher runtime $scenario (Java $version)"
}
compare_overrides env 'LOADER_ARGS=  env  args  '
compare_overrides aliases 'LOADER_ARGS=upper' 'loader_args=underscore' 'loader.args=exact'
compare_overrides property 'LOADER_ARGS=env' '-Dloader.args=flag ${unjw.probe} ${unjw.value:default}' UNJW_VALUE=value
compare_overrides nested '-Dloader.args=${unjw.unknown:${unjw.probe}} ${prefix.${unjw.key:k}:fallback}' -Dprefix.k=resolved
compare_overrides empty -Dloader.args=
compare_overrides export -Dloader.system=true -Dloader.args=ignored
compare_overrides reset
compare_overrides literal '-Dloader.args=${unjw.key:default} ${unjw.key:${suffix}} ${unjw.key:other}' \
    -Dunjw.key=short -Dunjw.key:default=literal -Dsuffix=env 'UNJW_KEY:ENV=environment'
compare_overrides expanded '-Dloader.args=${unjw.key} ${unjw.straße}' \
    '-Dunjw.key=${unjw.key:next}' -Dunjw.key:next=done UNJW_STRASSE=street
cycle=('-Dloader.args=${unjw.key}' '-Dunjw.key=${unjw.key:next}' '-Dunjw.key:next=${unjw.key}')
if (cd "$work" && "$reference" "${cycle[@]}" -jar classes.jar) >"$work/reference" 2>&1; then
    echo 'Expected PropertiesLauncher to reject a circular placeholder' >&2
    exit 1
fi
grep -q 'IllegalArgumentException: .*unjw.key' "$work/reference"
if "$cli" run "${cycle[@]}" "$work/app.wasm" >"$work/actual" 2>&1; then
    echo 'Expected unjw to reject a circular placeholder' >&2
    exit 1
fi
grep -q 'recursive launcher property unjw.key' "$work/actual"
echo "PASS PropertiesLauncher circular placeholder (Java $version)"

# Direct JAR runs select the entry point and class path before linking.
compare_direct() {
    local scenario=$1 jar=$2 env_setting=$3 property=$4
    (cd "$work" && env "$env_setting" "$reference" "$property" -jar "$jar.jar" direct) >"$work/reference"
    "$cli" run --java-version "$version" --allow-env "$env_setting" "$property" "$work/$jar.jar" -- direct >"$work/actual"
    diff -u "$work/reference" "$work/actual"
    echo "PASS PropertiesLauncher direct $scenario (Java $version)"
}
compare_direct entry classes LOADER_MAIN=invalid -Dloader.main=PropertiesProbe
compare_direct entry-env manifest 'LOADER_MAIN=PropertiesProbe$Override' -Dloader.args=one

cat >"$root/loader.properties" <<'PROPERTIES'
unjw.entry\:primary=PropertiesProbe$Override
unjw.entry=PropertiesProbe
loader.main=${unjw.entry:primary}
loader.system=true
unjw.probe=${unjw.entry:primary}
loader.args=${unjw.entry:primary} ${unjw.entry:secondary}
PROPERTIES
compare literal-config
cat >"$root/loader.properties" <<'PROPERTIES'
loader.system=false
unjw.unused=${unjw.other}
unjw.other=${unjw.unused}
PROPERTIES
jar c0fm "$work/cycle.jar" "$work/manifest" -C "$root" .
if (cd "$work" && "$reference" -jar cycle.jar) >"$work/reference" 2>&1; then
    echo 'Expected PropertiesLauncher to reject an unused circular property' >&2
    exit 1
fi
grep -Eq 'IllegalArgumentException: .*unjw\.(unused|other)' "$work/reference"
if "$cli" wasm --java-version "$version" "$work/cycle.jar" -o "$work/cycle.wasm" >"$work/actual" 2>&1; then
    echo 'Expected unjw to reject an unused circular property' >&2
    exit 1
fi
grep -Eq 'recursive launcher property unjw\.(unused|other)' "$work/actual"
echo "PASS PropertiesLauncher unused circular property (Java $version)"
printf 'loader.args=root\n' >"$root/loader.properties"
compare root
printf 'Loader-Config-Name: alternate\n' >>"$work/manifest"
printf 'loader.args=alternate\n' >"$classes/alternate.properties"
printf 'loader.args=empty-name\n' >"$root/.properties"
compare alternate one
compare_direct trailing-config-name alternate LOADER_CONFIG_NAME=loader -Dloader.config.name=absent,,
cat >"$work/manifest" <<'MANIFEST'
Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher
Loader-Config-Location: classpath:settings.properties
MANIFEST
printf 'loader.main=PropertiesProbe\nloader.args=location\n' >"$root/settings.properties"
compare location "explicit arg"
compare_direct config location LOADER_CONFIG_NAME=loader -Dloader.config.location=classpath:BOOT-INF/classes/loader.properties

# A configured directory supplies loose classes and resources as well as
# nested libraries. Overlapping path elements contribute each URL once.
mkdir -p "$root/extras/sub" "$root/second" "$root/BOOT-INF/lib"
for key in A B C; do
    printf 'public class Source { public static String value() { return "%s"; } }\n' "$key" >"$work/Source.java"
    javac --release 17 -d "$work/$key" "$work/Source.java"
    echo "$key" >"$work/$key/choice.txt"
done
jar cf "$root/extras/sub/a.zip" -C "$work/A" .
jar cf "$root/second/b.JAR" -C "$work/B" .
jar cf "$root/BOOT-INF/lib/c.jar" -C "$work/C" .
echo D >"$root/extras/choice.txt"
echo E >"$classes/choice.txt"
javac --release 17 -cp "$work/A" -d "$root/extras" tests/fixtures/boot/PropertiesPathProbe.java
cat >"$work/manifest" <<'MANIFEST'
Main-Class: org.springframework.boot.loader.launch.PropertiesLauncher
Start-Class: PropertiesPathProbe
Loader-Path: extras,second
MANIFEST
printf 'loader.path=second,extras/*,extras/sub,second\n' >"$root/loader.properties"
compare path
cat >"$root/loader.properties" <<'PROPERTIES'
unjw.path\:primary=second,extras
unjw.path=extras,second
loader.path=${unjw.path:primary}
PROPERTIES
compare literal-path
printf 'loader.path=/,extras\n' >"$root/loader.properties"
compare root-prefix
printf 'loader.path=./,extras\n' >"$root/loader.properties"
compare dot-slash-prefix
printf 'loader.path=,extras\n' >"$root/loader.properties"
compare leading-comma
printf 'loader.path=extras,,\n' >"$root/loader.properties"
compare trailing-commas
mkdir -p "$work/empty-home/lib"
cp "$root/extras/PropertiesPathProbe.class" "$work/empty-home/lib/"
cp "$root/second/b.JAR" "$work/empty-home/lib/"
compare_direct only-commas path "LOADER_HOME=$work/empty-home" -Dloader.path=,,
compare_direct current-directory path "LOADER_HOME=$work/empty-home" -Dloader.path=.,extras
cp "$root/extras/PropertiesPathProbe.class" "$classes/"
printf 'loader.path=\n' >"$root/loader.properties"
compare empty-path
mv "$classes/PropertiesPathProbe.class" "$work/embedded-probe.class"
printf '# use Loader-Path\n' >"$root/loader.properties"
compare manifest-path
compare_direct path path LOADER_PATH=second -Dloader.path=extras,second

# The loader searches each external directory and its libraries before
# moving to the corresponding path inside the executable JAR.
cli=$(realpath "$cli")
home="$work/home"
mkdir -p "$home/extras/z" "$home/second" "$home/loose classes"
cp "$work/C/Source.class" "$home/loose classes/"
cp "$root/extras/PropertiesPathProbe.class" "$home/loose classes/"
mv "$root/extras/PropertiesPathProbe.class" "$work/"
echo X >"$home/extras/choice.txt"
echo Y >"$home/second/choice.txt"
echo Z >"$home/loose classes/choice.txt"
cp "$root/second/b.JAR" "$home/extras/z/b.JAR"
cp "$root/BOOT-INF/lib/c.jar" "$home/extras/c.jar"
cp "$root/extras/sub/a.zip" "$home/second/a.zip"
printf 'loader.path=second,extras,loose classes,extras/z/b.JAR,second\n' >"$root/loader.properties"
jar c0fm "$work/external.jar" "$work/manifest" -C "$root" .
(
    cd "$home"
    "$reference" -jar ../external.jar >../external-reference
    "$cli" wasm --java-version "$version" ../external.jar -o ../external.wasm
)
"$cli" run --java-version "$version" "-Dloader.home=$home" "$work/external.jar" -- >"$work/actual"
diff -u "$work/external-reference" "$work/actual"
paths="loose classes,extras/c.jar,second"
"$reference" "-Dloader.home=$home" "-Dloader.path=$paths" -jar "$work/external.jar" >"$work/override"
"$cli" run --java-version "$version" --allow-env "LOADER_HOME=$home" "-Dloader.path=$paths" "$work/external.jar" -- >"$work/direct"
diff -u "$work/override" "$work/direct"
# Local properties precede the file in the outer JAR. Name-based discovery
# starts at loader.home. An explicit file location is independent of it.
cat >"$home/loader.properties" <<'PROPERTIES'
loader.main=PropertiesProbe$Override
loader.args=home-file
PROPERTIES
printf 'loader.main=PropertiesProbe\nloader.args=by-name\n' >"$home/other.properties"
printf 'loader.main=PropertiesProbe\nloader.args=explicit-file\n' >"$work/explicit.properties"
compare_direct local-home external "LOADER_HOME=$home" -Dloader.config.name=loader
compare_direct local-name external "LOADER_HOME=$home" -Dloader.config.name=other
compare_direct local-file external "LOADER_HOME=$home" "-Dloader.config.location=file:$work/explicit.properties"
(
    cd "$home"
    "$reference" -jar ../external.jar first >../local-reference
    "$cli" wasm --java-version "$version" ../external.jar -o ../local.wasm
)
mv "$home" "$work/removed"
mv "$work/external.jar" "$work/removed/"
"$cli" run "$work/external.wasm" -- >"$work/actual"
diff -u "$work/external-reference" "$work/actual"
echo "PASS PropertiesLauncher external dependencies and standalone Wasm (Java $version)"
"$cli" run "$work/local.wasm" -- first >"$work/actual"
diff -u "$work/local-reference" "$work/actual"
echo "PASS PropertiesLauncher embedded local configuration (Java $version)"
