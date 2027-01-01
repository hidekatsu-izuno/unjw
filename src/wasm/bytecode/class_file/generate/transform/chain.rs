//! Each stage is a builder view whose with() calls the next transform.
//! Resolve from right to left. The schedule retains (transform, builder)
//! pairs in start order and runs them in reverse order at the end.
use super::*;
use body::reject;
use crate::wasm::bytecode::{instruction, opcodes};
const RESOLVE: &str = "(Ljava/lang/classfile/ClassFileBuilder;Ljava/lang/classfile/ClassFileTransform;Ljava/util/List;)Ljava/lang/classfile/ClassFileBuilder;";
const STAGES: [(Class, Class, Class); 4] = [
    (ClassBuilder, ChainedClassBuilder, ClassTransformImpl),
    (FieldBuilder, ChainedFieldBuilder, FieldTransformImpl),
    (MethodBuilder, ChainedMethodBuilder, MethodTransformImpl),
    (CodeBuilder, ChainedCodeBuilder, CodeTransformImpl),
];

pub(super) fn resolve<R: Read + Seek>(
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let resolve = static_call(id, TransformConsumer.builtin(), "$resolve", RESOLVE, l)?;
    // Locals 0..2 are the downstream builder, recipe and schedule.
    c.push(Loop(E));
    for (_, _, kind) in STAGES {
        let ty = l.builtin_instance(kind.builtin());
        c.extend([LocalGet(1), RefTestNonNull(HeapType::Concrete(ty)), If(E)]);
        field(ty, 2, 1, c);
        c.extend([
            LocalTee(3),
            RefIsNull,
            I32Eqz,
            If(E),
            LocalGet(3),
            call(
                Builtin::Sam(sam::SUPPLIER),
                "get",
                "()Ljava/lang/Object;",
                l,
            )?,
            LocalSet(1),
        ]);
        nonnull(1, l, c);
        c.extend([Br(2), End]);
        field(ty, 7, 1, c);
        c.extend([LocalTee(3), RefIsNull, I32Eqz, If(E), LocalGet(0)]);
        field(ty, 8, 1, c);
        c.extend([
            LocalGet(2),
            Call(resolve),
            LocalSet(0),
            LocalGet(3),
            LocalSet(1),
            Br(2),
            End,
            End,
        ]);
    }
    c.push(End);
    for i in [1, 0] {
        c.extend([
            LocalGet(2),
            LocalGet(i),
            call(LIST_T, "add", "(Ljava/lang/Object;)Z", l)?,
            Drop,
        ]);
    }
    for (builder, view, _) in STAGES {
        let ty = l.classes.load_builtin(builder.builtin());
        c.push(LocalGet(0));
        l.type_test(ty, c);
        c.extend([
            If(E),
            LocalGet(0),
            LocalGet(1),
            StructNew(l.builtin_instance(view.builtin())),
            Return,
            End,
        ]);
    }
    throw(Builtin::IllegalArgumentException, l, c);
    c.push(Unreachable);
    Ok(vec![PAYLOAD])
}

pub(super) fn apply<R: Read + Seek>(
    stream: bool,
    id: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let (list, ctor) =
        collections::constructor(id, Builtin::Collections(Collection::ArrayList), "()V", l)?;
    let size = call(LIST_T, "size", "()I", l)?;
    let get = call(LIST_T, "get", "(I)Ljava/lang/Object;", l)?;
    nonnull(1, l, c);
    nonnull(2, l, c);
    c.extend([
        StructNewDefault(list),
        LocalTee(3),
        Call(ctor),
        LocalGet(0),
        LocalGet(if stream { 1 } else { 2 }),
        LocalGet(3),
        Call(static_call(
            id,
            TransformConsumer.builtin(),
            "$resolve",
            RESOLVE,
            l,
        )?),
        LocalSet(4),
        LocalGet(3),
        size.clone(),
        LocalSet(6),
    ]);
    for start in [true, false] {
        if !start {
            if stream {
                c.extend([
                    LocalGet(2),
                    LocalGet(4),
                    call(
                        Builtin::Sam(sam::CONSUMER),
                        "accept",
                        "(Ljava/lang/Object;)V",
                        l,
                    )?,
                ]);
            } else {
                c.extend([
                    LocalGet(1),
                    call(CompoundElement.builtin(), "elementList", LIST, l)?,
                    LocalTee(7),
                    size.clone(),
                    LocalSet(9),
                ]);
                code::start(8, 9, c);
                c.extend([
                    LocalGet(4),
                    LocalGet(7),
                    LocalGet(8),
                    get.clone(),
                    call(ClassFileBuilder.builtin(), "with", WITH, l)?,
                    Drop,
                ]);
                code::end(8, c);
            }
        }
        c.extend([Block(E), Loop(E), LocalGet(5)]);
        if start {
            c.extend([LocalGet(6), I32GeU, BrIf(1)]);
        } else {
            c.extend([
                I32Eqz,
                BrIf(1),
                LocalGet(5),
                I32Const(2),
                I32Sub,
                LocalSet(5),
            ]);
        }
        c.extend([
            LocalGet(3),
            LocalGet(5),
            get.clone(),
            LocalGet(3),
            LocalGet(5),
            I32Const(1),
            I32Add,
            get.clone(),
            call(
                ClassFileTransform.builtin(),
                if start { "atStart" } else { "atEnd" },
                HOOK,
                l,
            )?,
        ]);
        if start {
            c.extend([LocalGet(5), I32Const(2), I32Add, LocalSet(5)]);
        }
        c.extend([Br(0), End, End]);
    }
    c.push(LocalGet(0));
    Ok(vec![PAYLOAD, PAYLOAD, INT, INT, PAYLOAD, INT, INT])
}

