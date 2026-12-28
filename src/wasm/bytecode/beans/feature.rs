//! Feature descriptor labels, flags and arbitrary Java attributes.

use super::*;
use crate::wasm::bytecode::{builder::TextBuilder, collections, concat::word, link::NULL_REF};
use wasm_encoder::BlockType;

pub(super) const NAME: u32 = 0;
pub(super) const DISPLAY: u32 = 1;
pub(super) const DESCRIPTION: u32 = 2;
pub(super) const TABLE: u32 = 3;
pub(super) const FLAGS: u32 = 4;
pub(super) const FIELDS: &[ValType] = &[PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32];

const FEATURE: Builtin = Builtin::Beans(FeatureDescriptor);
pub(super) const HASHTABLE: Builtin = Builtin::Collections(collections::Class::Hashtable);
const ENUMERATION: Builtin = Builtin::Collections(collections::Class::Enumeration);
const GET_TABLE: &str = "()Ljava/util/Hashtable;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";

const EXPERT: i32 = 1;
const HIDDEN: i32 = 2;
const PREFERRED: i32 = 4;
// An accessor annotation supplies all three flags, including false values.
pub(super) const ANNOTATED_PROPERTY: i32 = 8;

#[derive(Clone, Copy)]
pub(in crate::wasm::bytecode) enum Method {
    Construct,
    Get(u32),
    Defaulted(u32),
    Set(u32),
    Flag(i32, bool),
    Attribute,
    SetAttribute,
    Names,
    Table,
    Text,
}

impl Method {
    runtime_methods! {
        [pub(super) fn] class, name, descriptor => Self;
        (FeatureDescriptor, "<init>", "()V") => Self::Construct,
        (FeatureDescriptor, "getName", GET_STRING) => Self::Get(NAME),
        (FeatureDescriptor, "setName", SET_STRING) => Self::Set(NAME),
        (FeatureDescriptor, "getDisplayName", GET_STRING) => Self::Defaulted(DISPLAY),
        (FeatureDescriptor, "setDisplayName", SET_STRING) => Self::Set(DISPLAY),
        (FeatureDescriptor, "getShortDescription", GET_STRING) => Self::Defaulted(DESCRIPTION),
        (FeatureDescriptor, "setShortDescription", SET_STRING) => Self::Set(DESCRIPTION),
        (FeatureDescriptor, "isExpert", "()Z") => Self::Flag(EXPERT, false),
        (FeatureDescriptor, "setExpert", "(Z)V") => Self::Flag(EXPERT, true),
        (FeatureDescriptor, "isHidden", "()Z") => Self::Flag(HIDDEN, false),
        (FeatureDescriptor, "setHidden", "(Z)V") => Self::Flag(HIDDEN, true),
        (FeatureDescriptor, "isPreferred", "()Z") => Self::Flag(PREFERRED, false),
        (FeatureDescriptor, "setPreferred", "(Z)V") => Self::Flag(PREFERRED, true),
        (FeatureDescriptor, "getValue", "(Ljava/lang/String;)Ljava/lang/Object;") => Self::Attribute,
        (FeatureDescriptor, "setValue", "(Ljava/lang/String;Ljava/lang/Object;)V") => Self::SetAttribute,
        (FeatureDescriptor, "attributeNames", GET_ENUMERATION) => Self::Names,
        (FeatureDescriptor, "getTable", GET_TABLE) => Self::Table,
        (FeatureDescriptor, "toString", GET_STRING) => Self::Text,
    }

