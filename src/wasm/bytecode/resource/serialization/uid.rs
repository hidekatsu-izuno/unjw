//! Standard serialization UID calculation from linked classfile declarations.

use crate::java::append_write_utf as utf;
use anyhow::Result;
use unjw_crypto::sha1;

use crate::java::classfile::{
    ABSTRACT, ClassFile, FINAL, INTERFACE, NATIVE, PRIVATE, PROTECTED, PUBLIC, STATIC,
    SYNCHRONIZED, TRANSIENT, VOLATILE,
};

const STRICT: u16 = 0x0800;
const CLASS_FLAGS: u16 = PUBLIC | FINAL | INTERFACE | ABSTRACT;
const FIELD_FLAGS: u16 = PUBLIC | PRIVATE | PROTECTED | STATIC | FINAL | VOLATILE | TRANSIENT;
const METHOD_FLAGS: u16 =
    PUBLIC | PRIVATE | PROTECTED | STATIC | FINAL | SYNCHRONIZED | NATIVE | ABSTRACT | STRICT;

pub(super) fn compute(name: &str, flags: u16, file: Option<&ClassFile>) -> Result<i64> {
    let mut bytes = Vec::new();
    utf(&mut bytes, &name.replace('/', "."))?;
    let mut flags = flags & CLASS_FLAGS;
    if flags & INTERFACE != 0 {
        // Older compilers omitted the interface's abstract bit when it declared no methods.
        let declares_methods = file.is_some_and(|file| {
            file.methods
                .iter()
                .any(|method| !method.name.starts_with('<'))
        });
        flags &= !ABSTRACT;
        if declares_methods {
            flags |= ABSTRACT;
        }
    }
    int(&mut bytes, flags);
    if let Some(file) = file {
        class_bytes(file, &mut bytes)?;
    }
    let digest = sha1(&[&bytes])?;
    Ok(i64::from_le_bytes(digest[..8].try_into().unwrap()))
}

fn class_bytes(file: &ClassFile, bytes: &mut Vec<u8>) -> Result<()> {
    let mut interfaces: Vec<_> = file
        .interfaces
        .iter()
        .map(|name| name.replace('/', "."))
        .collect();
    interfaces.sort_by(|left, right| java_order(left, right));
    for interface in interfaces {
        utf(bytes, &interface)?;
    }

    let mut fields: Vec<_> = file
        .fields
        .iter()
        .filter(|field| field.access & PRIVATE == 0 || field.access & (STATIC | TRANSIENT) == 0)
        .collect();
    fields.sort_by(|left, right| java_order(&left.name, &right.name));
    for field in fields {
        utf(bytes, &field.name)?;
        int(bytes, field.access & FIELD_FLAGS);
        utf(bytes, &field.descriptor)?;
    }

    if file.methods.iter().any(|method| method.name == "<clinit>") {
        utf(bytes, "<clinit>")?;
        int(bytes, STATIC);
        utf(bytes, "()V")?;
    }
    let mut methods: Vec<_> = file
        .methods
        .iter()
        .filter(|method| method.name != "<clinit>" && method.access & PRIVATE == 0)
        .collect();
    // The JVM gives constructors a separate section, before ordinary methods.
    methods.sort_by(|left, right| {
        (left.name != "<init>")
            .cmp(&(right.name != "<init>"))
            .then_with(|| java_order(&left.name, &right.name))
            .then_with(|| java_order(&left.descriptor, &right.descriptor))
    });
    for method in methods {
        utf(bytes, &method.name)?;
        int(bytes, method.access & METHOD_FLAGS);
        utf(bytes, &method.descriptor.replace('/', "."))?;
    }
    Ok(())
}

pub(super) fn java_order(left: &str, right: &str) -> std::cmp::Ordering {
    left.encode_utf16().cmp(right.encode_utf16())
}

fn int(bytes: &mut Vec<u8>, flags: u16) {
    bytes.extend_from_slice(&i32::from(flags).to_be_bytes());
}
