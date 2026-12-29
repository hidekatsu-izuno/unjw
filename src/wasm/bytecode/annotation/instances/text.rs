use crate::wasm::{
    archive_runtime::floating_text_for_release,
    bytecode::{
        builder::TextBuilder, exceptions::PAYLOAD, resource::class_type::linked_canonical_name,
        standard,
    },
};
use wasm_encoder::ValType;

use super::*;

#[derive(Default)]
struct Text {
    chars: Vec<u16>,
    parts: Vec<W<'static>>,
    count: u32,
    concat: Option<u32>,
}

impl Text {
    fn push(&mut self, text: &str) {
        self.chars.extend(text.encode_utf16());
    }

    fn flush<R: Read + Seek>(&mut self, linker: &mut Linker<R>) {
        if !self.chars.is_empty() {
            self.parts
                .push(W::Call(linker.string_literal(&self.chars).1));
            if let Some(concat) = self.concat
                && self.count != 0
            {
                self.parts.push(W::Call(concat));
            }
            self.chars.clear();
            self.count += 1;
        }
    }

    fn emit<R: Read + Seek>(
        mut self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<()> {
        if self.count == 0 {
            code.push(W::Call(linker.string_literal(&self.chars).1));
        } else {
            self.flush(linker);
            code.extend(self.parts);
            if self.concat.is_some() {
                return Ok(());
            }
            code.push(W::ArrayNewFixed {
                array_type_index: linker.classes.load("[Ljava/lang/Object;")?,
                array_size: self.count,
            });
        }
        Ok(())
    }
}

impl Instances {
    pub(super) fn render_text<R: Read + Seek>(
        &mut self,
        owner: u32,
        annotation: &RuntimeAnnotation,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
        depth: usize,
        runtime_values: &[(&str, u32)],
    ) -> Result<()> {
        let mut text = Text::default();
        if !runtime_values.is_empty() && linker.classes.target_release() >= 21 {
            text.concat = Some(virtual_call(
                Builtin::String,
                "concat",
                "(Ljava/lang/String;)Ljava/lang/String;",
                linker,
            )?);
        }
        self.annotation_text(owner, annotation, linker, &mut text, depth, runtime_values)?;
        text.emit(linker, code)
    }

    fn annotation_text<R: Read + Seek>(
        &mut self,
        owner: u32,
        annotation: &RuntimeAnnotation,
        linker: &mut Linker<R>,
        text: &mut Text,
        depth: usize,
        runtime_values: &[(&str, u32)],
    ) -> Result<()> {
        ensure!(depth < 128, "recursive annotation element defaults");
        let release = linker.classes.target_release();
        let proxy = self.ensure_proxy(owner, linker)?;
        text.push("@");
        text.push(&annotation_name(owner, linker));
        text.push("(");
        for (index, element) in ordered_elements(&proxy, annotation).into_iter().enumerate() {
            if index != 0 {
                text.push(", ");
            }
            if release < 17 || proxy.elements.len() != 1 || element.name != "value" {
                text.push(&element.name);
                text.push("=");
            }
            if let Some((_, slot)) = runtime_values
                .iter()
                .find(|(name, _)| *name == element.name)
            {
                if element.descriptor == "[Ljakarta/validation/constraints/Pattern$Flag;" {
                    text.flush(linker);
                    text.parts.extend([
                        W::LocalGet(*slot),
                        W::Call(crate::wasm::bytecode::instant::static_call(
                            0,
                            Builtin::Streams(crate::wasm::bytecode::streams::Class::Arrays),
                            "toString",
                            "([Ljava/lang/Object;)Ljava/lang/String;",
                            linker,
                        )?),
                    ]);
                    // Enum names cannot contain brackets.
                    if release != 8 {
                        let replace = virtual_call(
                            Builtin::String,
                            "replace",
                            "(CC)Ljava/lang/String;",
                            linker,
                        )?;
                        for (from, to) in [(b'[', b'{'), (b']', b'}')] {
                            text.parts.extend([
                                W::I32Const(from.into()),
                                W::I32Const(to.into()),
                                W::Call(replace),
                            ]);
                        }
                    }
                    if let Some(concat) = text.concat {
                        text.parts.push(W::Call(concat));
                    }
                    text.count += 1;
                    continue;
                }
                if element.descriptor == "Ljava/lang/String;" {
                    text.flush(linker);
                    text.parts.push(W::LocalGet(*slot));
                    if release != 8 {
                        let string = linker.runtime_string();
                        let chars = linker.classes.load("[C")?;
                        text.parts.extend(standard::backing(string, chars));
                        text.parts.extend([
                            W::I32Const(i32::from(release)),
                            W::Call(
                                linker
                                    .import(crate::wasm::archive_runtime::Import::ValidationQuote),
                            ),
                            W::RefCastNonNull(HeapType::Concrete(chars)),
                            W::StructNew(string),
                        ]);
                    }
                    if let Some(concat) = text.concat {
                        text.parts.push(W::Call(concat));
                    }
                    text.count += 1;
                    continue;
                }
                text.flush(linker);
                text.parts.extend([
                    W::LocalGet(*slot),
                    W::Call(crate::wasm::bytecode::instant::static_call(
                        0,
                        Builtin::String,
                        "valueOf",
                        match element.descriptor.as_str() {
                            "J" => "(J)Ljava/lang/String;",
                            "Z" => "(Z)Ljava/lang/String;",
                            _ => "(I)Ljava/lang/String;",
                        },
                        linker,
                    )?),
                ]);
                if let Some(concat) = text.concat {
                    text.parts.push(W::Call(concat));
                }
                text.count += 1;
                if element.descriptor == "J" && release >= 17 {
                    text.push("L");
                }
                continue;
            }
            let value = annotation
                .elements
                .get(&element.name)
                .or(element.default.as_ref())
                .with_context(|| format!("missing annotation element {}", element.name))?;
            self.value_text(value, linker, text, depth)?;
        }
        text.push(")");
        Ok(())
    }