    pub(super) fn emit<R: Read + Seek>(
        self,
        class: u32,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        match self {
            Self::Construct => {}
            Self::Get(field) => code.extend(get(class, field, 0)),
            Self::Set(field) => code.extend(set(class, field, W::LocalGet(1))),
            Self::Defaulted(field) => {
                let fallback = if field == DISPLAY {
                    "getName"
                } else {
                    "getDisplayName"
                };
                code.extend(get(class, field, 0));
                code.extend([
                    W::LocalTee(1),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::LocalGet(0),
                    W::Call(virtual_call(FEATURE, fallback, GET_STRING, linker)?),
                    W::Else,
                    W::LocalGet(1),
                    W::End,
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Flag(mask, true) => {
                code.extend([W::LocalGet(0), cast(class)]);
                code.extend(get(class, FLAGS, 0));
                code.extend([
                    W::I32Const(!mask),
                    W::I32And,
                    W::LocalGet(1),
                    W::I32Const(mask),
                    W::I32Mul,
                    W::I32Or,
                    W::StructSet {
                        struct_type_index: class,
                        field_index: FLAGS,
                    },
                ]);
            }
            Self::Flag(mask, false) => {
                code.extend(get(class, FLAGS, 0));
                code.extend([W::I32Const(mask), W::I32And, W::I32Eqz, W::I32Eqz]);
            }
            Self::Attribute => {
                code.extend(get(class, TABLE, 0));
                code.extend([
                    W::LocalTee(2),
                    W::RefIsNull,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::RefNull(NULL_REF),
                    W::Else,
                    W::LocalGet(2),
                    W::LocalGet(1),
                    W::Call(virtual_call(HASHTABLE, "get", GET, linker)?),
                    W::End,
                ]);
                return Ok(vec![PAYLOAD]);
            }
            Self::Names | Self::SetAttribute => {
                let (table, _) = linker.special_call(
                    class,
                    &reference(FEATURE, "getTable", GET_TABLE),
                    false,
                )?;
                code.extend([W::LocalGet(0), W::Call(table)]);
                if matches!(self, Self::Names) {
                    code.push(W::Call(virtual_call(
                        HASHTABLE,
                        "keys",
                        GET_ENUMERATION,
                        linker,
                    )?));
                } else {
                    code.extend([
                        W::LocalGet(1),
                        W::LocalGet(2),
                        W::Call(virtual_call(HASHTABLE, "put", PUT, linker)?),
                        W::Drop,
                    ]);
                }
            }
            Self::Table => return table(class, linker, code),
            Self::Text => return text(class, linker, code),
        }
        Ok(Vec::new())
    }
}

fn table<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let table_class = linker.builtin_instance(HASHTABLE);
    let constructor = linker
        .construct(
            OBJECT,
            &reference(HASHTABLE, "<init>", "()V"),
            table_class,
            table_class,
        )?
        .expect("Hashtable constructor");
    code.extend(get(class, TABLE, 0));
    code.extend([
        W::LocalTee(1),
        W::RefIsNull,
        W::If(BlockType::Empty),
        W::StructNewDefault(table_class),
        W::LocalTee(1),
        W::Call(constructor),
    ]);
    code.extend(set(class, TABLE, W::LocalGet(1)));
    code.extend([W::End, W::LocalGet(1)]);
    Ok(vec![PAYLOAD])
}

fn text<R: Read + Seek>(
    class: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let builder = TextBuilder::start(1, linker, code)?;
    let class_object = virtual_call(Builtin::Object, "getClass", GET_CLASS, linker)?;
    let name = virtual_call(Builtin::Class, "getName", GET_STRING, linker)?;
    let stringify = call(
        OBJECT,
        Builtin::String,
        "valueOf",
        "(Ljava/lang/Object;)Ljava/lang/String;",
        linker,
    )?;
    builder.append([W::LocalGet(0), W::Call(class_object), W::Call(name)], code);
    builder.append([W::Call(word("[name=", linker))], code);
    builder.append(get(class, NAME, 0), code);
    for (label, field) in [
        ("; displayName=", DISPLAY),
        ("; shortDescription=", DESCRIPTION),
    ] {
        append_field(&builder, class, label, field, 2, stringify, linker, code);
    }
    for (label, mask) in [
        ("; preferred", PREFERRED),
        ("; hidden", HIDDEN),
        ("; expert", EXPERT),
    ] {
        code.extend(get(class, FLAGS, 0));
        code.extend([W::I32Const(mask), W::I32And, W::If(BlockType::Empty)]);
        builder.append([W::Call(word(label, linker))], code);
        code.push(W::End);
    }
    append_attributes(class, &builder, stringify, linker, code)?;
    let bean = linker.classes.load_builtin(Builtin::Beans(BeanDescriptor));
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(bean)),
        W::If(BlockType::Empty),
    ]);
    for (label, slot) in [
        ("; beanClass=", info::BEAN_CLASS),
        ("; customizerClass=", info::CUSTOMIZER),
    ] {
        append_field(&builder, bean, label, slot, 2, stringify, linker, code);
    }
    code.push(W::End);
    let property_class = linker
        .classes
        .load_builtin(Builtin::Beans(PropertyDescriptor));
    code.extend([
        W::LocalGet(0),
        W::RefTestNonNull(HeapType::Concrete(property_class)),
        W::If(BlockType::Empty),
    ]);
    property::append_text(&builder, property_class, stringify, linker, code);
    code.push(W::End);
    info::append_method_text(&builder, stringify, linker, code)?;
    info::append_event_text(&builder, stringify, linker, code);
    builder.append([W::Call(word("]", linker))], code);
    builder.finish(code);
    Ok(vec![PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32])
}

