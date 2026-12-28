//! A handle captures access at creation. Keep a private copy of the member
//! mirror so changing AccessibleObject afterwards cannot affect the handle.
use super::*;
use crate::wasm::bytecode::reflection::{ACCESSIBLE, Kind};
use field_lookup::policy;

const MEMBER: u32 = 4;
const FLAGS: u32 = 5;
const OWNER: u32 = 6;
const RECEIVER: u32 = 7;
const TEMP: u32 = 8;
const CLASS: &str = "()Ljava/lang/Class;";

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Operation {
    Invoke,
    Special,
    Construct,
    Field(Access),
}

impl Operation {
    pub(super) fn emit<R: Read + Seek>(
        self,
        lookup: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        let kind = match self {
            Self::Invoke | Self::Special => Kind::Method,
            Self::Construct => Kind::Constructor,
            Self::Field(_) => Kind::Field,
        };
        let builtin = kind.builtin();
        let class = linker.classes.load_builtin(builtin);
        let special = matches!(self, Self::Special);
        nonnull(0, linker, code);
        nonnull(1, linker, code);
        // Slots 1 and 4..8 match the shared member lookup policy.
        let parameters = if special { 3 } else { 2 };
        let mut locals = vec![PAYLOAD; (TEMP + 1 - parameters) as usize];
        locals[(FLAGS - parameters) as usize] = ValType::I32;
        code.extend([
            W::LocalGet(1),
            W::LocalSet(MEMBER),
            W::LocalGet(MEMBER),
            W::Call(virtual_call(builtin, "getDeclaringClass", CLASS, linker)?),
            W::LocalTee(OWNER),
            W::LocalTee(RECEIVER),
            W::LocalSet(1),
            W::LocalGet(MEMBER),
            W::Call(virtual_call(builtin, "getModifiers", "()I", linker)?),
            W::LocalSet(FLAGS),
        ]);
        if special {
            nonnull(2, linker, code);
            code.extend([
                W::LocalGet(FLAGS),
                W::I32Const(i32::from(STATIC)),
                W::I32And,
                W::If(BlockType::Empty),
            ]);
            throw(Builtin::IllegalAccessException, linker, code);
            code.extend([
                W::End,
                W::LocalGet(0),
                W::LocalGet(OWNER),
                W::LocalGet(MEMBER),
                W::Call(virtual_call(
                    builtin,
                    "getName",
                    "()Ljava/lang/String;",
                    linker,
                )?),
            ]);
            signature(builtin, lookup, linker, code)?;
            code.extend([W::LocalGet(2), W::Call(linker.find_reflected_special())]);
            return Ok(locals);
        }

        code.push(W::Block(BlockType::Empty));
        // unreflectVarHandle always checks Lookup privileges, regardless of
        // the Field's accessible flag.
        if !matches!(self, Self::Field(Access::Variable)) {
            field(class, ACCESSIBLE, MEMBER, code);
            code.push(W::BrIf(0));
        }
        locals.extend(policy::reference_access(lookup, TEMP, linker, code)?);
        policy::member_access(
            [FLAGS, OWNER, RECEIVER, TEMP],
            kind == Kind::Constructor,
            None,
            linker,
            code,
        )?;
        code.push(W::End);
        if matches!(self, Self::Field(Access::Setter)) {
            code.extend([
                W::LocalGet(FLAGS),
                W::I32Const(i32::from(FINAL)),
                W::I32And,
                W::If(BlockType::Empty),
            ]);
            field(class, ACCESSIBLE, MEMBER, code);
            code.extend([
                W::I32Eqz,
                W::LocalGet(FLAGS),
                W::I32Const(i32::from(STATIC)),
                W::I32And,
                W::I32Or,
            ]);
            if linker.classes.target_release() >= 17 {
                for query in ["isRecord", "isHidden"] {
                    code.extend([
                        W::LocalGet(OWNER),
                        W::Call(virtual_call(Builtin::Class, query, "()Z", linker)?),
                        W::I32Or,
                    ]);
                }
            }
            code.push(W::If(BlockType::Empty));
            throw(Builtin::IllegalAccessException, linker, code);
            code.extend([W::End, W::End]);
        }

        for index in 0..linker.classes.field_types(class).count() as u32 {
            if index == ACCESSIBLE {
                code.push(W::I32Const(1));
            } else {
                field(class, index, MEMBER, code);
            }
        }
        code.extend([W::StructNew(class), W::LocalSet(MEMBER)]);
        if kind == Kind::Field {
            code.extend([
                W::LocalGet(MEMBER),
                W::Call(virtual_call(builtin, "getType", CLASS, linker)?),
                W::LocalSet(3),
            ]);
        } else {
            signature(builtin, lookup, linker, code)?;
            code.push(W::LocalSet(3));
        }
        if kind == Kind::Constructor {
            linker.enable_constructor_handles()?;
            code.extend([
                W::LocalGet(3),
                W::LocalGet(MEMBER),
                W::I32Const(member::CONSTRUCTOR),
            ]);
            varargs::finish_member(FLAGS, TEMP, linker, code);
        } else {
            code.extend([
                W::LocalGet(FLAGS),
                W::I32Const(i32::from(STATIC)),
                W::I32And,
                W::If(BlockType::Result(PAYLOAD)),
            ]);
            for is_static in [true, false] {
                if !is_static {
                    code.push(W::Else);
                }
                match self {
                    Self::Invoke => member::finish_method(is_static, linker, code)?,
                    Self::Field(Access::Variable) => {
                        if is_static {
                            field_lookup::initialize_static(OWNER, true, linker, code);
                            code.extend([W::RefNull(NULL_REF), W::LocalSet(RECEIVER)]);
                        }
                        field_lookup::variable(MEMBER, RECEIVER, FLAGS, linker, code);
                    }
                    Self::Field(access) => fields::create(
                        is_static,
                        access == Access::Setter,
                        lookup,
                        MEMBER,
                        RECEIVER,
                        linker,
                        code,
                    )?,
                    _ => unreachable!(),
                }
            }
            code.push(W::End);
        }
        Ok(locals)
    }
}

