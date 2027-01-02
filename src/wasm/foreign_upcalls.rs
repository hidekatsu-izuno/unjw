//! The store-local WasmGC registry for Java foreign callbacks.

use wasm_encoder::{
    BlockType, CodeSection, ConstExpr, ExportKind, ExportSection, FieldType,
    Function, FunctionSection, GlobalSection, GlobalType, HeapType, Instruction as W, Module,
    RefType, StorageType, TypeSection, ValType,
};

pub const MODULE: &str = "unjw:runtime/foreign-upcalls";

/// Checks whether a core module or component imports the foreign callback registry.
pub fn used(bytes: &[u8]) -> bool {
    use wasmparser::{Parser, Payload};

    Parser::new(0)
        .parse_all(bytes)
        .map_while(Result::ok)
        .any(|payload| match payload {
            Payload::ImportSection(section) => section
                .into_imports()
                .flatten()
                .any(|import| import.module == MODULE),
            _ => false,
        })
}

const EQ: ValType = ValType::Ref(RefType::EQREF);
const CALLBACK_REF: ValType = ValType::Ref(RefType::FUNCREF);
const ENTRY: u32 = 1;
const FRAME: u32 = 2;
const ENTRY_REF: ValType = ValType::Ref(RefType {
    nullable: true,
    heap_type: HeapType::Concrete(ENTRY),
});

#[cfg(feature = "compiler")]
pub(super) fn component_instance(builder: &mut wasm_encoder::ComponentBuilder) -> u32 {
    let module = builder.core_module_raw(None, &registry());
    builder.core_instantiate(None, module, [])
}

/// Builds the core module supplied to modules importing [`MODULE`].
pub fn registry() -> Vec<u8> {
    use ValType::{I32, I64};
    const FIND: u32 = IMPORTS;
    const HEAD: u32 = 0;
    const NEXT_ADDRESS: u32 = 1;

    let mut types = TypeSection::new();
    callback_type(&mut types);
    types.ty().struct_(
        [I64, EQ, CALLBACK_REF, ENTRY_REF]
            .into_iter()
            .enumerate()
            .map(|(index, ty)| FieldType {
                element_type: StorageType::Val(ty),
                mutable: index == 3,
            }),
    );
    types.ty().array(&StorageType::Val(I64), true);
    let mut functions = FunctionSection::new();
    let mut exports = ExportSection::new();
    for (index, operation) in Operation::ALL.into_iter().enumerate() {
        let (name, params, result) = operation.signature();
        types
            .ty()
            .function(params.iter().copied(), result.iter().copied());
        functions.function(FRAME + 1 + index as u32);
        exports.export(name, ExportKind::Func, index as u32);
    }
    types.ty().function([I64, I32], [ENTRY_REF]);
    functions.function(FRAME + 1 + FIND);
    let mut globals = GlobalSection::new();
    for (val_type, initial) in [
        (ENTRY_REF, ConstExpr::ref_null(HeapType::Concrete(ENTRY))),
        (I64, ConstExpr::i64_const(ADDRESS_BASE)),
    ] {
        globals.global(
            GlobalType {
                val_type,
                mutable: true,
                shared: false,
            },
            &initial,
        );
    }
    let mut code = CodeSection::new();
    let mut emit = |locals: &[ValType], instructions: &[W<'_>]| {
        let mut function = Function::new_with_locals_types(locals.iter().copied());
        for instruction in instructions {
            function.instruction(instruction);
        }
        function.instruction(&W::End);
        code.function(&function);
    };
    emit(
        &[I64],
        &[
            W::GlobalGet(NEXT_ADDRESS),
            W::LocalTee(2),
            W::I64Const(i64::MAX),
            W::I64Eq,
            W::If(BlockType::Empty),
            W::I64Const(0),
            W::Return,
            W::End,
            W::LocalGet(2),
            W::LocalGet(0),
            W::LocalGet(1),
            W::GlobalGet(HEAD),
            W::StructNew(ENTRY),
            W::GlobalSet(HEAD),
            W::LocalGet(2),
            W::I64Const(1),
            W::I64Add,
            W::GlobalSet(NEXT_ADDRESS),
            W::LocalGet(2),
        ],
    );
    emit(
        &[],
        &[
            W::LocalGet(0),
            W::I32Const(1),
            W::Call(FIND),
            W::RefIsNull,
            W::I32Eqz,
        ],
    );
    emit(&[], &[W::LocalGet(0), W::ArrayNewDefault(FRAME)]);
    emit(
        &[],
        &[
            W::LocalGet(0),
            W::RefCastNonNull(HeapType::Concrete(FRAME)),
            W::ArrayLen,
        ],
    );
    emit(
        &[],
        &[
            W::LocalGet(0),
            W::RefCastNonNull(HeapType::Concrete(FRAME)),
            W::LocalGet(1),
            W::ArrayGet(FRAME),
        ],
    );
    emit(
        &[],
        &[
            W::LocalGet(0),
            W::RefCastNonNull(HeapType::Concrete(FRAME)),
            W::LocalGet(1),
            W::LocalGet(2),
            W::ArraySet(FRAME),
        ],
    );
    emit(
        &[],
        &[
            W::LocalGet(0),
            W::I32Const(0),
            W::Call(FIND),
            W::RefIsNull,
            W::I32Eqz,
        ],
    );
    emit(
        &[ENTRY_REF],
        &[
            W::LocalGet(0),
            W::I32Const(0),
            W::Call(FIND),
            W::LocalTee(2),
            field(1),
            W::LocalGet(1),
            W::LocalGet(2),
            field(2),
            W::RefCastNonNull(HeapType::Concrete(0)),
            W::CallRef(0),
        ],
    );
    // The active entries form a linked list. Removing one drops the registry's
    // references to the Java target and callback, without reusing its address.
    emit(
        &[ENTRY_REF, ENTRY_REF],
        &[
            W::GlobalGet(HEAD),
            W::LocalSet(2),
            W::Loop(BlockType::Empty),
            W::LocalGet(2),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(2),
            W::Return,
            W::End,
            W::LocalGet(2),
            field(0),
            W::LocalGet(0),
            W::I64Eq,
            W::If(BlockType::Empty),
            W::LocalGet(1),
            W::If(BlockType::Empty),
            W::LocalGet(3),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::LocalGet(2),
            field(3),
            W::GlobalSet(HEAD),
            W::Else,
            W::LocalGet(3),
            W::LocalGet(2),
            field(3),
            W::StructSet {
                struct_type_index: ENTRY,
                field_index: 3,
            },
            W::End,
            W::End,
            W::LocalGet(2),
            W::Return,
            W::End,
            W::LocalGet(2),
            W::LocalTee(3),
            field(3),
            W::LocalSet(2),
            W::Br(0),
            W::End,
            W::Unreachable,
        ],
    );
    let mut module = Module::new();
    module
        .section(&types)
        .section(&functions)
        .section(&globals)
        .section(&exports)
        .section(&code);
    module.finish()
}

