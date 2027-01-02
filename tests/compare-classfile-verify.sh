#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
java=${UNJW_REFERENCE_JAVA:-java}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
javac --release 25 -g -d "$work/classes" tests/fixtures/ClassFileVerifyProbe.java
mkdir "$work/cases"
javac --release 8 -Xlint:-options -d "$work/generator" tests/fixtures/ClassFormatCases.java
"$java" -cp "$work/generator" ClassFormatCases "$work/cases" 25 >/dev/null
cases=(DuplicateMethod DuplicateField BadFieldName BadMethodName SameInterface AliasInterface
       BadClinit IntfInit NativeCode MissingCode FewLocals BridgeConstructor
       FinalSealed HostMembers MembersHost InnerSelf ConstantType ConstantFloat ConstantLong
       ConstantDouble ConstantString ConstantObject ConstantArray StaticByte StaticText
       DottedClass VoidArray BadType FieldNameRef MethodNameRef MethodTypeRef WeirdMethod
       FieldMethodRef MethodFieldRef EmptyFieldName EmptyMethodType
       DuplicateCode DuplicateConstant DuplicateExceptions DuplicateParameters
       DuplicateFieldSignature DuplicateMethodSignature DuplicateSignature DuplicateSource
       DuplicateInner DuplicateEnclosing DuplicateHost DuplicateMembers DuplicateRecord
       DuplicatePermitted DuplicateBootstrap DuplicateStackMap DuplicateTypeAnnotations
       VisibleParameters InvisibleParameters DefaultValue
       LongCodeAttribute LineLength LocalVariableTableLength LocalVariableTypeTableLength
       ConstantLength ExceptionsLength ParametersLength FieldSignatureLength MethodSignatureLength
       SignatureLength SourceLength InnerLength EnclosingExtra HostLength MembersLength
       RecordLength PermittedLength)
for owner in Class Field Method Record; do
    for visibility in Visible Invisible; do
        cases+=("${owner}Runtime${visibility}Annotations" "${owner}Runtime${visibility}TypeAnnotations")
    done
done
for name in "${cases[@]}"; do
    cp "$work/cases/$name.class" "$work/classes/$name.bin"
done
cp "$work/classes/"'ClassFileVerifyProbe$Sample.class' "$work/classes/sample.bin"
cp "$work/classes/"'ClassFileVerifyProbe$Tag.class' "$work/classes/tag.bin"
# Same-length descriptors keep all pool indices and method offsets intact.
python3 - "$work/classes" <<'PYTHON'
from pathlib import Path
from struct import pack
import sys
root = Path(sys.argv[1])
data = (root / "sample.bin").read_bytes()
assert data.count(b"(I)Ljava/lang/Number;") == 1
(root / "wrong.bin").write_bytes(data.replace(b"(I)Ljava/lang/Number;", b"(I)Ljava/lang/String;"))
# Duplicate field plus two illegal field names must produce three diagnostics.
bad = (root / "DuplicateField.bin").read_bytes()
assert bad.count(b"value") == 1
(root / "Multiple.bin").write_bytes(bad.replace(b"value", b"va.ue"))
# The two SourceFile names have distinct UTF-8 entries. Add a third occurrence
# and also test repeatable marker attributes and an unknown attribute.
source = (root / "DuplicateSource.bin").read_bytes()
assert source[-18:] == pack(">HHIHHIH", 2, 11, 2, 1, 12, 2, 1)
(root / "Triple.bin").write_bytes(source[:-18] + pack(">H", 3) + source[-16:] + source[-8:])
for name in (b"Synthetic", b"Deprecated", b"VendorData"):
    tag = pack(">H", len(name)) + name
    data = source[:-18].replace(b"\x00\x0aSourceFile", tag)
    (root / (name.decode() + ".bin")).write_bytes(data + pack(">HHIHI", 2, 11, 0, 12, 0))
# The nested attributes each contain a zero u2 entry count, also valid for
# empty debug tables. Keep both copies and change just the name constant.
code = (root / "DuplicateTypeAnnotations.bin").read_bytes()
original = b"RuntimeVisibleTypeAnnotations"
key = pack(">H", len(original)) + original
assert code.count(key) == 1
for name in (b"LineNumberTable", b"LocalVariableTable", b"LocalVariableTypeTable", b"CharacterRangeTable"):
    (root / (name.decode() + ".bin")).write_bytes(code.replace(key, pack(">H", len(name)) + name))
# Change only the second payload. The parser must still see the next table
# and the verifier must report both duplicate and independent content errors.
def mutate(name, original, replacement, output):
    data = (root / (name + ".bin")).read_bytes()
    before, sep, after = data.rpartition(original)
    assert sep and original in before, name
    (root / (output + ".bin")).write_bytes(before + replacement + after)

constant = pack(">HIH", 7, 2, 10)
mutate("DuplicateConstant", constant, pack(">HIH", 7, 2, 11), "SecondConstantType")
mutate("DuplicateConstant", constant, pack(">HIHH", 7, 4, 11, 0), "SecondConstantBoth")
body = pack(">HHIBI", 0, 1, 1, 177, 0)
code_attr = pack(">HI", 7, len(body)) + body
mutate("DuplicateCode", code_attr, pack(">HIHHIBI", 7, 13, 0, 0, 1, 177, 0), "SecondLocals")
mutate("DuplicateCode", code_attr, pack(">HI", 7, 14) + body + b"\0", "SecondCodeSize")
for name, index, output in (("DuplicateExceptions", 7, "SecondExceptions"),
                             ("MethodRuntimeVisibleAnnotations", 7, "SecondAnnotations")):
    mutate(name, pack(">HIH", index, 2, 0), pack(">HIHH", index, 4, 0, 0), output)
# A malformed marker is repeatable and therefore only produces a size error.
for marker in ("Synthetic", "Deprecated", "VendorData"):
    data = (root / (marker + ".bin")).read_bytes()
    (root / (marker + "Size.bin")).write_bytes(data[:-4] + pack(">IH", 2, 0))
# Each name index is distinct. Padding the first entry must leave the
# second header readable and the second entry detectable as a duplicate.
(root / "FirstSourceSize.bin").write_bytes(source[:-16] + pack(">HIHH", 11, 4, 1, 0) + source[-8:])
PYTHON
cases+=(SecondConstantType SecondConstantBoth SecondLocals SecondCodeSize SecondExceptions
        SecondAnnotations SyntheticSize DeprecatedSize VendorDataSize FirstSourceSize)
cases+=(Multiple Triple Synthetic Deprecated VendorData
        LineNumberTable LocalVariableTable LocalVariableTypeTable CharacterRangeTable)
jar cfe "$work/app.jar" ClassFileVerifyProbe -C "$work/classes" .
"$java" -jar "$work/app.jar" "$work/classes/sample.bin" "${cases[@]}" >"$work/ref"
"$cli" wasm --java-version 25 "$work/app.jar" -o "$work/app.wasm"
"$cli" run --allow-dir "$work/classes::/data" "$work/app.wasm" -- /data/sample.bin "${cases[@]}" >"$work/actual"
diff -u "$work/ref" "$work/actual"
echo "PASS ClassFileVerifyProbe"