fn signature<R: Read + Seek>(
    builtin: Builtin,
    lookup: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    if builtin == Builtin::ReflectConstructor {
        code.push(W::LocalGet(OWNER));
    } else {
        code.extend([
            W::LocalGet(MEMBER),
            W::Call(virtual_call(builtin, "getReturnType", CLASS, linker)?),
        ]);
    }
    code.extend([
        W::LocalGet(MEMBER),
        W::Call(virtual_call(
            builtin,
            "getParameterTypes",
            "()[Ljava/lang/Class;",
            linker,
        )?),
        W::Call(static_call(
            lookup,
            method_type::BUILTIN,
            "methodType",
            "(Ljava/lang/Class;[Ljava/lang/Class;)Ljava/lang/invoke/MethodType;",
            linker,
        )?),
    ]);
    Ok(())
}

// revealDirect needs the actual descriptor and flags, even when the public
// reflection API chooses a more specific covariant return type.
pub(super) fn exact_mirror<R: Read + Seek>(
    slot: u32,
    kind_id: u32,
    mirror: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let handle = linker.classes.load_builtin(HANDLE);
    nonnull(slot, linker, code);
    varargs::member_target(slot, mirror, kind_id, linker, code)?;
    code.push(W::Block(BlockType::Result(PAYLOAD)));
    field(handle, KIND, slot, code);
    code.extend([
        W::LocalTee(kind_id),
        W::I32Const(direct::BASE),
        W::I32GeS,
        W::If(BlockType::Empty),
        W::LocalGet(kind_id),
        W::I32Const(direct::BASE),
        W::I32Sub,
        W::Call(linker.direct_handle_member()?),
        W::LocalTee(mirror),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(mirror),
        W::Br(2),
        W::End,
        W::End,
    ]);
    field(handle, TARGET, slot, code);
    code.push(W::LocalSet(mirror));
    special::is_conflict(handle, slot, code);
    member::static_pair(handle, slot, code);
    code.push(W::I32Or);
    let pair = linker.classes.load("[Ljava/lang/Object;")?;
    code.extend([
        W::If(BlockType::Empty),
        W::LocalGet(mirror),
        cast(pair),
        W::I32Const(0),
        W::ArrayGet(pair),
        W::LocalTee(mirror),
        W::RefTestNonNull(wasm_encoder::HeapType::I31),
        W::If(BlockType::Empty),
        W::LocalGet(mirror),
        W::RefCastNonNull(wasm_encoder::HeapType::I31),
        W::I31GetU,
        W::Call(linker.direct_handle_member()?),
        W::LocalSet(mirror),
        W::End,
        W::End,
    ]);
    for kind in Kind::ALL {
        let class = linker.builtin_instance(kind.builtin());
        let (low, high) = match kind {
            Kind::Method => (member::STATIC_METHOD, member::SPECIAL_METHOD),
            Kind::Constructor => (member::CONSTRUCTOR, member::CONSTRUCTOR),
            Kind::Field => (fields::PUT_STATIC, fields::GET_FIELD),
        };
        code.extend([
            W::LocalGet(kind_id),
            W::I32Const(low),
            W::I32Sub,
            W::I32Const(high - low),
            W::I32LeU,
            W::If(BlockType::Empty),
        ]);
        for index in 0..linker.classes.field_types(class).count() as u32 {
            if index == ACCESSIBLE {
                code.push(W::I32Const(0));
            } else {
                field(class, index, mirror, code);
            }
        }
        code.extend([W::StructNew(class), W::Br(1), W::End]);
    }
    crate::wasm::bytecode::exceptions::throw_new_with_message(
        linker.exception(Builtin::IllegalArgumentException),
        W::Call(concat::word("not a direct method handle", linker)),
        code,
    );
    code.extend([W::End, W::LocalSet(mirror)]);
    Ok(())
}