fn field(index: u32) -> W<'static> {
    W::StructGet {
        struct_type_index: ENTRY,
        field_index: index,
    }
}

pub(super) const ADDRESS_BASE: i64 = 1 << 62;

#[derive(Clone, Copy)]
pub(super) enum Operation {
    Register,
    Release,
    NewFrame,
    FrameLen,
    FrameGet,
    FrameSet,
    IsLive,
    Invoke,
}

pub(super) const IMPORTS: u32 = Operation::ALL.len() as u32;

pub(super) fn callback_type(types: &mut TypeSection) {
    types.ty().function([EQ, EQ], [ValType::I64]);
}

impl Operation {
    const ALL: [Self; 8] = [
        Self::Register,
        Self::Release,
        Self::NewFrame,
        Self::FrameLen,
        Self::FrameGet,
        Self::FrameSet,
        Self::IsLive,
        Self::Invoke,
    ];

    fn signature(self) -> (&'static str, &'static [ValType], &'static [ValType]) {
        use ValType::{I32, I64};
        match self {
            Self::Register => ("register", &[EQ, CALLBACK_REF], &[I64]),
            Self::Release => ("release", &[I64], &[I32]),
            Self::NewFrame => ("new-frame", &[I32], &[EQ]),
            Self::FrameLen => ("frame-len", &[EQ], &[I32]),
            Self::FrameGet => ("frame-get", &[EQ, I32], &[I64]),
            Self::FrameSet => ("frame-set", &[EQ, I32, I64], &[]),
            Self::IsLive => ("is-live", &[I64], &[I32]),
            Self::Invoke => ("invoke", &[I64, EQ], &[I64]),
        }
    }
}
