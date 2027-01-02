//! Shared WasmGC loop operation. Only the runtime instantiates this module.
use super::{
    Builtin, CURSOR, Class, ELEMENTS, EXPECTED, LAST, LIST, MOD_COUNT, PAYLOAD, SIZE, set,
};
use crate::{
    java::{JavaVersion, binary_archive::BinaryArchive},
    wasm::{
        bytecode::{classes::Classes, identity, link::NULL_REF},
        dynamic_class::BuiltinAbi,
    },
};
use wasm_encoder::{
    BlockType, CodeSection, ExportKind, ExportSection, Function, FunctionSection, HeapType,
    Instruction as W, Module, RefType, TypeSection, ValType,
};

/// Return (element, 1), (null, 0) at end, or (null, -1) for Java dispatch.
/// No state may change on a miss. In particular hasNext ignores modCount.
pub fn compile_array_list_step(target: JavaVersion) -> anyhow::Result<Vec<u8>> {
    let jar = zip::ZipWriter::new(std::io::Cursor::new(Vec::new())).finish()?;
    let archive = BinaryArchive::open(jar, target, false)?;
    let mut classes = Classes::new(archive, target, false);
    classes.set_builtin_abi(BuiltinAbi::SharedState);
    let iter = classes.load_builtin(Builtin::Collections(Class::ArrayListIterator));
    let list = classes.load_builtin(Builtin::Collections(Class::ArrayList));
    classes.load("[Ljava/lang/Object;")?;
    let data = classes.reference_array().unwrap();
    let mut types = TypeSection::new();
    classes.emit(&mut types, true)?;
    types.ty().function([PAYLOAD], [PAYLOAD, ValType::I32]);
    let mut functions = FunctionSection::new();
    functions.function(classes.count());
    let mut exports = ExportSection::new();
    exports.export("step", ExportKind::Func, 0);
    let local = |id| {
        ValType::Ref(RefType {
            nullable: true,
            heap_type: HeapType::Concrete(id),
        })
    };
    let mut body = Function::new([(1, local(iter)), (1, local(list)), (2, ValType::I32)]);
    const IT: u32 = 1;
    const OWNER: u32 = 2;
    const INDEX: u32 = 3;
    const LENGTH: u32 = 4;
    let get = |struct_type_index, field_index| W::StructGet {
        struct_type_index,
        field_index,
    };
    let mut layout = identity::Layout::new(true, 1);
    for op in [
        W::Block(BlockType::Empty),
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(iter)),
        W::I32Eqz,
        W::BrIf(0),
        W::LocalGet(0),
        W::RefCastNonNull(HeapType::Concrete(iter)),
        W::LocalTee(IT),
        get(iter, LIST),
        W::RefCastNonNull(HeapType::Concrete(list)),
        W::LocalTee(OWNER),
        get(list, SIZE),
        W::LocalTee(LENGTH),
        W::LocalGet(IT),
        get(iter, CURSOR),
        W::LocalTee(INDEX),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::RefNull(NULL_REF),
        W::I32Const(0),
        W::Return,
        W::End,
        W::LocalGet(INDEX),
        W::LocalGet(LENGTH),
        W::I32GtU,
        W::BrIf(0),
        W::LocalGet(IT),
        get(iter, EXPECTED),
        W::LocalGet(OWNER),
        get(list, MOD_COUNT),
        W::I32Ne,
        W::BrIf(0),
        W::LocalGet(OWNER),
        get(list, ELEMENTS),
        W::RefCastNonNull(HeapType::Concrete(data)),
        W::LocalGet(INDEX),
        W::ArrayGet(data),
        W::LocalGet(IT),
        W::LocalGet(INDEX),
        W::I32Const(1),
        W::I32Add,
        set(iter, CURSOR),
        W::LocalGet(IT),
        W::LocalGet(INDEX),
        set(iter, LAST),
        W::I32Const(1),
        W::Return,
        W::End,
        W::RefNull(NULL_REF),
        W::I32Const(-1),
        W::End,
    ] {
        body.instruction(&layout.instruction(op));
    }
    let mut code = CodeSection::new();
    code.function(&body);
    let mut module = Module::new();
    module
        .section(&types)
        .section(&functions)
        .section(&exports)
        .section(&code);
    Ok(module.finish())
}
