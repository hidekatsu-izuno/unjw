//! LDAP distinguished names and attribute values.
mod views;
use super::{
    Body, collections,
    concat::word,
    documents::{cast, field, nonnull, throw, virtual_call},
    exceptions::{Builtin, PAYLOAD},
    link::Linker,
    naming, standard,
};
use crate::{
    java::classfile::{PUBLIC, STATIC},
    wasm::archive_runtime::Import,
};
use Class::*;
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, HeapType, Instruction as W, RefType, ValType};
const HANDLE: ValType = ValType::Ref(RefType::EXTERNREF);
const INVALID: Builtin = Builtin::Naming(naming::Class::InvalidNameException);
const VECTOR: Builtin = Builtin::Collections(collections::Class::Vector);

const GET: &str = "(I)Ljava/lang/String;";
const ENUMERATION: &str = "()Ljava/util/Enumeration;";

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Class {
    LdapName,
    Rdn,
}
const R: Builtin = Builtin::JndiLdap(Rdn);
const DN: Builtin = Builtin::JndiLdap(LdapName);
const SET_RDN: &str = "(Ljavax/naming/ldap/Rdn;)Ljavax/naming/Name;";
const GET_RDN: &str = "(I)Ljavax/naming/ldap/Rdn;";
const LIST: &str = "(Ljava/util/List;)V";
const ATTRS: &str = "(Ljavax/naming/directory/Attributes;)V";
impl Class {
    pub(super) const ALL: &[Self] = &[LdapName, Rdn];
    pub(super) fn name(self) -> &'static str {
        match self {
            LdapName => "javax/naming/ldap/LdapName",
            Rdn => "javax/naming/ldap/Rdn",
        }
    }
    pub(super) fn access(self) -> u16 {
        PUBLIC
    }
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn parent(self) -> Builtin {
        Builtin::Object
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        &[HANDLE]
    }
    pub(super) fn interfaces(self) -> Vec<Builtin> {
        if self == Rdn {
            vec![Builtin::Serializable, Builtin::Sam(super::sam::COMPARABLE)]
        } else {
            vec![Builtin::Naming(naming::Class::Name)]
        }
    }
}
pub(super) fn method_exceptions(owner: &str, n: &str, d: &str) -> &'static [&'static str] {
    if matches!(
        owner,
        "javax/naming/ldap/LdapName" | "javax/naming/ldap/Rdn"
    ) && matches!(n, "<init>" | "addAll" | "add" | "remove")
        && !d.contains("Ljava/util/List;")
        && !d.contains("Ljavax/naming/ldap/Rdn;")
    {
        &["javax/naming/InvalidNameException"]
    } else {
        &[]
    }
}
#[derive(Clone, Copy)]
pub(super) struct Method(Class, &'static str, &'static str);
impl Method {
    pub(super) fn signatures(owner: Class) -> impl Iterator<Item = (&'static str, &'static str)> {
        let entries: &'static [(&str, &str)] = match owner {
            LdapName => &[
                ("<init>", "(Ljava/lang/String;)V"),
                ("<init>", "(Ljava/util/List;)V"),
                ("size", "()I"),
                ("isEmpty", "()Z"),
                ("getAll", "()Ljava/util/Enumeration;"),
                ("get", "(I)Ljava/lang/String;"),
                ("getRdn", "(I)Ljavax/naming/ldap/Rdn;"),
                ("getPrefix", "(I)Ljavax/naming/Name;"),
                ("getSuffix", "(I)Ljavax/naming/Name;"),
                ("startsWith", "(Ljavax/naming/Name;)Z"),
                ("startsWith", "(Ljava/util/List;)Z"),
                ("endsWith", "(Ljavax/naming/Name;)Z"),
                ("endsWith", "(Ljava/util/List;)Z"),
                ("addAll", "(Ljavax/naming/Name;)Ljavax/naming/Name;"),
                ("addAll", "(Ljava/util/List;)Ljavax/naming/Name;"),
                ("addAll", "(ILjavax/naming/Name;)Ljavax/naming/Name;"),
                ("addAll", "(ILjava/util/List;)Ljavax/naming/Name;"),
                ("add", "(Ljava/lang/String;)Ljavax/naming/Name;"),
                ("add", "(Ljavax/naming/ldap/Rdn;)Ljavax/naming/Name;"),
                ("add", "(ILjava/lang/String;)Ljavax/naming/Name;"),
                ("add", "(ILjavax/naming/ldap/Rdn;)Ljavax/naming/Name;"),
                ("remove", "(I)Ljava/lang/Object;"),
                ("getRdns", "()Ljava/util/List;"),
                ("clone", "()Ljava/lang/Object;"),
                ("toString", "()Ljava/lang/String;"),
                ("equals", "(Ljava/lang/Object;)Z"),
                ("compareTo", "(Ljava/lang/Object;)I"),
                ("hashCode", "()I"),
            ],
            Rdn => &[
                ("<init>", "(Ljavax/naming/directory/Attributes;)V"),
                ("<init>", "(Ljava/lang/String;)V"),
                ("<init>", "(Ljavax/naming/ldap/Rdn;)V"),
                ("<init>", "(Ljava/lang/String;Ljava/lang/Object;)V"),
                ("getValue", "()Ljava/lang/Object;"),
                ("getType", "()Ljava/lang/String;"),
                ("toString", "()Ljava/lang/String;"),
                ("compareTo", "(Ljava/lang/Object;)I"),
                ("equals", "(Ljava/lang/Object;)Z"),
                ("hashCode", "()I"),
                ("toAttributes", "()Ljavax/naming/directory/Attributes;"),
                ("size", "()I"),
                ("escapeValue", "(Ljava/lang/Object;)Ljava/lang/String;"),
                ("unescapeValue", "(Ljava/lang/String;)Ljava/lang/Object;"),
            ],
        };
        entries.iter().copied()
    }
    pub(super) fn find(owner: Class, n: &str, d: &str) -> Option<Self> {
        Self::signatures(owner)
            .find(|&(a, b)| (a, b) == (n, d))
            .map(|(a, b)| Self(owner, a, b))
    }
    pub(super) fn access(self) -> u16 {
        if self.1.ends_with("escapeValue") {
            PUBLIC | STATIC
        } else {
            PUBLIC
        }
    }
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn emit<T: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<T>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let c = &mut code;
        let Self(owner, n, d) = self;
        let indexed = d.starts_with("(I");
        let argc = if self.access() & STATIC != 0 {
            0
        } else {
            d.split(')').next().unwrap().matches(';').count() as u32 + u32::from(indexed)
        };
        if matches!(n, "getAll" | "getRdns" | "toAttributes")
            || (n == "<init>" && matches!(d, LIST | ATTRS))
        {
            let locals = views::emit(self, class, l, c)?;
            c.push(W::End);
            return Ok(Body::new(locals, code));
        }
        if d.contains("Ljava/util/List;") {
            let (ty, init) = collections::constructor(class, DN, LIST, l)?;
            c.extend([
                W::StructNewDefault(ty),
                W::LocalTee(argc + 1),
                W::LocalGet(argc),
                W::Call(init),
                W::LocalGet(0),
            ]);
            if indexed {
                c.push(W::LocalGet(1))
            }
            c.extend([
                W::LocalGet(argc + 1),
                W::Call(virtual_call(
                    DN,
                    n,
                    &d.replace("Ljava/util/List;", "Ljavax/naming/Name;"),
                    l,
                )?),
                W::End,
            ]);
            return Ok(Body::new(vec![PAYLOAD], code));
        }
        if d.starts_with("(Ljavax/naming/ldap/Rdn;") && n == "<init>" {
            nonnull(1, l, c);
            c.extend([W::LocalGet(0), cast(class)]);
            field(class, 0, 1, c);
            c.extend([put(class), W::End]);
            return Ok(Body::new(vec![], code));
        }
        let op = match n {
            "<init>" if argc == 2 => 20,
            "<init>" => 0,
            "toString" => 1,
            "size" | "isEmpty" => 2,
            "get" => 3,
            "getPrefix" => 4,
            "getSuffix" => 5,
            "clone" => 6,
            "equals" => 7,
            "startsWith" => 8,
            "endsWith" => 9,
            "compareTo" => 10,
            "add" if d.contains("ldap/Rdn;") => 12,
            "add" => 11,
            "addAll" => 12,
            "remove" => 13,
            "hashCode" => 14,
            "getRdn" => 15,
            "getType" => 16,
            "getValue" => 17,
            "escapeValue" => 18,
            "unescapeValue" => 19,
            _ => unreachable!("{n}"),
        };
        let handle = argc + 1;
        let result = argc + 2;
        let text = argc + 3;
        let ty = if n == "add" && op == 12 {
            l.builtin_instance(R)
        } else {
            class
        };
        if matches!(op, 7..=10 | 12) {
            c.push(W::LocalGet(argc));
            l.type_test(ty, c);
            c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
            match op {
                10 => throw(Builtin::ClassCastException, l, c),
                12 => throw(INVALID, l, c),
                _ => c.extend([W::I32Const(0), W::Return]),
            }
            c.push(W::End);
        }
        if matches!(op, 0 | 18..=20) {
            c.push(W::RefNull(HeapType::EXTERN))
        } else {
            field(class, 0, 0, c)
        }
        if matches!(op, 7..=10 | 12) {
            field(ty, 0, argc, c)
        } else {
            c.push(W::RefNull(HeapType::EXTERN))
        }
        c.push(W::I32Const(op + if owner == Rdn { 100 } else { 0 }));
        if indexed && matches!(op, 11 | 12) {
            super::jndiname::insertion_index(c);
        } else if indexed {
            // Java 8's list access distinguishes negative get/remove indices.
            if l.classes.target_release() == 8 && matches!(op, 3 | 13 | 15) {
                c.extend([W::LocalGet(1), W::I32Const(0), W::I32LtS, W::If(BlockType::Empty)]);
                throw(Builtin::ArrayIndexOutOfBoundsException, l, c);
                c.push(W::End);
            }
            c.push(W::LocalGet(1));
        } else if matches!(op, 16 | 17) {
            c.push(W::I32Const(0));
        } else {
            c.push(W::I32Const(i32::MIN));
        }
        let source = match op {
            0 | 11 | 19 => Some(argc),
            20 => Some(1),
            _ => None,
        };
        invoke(source, matches!(op, 18 | 20).then_some(argc), handle, l, c)?;
        if matches!(op, 0 | 11..=13 | 20) {
            c.extend([W::LocalGet(0), cast(class), W::LocalGet(handle), put(class)])
        }
        match op {
            0 | 20 => {}
            1 | 3 | 13 | 16..=19 => output(result, text, matches!(op, 17 | 19), l, c)?,
            4..=6 | 15 => c.extend([
                W::LocalGet(handle),
                W::StructNew(if op == 15 {
                    l.builtin_instance(R)
                } else {
                    class
                }),
            ]),
            11 | 12 => c.push(W::LocalGet(0)),
            _ => {
                c.push(W::LocalGet(result));
                if n == "isEmpty" {
                    c.push(W::I32Eqz)
                }
            }
        }
        c.push(W::End);
        Ok(Body::new(vec![HANDLE, ValType::I32, PAYLOAD], code))
    }
}
fn put(class: u32) -> W<'static> {
    W::StructSet {
        struct_type_index: class,
        field_index: 0,
    }
}
fn output<T: Read + Seek>(
    result: u32,
    text: u32,
    binary: bool,
    l: &mut Linker<T>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    if binary {
        c.extend([
            W::LocalGet(result),
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(text),
            W::Else,
        ])
    }
    c.extend([
        W::LocalGet(text),
        cast(l.classes.load("[C")?),
        W::StructNew(l.runtime_string()),
    ]);
    if binary {
        c.push(W::End)
    }
    Ok(())
}
fn invoke<T: Read + Seek>(
    source: Option<u32>,
    value: Option<u32>,
    h: u32,
    l: &mut Linker<T>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let chars = l.classes.load("[C")?;
    let bytes = l.classes.load("[B")?;
    let string = l.runtime_string();
    if let Some(i) = source {
        nonnull(i, l, c);
        c.push(W::LocalGet(i))
    } else {
        c.push(W::Call(word("", l)))
    }
    c.extend(standard::backing(string, chars));
    if let Some(i) = value {
        nonnull(i, l, c);
        c.push(W::LocalGet(i));
        l.type_test(bytes, c);
        c.extend([
            W::If(BlockType::Result(PAYLOAD)),
            W::LocalGet(i),
            W::Else,
            W::LocalGet(i),
        ]);
        c.extend(standard::backing(string, chars));
        c.extend([
            W::End,
            W::RefCastNonNull(HeapType::Abstract {
                shared: false,
                ty: wasm_encoder::AbstractHeapType::Array,
            }),
        ]);
    } else {
        c.extend([W::I32Const(0), W::ArrayNewDefault(chars)])
    }
    c.extend([
        W::I32Const(0),
        W::ArrayNewDefault(bytes),
        W::Call(l.import(Import::JndiLdap)),
        W::LocalSet(h + 2),
        W::LocalSet(h + 1),
        W::LocalTee(h),
        W::RefIsNull,
        W::If(BlockType::Empty),
    ]);
    for (i, ex) in [
        (2, Builtin::IllegalArgumentException),
        (3, Builtin::IndexOutOfBoundsException),
    ] {
        c.extend([
            W::LocalGet(h + 1),
            W::I32Const(i),
            W::I32Eq,
            W::If(BlockType::Empty),
        ]);
        throw(ex, l, c);
        c.push(W::End)
    }
    throw(INVALID, l, c);
    c.push(W::End);
    Ok(())
}
