//! java.lang.reflect.Member declarations and access flag selection.

use std::io::{Read, Seek};

use anyhow::Result;
use wasm_encoder::Instruction as W;

use crate::{
    java::classfile::MethodRef,
    wasm::bytecode::{
        classes::OBJECT,
        exceptions::Builtin,
        language::{self, access_flags},
        link::Linker,
    },
};

pub(super) const ACCESSORS: [(&str, &str); 4] = [
    ("getDeclaringClass", "()Ljava/lang/Class;"),
    ("getName", "()Ljava/lang/String;"),
    ("getModifiers", "()I"),
    ("isSynthetic", "()Z"),
];
pub(super) const ACCESS_FLAGS: (&str, &str) = ("accessFlags", "()Ljava/util/Set;");

pub(in crate::wasm::bytecode) fn abstract_declaration(
    owner: Builtin,
    name: &str,
    descriptor: &str,
) -> bool {
    (owner == Builtin::ReflectMember || owner == Builtin::Executable && name != "isSynthetic")
        && ACCESSORS.contains(&(name, descriptor))
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Location {
    Field,
    Method,
    Class,
    InnerClass,
}

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) struct Flags {
    initialize: u32,
    locations: [u32; 4],
    select: u32,
    format: Option<(u32, u32)>,
    pub(in crate::wasm::bytecode) major: u16,
}

impl Flags {
    pub(in crate::wasm::bytecode) fn new<R: Read + Seek>(linker: &mut Linker<R>) -> Result<Self> {
        let release = linker.classes.target_release();
        let location = builtin(access_flags::Class::Location);
        let location_id = linker.classes.load_builtin(location);
        let initialize = linker.initialize(location_id);
        let locations = ["FIELD", "METHOD", "CLASS", "INNER_CLASS"]
            .map(|name| linker.object_constant(location, name).index);
        let format = if release >= 25 {
            Some(static_call(
                builtin(access_flags::Class::Format),
                "fromMajor",
                "(I)Ljava/lang/reflect/ClassFileFormatVersion;",
                linker,
            )?)
        } else {
            None
        };
        let descriptor = if format.is_some() {
            "(ILjava/lang/reflect/AccessFlag$Location;Ljava/lang/reflect/ClassFileFormatVersion;)Ljava/util/Set;"
        } else {
            "(ILjava/lang/reflect/AccessFlag$Location;)Ljava/util/Set;"
        };
        let select = static_call(
            builtin(access_flags::Class::Flag),
            "maskToAccessFlags",
            descriptor,
            linker,
        )?;
        Ok(Self {
            initialize,
            locations,
            select,
            format: format.map(|f| (f, linker.import(crate::wasm::archive_runtime::Import::AccessFlagQuery))),
            major: release + 44,
        })
    }

    pub(in crate::wasm::bytecode) fn select(
        self,
        location: Location,
        major: impl IntoIterator<Item = W<'static>>,
        code: &mut Vec<W<'static>>,
    ) {
        if let Some((_, query)) = self.format {
            // Reflection must ignore flags reserved by the declaring
            // format. The public maskToAccessFlags API still rejects them.
            // The packed modifier scratch slot can now hold the major.
            code.extend(major);
            code.extend([
                W::LocalSet(1),
                W::I32Const(crate::java::access_flags::Query::LocationMask as i32),
                W::I32Const(i32::from(self.major) - 44),
                W::I32Const(match location {
                    Location::Class => 0,
                    Location::Field => 1,
                    Location::Method => 2,
                    Location::InnerClass => 3,
                }),
                W::LocalGet(1),
                W::I32Const(44),
                W::I32Sub,
                W::I32Const(0),
                W::Call(query),
                W::I32And,
            ]);
        }
        code.extend([
            W::Call(self.initialize),
            W::GlobalGet(self.locations[location as usize]),
        ]);
        if let Some((format, _)) = self.format {
            code.extend([W::LocalGet(1), W::Call(format)]);
        }
        code.push(W::Call(self.select));
    }
}

fn builtin(class: access_flags::Class) -> Builtin {
    Builtin::Language(language::Class::Access(class))
}

fn static_call<R: Read + Seek>(
    owner: Builtin,
    name: &str,
    descriptor: &str,
    linker: &mut Linker<R>,
) -> Result<u32> {
    linker.call(
        OBJECT,
        &MethodRef {
            class: owner.name().into(),
            name: name.into(),
            descriptor: descriptor.into(),
        },
        false,
    )
}