    fn value_text<R: Read + Seek>(
        &mut self,
        value: &AnnotationValue,
        linker: &mut Linker<R>,
        text: &mut Text,
        depth: usize,
    ) -> Result<()> {
        use AnnotationValue::*;
        let release = linker.classes.target_release();
        match value {
            Integer(value) => text.push(&value.to_string()),
            Narrow(b'B', value) if release >= 17 => {
                text.push(&format!("(byte)0x{:02x}", *value as u8));
            }
            Narrow(b'C', value) => quoted(text, &[*value as u16], b'\'', release),
            Narrow(b'B', value) => text.push(&(*value as i8).to_string()),
            Narrow(b'S', value) => text.push(&(*value as i16).to_string()),
            Narrow(_, _) => bail!("invalid narrow annotation value"),
            Boolean(value) => text.push(if *value { "true" } else { "false" }),
            Long(value) => {
                text.push(&value.to_string());
                if release >= 17 || release == 11 && i32::try_from(*value).is_err() {
                    text.push("L");
                }
            }
            Float(bits) => floating(text, i64::from(*bits), false, release),
            Double(bits) => floating(text, *bits as i64, true, release),
            String(units) => quoted(text, units, b'"', release),
            Class(descriptor) => text.push(&class_literal(descriptor, linker)?),
            Enum { descriptor, name } => {
                if release >= 21 {
                    text.push(name);
                } else {
                    text.flush(linker);
                    let class = linker.classes.load(class_name(descriptor)?)?;
                    self.value(
                        descriptor,
                        Value::Ref(class),
                        value,
                        linker,
                        &mut text.parts,
                        depth,
                    )?;
                    text.count += 1;
                }
            }
            Annotation(annotation) => {
                let owner = linker.classes.load(class_name(&annotation.descriptor)?)?;
                self.annotation_text(owner, annotation, linker, text, depth + 1, &[])?;
            }
            Array(values) => {
                let (open, close) = if release == 8 { ("[", "]") } else { ("{", "}") };
                text.push(open);
                for (index, value) in values.iter().enumerate() {
                    if index != 0 {
                        text.push(", ");
                    }
                    self.value_text(value, linker, text, depth)?;
                }
                text.push(close);
            }
        }
        Ok(())
    }
}

impl Proxy {
    pub(super) fn text<R: Read + Seek>(
        &self,
        linker: &mut Linker<R>,
        code: &mut Vec<W<'static>>,
    ) -> Result<Vec<ValType>> {
        const FORMAT: u32 = 1;
        const BUILDER: u32 = 2;
        const INDEX: u32 = 3;
        let string = linker.runtime_string();
        let chars = linker.classes.load("[C")?;
        field(
            self.class,
            (self.elements.len() - self.missing.len()) as u32,
            0,
            code,
        );
        if linker.classes.target_release() >= 21 {
            code.extend(standard::backing(string, chars));
            code.push(W::StructNew(string));
            return Ok(Vec::new());
        }
        code.extend([
            W::LocalTee(FORMAT),
            W::RefTestNonNull(HeapType::Concrete(string)),
            W::If(BlockType::Empty),
            W::LocalGet(FORMAT),
        ]);
        code.extend(standard::backing(string, chars));
        code.extend([W::StructNew(string), W::Return, W::End]);
        let array = linker.classes.load("[Ljava/lang/Object;")?;
        let builder = TextBuilder::start(BUILDER, linker, code)?;
        code.push(W::Loop(BlockType::Empty));
        builder.append(
            [
                W::LocalGet(FORMAT),
                W::RefCastNonNull(HeapType::Concrete(array)),
                W::LocalGet(INDEX),
                W::ArrayGet(array),
                W::Call(linker.object_to_string()?),
            ],
            code,
        );
        code.extend([
            W::LocalGet(INDEX),
            W::I32Const(1),
            W::I32Add,
            W::LocalTee(INDEX),
            W::LocalGet(FORMAT),
            W::RefCastNonNull(HeapType::Concrete(array)),
            W::ArrayLen,
            W::I32LtU,
            W::BrIf(0),
            W::End,
        ]);
        builder.finish(code);
        Ok(vec![PAYLOAD, PAYLOAD, ValType::I32])
    }
}

fn ordered_elements<'a>(proxy: &'a Proxy, annotation: &RuntimeAnnotation) -> Vec<&'a Element> {
    let mut elements: Vec<_> = proxy
        .elements
        .iter()
        .filter(|element| element.default.is_some())
        .collect();
    // The reference implementation copies the default values from a HashMap,
    // then adds explicit values in classfile order without moving existing keys.
    let capacity = (elements.len() + elements.len().div_ceil(3)).next_power_of_two();
    elements.sort_by_key(|element| {
        let hash = element.name.encode_utf16().fold(0_u32, |hash, unit| {
            hash.wrapping_mul(31).wrapping_add(u32::from(unit))
        });
        (hash ^ (hash >> 16)) as usize & (capacity - 1)
    });
    elements.extend(annotation.elements.keys().filter_map(|name| {
        proxy
            .elements
            .iter()
            .find(|element| element.default.is_none() && &element.name == name)
    }));
    elements
}

