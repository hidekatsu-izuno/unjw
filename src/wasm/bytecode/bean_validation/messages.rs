//! Resolve literal validation templates at link time. Keep the original
//! templates for descriptors and violations. Factories select a bundle once.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

pub(super) mod callback;
pub(super) const EXPLICIT: &str = "(Ljava/lang/String;Ljakarta/validation/MessageInterpolator$Context;Ljava/util/Locale;)Ljava/lang/String;";
pub(super) const CALLBACK: &str =
    "(Ljava/lang/String;Ljakarta/validation/MessageInterpolator$Context;)Ljava/lang/String;";
pub(super) const VIOLATION_TEMPLATE: &str = "(Ljava/lang/String;I)Ljava/lang/String;";
pub(super) const CUSTOM: &str = "(Ljava/lang/String;Ljava/lang/Object;I)Ljava/lang/String;";
pub(super) const BUNDLE: &str = "(Ljava/util/Locale;)I";
mod candidates;
mod formatter;
mod quoted;

// Keep factory-dependent attributes out of EL constant folding.
struct TemplateAnnotation<'a> {
    annotation: &'a index::Rule,
    bounds: Option<(i32, bool)>,
}

impl std::ops::Deref for TemplateAnnotation<'_> {
    type Target = crate::java::classfile::RuntimeAnnotation;
    fn deref(&self) -> &Self::Target {
        self.annotation
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Bound {
    offset: i32,
    delegated: bool,
    default: DefaultBound,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum DefaultBound {
    Array(xml_array::Array),
    Annotation(xml_annotation::Literal),
    Class(String),
    Flags(Vec<String>),
    Inclusive(bool),
    Boolean(bool),
    Narrow(u8, i32),
    Int(i32),
    Float(u32),
    Double(u64),
    Long(i64),
    Text(String),
}

impl TemplateAnnotation<'_> {
    fn bound(&self, key: &str, value: &str) -> Option<Bound> {
        let (base, delegated) = self.bounds?;
        if self.annotation.custom_offsets.is_some() {
            let field = self.annotation.custom_offsets.as_ref()?.get(key)?;
            let offset = field.offset;
            let default = match self.elements.get(key)? {
                crate::java::classfile::AnnotationValue::Annotation(a) => {
                    DefaultBound::Annotation(xml_annotation::Literal::new(a))
                }
                crate::java::classfile::AnnotationValue::Class(desc) => {
                    DefaultBound::Class(xml_array::binary_name(desc))
                }
                crate::java::classfile::AnnotationValue::Array(values) => {
                    DefaultBound::Array(xml_array::Array::new(field.array.as_deref()?, values)?)
                }
                crate::java::classfile::AnnotationValue::Boolean(b) => DefaultBound::Boolean(*b),
                crate::java::classfile::AnnotationValue::Narrow(ty, n) => {
                    DefaultBound::Narrow(*ty, *n)
                }
                crate::java::classfile::AnnotationValue::Integer(n) => DefaultBound::Int(*n),
                crate::java::classfile::AnnotationValue::Float(bits) => DefaultBound::Float(*bits),
                crate::java::classfile::AnnotationValue::Double(bits) => {
                    DefaultBound::Double(*bits)
                }
                crate::java::classfile::AnnotationValue::Long(n) => DefaultBound::Long(*n),
                crate::java::classfile::AnnotationValue::Enum { name, .. } => {
                    DefaultBound::Text(name.clone())
                }
                crate::java::classfile::AnnotationValue::String(s) => {
                    DefaultBound::Text(String::from_utf16_lossy(s))
                }
            };
            return Some(Bound {
                offset,
                delegated,
                default,
            });
        }
        let (offset, default) = match key {
            "value"
                if self
                    .descriptor
                    .starts_with("Ljakarta/validation/constraints/Decimal") =>
            {
                (base, DefaultBound::Text(value.to_owned()))
            }
            "inclusive" => (base, DefaultBound::Inclusive(value.parse().ok()?)),
            "flags" => (
                base,
                DefaultBound::Flags(
                    rules::flag_names(self.annotation)
                        .map(str::to_owned)
                        .collect(),
                ),
            ),
            "regexp" => (base, DefaultBound::Text(value.to_owned())),
            "value" => (base, DefaultBound::Long(value.parse().ok()?)),
            "min" | "integer" | "max" | "fraction" => (
                self.annotation.limit_offset(key)?,
                DefaultBound::Int(value.parse().ok()?),
            ),
            _ => return None,
        };
        Some(Bound {
            offset,
            delegated,
            default,
        })
    }
}

impl Bound {
    fn text<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        if let Some(ty) = self.emit(l, c)? {
            c.push(W::Call(static_call(
                0,
                Builtin::String,
                "valueOf",
                match ty {
                    Primitive::Float => "(F)Ljava/lang/String;",
                    Primitive::Double => "(D)Ljava/lang/String;",
                    Primitive::Long => "(J)Ljava/lang/String;",
                    Primitive::Boolean => "(Z)Ljava/lang/String;",
                    Primitive::Char => "(C)Ljava/lang/String;",
                    _ => "(I)Ljava/lang/String;",
                },
                l,
            )?));
        } else if matches!(
            self.default,
            DefaultBound::Class(_) | DefaultBound::Annotation(_)
        ) {
            c.push(W::Call(l.object_to_string()?));
        } else if let DefaultBound::Array(array) = &self.default {
            c.push(W::Call(static_call(
                0,
                Builtin::Streams(crate::wasm::bytecode::streams::Class::Arrays),
                "toString",
                &format!("({})Ljava/lang/String;", array.argument()),
                l,
            )?));
        } else if matches!(self.default, DefaultBound::Flags(_)) {
            c.push(W::Call(static_call(
                0,
                Builtin::Streams(crate::wasm::bytecode::streams::Class::Arrays),
                "toString",
                "([Ljava/lang/Object;)Ljava/lang/String;",
                l,
            )?));
        }
        Ok(())
    }

    fn boxed<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        if let Some(ty) = self.emit(l, c)? {
            c.push(W::Call(l.wrapper_factory(ty)));
        }
        Ok(())
    }

    fn emit<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<Option<Primitive>> {
        let context = |l: &mut Linker<R>, c: &mut Code| {
            if self.delegated {
                field(l.builtin_instance(B(MessageContext)), 2, 2, c);
                Ok(())
            } else {
                index::descriptor_context(B(Engine), l, c)
            }
        };
        match &self.default {
            DefaultBound::Annotation(a) => {
                a.emit(Some(self.offset), context, l, c)?;
                Ok(None)
            }
            DefaultBound::Array(array) => {
                array.emit(Some(self.offset), context, l, c)?;
                Ok(None)
            }
            DefaultBound::Flags(names) => {
                rules::flag_array(self.offset, names.iter().map(String::as_str), context, l, c)?;
                Ok(None)
            }
            DefaultBound::Boolean(default) => {
                context(l, c)?;
                index::integer_value(self.offset, i32::from(*default), l, c)?;
                Ok(Some(Primitive::Boolean))
            }
            DefaultBound::Inclusive(default) => {
                context(l, c)?;
                index::inclusive_value(self.offset, *default, l, c)?;
                Ok(Some(Primitive::Boolean))
            }
            DefaultBound::Float(bits) => {
                context(l, c)?;
                index::integer_value(self.offset, *bits as i32, l, c)?;
                c.push(W::F32ReinterpretI32);
                Ok(Some(Primitive::Float))
            }
            DefaultBound::Double(bits) => {
                index::long_value(self.offset, *bits as i64, l, c, context)?;
                c.push(W::F64ReinterpretI64);
                Ok(Some(Primitive::Double))
            }
            DefaultBound::Long(n) => {
                index::long_value(self.offset, *n, l, c, context)?;
                Ok(Some(Primitive::Long))
            }
            DefaultBound::Narrow(ty, n) => {
                context(l, c)?;
                index::integer_value(self.offset, *n, l, c)?;
                Ok(Some(match *ty {
                    b'B' => Primitive::Byte,
                    b'S' => Primitive::Short,
                    b'C' => Primitive::Char,
                    _ => unreachable!("invalid narrow annotation member"),
                }))
            }
            DefaultBound::Int(n) => {
                context(l, c)?;
                index::integer_value(self.offset, *n, l, c)?;
                Ok(Some(Primitive::Int))
            }
            DefaultBound::Class(s) => {
                context(l, c)?;
                index::text_value(self.offset, s, l, c)?;
                xml_array::resolve_class(l, c);
                Ok(None)
            }
            DefaultBound::Text(s) => {
                context(l, c)?;
                index::text_value(self.offset, s, l, c)?;
                Ok(None)
            }
        }
    }
}

