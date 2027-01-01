//! Cache each batch lazily. Only misses dispatch on the literal number.
use std::io::{Read, Seek};

use wasm_encoder::{BlockType, Instruction as W, ValType};

use super::super::{Body, Linker, TextData, Value};
use super::ARMS_PER_FUNCTION;
use crate::wasm::bytecode::{documents::cast, exceptions::PAYLOAD};

#[derive(Default)]
pub(in super::super) struct LiteralSlots {
    current: Option<(u32, u32, u8)>,
}

impl LiteralSlots {
    pub(in super::super) fn allocate<R: Read + Seek>(
        &mut self,
        linker: &mut Linker<R>,
        string: u32,
        segment: u32,
    ) -> (u32, Option<(u32, u8)>) {
        // Don't introduce an array type just for strings. Split modules
        // require independent ownership of both literals and data segments.
        if let Some(storage) = linker.classes.reference_array()
            && linker.literal_indices.len() >= 16
            && !crate::wasm::split::enabled()
        {
            let (_, global, arm) = self
                .current
                .filter(|&(id, _, next)| id == segment && next < ARMS_PER_FUNCTION)
                .unwrap_or_else(|| (segment, linker.global(Value::Ref(storage)), 0));
            self.current = Some((segment, global, arm + 1));
            (global, Some((storage, arm)))
        } else {
            (linker.global(Value::Ref(string)), None)
        }
    }
}

pub(in super::super) struct LiteralPool {
    storage: u32,
    global: u32,
    chars: u32,
    pub(super) string: u32,
    intern: Option<u32>,
    pub(super) entries: Vec<TextData>,
}

impl LiteralPool {
    pub(in super::super) fn new(
        storage: u32,
        global: u32,
        chars: u32,
        string: u32,
        intern: Option<u32>,
    ) -> Self {
        Self {
            storage,
            global,
            chars,
            string,
            intern,
            entries: Vec::new(),
        }
    }

    pub(super) fn body(self) -> Body {
        let count = self.entries.len() as u32;
        let segment = self.entries[0].segment;
        let mut code = vec![
            W::GlobalGet(self.global),
            W::RefIsNull,
            W::If(BlockType::Empty),
            W::I32Const(count as i32),
            W::ArrayNewDefault(self.storage),
            W::GlobalSet(self.global),
            W::End,
            W::GlobalGet(self.global),
            cast(self.storage),
            W::LocalGet(0),
            W::ArrayGet(self.storage),
            W::BrOnNonNull(0),
            W::GlobalGet(self.global),
            cast(self.storage),
            W::LocalGet(0),
            W::Block(BlockType::Result(ValType::I32)),
        ];
        // ArrayGet has already checked the selector. Each arm leaves the
        // byte offset on the stack and the Java char count in local 1.
        for _ in 0..count {
            code.push(W::Block(BlockType::Empty));
        }
        code.extend([
            W::LocalGet(0),
            W::BrTable(std::borrow::Cow::Owned((0..count - 1).collect()), count - 1),
        ]);
        for (arm, data) in self.entries.into_iter().enumerate() {
            debug_assert_eq!(data.segment, segment);
            code.extend([
                W::End,
                W::I32Const(data.length),
                W::LocalSet(1),
                W::I32Const(data.offset),
            ]);
            if arm as u32 + 1 < count {
                code.push(W::Br(count - 1 - arm as u32));
            }
        }
        code.extend([
            W::End,
            W::LocalGet(1),
            W::ArrayNewData {
                array_type_index: self.chars,
                array_data_index: segment,
            },
            W::StructNew(self.string),
        ]);
        code.extend(self.intern.map(W::Call));
        code.extend([
            W::LocalTee(2),
            W::ArraySet(self.storage),
            W::LocalGet(2),
            W::End,
        ]);
        Body::new([ValType::I32, PAYLOAD], code)
    }
}