fn annotation_name<R: Read + Seek>(class: u32, linker: &mut Linker<R>) -> String {
    if linker.classes.target_release() >= 21 {
        linked_canonical_name(class, &mut linker.classes)
            .unwrap_or_else(|| "<no canonical name>".into())
    } else {
        linker.classes.name(class).replace('/', ".")
    }
}

fn class_literal<R: Read + Seek>(descriptor: &str, linker: &mut Linker<R>) -> Result<String> {
    let release = linker.classes.target_release();
    let component = descriptor.trim_start_matches('[');
    let dimensions = descriptor.len() - component.len();
    if release == 8 && dimensions != 0 {
        return Ok(format!("class {}", descriptor.replace('/', ".")));
    }
    let name = if let Some(primitive) = component
        .as_bytes()
        .first()
        .copied()
        .filter(|_| component.len() == 1)
        .and_then(Primitive::of)
    {
        primitive.name().to_owned()
    } else {
        let name = class_name(component)?;
        let class = linker.classes.load(name)?;
        if release == 8 {
            let kind = if linker.classes.is_interface(class) {
                "interface"
            } else {
                "class"
            };
            return Ok(format!("{kind} {}", name.replace('/', ".")));
        }
        annotation_name(class, linker)
    };
    if release == 8 {
        Ok(name)
    } else {
        let dimensions = if name == "<no canonical name>" {
            0
        } else {
            dimensions
        };
        Ok(format!("{name}{}.class", "[]".repeat(dimensions)))
    }
}

fn floating(text: &mut Text, bits: i64, double: bool, release: u16) {
    let value = if double {
        f64::from_bits(bits as u64)
    } else {
        f32::from_bits(bits as u32).into()
    };
    if release == 8 || value.is_finite() {
        text.push(&floating_text_for_release(bits, double, release));
        if release != 8 && !double {
            text.push("f");
        }
    } else {
        if value.is_sign_negative() && !value.is_nan() {
            text.push("-");
        }
        text.push(if value.is_nan() { "0.0" } else { "1.0" });
        text.push(if double { "/0.0" } else { "f/0.0f" });
    }
}

fn quoted(text: &mut Text, units: &[u16], delimiter: u8, release: u16) {
    crate::wasm::archive_runtime::append_annotation_literal(
        &mut text.chars,
        units,
        delimiter,
        release,
    );
}