pub(super) fn append_field<R: Read + Seek>(
    builder: &TextBuilder,
    class: u32,
    label: &str,
    field: u32,
    local: u32,
    stringify: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) {
    code.extend(get(class, field, 0));
    code.extend([
        W::LocalTee(local),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    builder.append([W::Call(word(label, linker))], code);
    builder.append([W::LocalGet(local), W::Call(stringify)], code);
    code.push(W::End);
}

fn append_attributes<R: Read + Seek>(
    class: u32,
    builder: &TextBuilder,
    stringify: u32,
    linker: &mut Linker<R>,
    code: &mut Vec<W<'static>>,
) -> Result<()> {
    let is_empty = virtual_call(HASHTABLE, "isEmpty", "()Z", linker)?;
    let keys = virtual_call(HASHTABLE, "keys", GET_ENUMERATION, linker)?;
    let get_value = virtual_call(HASHTABLE, "get", GET, linker)?;
    let more = virtual_call(ENUMERATION, "hasMoreElements", "()Z", linker)?;
    let next = virtual_call(ENUMERATION, "nextElement", GET_OBJECT, linker)?;
    code.extend(get(class, TABLE, 0));
    code.extend([
        W::LocalTee(2),
        W::RefIsNull,
        W::I32Eqz,
        W::If(BlockType::Empty),
        W::LocalGet(2),
        W::Call(is_empty),
        W::I32Eqz,
        W::If(BlockType::Empty),
    ]);
    builder.append([W::Call(word("; values={", linker))], code);
    code.extend([
        W::LocalGet(2),
        W::Call(keys),
        W::LocalSet(3),
        W::Block(BlockType::Empty),
        W::Loop(BlockType::Empty),
        W::LocalGet(3),
        W::Call(more),
        W::I32Eqz,
        W::BrIf(1),
        W::LocalGet(3),
        W::Call(next),
        W::LocalSet(4),
    ]);
    builder.append([W::LocalGet(4)], code);
    builder.append([W::Call(word("=", linker))], code);
    builder.append(
        [
            W::LocalGet(2),
            W::LocalGet(4),
            W::Call(get_value),
            W::Call(stringify),
        ],
        code,
    );
    code.extend([W::LocalGet(3), W::Call(more), W::I32Eqz, W::BrIf(1)]);
    builder.append([W::Call(word("; ", linker))], code);
    code.extend([W::Br(0), W::End, W::End]);
    builder.append([W::Call(word("}", linker))], code);
    code.extend([W::End, W::End]);
    Ok(())
}
