//! Jakarta EL overload resolution uses JavaBeans' reflection walk, with
//! separate precedence rules and a trial conversion via ExpressionFactory.
use super::*;
use crate::wasm::bytecode::{
    instant::static_call,
    servlet::Class::{ElFactory, ElIndex, ElManager},
};

const ASSIGNABLE: i32 = 1;
const COERCIBLE: i32 = 2;
pub(super) const VARIADIC: i32 = 3;

// A subtype match or boxing is weaker than an exact parameter class.
// Test this before replacing primitive formals by their boxed equivalents.
pub(super) fn exact<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    c.extend([
        W::LocalGet(RANK),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(ACTUAL),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(ASSIGNABLE),
        W::Else,
        W::LocalGet(ACTUAL),
        W::Call(virtual_call(Builtin::Object, "getClass", GET_CLASS, l)?),
        W::LocalGet(FORMAL),
        W::RefEq,
        W::I32Eqz,
        W::End,
        W::LocalSet(RANK),
        W::End,
    ]);
    Ok(())
}

// Preserve the caller's argument array. The selected method's arguments
// will be converted separately via ELContext, including custom resolvers.
pub(super) fn applicable<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<W<'static>>) -> Result<()> {
    let caller = l.classes.load_builtin(Builtin::Servlet(ElIndex));
    c.extend([
        W::LocalGet(ACTUAL),
        W::RefIsNull,
        W::If(BlockType::Result(ValType::I32)),
        W::I32Const(1),
        W::Else,
        W::LocalGet(RANK),
        W::I32Const(VARIADIC),
        W::I32Ne,
        W::If(BlockType::Empty),
        W::I32Const(COERCIBLE),
        W::LocalSet(RANK),
        W::End,
        W::Block(BlockType::Result(ValType::I32)),
    ]);
    exceptions::open_catch(c);
    c.extend([
        W::Call(static_call(
            caller,
            Builtin::Servlet(ElManager),
            "getExpressionFactory",
            "()Ljakarta/el/ExpressionFactory;",
            l,
        )?),
        W::LocalGet(ACTUAL),
        W::LocalGet(FORMAL),
        W::Call(virtual_call(
            Builtin::Servlet(ElFactory),
            "coerceToType",
            "(Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;",
            l,
        )?),
        W::Drop,
        W::I32Const(1),
        W::Br(2),
    ]);
    exceptions::close_catch(c);
    c.extend([
        W::LocalTee(ACTUAL),
        W::RefTestNonNull(HeapType::Concrete(l.exception(Builtin::Exception))),
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(ACTUAL),
        W::Throw(exceptions::TAG),
        W::End,
        W::I32Const(0),
        W::End,
        W::End,
    ]);
    Ok(())
}

// For an actual number, prefer a numeric target over an unrelated
// non-numeric one when EL conversion is required.
pub(super) fn numeric<R: Read + Seek>(
    parent: u32,
    child: u32,
    args: u32,
    assignable: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) {
    let number = l.classes.load_builtin(Builtin::Number);
    let mirror = l.class_mirror(number).1;
    c.extend([
        W::LocalGet(RANK),
        W::I32Const(COERCIBLE),
        W::I32GeU,
        W::If(BlockType::Result(ValType::I32)),
        W::LocalGet(ARGUMENTS),
        cast(args),
        W::LocalGet(ARG),
        W::ArrayGet(args),
        W::RefTestNonNull(HeapType::Concrete(number)),
        W::Call(mirror),
        W::LocalGet(child),
        W::Call(assignable),
        W::I32And,
        W::Call(mirror),
        W::LocalGet(parent),
        W::Call(assignable),
        W::I32Eqz,
        W::I32And,
        W::LocalGet(child),
        W::LocalGet(parent),
        W::Call(assignable),
        W::I32Eqz,
        W::I32And,
        W::Else,
        W::I32Const(0),
        W::End,
        W::I32Or,
    ]);
}