/// The invocation mirror has its accessible flag set by the originating
/// lookup. Reflection returns a fresh mirror with ordinary access checks.
pub(super) fn reflect_as<R: Read + Seek>(
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    const KIND_ID: u32 = 2;
    const MIRROR: u32 = 3;
    exact_mirror(1, KIND_ID, MIRROR, linker, code)?;
    let method = Builtin::Method;
    let method_class = linker.classes.load_builtin(method);
    code.extend([
        W::LocalGet(MIRROR),
        W::RefTestNonNull(wasm_encoder::HeapType::Concrete(method_class)),
        W::If(BlockType::Empty),
        W::LocalGet(MIRROR),
        W::Call(virtual_call(method, "isBridge", "()Z", linker)?),
        W::If(BlockType::Empty),
        W::LocalGet(MIRROR),
        W::Call(virtual_call(method, "getModifiers", "()I", linker)?),
        W::I32Const(i32::from(crate::java::classfile::PUBLIC)),
        W::I32And,
        W::If(BlockType::Result(PAYLOAD)),
    ]);
    for public in [true, false] {
        if !public {
            code.push(W::Else);
        }
        code.extend([
            W::LocalGet(MIRROR),
            W::Call(virtual_call(method, "getDeclaringClass", CLASS, linker)?),
            W::LocalGet(MIRROR),
            W::Call(virtual_call(
                method,
                "getName",
                "()Ljava/lang/String;",
                linker,
            )?),
            W::LocalGet(MIRROR),
            W::Call(virtual_call(
                method,
                "getParameterTypes",
                "()[Ljava/lang/Class;",
                linker,
            )?),
            W::Call(linker.scoped_method_lookup(public)),
        ]);
    }
    code.extend([W::End, W::LocalSet(MIRROR), W::End, W::End]);
    nonnull(0, linker, code);
    code.extend([
        W::LocalGet(0),
        W::LocalGet(MIRROR),
        W::Call(virtual_call(
            Builtin::Class,
            "cast",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            linker,
        )?),
    ]);
    Ok(vec![ValType::I32, PAYLOAD])
}