// Keep the JVM type and raw bits for EL and formatter arguments. The
// interpolated text alone loses negative zero, signed widths and char.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct Attribute(Primitive, i64);

impl Attribute {
    fn read(a: &crate::java::classfile::RuntimeAnnotation, key: &str, text: &str) -> Option<Self> {
        use crate::java::classfile::AnnotationValue as A;
        let (ty, bits) = match a.elements.get(key) {
            Some(A::Narrow(tag, n)) => (Primitive::of(*tag)?, i64::from(*n)),
            Some(A::Integer(n)) => (Primitive::Int, i64::from(*n)),
            Some(A::Long(n)) => (Primitive::Long, *n),
            Some(A::Float(bits)) => (Primitive::Float, i64::from(*bits)),
            Some(A::Double(bits)) => (Primitive::Double, *bits as i64),
            Some(A::Boolean(b)) => (Primitive::Boolean, i64::from(*b)),
            None if a.descriptor.starts_with(index::PREFIX) => match key {
                "min" | "max" | "integer" | "fraction" => (Primitive::Int, text.parse().ok()?),
                "inclusive" => (Primitive::Boolean, i64::from(text.parse::<bool>().ok()?)),
                _ => return None,
            },
            _ => return None,
        };
        Some(Self(ty, bits))
    }

