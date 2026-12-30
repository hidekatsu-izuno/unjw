//! Shared classfile scaffolding for compiler-generated HTTP servlets.
use super::classfile::{ClassHeader, Code, Member, Pool, write};
use crate::java::classfile::{FINAL, PROTECTED, PUBLIC};
use anyhow::Result;

pub(super) const HTTP: &str = "jakarta/servlet/http/HttpServlet";
pub(super) const REQ: &str = "jakarta/servlet/http/HttpServletRequest";
pub(super) const RES: &str = "jakarta/servlet/http/HttpServletResponse";
pub(super) const SERVICE: &str =
    "(Ljakarta/servlet/http/HttpServletRequest;Ljakarta/servlet/http/HttpServletResponse;)V";

pub(super) fn method(name: &str, code: Code, locals: u16) -> Result<Member> {
    let init = name == "<init>";
    Ok(Member {
        name: name.into(),
        descriptor: if init { "()V" } else { SERVICE }.into(),
        access: if init { PUBLIC } else { PROTECTED },
        body: Some(code.body(locals, vec![], vec![])?),
        annotations: Default::default(),
        exceptions: vec![],
        parameters: vec![],
        signature: None,
    })
}

pub(super) fn interface(code: &mut Code, index: u16, args: u8, result: u16) -> Result<()> {
    let [hi, lo] = index.to_be_bytes();
    code.op(&[0xb9, hi, lo, args, 0], args.into(), result)
}

pub(super) fn literal(pool: &mut Pool, code: &mut Code, value: &str) -> Result<()> {
    code.indexed(
        0x13,
        pool.string(&value.encode_utf16().collect::<Vec<_>>())?,
        0,
        1,
    )
}

pub(super) fn constructor(pool: &mut Pool) -> Result<Member> {
    subclass_constructor(pool, HTTP)
}

pub(super) fn subclass_constructor(pool: &mut Pool, parent: &str) -> Result<Member> {
    let mut init = Code::default();
    init.op(&[0x2a], 0, 1)?;
    init.indexed(0xb7, pool.member(10, parent, "<init>", "()V")?, 1, 0)?;
    init.op(&[0xb1], 0, 0)?;
    method("<init>", init, 1)
}

pub(super) fn finish(pool: Pool, name: &str, release: u16, methods: &[Member]) -> Result<Vec<u8>> {
    finish_class(pool, name, HTTP, release, &[], methods)
}

pub(super) fn finish_class(
    pool: Pool,
    name: &str,
    superclass: &str,
    release: u16,
    fields: &[Member],
    methods: &[Member],
) -> Result<Vec<u8>> {
    write(
        pool,
        ClassHeader {
            source_file: None,
            name,
            superclass: Some(superclass),
            interfaces: &[],
            signature: None,
            record: None,
            permits: None,
            inner_classes: &[],
            enclosing: None,
            nest_host: None,
            nest_members: &[],
            major: 44 + release,
            access: PUBLIC | FINAL | 0x20,
            runtime_binding: false,
            field_constants: None,
            visible_annotations: &[],
            invisible_annotations: &[],
            annotation_defaults: None,
            type_annotations: None,
        },
        fields,
        methods,
    )
}
