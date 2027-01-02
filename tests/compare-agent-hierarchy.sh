#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/data"
mkdir "$work/app" "$work/bootstrap"
for prefix in App Boot; do
    cat >"$work/${prefix}Base.java" <<JAVA
package shadow;
public class ${prefix}Base {
    public int number = "$prefix".length();
    public String inherited() { return "$prefix base"; }
}
JAVA
    cat >"$work/${prefix}Tag.java" <<JAVA
package shadow;
public interface ${prefix}Tag {
    default String tag() { return "$prefix tag"; }
}
JAVA
done
cat >"$work/Variant.java" <<'JAVA'
package shadow;
public class Variant extends AppBase implements AppTag {
    public int removedField;
    public String removed() { return "app"; }
}
JAVA
cat >"$work/LocalChild.java" <<'JAVA'
package shadow;
public class LocalChild extends Variant {
    public String callSuper() { return super.inherited(); }
}
JAVA
cat >"$work/Grandchild.java" <<'JAVA'
package shadow;
public class Grandchild extends LocalChild {}
JAVA
cat >"$work/LocalImpl.java" <<'JAVA'
package shadow;
public class LocalImpl implements BootTag {}
JAVA
cat >"$work/LateTag.java" <<'JAVA'
package shadow;
public interface LateTag {
    default String late() { return "app late"; }
}
JAVA
cat >"$work/LateImpl.java" <<'JAVA'
package shadow;
public class LateImpl implements LateTag {}
JAVA
javac --release 11 -d "$work/app" "$work"/*.java
cat >"$work/LateTag.java" <<'JAVA'
package shadow;
public interface LateTag {
    default String late() { return "bootstrap late"; }
}
JAVA
cat >"$work/BootTag.java" <<'JAVA'
package shadow;
public interface BootTag {
    default String tag() { return "replacement tag"; }
}
JAVA
cat >"$work/Variant.java" <<'JAVA'
package shadow;
public class Variant extends BootBase implements BootTag {}
JAVA
javac --release 11 -d "$work/bootstrap" "$work"/Boot*.java "$work/Variant.java" "$work/LateTag.java"
javac --release 11 -cp "$work/app" -d "$work/app" tests/fixtures/AgentHierarchyProbe.java
printf 'Main-Class: AgentHierarchyProbe\nLauncher-Agent-Class: AgentHierarchyProbe\n' >"$work/manifest"
jar cfm "$work/app.jar" "$work/manifest" -C "$work/app" shadow -C "$work/app" AgentHierarchyProbe.class
jar cf "$work/data/boot.jar" -C "$work/bootstrap" shadow
if (( $# == 0 )); then set -- "${UNJW_REFERENCE_JAVA:-java}"; fi
for java in "$@"; do
    version=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {print $3}')
    "$java" -Xshare:off "-Dextra=$work/data/boot.jar" -jar "$work/app.jar" >"$work/expected"
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    mv "$work/app.jar" "$work/removed"
    "$cli" run --allow-dir "$work/data::/data" -Dextra=/data/boot.jar "$work/app.wasm" >"$work/actual" || {
        diff -u "$work/expected" "$work/actual" || true
        exit 1
    }
    diff -u "$work/expected" "$work/actual"
    mv "$work/removed" "$work/app.jar"
    echo "PASS AgentHierarchyProbe (Java $version)"
done
