#!/usr/bin/env bash
# Measure generated code with repeated constraints shared by two sequences.
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
repo="${MAVEN_REPO_LOCAL:-$HOME/.m2/repository}"
api="$repo/jakarta/validation/jakarta.validation-api/3.1.1/jakarta.validation-api-3.1.1.jar"
cli=target/debug/unjw
for count in 1 128; do
    {
        cat <<'JAVA'
import jakarta.validation.*;
import jakarta.validation.constraints.NotNull;
public class Shared {
    interface A {}
    interface B {}
    @GroupSequence({A.class, B.class}) interface Left {}
    @GroupSequence({B.class, A.class}) interface Right {}
JAVA
        for ((i=0; i<count; ++i)); do
            echo "    @NotNull(groups={A.class,B.class}) String f$i = \"ok\";"
        done
        cat <<'JAVA'
    public static void main(String[] args) {
        try (var factory = Validation.buildDefaultValidatorFactory()) {
            var validator = factory.getValidator();
            var bean = new Shared();
            if (!validator.validate(bean, Left.class, Right.class).isEmpty()) throw new AssertionError();
            bean.f0 = null;
            if (validator.validate(bean, Left.class, Right.class).size() != 1) throw new AssertionError();
            System.out.println("PASS");
        }
    }
}
JAVA
    } > "$work/Shared.java"
    javac --release 17 -cp "$api" -d "$work/classes" "$work/Shared.java"
    jar cfe "$work/app.jar" Shared -C "$work/classes" .
    "$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
    printf '%s fields\t%s bytes\n' "$count" "$(wc -c < "$work/app.wasm")"
    "$cli" run "$work/app.wasm" | grep -Fx PASS
done
