//! Direct `struct.new` lowering for trivial constructors of `Object` subclasses.
//!
//! When `new C(args...)` allocates a direct `java/lang/Object` subclass whose
//! `<init>` only calls `Object.<init>()` and stores each parameter into the
//! corresponding instance field in struct layout order, replace:
//!   `call $clinit; struct.new_default $C; dup; <args...>; call $C.<init>`
//! with:
//!   `call $clinit; <args...>; struct.new $C`
//!
//! This runs after `scalar_pair::replace` so non-escaping objects still get
//! full scalar replacement first, while escaping allocations (trees, DTOs,
//! collection nodes) avoid zero-initialization, constructor call overhead,
//! `Object.<init>`, and per-field `struct.set` write barriers.

use std::io::{Read, Seek};

use wasm_encoder::{Instruction as W, ValType};

use super::*;
use crate::{
    java::classfile::{STATIC, SYNCHRONIZED, VOLATILE},
    wasm::bytecode::exceptions::PAYLOAD,
};

pub(super) struct Candidate {
    pub site_pos: usize,
    pub call_pos: usize,
    pub class: u32,
    pub method: MethodRef,
    pub target: u32,
}

/// Check whether `method` is a direct-order trivial constructor of `class`
/// whose parameters map 1-to-1 onto all instance fields `0..k` of `class`
/// with matching Wasm value types.
pub(super) fn is_direct_order_trivial<R: Read + Seek>(
    class: u32,
    method: &MethodRef,
    check_layout: bool,
    link: &Linker<R>,
) -> bool {
    if method.name != CONSTRUCTOR || link.classes.defined_identity(class).is_some() {
        return false;
    }
    let Some(file) = link.classes.file(class) else {
        return false;
    };
    if file.super_class.as_deref() != Some("java/lang/Object")
        || file.methods.iter().any(|m| m.name == "finalize")
    {
        return false;
    }
    let instance_fields: Vec<_> = file
        .fields
        .iter()
        .filter(|f| f.access & STATIC == 0)
        .collect();
    if instance_fields.is_empty() || instance_fields.iter().any(|f| f.access & VOLATILE != 0) {
        return false;
    }
    let Some(ctor) = file
        .methods
        .iter()
        .find(|m| m.name == CONSTRUCTOR && m.descriptor == method.descriptor)
    else {
        return false;
    };
    if ctor.access & (STATIC | SYNCHRONIZED) != 0 {
        return false;
    }
    let Some(body) = ctor.code.as_ref() else {
        return false;
    };
    if !body.handlers.is_empty() {
        return false;
    }
    let Ok(ops) = decode::instructions(&file, &body.bytes) else {
        return false;
    };
    // Expect: aload_0; invokespecial Object.<init>()V; (aload_0; load param_i; putfield f_i)*; return
    let expected_len = 2 + instance_fields.len() * 3 + 1;
    if ops.len() != expected_len {
        return false;
    }
    let [
        (_, Op::Load(Value::Ref(_), 0)),
        (
            _,
            Op::Call {
                kind: CallKind::Special,
                method: super_ctor,
                interface: false,
                ..
            },
        ),
        rest @ ..,
        (_, Op::Return(None)),
    ] = ops.as_slice()
    else {
        return false;
    };
    if super_ctor.class != "java/lang/Object"
        || super_ctor.name != CONSTRUCTOR
        || super_ctor.descriptor != "()V"
    {
        return false;
    }
    let wasm_fields: Vec<ValType> = link.classes.field_types(class).collect();
    if check_layout && wasm_fields.len() != instance_fields.len() {
        return false;
    }
    let mut expected_desc = String::from("(");
    let mut next_slot = 1u16;
    for (idx, field) in instance_fields.iter().enumerate() {
        let [
            (_, Op::Load(Value::Ref(_), 0)),
            (_, Op::Load(load_kind, slot)),
            (
                _,
                Op::Field {
                    field: put_field,
                    write: true,
                    is_static: false,
                    ..
                },
            ),
        ] = &rest[idx * 3..idx * 3 + 3]
        else {
            return false;
        };
        if *slot != next_slot
            || put_field.class != file.name
            || put_field.name != field.name
            || put_field.descriptor != field.descriptor
        {
            return false;
        }
        let (expected_kind, expected_wasm) = match field.descriptor.as_str() {
            "Z" | "B" | "S" | "C" | "I" => (Value::Int, ValType::I32),
            "J" => (Value::Long, ValType::I64),
            "F" => (Value::Float, ValType::F32),
            "D" => (Value::Double, ValType::F64),
            d if d.starts_with(['L', '[']) => (Value::Ref(OBJECT), PAYLOAD),
            _ => return false,
        };
        if *load_kind != expected_kind || check_layout && wasm_fields[idx] != expected_wasm {
            return false;
        }
        expected_desc.push_str(&field.descriptor);
        next_slot += expected_kind.slots() as u16;
    }
    expected_desc.push_str(")V");
    method.descriptor == expected_desc
}

pub(super) fn replace<R: Read + Seek>(
    candidates: &[Candidate],
    offsets: &[usize],
    link: &Linker<R>,
    code: &mut [W<'static>],
) {
    for candidate in candidates {
        let site = candidate.site_pos;
        let call = candidate.call_pos;
        if site + 2 > call || call + 1 >= offsets.len() {
            continue;
        }
        // Only transform sites still intact after `scalar_pair::replace`.
        let new_slice = &code[offsets[site]..offsets[site + 1]];
        let dup_slice = &code[offsets[site + 1]..offsets[site + 2]];
        let call_slice = &code[offsets[call]..offsets[call + 1]];
        if !matches!(new_slice, [W::Call(_), W::StructNewDefault(c)] if *c == candidate.class) {
            continue;
        }
        if !matches!(dup_slice, [W::LocalSet(a), W::LocalGet(b), W::LocalGet(c)] if a == b && b == c)
        {
            continue;
        }
        if !matches!(call_slice, [W::Call(t)] if *t == candidate.target) {
            continue;
        }
        if !link.direct_method(candidate.target, &candidate.method)
            || !is_direct_order_trivial(candidate.class, &candidate.method, true, link)
        {
            continue;
        }
        // Rewrite in place so `op_offsets` and `lines` remain exact.
        code[offsets[site] + 1] = W::Nop;
        code[offsets[site + 1]] = W::Nop;
        code[offsets[site + 1] + 1] = W::Nop;
        code[offsets[site + 1] + 2] = W::Nop;
        code[offsets[call]] = W::StructNew(candidate.class);
    }
}
