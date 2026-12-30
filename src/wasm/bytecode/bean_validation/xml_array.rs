//! XML annotation arrays. The factory carries only the packed items. Link a
//! single reader and annotation renderer for the array types used by the app.
use super::*;
use crate::java::classfile::AnnotationValue as A;
use crate::wasm::bytecode::builder::TextBuilder;

#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
enum Literal {
    Bits(i64),
    Text(Vec<u16>),
    Enum(String),
    Class(String),
    Annotation(xml_annotation::Literal),
}

#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
pub(super) struct Array {
    desc: String,
    items: Vec<Literal>,
}

impl Array {
    pub(super) fn new(desc: &str, values: &[A]) -> Option<Self> {
        let items = values
            .iter()
            .map(|v| {
                Some(match v {
                    A::Integer(n) | A::Narrow(_, n) => Literal::Bits(i64::from(*n)),
                    A::Boolean(b) => Literal::Bits(i64::from(*b)),
                    A::Long(n) => Literal::Bits(*n),
                    A::Float(n) => Literal::Bits(i64::from(*n)),
                    A::Double(n) => Literal::Bits(*n as i64),
                    A::Class(desc) => Literal::Class(desc.clone()),
                    A::String(s) => Literal::Text(s.clone()),
                    A::Enum { name, .. } => Literal::Enum(name.clone()),
                    A::Array(_) => return None,
                    A::Annotation(a) => Literal::Annotation(xml_annotation::Literal::new(a)),
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            desc: desc.into(),
            items,
        })
    }

    pub(super) fn argument(&self) -> &str {
        if self.desc.starts_with("[L") {
            "[Ljava/lang/Object;"
        } else {
            &self.desc
        }
    }

    pub(super) fn emit<R: Read + Seek>(
        &self,
        offset: Option<i32>,
        context: impl Fn(&mut Linker<R>, &mut Code) -> Result<()>,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<()> {
        let array = l.classes.load(&self.desc)?;
        if offset.is_some() {
            context(l, c)?;
            c.extend([W::RefIsNull, W::If(BlockType::Result(PAYLOAD))]);
        }
        for item in &self.items {
            let op = match item {
                Literal::Annotation(a) => {
                    a.emit(None, |_, _| Ok(()), l, c)?;
                    continue;
                }
                Literal::Class(desc) => {
                    let ty = l.classes.load(
                        desc.strip_prefix('L')
                            .and_then(|s| s.strip_suffix(';'))
                            .unwrap_or(desc),
                    )?;
                    W::Call(l.class_mirror(ty).1)
                }
                Literal::Text(s) => W::Call(l.string_literal(s).1),
                Literal::Enum(name) => {
                    annotation::instances::enum_constant(&self.desc[1..], name, l, c)?
                }
                Literal::Bits(n) => match &self.desc[1..] {
                    "J" => W::I64Const(*n),
                    "F" => W::F32Const(f32::from_bits(*n as u32).into()),
                    "D" => W::F64Const(f64::from_bits(*n as u64).into()),
                    _ => W::I32Const(*n as i32),
                },
            };
            c.push(op);
        }
        c.push(W::ArrayNewFixed {
            array_type_index: array,
            array_size: self.items.len() as u32,
        });
        if let Some(offset) = offset {
            c.push(W::Else);
            context(l, c)?;
            c.push(W::I32Const(offset));
            if self.desc == crate::wasm::validation_xml::mappings::scalars::FLAG_ARRAY {
                c.push(W::Call(descriptor_call("unjwXmlFlags", XML_FLAGS, l)?));
            } else {
                c.extend([
                    W::I32Const(array as i32),
                    W::Call(descriptor_call("unjwXmlArray", XML_ARRAY, l)?),
                ]);
            }
            c.push(W::End);
        }
        Ok(())
    }
}

pub(super) fn binary_name(desc: &str) -> String {
    desc.strip_prefix('L')
        .and_then(|s| s.strip_suffix(';'))
        .unwrap_or(desc)
        .replace('/', ".")
}

// Resolve only linked types. Reading an annotation must not run <clinit>.
pub(super) fn resolve_class<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) {
    c.extend([
        W::I32Const(0),
        W::Call(l.loader(crate::wasm::bytecode::resource::SYSTEM)),
        W::Call(l.for_name_without_initialization()),
    ]);
}

fn descriptors<R: Read + Seek>(l: &mut Linker<R>) -> Result<std::collections::BTreeSet<String>> {
    Ok(index::mappings::catalog(l)?
        .scalars
        .values()
        .flat_map(|fields| {
            fields
                .arrays
                .values()
                .chain(fields.nested.values().filter(|d| d.starts_with('[')))
                .cloned()
        })
        .collect())
}

// Arguments are the descriptor context, slot offset and array class id.
// Local 3 is the offset of the next item, 4 the index, 5 the result.
pub(super) fn read<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let read = descriptor_call("unjwXmlInteger", XML_INTEGER, l)?;
    let word = |offset: u32, delta: i32, c: &mut Code| {
        c.extend([W::LocalGet(0), W::LocalGet(offset)]);
        if delta != 0 {
            c.extend([W::I32Const(delta), W::I32Add]);
        }
        c.extend([W::I32Const(0), W::Call(read)]);
    };
    word(1, 0, c);
    c.push(W::LocalSet(3));
    for desc in descriptors(l)? {
        if desc == crate::wasm::validation_xml::mappings::scalars::FLAG_ARRAY {
            continue;
        }
        let array = l.classes.load(&desc)?;
        let item = &desc[1..];
        c.extend([
            W::LocalGet(2),
            W::I32Const(array as i32),
            W::I32Eq,
            W::If(EMPTY),
        ]);
        word(1, 4, c);
        c.extend([
            W::ArrayNewDefault(array),
            W::LocalSet(5),
            W::Block(EMPTY),
            W::Loop(EMPTY),
            W::LocalGet(4),
            W::LocalGet(5),
            cast(array),
            W::ArrayLen,
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(5),
            cast(array),
            W::LocalGet(4),
        ]);
        let width = read_value(item, 0, l, c)?;
        c.extend([
            W::ArraySet(array),
            W::LocalGet(3),
            W::I32Const(width),
            W::I32Add,
            W::LocalSet(3),
            W::LocalGet(4),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(4),
            W::Br(0),
            W::End,
            W::End,
            W::LocalGet(5),
            W::Return,
            W::End,
        ]);
    }
    let mut locals = vec![ValType::I32, ValType::I32, PAYLOAD];
    xml_annotation::read(l, c, &mut locals)?;
    c.push(W::Unreachable);
    Ok(locals)
}

pub(super) fn render<R: Read + Seek>(l: &mut Linker<R>, c: &mut Code) -> Result<Vec<ValType>> {
    let (open, close) = if l.classes.target_release() == 8 {
        ("[", "]")
    } else {
        ("{", "}")
    };
    let builder = TextBuilder::start(2, l, c)?;
    builder.append([W::Call(concat::word(open, l))], c);
    for desc in descriptors(l)? {
        let array = l.classes.load(&desc)?;
        let item = &desc[1..];
        c.extend([
            W::LocalGet(1),
            W::I32Const(array as i32),
            W::I32Eq,
            W::If(EMPTY),
            W::Block(EMPTY),
            W::Loop(EMPTY),
            W::LocalGet(3),
            W::LocalGet(0),
            cast(array),
            W::ArrayLen,
            W::I32GeU,
            W::BrIf(1),
            W::LocalGet(3),
            W::If(EMPTY),
        ]);
        builder.append([W::Call(concat::word(", ", l))], c);
        c.push(W::End);
        let get = match item {
            "B" | "S" => W::ArrayGetS(array),
            "Z" | "C" => W::ArrayGetU(array),
            _ => W::ArrayGet(array),
        };
        let mut value = Vec::new();
        annotation::instances::literal(
            item,
            [W::LocalGet(0), cast(array), W::LocalGet(3), get],
            l,
            &mut value,
        )?;
        if item.starts_with('L')
            && !matches!(item, "Ljava/lang/String;" | "Ljava/lang/Class;")
            && l.classes.target_release() < 21
            && !xml_annotation::is_nested(item, l)?
        {
            value.push(W::Call(l.object_to_string()?));
        }
        builder.append(value, c);
        c.extend([
            W::LocalGet(3),
            W::I32Const(1),
            W::I32Add,
            W::LocalSet(3),
            W::Br(0),
            W::End,
            W::End,
        ]);
        builder.append([W::Call(concat::word(close, l))], c);
        builder.finish(c);
        c.extend([W::Return, W::End]);
    }
    c.push(W::Unreachable);
    Ok(vec![PAYLOAD, ValType::I32])
}

// Local 3 points at the current array item or annotation record.
pub(super) fn read_value<R: Read + Seek>(
    item: &str,
    delta: i32,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<i32> {
    let address = |c: &mut Code| {
        c.extend([W::LocalGet(0), W::LocalGet(3)]);
        if delta != 0 {
            c.extend([W::I32Const(delta), W::I32Add]);
        }
    };
    let read = descriptor_call("unjwXmlInteger", XML_INTEGER, l)?;
    let word = |offset: i32, c: &mut Code| {
        c.extend([W::LocalGet(0), W::LocalGet(3)]);
        if offset != 0 {
            c.extend([W::I32Const(offset), W::I32Add]);
        }
        c.extend([W::I32Const(0), W::Call(read)]);
    };
    let width = if item == crate::wasm::validation_xml::mappings::scalars::FLAG_ARRAY {
        address(c);
        c.push(W::Call(descriptor_call("unjwXmlFlags", XML_FLAGS, l)?));
        8
    } else if item.starts_with('[') || xml_annotation::is_nested(item, l)? {
        address(c);
        let ty = l.classes.load(
            item.strip_prefix('L')
                .and_then(|s| s.strip_suffix(';'))
                .unwrap_or(item),
        )?;
        c.extend([
            W::I32Const(ty as i32),
            W::Call(descriptor_call("unjwXmlArray", XML_ARRAY, l)?),
        ]);
        8
    } else if item.starts_with('L') {
        let is_enum = !matches!(item, "Ljava/lang/String;" | "Ljava/lang/Class;");
        if is_enum {
            let class = l.classes.load(&item[1..item.len() - 1])?;
            c.push(W::Call(l.class_mirror(class).1));
        }
        address(c);
        c.extend([
            W::RefNull(NULL_REF),
            W::Call(descriptor_call("unjwXmlText", XML_TEXT, l)?),
        ]);
        if item == "Ljava/lang/Class;" {
            resolve_class(l, c);
        } else if is_enum {
            c.push(W::Call(static_call(
                0,
                Builtin::Enum,
                "valueOf",
                "(Ljava/lang/Class;Ljava/lang/String;)Ljava/lang/Enum;",
                l,
            )?));
        }
        8
    } else if matches!(item, "J" | "D") {
        word(delta, c);
        c.push(W::I64ExtendI32U);
        word(delta + 4, c);
        c.extend([W::I64ExtendI32U, W::I64Const(32), W::I64Shl, W::I64Or]);
        if item == "D" {
            c.push(W::F64ReinterpretI64);
        }
        8
    } else {
        word(delta, c);
        if item == "F" {
            c.push(W::F32ReinterpretI32);
        }
        4
    };
    Ok(width)
}
