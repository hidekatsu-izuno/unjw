//! A release-specific runtime image for large counted Character scans.
//! Reuse the generated Java data, with just one release root. Neither the
//! memory nor the data segment is exported to the application.
use super::{BLOCKS, CharacterProperty as Query, PAGES, PROPERTIES, root};
use crate::JavaVersion;
use wasm_encoder::{
    BlockType, CodeSection, ConstExpr, DataSection, ExportKind, ExportSection, Function,
    FunctionSection, Instruction as W, MemArg, MemorySection, MemoryType, Module, TypeSection,
    ValType::I32,
};

pub fn compile(target: JavaVersion) -> anyhow::Result<Vec<u8>> {
    let root = root(i32::from(target.release())).unwrap();
    let mut data = Vec::with_capacity(65536);
    for page in root {
        data.extend(page.to_le_bytes());
    }
    let pages = data.len();
    for block in PAGES.iter().flatten() {
        data.extend(block.to_le_bytes());
    }
    let blocks = data.len();
    for id in BLOCKS.iter().flatten() {
        data.extend(id.to_le_bytes());
    }
    let props = data.len();
    for (bits, number) in &PROPERTIES {
        data.extend(bits.to_le_bytes());
        data.extend(number.to_le_bytes());
    }
    let size = data.len().div_ceil(65536) as u64;
    let mut types = TypeSection::new();
    types.ty().function([I32, I32], [I32]);
    let mut functions = FunctionSection::new();
    functions.function(0);
    let mut memory = MemorySection::new();
    memory.memory(MemoryType {
        minimum: size,
        maximum: Some(size),
        memory64: false,
        shared: false,
        page_size_log2: None,
    });
    let mut exports = ExportSection::new();
    exports.export("property", ExportKind::Func, 0);
    let mut body = Function::new([(1, I32)]);
    let at = |offset: usize| MemArg {
        offset: offset as u64,
        target: wasm_encoder::MemArgTarget::Memory(0),
        ordering: None,
        align: 1,
    };
    const POINT: u32 = 0;
    const KIND: u32 = 1;
    const FLAGS: u32 = 2;
    let bits = BLOCKS[0].len().ilog2() as i32;
    let page = bits + PAGES[0].len().ilog2() as i32;
    for op in [
        W::LocalGet(POINT),
        W::I32Const(0x110000),
        W::I32GeU,
        W::If(BlockType::Empty),
        W::I32Const(-1),
        W::I32Const(0),
        W::LocalGet(KIND),
        W::I32Const(Query::Directionality as i32),
        W::I32GeU,
        W::Select,
        W::Return,
        W::End,
        // Root -> page -> block -> eight-byte (flags, numeric) record.
        W::LocalGet(POINT),
        W::I32Const(page),
        W::I32ShrU,
        W::I32Const(1),
        W::I32Shl,
        W::I32Load16U(at(0)),
        W::I32Const(page - bits),
        W::I32Shl,
        W::LocalGet(POINT),
        W::I32Const(bits),
        W::I32ShrU,
        W::I32Const(PAGES[0].len() as i32 - 1),
        W::I32And,
        W::I32Or,
        W::I32Const(1),
        W::I32Shl,
        W::I32Load16U(at(pages)),
        W::I32Const(bits),
        W::I32Shl,
        W::LocalGet(POINT),
        W::I32Const(BLOCKS[0].len() as i32 - 1),
        W::I32And,
        W::I32Or,
        W::I32Const(1),
        W::I32Shl,
        W::I32Load16U(at(blocks)),
        W::I32Const(3),
        W::I32Shl,
        W::LocalSet(FLAGS),
        W::LocalGet(KIND),
        W::I32Const(Query::NumericValue as i32),
        W::I32Eq,
        W::If(BlockType::Empty),
        W::LocalGet(FLAGS),
        W::I32Load(at(props + 4)),
        W::Return,
        W::End,
        W::LocalGet(FLAGS),
        W::I32Load(at(props)),
        W::LocalSet(FLAGS),
        W::LocalGet(KIND),
        W::I32Const(Query::Type as i32),
        W::I32LtU,
        W::If(BlockType::Empty),
        W::LocalGet(FLAGS),
        W::LocalGet(KIND),
        W::I32ShrU,
        W::I32Const(1),
        W::I32And,
        W::Return,
        W::End,
        W::LocalGet(KIND),
        W::I32Const(Query::Type as i32),
        W::I32Eq,
        W::If(BlockType::Result(I32)),
        W::LocalGet(FLAGS),
        W::I32Const(15),
        W::I32ShrU,
        W::I32Const(31),
        W::I32And,
        W::Else,
        W::LocalGet(FLAGS),
        W::I32Const(20),
        W::I32ShrU,
        W::I32Const(31),
        W::I32And,
        W::I32Const(1),
        W::I32Sub,
        W::End,
        W::End,
    ] {
        body.instruction(&op);
    }
    let mut code = CodeSection::new();
    code.function(&body);
    let mut segments = DataSection::new();
    segments.active(0, &ConstExpr::i32_const(0), data);
    let mut module = Module::new();
    module
        .section(&types)
        .section(&functions)
        .section(&memory)
        .section(&exports)
        .section(&code)
        .section(&segments);
    Ok(module.finish())
}
