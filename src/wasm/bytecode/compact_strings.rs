//! Physical String storage. These helpers are shared by every method in an
//! image, including generated library code. String indices remain UTF-16 units.
use wasm_encoder::{
    BlockType, CodeSection, Function, FunctionSection, HeapType, Instruction as W, ValType,
};

use super::{exceptions::PAYLOAD, function_types::FunctionTypes, standard};

// Like the identity header, this symbolic field is resolved at final emission.
// Only consumers which explicitly support both widths request this view.
pub(super) const RAW: u32 = u32::MAX - 1;

#[derive(Clone, Copy)]
pub(super) struct Storage {
    pub string: u32,
    pub bytes: u32,
    pub chars: u32,
    pub pack: u32,
}

impl Storage {
    pub fn widen(self) -> u32 {
        self.pack + 1
    }

    pub fn emit(
        self,
        types: &mut FunctionTypes,
        functions: &mut FunctionSection,
        code: &mut CodeSection,
    ) {
        let sig = types.intern([PAYLOAD], [PAYLOAD]);
        for narrow in [true, false] {
            functions.function(sig);
            let mut body = Function::new([(1, PAYLOAD), (2, ValType::I32)]);
            for op in self.convert(narrow) {
                body.instruction(&op);
            }
            code.function(&body);
        }
    }

    fn convert(self, narrow: bool) -> Vec<W<'static>> {
        const SOURCE: u32 = 0;
        const OUTPUT: u32 = 1;
        const LEN: u32 = 2;
        const INDEX: u32 = 3;
        let (src, dst) = if narrow {
            (self.chars, self.bytes)
        } else {
            (self.bytes, self.chars)
        };
        let mut ops = vec![
            W::LocalGet(SOURCE),
            W::RefTestNonNull(HeapType::Concrete(src)),
            W::I32Eqz,
            W::If(BlockType::Empty),
            W::LocalGet(SOURCE),
            W::Return,
            W::End,
            W::LocalGet(SOURCE),
            W::RefCastNonNull(HeapType::Concrete(src)),
            W::ArrayLen,
            W::LocalSet(LEN),
        ];
        if narrow {
            // Check before allocating. A surrogate or any other wide unit
            // preserves the original array, including unpaired surrogates.
            ops.extend([
                W::Block(BlockType::Empty),
                W::Loop(BlockType::Empty),
                W::LocalGet(INDEX),
                W::LocalGet(LEN),
                W::I32GeU,
                W::BrIf(1),
                W::LocalGet(SOURCE),
                W::RefCastNonNull(HeapType::Concrete(src)),
                W::LocalGet(INDEX),
                W::ArrayGetU(src),
                W::I32Const(255),
                W::I32GtU,
                W::If(BlockType::Empty),
                W::LocalGet(SOURCE),
                W::Return,
                W::End,
                W::LocalGet(INDEX),
                W::I32Const(1),
                W::I32Add,
                W::LocalSet(INDEX),
                W::Br(0),
                W::End,
                W::End,
            ]);
        }
        ops.extend([
            W::LocalGet(LEN),
            W::ArrayNewDefault(dst),
            W::LocalSet(OUTPUT),
        ]);
        standard::convert_storage_range([src, dst], SOURCE, None, LEN, OUTPUT, INDEX, &mut ops);
        ops.extend([W::LocalGet(OUTPUT), W::End]);
        ops
    }
}