    fn constant(self) -> (W<'static>, Primitive) {
        let value = match self.0 {
            Primitive::Float => W::F32Const(f32::from_bits(self.1 as u32).into()),
            Primitive::Double => W::F64Const(f64::from_bits(self.1 as u64).into()),
            Primitive::Long => W::I64Const(self.1),
            _ => W::I32Const(self.1 as i32),
        };
        (value, self.0)
    }
}
mod interpolation;
mod property;
pub(super) use interpolation::Template;
pub(in crate::wasm::bytecode) use property::GetterIndex;

pub(super) const INTERPOLATE: &str = "(Ljava/lang/String;)Ljava/lang/String;";

#[derive(Default)]
pub(super) struct Messages {
    base: Bundle,
    localized: Vec<(String, Bundle)>,
    named: usize,
    regions: BTreeMap<usize, Vec<(i32, i32)>>,
}

#[derive(Default, Clone)]
struct Bundle(BTreeMap<String, String>);

#[derive(Default)]
pub(super) struct Text {
    base: Template,
    variants: Vec<(i32, Template)>,
}

impl Text {
    pub(super) fn emit<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        for (id, value) in &self.variants {
            field(l.builtin_instance(B(Engine)), 0, 0, c);
            c.extend([
                W::I32Const(*id),
                W::I32Eq,
                W::If(BlockType::Result(PAYLOAD)),
            ]);
            value.emit(l, c)?;
            c.push(W::Else);
        }
        self.base.emit(l, c)?;
        for _ in &self.variants {
            c.push(W::End);
        }
        Ok(())
    }
}