pub(in crate::wasm::bytecode::class_file) fn chained_method(
    class: Class,
    name: &str,
    desc: &str,
) -> Option<Method> {
    let &(builder, _, _) = STAGES.iter().find(|&&(_, view, _)| view == class)?;
    if builder == ClassBuilder
        && matches!(
            name,
            "withField" | "withMethod" | "withMethodBody" | "transformField" | "transformMethod"
        )
    {
        return Method::operation(DirectBuilder, name, desc)
            .or_else(|| Method::operation(ClassBuilder, name, desc));
    }
    if name == "transforming" {
        return None;
    }
    Method::operation_signatures(builder)
        .find(|&p| p == (name, desc))
        .map(|(name, desc)| Method::Transform(Op::Proxy(builder, name, desc)))
}

pub(super) fn proxy<R: Read + Seek>(
    id: u32,
    builder: Class,
    name: &str,
    desc: &str,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let args = l.signature(desc)?.params.len() as u32;
    let with = call(ClassFileBuilder.builtin(), "with", WITH, l)?;
    let mut locals = vec![];
    if builder == CodeBuilder
        && let Some(Method::Emit(body::Op::Reference(op, form @ (body::Form::Symbol | body::Form::Select)))) =
            Method::operation(builder, name, desc)
    {
        nonnull(1, l, c);
        body::symbolic_reference(op, form, l, c)?;
        return Ok(locals);
    }
    if name == "withFlags" {
        let location = match builder {
            ClassBuilder => "CLASS",
            FieldBuilder => "FIELD",
            _ => "METHOD",
        };
        c.push(LocalGet(0));
        if desc.starts_with("([") {
            locals = modules::builder::flag_mask(id, 1, 2, location, true, l, c)?;
        } else {
            c.push(LocalGet(1));
        }
        c.extend([
            Call(word(location, l)),
            Call(static_call(
                id,
                access_flag(access_flags::Class::Location),
                "valueOf",
                "(Ljava/lang/String;)Ljava/lang/reflect/AccessFlag$Location;",
                l,
            )?),
            RefNull(NULL_REF),
            StructNew(l.builtin_instance(ParsedFlags.builtin())),
            with,
        ]);
    } else if name == "withVersion" {
        c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            StructNew(l.builtin_instance(ParsedVersion.builtin())),
            with,
        ]);
    } else if name == "withSuperclass" {
        c.push(LocalGet(0));
        if desc.starts_with("(Ljava/lang/constant/") {
            c.extend([
                LocalGet(0),
                call(
                    ClassFileBuilder.builtin(),
                    "constantPool",
                    "()Ljava/lang/classfile/constantpool/ConstantPoolBuilder;",
                    l,
                )?,
                LocalGet(1),
                call(CPB, "classEntry", CLASS_DESC, l)?,
            ]);
        } else {
            c.push(LocalGet(1));
        }
        c.extend([
            StructNew(l.builtin_instance(ParsedSuperclass.builtin())),
            with,
        ]);
    } else if name == "withInterfaceSymbols" || name == "withInterfaces" {
        let result = desc.replace(
            ")Ljava/lang/classfile/ClassBuilder;",
            ")Ljava/lang/classfile/Interfaces;",
        );
        c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(static_call(
                id,
                Interfaces.builtin(),
                if name == "withInterfaces" {
                    "of"
                } else {
                    "ofSymbols"
                },
                &result,
                l,
            )?),
            with,
        ]);
    } else if builder == CodeBuilder && emit_instruction(name, desc, args, l, c)? {
        locals.push(PAYLOAD);
        c.push(with);
    } else {
        field(id, 0, 0, c);
        c.extend((1..=args).map(LocalGet));
        c.push(call(builder.builtin(), name, desc, l)?);
        if desc.ends_with("Builder;") {
            c.extend([Drop, LocalGet(0)]);
        }
    }
    Ok(locals)
}

