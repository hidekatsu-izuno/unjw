use super::*;
fn reject<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.push(W::If(BlockType::Empty));
    throw(BAD, l, c);
    c.push(W::End)
}
fn range<R: Read + Seek>(
    slot: u32,
    min: i32,
    max: i32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    c.extend([
        W::LocalGet(slot),
        W::I32Const(min),
        W::I32Sub,
        W::I32Const(max - min),
        W::I32GtU,
    ]);
    reject(l, c);
}
fn select<R: Read + Seek>(yes: &str, no: &str, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    c.push(W::If(BlockType::Result(PAYLOAD)));
    constant(OP, yes, l, c);
    c.push(W::Else);
    constant(OP, no, l, c);
    c.push(W::End)
}
pub(super) fn matches_op(k: Kind, index: usize, op: &str) -> bool {
    opcodes::group(index)
        == match k {
            ArrayLoadInstruction => "ARRAY_LOAD",
            ArrayStoreInstruction => "ARRAY_STORE",
            BranchInstruction => "BRANCH",
            ConvertInstruction => "CONVERT",
            FieldInstruction => "FIELD_ACCESS",
            InvokeInstruction => "INVOKE",
            JsrInstruction => "DISCONTINUED_JSR",
            RetInstruction => "DISCONTINUED_RET",
            LoadInstruction => "LOAD",
            StoreInstruction => "STORE",
            OperatorInstruction => "OPERATOR",
            MonitorInstruction => "MONITOR",
            ReturnInstruction => "RETURN",
            StackInstruction => "STACK",
            TypeCheckInstruction => "TYPE_CHECK",
            IntrinsicConstantInstruction => return op.contains("CONST_"),
            ArgumentConstantInstruction => return matches!(op, "BIPUSH" | "SIPUSH"),
            LoadConstantInstruction => return op.starts_with("LDC"),
            _ => return false,
        }
}
pub(super) fn variants(k: Kind) -> impl Iterator<Item = &'static str> {
    opcodes::constants(opcodes::Class::Opcode)
        .iter()
        .copied()
        .enumerate()
        .filter(move |&(i, n)| matches_op(k, i, n))
        .map(|(_, n)| n)
}
pub(super) fn letter(ch: u8) -> &'static str {
    match ch {
        b'I' => "INT",
        b'L' => "LONG",
        b'F' => "FLOAT",
        b'D' => "DOUBLE",
        b'B' => "BYTE",
        b'C' => "CHAR",
        b'S' => "SHORT",
        b'R' => "VOID",
        _ => "REFERENCE",
    }
}
fn same<R: Read + Seek>(
    slot: u32,
    kind: Builtin,
    name: &str,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    c.push(W::LocalGet(slot));
    constant(kind, name, l, c);
    c.push(W::RefEq)
}
fn typed<R: Read + Seek>(kind: Kind, l: &mut Linker<R>, c: &mut Vec<W<'static>>) {
    for op in variants(kind) {
        let bytes = op.as_bytes();
        let first = letter(bytes[0]);
        same(0, TYPE, first, l, c);
        if first == "INT" {
            for sub in ["BOOLEAN", "BYTE", "SHORT", "CHAR"] {
                same(0, TYPE, sub, l, c);
                c.push(W::I32Or)
            }
        }
        if kind == ConvertInstruction {
            same(1, TYPE, letter(bytes[2]), l, c);
            c.push(W::I32And);
        }
        if matches!(kind, LoadInstruction | StoreInstruction) {
            c.push(W::LocalGet(1));
            if let Some((_, suffix)) = op.split_once('_') {
                if suffix == "W" {
                    c.extend([W::I32Const(255), W::I32GtU]);
                } else {
                    c.extend([W::I32Const(suffix.parse().unwrap()), W::I32Eq]);
                }
            } else {
                c.extend([W::I32Const(4), W::I32Sub, W::I32Const(252), W::I32LtU]);
            }
            c.push(W::I32And)
        }
        c.push(W::If(BlockType::Empty));
        constant(OP, op, l, c);
        let mut a = std::array::from_fn(|_| None);
        if matches!(kind, LoadInstruction | StoreInstruction) {
            a[0] = Some(W::LocalGet(1));
        }
        construct(kind, a, l, c);
        c.extend([W::Return, W::End]);
    }
    throw(BAD, l, c);
}
pub(super) fn emit<R: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let Method(_, _, d, _) = m;
    let (params, ret) = d[1..].split_once(')').unwrap();
    let k = lookup(ret.trim_end_matches(';'))?;
    let mut n = 0;
    let mut rest = params;
    while !rest.is_empty() {
        if rest.starts_with('L') {
            nonnull(n, l, c);
            rest = rest.split_once(';').unwrap().1;
        } else {
            rest = &rest[1..];
        }
        n += 1;
    }
    let explicit = params.starts_with("Ljava/lang/classfile/Opcode;");
    let typed_form =
        params.starts_with("Ljava/lang/classfile/TypeKind;") && k != NewPrimitiveArrayInstruction;
    if matches!(
        k,
        LoadInstruction
            | StoreInstruction
            | RetInstruction
            | IncrementInstruction
            | LocalVariable
            | LocalVariableType
    ) {
        range((explicit || typed_form) as u32, 0, 65535, l, c);
    }
    if typed_form {
        typed(k, l, c);
        return Ok(vec![]);
    }
    let mut locals = vec![];
    let start = explicit as u32;
    let mut args =
        std::array::from_fn(|i| ((i as u32) + start < n).then_some(W::LocalGet(i as u32 + start)));
    if explicit {
        c.push(W::I32Const(0));
        for op in variants(k) {
            same(0, OP, op, l, c);
            if matches!(k, LoadInstruction | StoreInstruction | RetInstruction)
                && !op.ends_with("_W")
            {
                c.push(W::LocalGet(1));
                if let Some((_, slot)) = op.split_once('_') {
                    c.extend([W::I32Const(slot.parse()?), W::I32Eq]);
                } else {
                    c.extend([W::I32Const(256), W::I32LtU]);
                }
                c.push(W::I32And);
            }
            c.push(W::I32Or)
        }
        c.push(W::I32Eqz);
        reject(l, c);
        if k == LoadConstantInstruction {
            // LDC has a single unsigned operand byte. A larger index
            // would silently select a different constant when written.
            same(0, OP, "LDC", l, c);
            c.extend([
                W::If(BlockType::Empty),
                W::LocalGet(1),
                W::Call(virtual_call(
                    Builtin::ClassFileApi(class_file::Class::PoolEntry),
                    "index",
                    "()I",
                    l,
                )?),
                W::I32Const(255),
                W::I32GtU,
            ]);
            reject(l, c);
            c.push(W::End);
        }
        if k == ArgumentConstantInstruction {
            same(0, OP, "BIPUSH", l, c);
            c.push(W::If(BlockType::Empty));
            range(1, -128, 127, l, c);
            c.push(W::Else);
            range(1, -32768, 32767, l, c);
            c.push(W::End);
        }
        c.push(W::LocalGet(0));
    } else {
        match k {
            IncrementInstruction => {
                range(1, -32768, 32767, l, c);
                c.extend([
                    W::LocalGet(0),
                    W::I32Const(255),
                    W::I32GtU,
                    W::LocalGet(1),
                    W::I32Const(128),
                    W::I32Add,
                    W::I32Const(255),
                    W::I32GtU,
                    W::I32Or,
                ]);
                select("IINC_W", "IINC", l, c)
            }
            RetInstruction => {
                c.extend([W::LocalGet(0), W::I32Const(255), W::I32GtU]);
                select("RET_W", "RET", l, c)
            }
            NewPrimitiveArrayInstruction => {
                for t in ["VOID", "REFERENCE"] {
                    same(0, TYPE, t, l, c);
                    reject(l, c)
                }
                constant(OP, "NEWARRAY", l, c)
            }
            NewMultiArrayInstruction => {
                range(1, 1, 255, l, c);
                constant(OP, "MULTIANEWARRAY", l, c)
            }
            NewObjectInstruction => constant(OP, "NEW", l, c),
            NewReferenceArrayInstruction => constant(OP, "ANEWARRAY", l, c),
            NopInstruction => constant(OP, "NOP", l, c),
            ThrowInstruction => constant(OP, "ATHROW", l, c),
            JsrInstruction => constant(OP, "JSR", l, c),
            InvokeDynamicInstruction => constant(OP, "INVOKEDYNAMIC", l, c),
            LookupSwitchInstruction => constant(OP, "LOOKUPSWITCH", l, c),
            TableSwitchInstruction => {
                c.extend([W::LocalGet(0), W::LocalGet(1), W::I32GtS]);
                reject(l, c);
                constant(OP, "TABLESWITCH", l, c)
            }
            _ => c.push(NIL),
        }
    }
    match k {
        FieldInstruction | InvokeInstruction if n > 2 => {
            let invoke = k == InvokeInstruction;
            let itf = invoke.then_some(n - 1);
            if params.contains("NameAndTypeEntry;") {
                memberentry::create_member_nat(invoke, 1, 2, itf, l, c)?;
            } else {
                memberentry::create_member(invoke, 1, 2, 3, itf, l, c)?;
            }
            locals.push(PAYLOAD);
            c.push(W::LocalSet(n));
            args = std::array::from_fn(|_| None);
            args[0] = Some(W::LocalGet(n));
        }
        TypeCheckInstruction if params.contains("ClassDesc;") => {
            memberentry::class_entry(1, l, c)?;
            locals.push(PAYLOAD);
            c.push(W::LocalSet(n));
            args[0] = Some(W::LocalGet(n));
        }
        LineNumber => {
            range(0, 0, 65535, l, c);
        }
        ExceptionCatch if n == 3 => {
            args[3] = Some(W::Call(static_call(
                class,
                contract("java/util/Optional"),
                "empty",
                "()Ljava/util/Optional;",
                l,
            )?));
        }
        LocalVariable | LocalVariableType if params.contains("Ljava/lang/String;") => {
            c.push(W::LocalGet(1));
            c.extend(class_file::unbound_utf8(l));
            c.extend([W::LocalSet(n), W::LocalGet(2)]);
            let (owner, method) = if k == LocalVariable {
                ("java/lang/constant/ClassDesc", "descriptorString")
            } else {
                ("java/lang/classfile/Signature", "signatureString")
            };
            c.extend([
                W::Call(virtual_call(
                    contract(owner),
                    method,
                    "()Ljava/lang/String;",
                    l,
                )?),
            ]);
            c.extend(class_file::unbound_utf8(l));
            c.push(W::LocalSet(n + 1));
            locals.extend([PAYLOAD, PAYLOAD]);
            args[1] = Some(W::LocalGet(n));
            args[2] = Some(W::LocalGet(n + 1));
        }
        _ => {}
    }
    construct(k, args, l, c);
    Ok(locals)
}