impl Messages {
    pub(super) fn read<R: Read + Seek>(l: &mut Linker<R>) -> Result<Self> {
        let mut bundles = BTreeMap::new();
        let prefix: Vec<_> = "ValidationMessages".encode_utf16().collect();
        for (path, resources) in l.classes.resource_names().range(prefix.clone()..) {
            if !path.starts_with(&prefix) {
                break;
            }
            let suffix = String::from_utf16_lossy(&path[prefix.len()..]);
            let Some(name) = suffix.strip_suffix(".properties") else {
                continue;
            };
            let locale = if name.is_empty() {
                ""
            } else if let Some(tag) = name.strip_prefix('_') {
                if tag.is_empty() || !tag.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                    continue;
                }
                tag
            } else {
                continue;
            };
            if let Some(&entry) = resources.entries.first() {
                let bytes = l.classes.read_resource(entry)?.0;
                bundles.insert(locale.to_owned(), Bundle::parse(&bytes));
            }
        }
        Ok(Self::compile(bundles))
    }

    pub(super) fn bootstrap<R: Read + Seek>(
        class: u32,
        l: &mut Linker<R>,
        c: &mut Code,
        locals: &mut Vec<ValType>,
    ) -> Result<()> {
        let locale = Self::bundle(Some(class), l, c, locals)?;
        extractor::providers::create(l, c)?;
        c.push(W::LocalGet(locale));
        c.extend([W::RefNull(NULL_REF), W::RefNull(NULL_REF)]); // default clock and names
        c.extend([W::RefNull(NULL_REF), W::RefNull(NULL_REF)]); // default validator factory, empty cache
        c.push(W::RefNull(NULL_REF)); // lazily requested defaults
        c.push(W::RefNull(NULL_REF)); // default message interpolation
        c.push(W::I32Const(0)); // XML mappings enabled by xml::apply
        c.push(W::RefNull(NULL_REF)); // default traversal
        c.push(W::RefNull(NULL_REF)); // optional per-bean XML selection
        c.push(W::StructNew(l.builtin_instance(B(BuiltinFactory))));
        Ok(())
    }

    pub(super) fn bundle<R: Read + Seek>(
        bootstrap: Option<u32>,
        l: &mut Linker<R>,
        c: &mut Code,
        locals: &mut Vec<ValType>,
    ) -> Result<u32> {
        let bundles = Self::read(l)?;
        // Keep one locale snapshot for bundle selection and EL formatting.
        // Slot zero is also used by service construction.
        if bundles.localized.is_empty() {
            locals.push(PAYLOAD);
        } else if bundles.needs_candidates() {
            locals.extend(candidates::LOCALS);
        } else {
            locals.extend([PAYLOAD, ValType::I32]);
        }
        let locale = locals.len() as u32;
        locals.push(PAYLOAD);
        if let Some(class) = bootstrap {
            c.push(W::Call(static_call(
                class,
                J(C::Locale),
                "getDefault",
                "()Ljava/util/Locale;",
                l,
            )?));
        } else {
            // Explicit delegation takes its locale in argument zero.
            locals.remove(0);
            c.push(W::LocalGet(0));
        }
        c.push(W::LocalSet(locale));
        if bundles.localized.is_empty() {
            c.push(W::I32Const(0));
        } else if bundles.needs_candidates() {
            bundles.select(locale, l, c)?;
        } else {
            c.extend([
                W::LocalGet(locale),
                W::Call(virtual_call(J(C::Locale), "toString", STRING, l)?),
                W::LocalSet(0),
            ]);
            // A language prefix sorts before its more specific regional variants.
            for (n, (name, _)) in bundles.localized.iter().enumerate() {
                c.extend([
                    W::LocalGet(0),
                    W::Call(concat::word(name, l)),
                    W::Call(l.string_equals()),
                    W::LocalGet(0),
                    W::Call(concat::word(&format!("{name}_"), l)),
                    W::Call(virtual_call(
                        Builtin::String,
                        "startsWith",
                        "(Ljava/lang/String;)Z",
                        l,
                    )?),
                    W::I32Or,
                    W::If(EMPTY),
                    W::I32Const(n as i32 + 1),
                    W::LocalSet(1),
                    W::End,
                ]);
            }
            c.push(W::LocalGet(1));
        }
        Ok(locale)
    }

    pub(super) fn resolve(&self, template: &str, format: impl Fn(String) -> Template) -> Text {
        // Do not partially interpolate a malformed descriptor. In particular,
        // an escaped opening brace does not pair with a plain closing brace.
        if !balanced(template) {
            return Text {
                base: Template::literal(template.to_owned()),
                variants: Vec::new(),
            };
        }
        let base = format(self.base.resolve(template));
        let mut variants = Vec::new();
        for (n, (_, bundle)) in self.localized.iter().enumerate() {
            let value = format(bundle.resolve(template));
            if value != base {
                variants.push((n as i32 + 1, value));
            }
        }
        Text { base, variants }
    }

    pub(super) fn interpolate<R: Read + Seek>(
        &self,
        template: u32,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<()> {
        if self.base.0.is_empty() && self.localized.is_empty() {
            c.push(W::LocalGet(template));
        } else {
            let owner = l.builtin_instance(B(Engine));
            c.extend([
                W::LocalGet(0),
                W::LocalGet(template),
                W::Call(virtual_call_from(
                    owner,
                    B(Engine),
                    "unjwInterpolate",
                    INTERPOLATE,
                    l,
                )?),
            ]);
        }
        Ok(())
    }

    // One shared method per application. Dynamic templates without keys
    // bypass all lookups, including the locale-dependent replacements.
    pub(super) fn dynamic<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        c.extend([
            W::LocalGet(1),
            W::I32Const(123),
            W::Call(virtual_call(Builtin::String, "indexOf", "(I)I", l)?),
            W::I32Const(0),
            W::I32LtS,
            W::If(EMPTY),
            W::LocalGet(1),
            W::Return,
            W::End,
            W::LocalGet(1),
        ]);
        let keys: BTreeSet<_> = self
            .base
            .0
            .keys()
            .chain(self.localized.iter().flat_map(|(_, b)| b.0.keys()))
            .collect();
        for key in keys {
            let token = format!("{{{key}}}");
            let text = self.resolve(&token, Template::literal);
            c.push(W::Call(concat::word(&token, l)));
            text.emit(l, c)?;
            c.push(W::Call(virtual_call(
                Builtin::String,
                "replace",
                "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;",
                l,
            )?));
        }
        Ok(())
    }
}

// Dynamic templates use the equivalent check in callback::dynamic.
fn balanced(template: &str) -> bool {
    let mut bytes = template.bytes();
    let mut depth = 0usize;
    while let Some(b) = bytes.next() {
        match b {
            b'\\' => {
                bytes.next();
            }
            b'{' => depth += 1,
            b'}' if depth == 0 => return false,
            b'}' => depth -= 1,
            _ => {}
        }
    }
    depth == 0
}

