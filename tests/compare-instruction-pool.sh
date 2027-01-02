#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 25 -g -d "$work/classes" tests/fixtures/InstructionPoolProbe.java
cp "$work/classes/"'InstructionPoolProbe$Sample.class' "$work/classes/sample.bin"
# Emit ldc operands that javac normally only places in bootstrap arguments.
cat >"$work/Generate.java" <<'JAVA'
import java.lang.classfile.ClassFile;
import java.lang.constant.*;
import java.nio.file.*;
import static java.lang.constant.ConstantDescs.*;

class Generate {
    public static void main(String[] args) throws Exception {
        var bytes = ClassFile.of().build(ClassDesc.of("Loads"), builder ->
            builder.withMethodBody("load", MethodTypeDesc.of(CD_void), ClassFile.ACC_STATIC,
                code -> {
                    code.ldc(MethodTypeDesc.of(CD_String, CD_int)).pop();
                    code.ldc(BSM_NULL_CONSTANT).pop();
                    code.ldc(DynamicConstantDesc.ofNamed(BSM_NULL_CONSTANT, "nil", CD_String)).pop();
                    for (int i = 0; i < 130; i++) code.ldc("item" + i).pop();
                    code.return_();
                }));
        Files.write(Path.of(args[0]), bytes);
    }
}
JAVA
"$java" "$work/Generate.java" "$work/classes/loads.bin"
jar cfe "$work/app.jar" InstructionPoolProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" >"$work/ref"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "" "$work/app.wasm" >"$work/actual"
diff -u "$work/ref" "$work/actual"
echo "PASS InstructionPoolProbe"