fn emit_instruction<R: Read + Seek>(
    name: &str,
    desc: &str,
    args: u32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<bool> {
    use body::Op as Ins;
    let Some(Method::Emit(op)) = Method::operation(CodeBuilder, name, desc) else {
        return Ok(false);
    };
    let mut operands = [None; 5];
    let local = args + 1;
    let kind = match op {
        Ins::Fixed(byte) | Ins::Operand(byte) | Ins::Jump(byte) => {
            if args != 0 {
                operands[0] = Some(1);
            }
            if byte == 132 {
                operands[1] = Some(2);
            }
            if matches!(byte,21..=25|54..=58|132) {
                if byte != 132 {
                    let compact = if byte < 54 {
                        26 + (byte - 21) * 4
                    } else {
                        59 + (byte - 54) * 4
                    };
                    c.extend([
                        LocalGet(1),
                        I32Const(4),
                        I32LtU,
                        If(BlockType::Result(INT)),
                        LocalGet(1),
                        I32Const(compact),
                        I32Add,
                        Else,
                    ]);
                }
                c.extend([LocalGet(1), I32Const(255), I32GtU]);
                if byte == 132 {
                    c.extend([LocalGet(2), LocalGet(2), I32Extend8S, I32Ne, I32Or]);
                }
                c.extend([
                    If(BlockType::Result(INT)),
                    I32Const(0xc400 | byte),
                    Else,
                    I32Const(byte),
                    End,
                ]);
                if byte != 132 {
                    c.push(End);
                }
            } else {
                c.push(I32Const(byte));
            }
            opcodes::from_bytecode(l, c)?;
            c.push(LocalSet(local));
            decoded::opcode_kind(byte as u8)?.name()
        }
        Ins::Reference(byte, body::Form::Entry | body::Form::Interface) => {
            nonnull(1, l, c);
            operands[0] = Some(1);
            c.push(I32Const(byte));
            opcodes::from_bytecode(l, c)?;
            c.push(LocalSet(local));
            decoded::opcode_kind(byte as u8)?.name()
        }
        Ins::Member(member) => {
            nonnull(1, l, c);
            nonnull(2, l, c);
            let method = matches!(member, body::Member::Invoke | body::Member::InvokeSymbol);
            if matches!(member, body::Member::FieldSymbol | body::Member::InvokeSymbol) {
                return Ok(false);
            }
            c.extend([
                LocalGet(1),
                call(Builtin::Opcodes(opcodes::Class::Opcode), "bytecode", "()I", l)?,
                I32Const(if method { 182 } else { 178 }),
                I32Sub, I32Const(3), I32GtU,
            ]);
            reject(Builtin::IllegalArgumentException, l, c);
            operands[0] = Some(2);
            c.extend([LocalGet(1), LocalSet(local)]);
            if method { "InvokeInstruction" } else { "FieldInstruction" }
        }
        Ins::Typed(body::Typed::Multi(symbol)) => {
            nonnull(1, l, c);
            c.extend([LocalGet(2), I32Const(1), I32Sub, I32Const(254), I32GtU]);
            reject(Builtin::IllegalArgumentException, l, c);
            if symbol {
                c.extend([
                    LocalGet(0),
                    call(ClassFileBuilder.builtin(), "constantPool",
                        "()Ljava/lang/classfile/constantpool/ConstantPoolBuilder;", l)?,
                    LocalGet(1),
                    call(CPB, "classEntry", CLASS_DESC, l)?,
                    LocalSet(1),
                ]);
            }
            operands[0] = Some(1);
            operands[1] = Some(2);
            c.push(I32Const(197));
            opcodes::from_bytecode(l, c)?;
            c.push(LocalSet(local));
            "NewMultiArrayInstruction"
        }
        Ins::Load(body::Load::Entry) => {
            nonnull(1, l, c);
            operands[0] = Some(1);
            c.extend([
                LocalGet(1),
                call(LoadableConstantEntry.builtin(), "typeKind", "()Ljava/lang/classfile/TypeKind;", l)?,
                call(Builtin::Opcodes(opcodes::Class::TypeKind), "slotSize", "()I", l)?,
                I32Const(2), I32Eq, If(BlockType::Result(INT)),
                I32Const(20), Else,
                I32Const(19), I32Const(18), LocalGet(1),
                call(PoolEntry.builtin(), "index", "()I", l)?,
                I32Const(255), I32GtU, Select, End,
            ]);
            opcodes::from_bytecode(l, c)?;
            c.push(LocalSet(local));
            "LoadConstantInstruction"
        }
        Ins::Line => {
            operands[0] = Some(1);
            "LineNumber"
        }
        Ins::Bind => {
            operands[0] = Some(1);
            "LabelTarget"
        }
        Ins::Branch => {
            operands[0] = Some(2);
            c.extend([LocalGet(1), LocalSet(local)]);
            "BranchInstruction"
        }
        _ => return Ok(false),
    };
    c.push(LocalGet(0));
    instruction::new_decoded(kind, local, operands, l, c)?;
    Ok(true)
}