impl Bundle {
    fn parse(data: &[u8]) -> Self {
        // PropertyResourceBundle uses UTF-8 with an ISO-8859-1 fallback.
        let units: Vec<u16> = match std::str::from_utf8(data) {
            Ok(s) => s.encode_utf16().collect(),
            Err(_) => data.iter().copied().map(u16::from).collect(),
        };
        let (entries, malformed) = crate::java::properties::Lines::new(true).feed(&units, true);
        if malformed {
            return Self::default();
        }
        Self(
            entries
                .into_iter()
                .map(|(k, v)| (String::from_utf16_lossy(&k), String::from_utf16_lossy(&v)))
                .collect(),
        )
    }

    fn resolve(&self, template: &str) -> String {
        if self.0.is_empty() {
            return template.to_owned();
        }
        let mut text = String::new();
        let mut budget = 4096;
        if self.expand(template, &mut text, &mut Vec::new(), &mut budget) {
            text
        } else {
            template.to_owned()
        }
    }

    // Bound work even for circular or repeatedly nested references. Unknown
    // keys must survive for subsequent annotation parameter interpolation.
    fn expand<'a>(
        &'a self,
        mut input: &str,
        out: &mut String,
        active: &mut Vec<&'a str>,
        budget: &mut usize,
    ) -> bool {
        while let Some(start) = input.find('{') {
            if *budget == 0 || out.len() + start > 1_048_576 {
                return false;
            }
            *budget -= 1;
            out.push_str(&input[..start]);
            // Pairs of backslashes represent literal backslashes. Bundle keys
            // are expanded before EL, including the braces in a dollar token.
            let escaped = input.as_bytes()[..start]
                .iter()
                .rev()
                .take_while(|&&b| b == b'\\')
                .count()
                % 2
                != 0;
            input = &input[start..];
            let Some(end) = input.find('}') else { break };
            let key = &input[1..end];
            if !escaped && let Some((name, value)) = self.0.get_key_value(key) {
                if active.len() >= 32 || active.contains(&name.as_str()) {
                    return false;
                }
                active.push(name);
                if !self.expand(value, out, active, budget) {
                    return false;
                }
                active.pop();
            } else {
                out.push_str(&input[..=end]);
            }
            input = &input[end + 1..];
        }
        if out.len() + input.len() > 1_048_576 {
            return false;
        }
        out.push_str(input);
        true
    }
}

// Linked only for computed subscripts on a list, array or erased receiver.
// Map keys keep their Java type. Lists and arrays use the JSP EL conversion.
pub(super) fn subscript<R: Read + Seek>(class: u32, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
    use crate::wasm::bytecode::servlet::Class::ElIndex;
    let map = l.classes.load_builtin(J(C::Map));
    c.push(W::LocalGet(0));
    l.type_test(map, c);
    c.extend([
        W::If(EMPTY),
        W::LocalGet(0),
        W::LocalGet(1),
        W::Call(virtual_call(
            J(C::Map),
            "get",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
            l,
        )?),
        W::Return,
        W::End,
        W::LocalGet(1),
        W::Call(static_call(
            class,
            Builtin::Servlet(ElIndex),
            "position",
            "(Ljava/lang/Object;)I",
            l,
        )?),
        W::LocalSet(2),
        W::LocalGet(0),
    ]);
    let list = l.classes.load_builtin(J(C::List));
    l.type_test(list, c);
    c.extend([
        W::If(EMPTY),
        W::LocalGet(2),
        W::LocalGet(0),
        W::Call(virtual_call(J(C::List), "size", "()I", l)?),
        W::I32LtU,
        W::If(EMPTY),
        W::LocalGet(0),
        W::LocalGet(2),
        W::Call(virtual_call(J(C::List), "get", "(I)Ljava/lang/Object;", l)?),
        W::Return,
        W::End,
        W::Else,
        W::LocalGet(2),
        W::LocalGet(0),
        W::Call(static_call(
            class,
            Builtin::ReflectArray,
            "getLength",
            "(Ljava/lang/Object;)I",
            l,
        )?),
        W::I32LtU,
        W::If(EMPTY),
        W::LocalGet(0),
        W::LocalGet(2),
        W::Call(static_call(
            class,
            Builtin::ReflectArray,
            "get",
            "(Ljava/lang/Object;I)Ljava/lang/Object;",
            l,
        )?),
        W::Return,
        W::End,
        W::End,
        W::RefNull(NULL_REF),
    ]);
    Ok(())
}
