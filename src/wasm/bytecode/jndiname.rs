//! Mutable JNDI names backed by immutable component snapshots.
mod resolution;
use super::{
    Body, collections,
    concat::word,
    documents::{cast, field, nonnull, throw, virtual_call},
    exceptions::{Builtin, PAYLOAD},
    link::Linker,
    naming, standard,
};
use crate::{
    java::classfile::{PROTECTED, PUBLIC},
    wasm::archive_runtime::Import,
};
use Class::*;
use anyhow::Result;
use std::io::{Read, Seek};
use wasm_encoder::{BlockType, HeapType, Instruction as W, RefType, ValType};
// The name imports reserve MIN_VALUE for the no-index append overload.
// Map all explicit negative indices to -1 on insertion, preserving the
// host's argument checks and exception order without changing the ABI.
pub(super) fn insertion_index(c: &mut Vec<W<'static>>) {
    c.extend([
        W::LocalGet(1),
        W::LocalGet(1),
        W::I32Const(31),
        W::I32ShrS,
        W::I32Or,
    ]);
}

const HANDLE: ValType = ValType::Ref(RefType::EXTERNREF);
const INVALID: Builtin = Builtin::Naming(naming::Class::InvalidNameException);
const VECTOR: Builtin = Builtin::Collections(collections::Class::Vector);
const ENUM: Builtin = Builtin::Collections(collections::Class::Enumeration);
const ADD: &str = "(Ljava/lang/String;)Ljavax/naming/Name;";
const GET: &str = "(I)Ljava/lang/String;";
const ENUMERATION: &str = "()Ljava/util/Enumeration;";
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Class {
    CompositeName,
    CompoundName,
    LinkRef,
    ResolveResult,
}
impl Class {
    pub(super) const ALL: &[Self] = &[CompositeName, CompoundName, LinkRef, ResolveResult];
    pub(super) fn name(self) -> &'static str {
        match self {
            LinkRef => "javax/naming/LinkRef",
            ResolveResult => "javax/naming/spi/ResolveResult",
            CompositeName => "javax/naming/CompositeName",
            CompoundName => "javax/naming/CompoundName",
        }
    }
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn access(self) -> u16 {
        PUBLIC
    }
    pub(super) fn parent(self) -> Builtin {
        if self == LinkRef {
            Builtin::Naming(naming::Class::Reference)
        } else {
            Builtin::Object
        }
    }
    pub(super) fn fields(self) -> &'static [ValType] {
        match self {
            LinkRef => &[],
            ResolveResult => &[PAYLOAD; 2],
            CompositeName => &[HANDLE],
            CompoundName => &[PAYLOAD, HANDLE],
        }
    }
    pub(super) fn interfaces(self) -> Vec<Builtin> {
        match self {
            LinkRef => vec![],
            ResolveResult => vec![Builtin::Serializable],
            _ => vec![Builtin::Naming(naming::Class::Name)],
        }
    }
}
pub(super) fn method_exceptions(owner: &str, name: &str, desc: &str) -> &'static [&'static str] {
    if owner == LinkRef.name() && name == "getLinkName" {
        return &["javax/naming/NamingException"];
    }
    if matches!(
        owner,
        "javax/naming/CompositeName" | "javax/naming/CompoundName"
    ) && (matches!(name, "add" | "addAll" | "remove")
        || (name == "<init>" && desc.starts_with("(Ljava/lang/String;")))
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
        let init: &'static [(&str, &str)] = match owner {
            LinkRef => resolution::LINK,
            ResolveResult => resolution::RESULT,
            CompositeName => &[
                ("<init>", "()V"),
                ("<init>", "(Ljava/lang/String;)V"),
                ("<init>", "(Ljava/util/Enumeration;)V"),
            ],
            CompoundName => &[
                ("<init>", "(Ljava/lang/String;Ljava/util/Properties;)V"),
                ("<init>", "(Ljava/util/Enumeration;Ljava/util/Properties;)V"),
            ],
        };
        let common: &'static [(&str, &str)] = &[
            ("toString", "()Ljava/lang/String;"),
            ("size", "()I"),
            ("isEmpty", "()Z"),
            ("get", GET),
            ("getAll", ENUMERATION),
            ("getPrefix", "(I)Ljavax/naming/Name;"),
            ("getSuffix", "(I)Ljavax/naming/Name;"),
            ("clone", "()Ljava/lang/Object;"),
            ("equals", "(Ljava/lang/Object;)Z"),
            ("startsWith", "(Ljavax/naming/Name;)Z"),
            ("endsWith", "(Ljavax/naming/Name;)Z"),
            ("compareTo", "(Ljava/lang/Object;)I"),
            ("add", ADD),
            ("add", "(ILjava/lang/String;)Ljavax/naming/Name;"),
            ("addAll", "(Ljavax/naming/Name;)Ljavax/naming/Name;"),
            ("addAll", "(ILjavax/naming/Name;)Ljavax/naming/Name;"),
            ("remove", "(I)Ljava/lang/Object;"),
            ("hashCode", "()I"),
        ];
        init.iter()
            .chain(if matches!(owner, LinkRef | ResolveResult) {
                [].iter()
            } else {
                common.iter()
            })
            .copied()
    }
    pub(super) fn find(owner: Class, n: &str, d: &str) -> Option<Self> {
        Self::signatures(owner)
            .find(|&(a, b)| (a, b) == (n, d))
            .map(|(a, b)| Self(owner, a, b))
    }
    pub(super) fn since(self) -> u16 {
        8
    }
    pub(super) fn access(self) -> u16 {
        if self.2.starts_with("(Ljava/util/Enumeration;")
            || (self.0 == ResolveResult && self.1 == "<init>" && self.2 == "()V")
        {
            PROTECTED
        } else {
            PUBLIC
        }
    }
    pub(super) fn emit<T: Read + Seek>(
        self,
        class: u32,
        l: &mut Linker<T>,
        mut code: Vec<W<'static>>,
    ) -> Result<Body> {
        let c = &mut code;
        let Self(owner, n, d) = self;
        if matches!(owner, LinkRef | ResolveResult) {
            let locals = resolution::emit(self, class, l, c)?;
            c.push(W::End);
            return Ok(Body::new(locals, code));
        }
        let b = Builtin::JndiName(owner);
        if n == "getAll" {
            let (ty, init) = collections::constructor(class, VECTOR, "()V", l)?;
            c.extend([
                W::StructNewDefault(ty),
                W::LocalTee(1),
                W::Call(init),
                W::Block(BlockType::Empty),
                W::Loop(BlockType::Empty),
                W::LocalGet(2),
                W::LocalGet(0),
                W::Call(virtual_call(b, "size", "()I", l)?),
                W::I32GeS,
                W::BrIf(1),
                W::LocalGet(1),
                W::LocalGet(0),
                W::LocalGet(2),
                W::Call(virtual_call(b, "get", GET, l)?),
                W::Call(virtual_call(
                    VECTOR,
                    "addElement",
                    "(Ljava/lang/Object;)V",
                    l,
                )?),
                W::LocalGet(2),
                W::I32Const(1),
                W::I32Add,
                W::LocalSet(2),
                W::Br(0),
                W::End,
                W::End,
                W::LocalGet(1),
                W::Call(virtual_call(VECTOR, "elements", ENUMERATION, l)?),
                W::End,
            ]);
            return Ok(Body::new(vec![PAYLOAD, ValType::I32], code));
        }
        let op = match n {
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
            "add" => 11,
            "addAll" => 12,
            "remove" => 13,
            "hashCode" => 14,
            _ => unreachable!(),
        };
        let indexed = d.starts_with("(I");
        let argc = d.split(')').next().unwrap().matches(';').count() as u32 + u32::from(indexed);
        let handle = argc + 1;
        let result = handle + 1;
        let text = result + 1;
        let slot = u32::from(owner == CompoundName);
        let chars = l.classes.load("[C")?;
        let string = l.runtime_string();
        let empty = word("", l);
        if matches!(op, 7..=10 | 12) {
            c.push(W::LocalGet(argc));
            l.type_test(class, c);
            c.extend([W::I32Eqz, W::If(BlockType::Empty)]);
            match op {
                10 => throw(Builtin::ClassCastException, l, c),
                12 => throw(INVALID, l, c),
                _ => c.extend([W::I32Const(0), W::Return]),
            }
            c.push(W::End)
        }
        if op == 0 && owner == CompoundName {
            nonnull(2, l, c);
            c.extend([
                W::LocalGet(0),
                cast(class),
                W::LocalGet(2),
                W::StructSet {
                    struct_type_index: class,
                    field_index: 0,
                },
            ]);
        }
        if op == 0 {
            c.push(W::RefNull(HeapType::EXTERN))
        } else {
            field(class, slot, 0, c)
        }
        if matches!(op, 7..=10 | 12) {
            field(class, slot, argc, c)
        } else {
            c.push(W::RefNull(HeapType::EXTERN))
        }
        c.push(W::I32Const(op));
        if indexed && matches!(op, 11 | 12) {
            insertion_index(c);
        } else {
            c.push(if indexed { W::LocalGet(1) } else { W::I32Const(i32::MIN) });
        }
        if op == 11 || (op == 0 && d.starts_with("(Ljava/lang/String;")) {
            nonnull(1 + u32::from(indexed), l, c);
            c.push(W::LocalGet(1 + u32::from(indexed)))
        } else {
            c.push(W::Call(empty))
        }
        c.extend(standard::backing(string, chars));
        if op == 0 && owner == CompoundName {
            let props = Builtin::Collections(collections::Class::Properties);
            let get = virtual_call(
                props,
                "getProperty",
                "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                l,
            )?;
            for (i, key) in [
                "direction",
                "separator",
                "separator2",
                "escape",
                "beginquote",
                "endquote",
                "beginquote2",
                "endquote2",
                "ignorecase",
                "trimblanks",
                "separator.typeval",
            ]
            .into_iter()
            .enumerate()
            {
                if i != 0 {
                    c.push(W::Call(word("\0", l)))
                }
                c.extend([
                    W::LocalGet(2),
                    W::Call(word(&format!("jndi.syntax.{key}"), l)),
                    W::Call(if i == 0 { word("flat", l) } else { empty }),
                    W::Call(get),
                ]);
            }
            c.push(W::Call(l.concatenate_strings(21)));
        } else if op == 0 {
            c.push(W::Call(word(
                "left_to_right\0/\0\0\\\0\"\0\"\0'\0'\0\0\0",
                l,
            )));
        } else {
            c.push(W::Call(empty))
        }
        c.extend(standard::backing(string, chars));
        c.extend([
            W::Call(l.import(Import::JndiName)),
            W::LocalSet(text),
            W::LocalSet(result),
            W::LocalTee(handle),
            W::RefIsNull,
            W::If(BlockType::Empty),
        ]);
        for (i, ex) in [
            (2, Builtin::IllegalArgumentException),
            (3, Builtin::ArrayIndexOutOfBoundsException),
        ] {
            c.extend([
                W::LocalGet(result),
                W::I32Const(i),
                W::I32Eq,
                W::If(BlockType::Empty),
            ]);
            throw(ex, l, c);
            c.push(W::End)
        }
        throw(INVALID, l, c);
        c.push(W::End);
        if matches!(op, 0 | 11..=13) {
            c.extend([
                W::LocalGet(0),
                cast(class),
                W::LocalGet(handle),
                W::StructSet {
                    struct_type_index: class,
                    field_index: slot,
                },
            ]);
        }
        match op {
            0 if self.access() == PROTECTED => {
                nonnull(1, l, c);
                c.extend([
                    W::Block(BlockType::Empty),
                    W::Loop(BlockType::Empty),
                    W::LocalGet(1),
                    W::Call(virtual_call(ENUM, "hasMoreElements", "()Z", l)?),
                    W::I32Eqz,
                    W::BrIf(1),
                    W::LocalGet(0),
                    W::LocalGet(1),
                    W::Call(virtual_call(
                        ENUM,
                        "nextElement",
                        "()Ljava/lang/Object;",
                        l,
                    )?),
                    cast(string),
                    W::Call(virtual_call(b, "add", ADD, l)?),
                    W::Drop,
                    W::Br(0),
                    W::End,
                    W::End,
                ]);
            }
            0 => {}
            1 | 3 | 13 => c.extend([W::LocalGet(text), cast(chars), W::StructNew(string)]),
            4..=6 => {
                if owner == CompoundName {
                    field(class, 0, 0, c)
                }
                c.extend([W::LocalGet(handle), W::StructNew(class)])
            }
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
