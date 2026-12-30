//! Decode typed records packed by validation_xml::mappings::scalars.
//! The reader shares the descriptor context and recursion with XML arrays.
use super::*;
use anyhow::Context;
use crate::java::classfile::{AnnotationValue, RuntimeAnnotation};
use crate::wasm::validation_xml::mappings::scalars::nested_owner;

pub(super) fn is_nested<R: Read + Seek>(desc: &str, l: &mut Linker<R>) -> Result<bool> {
    let Some(name) = nested_owner(desc) else {
        return Ok(false);
    };
    Ok(index::mappings::catalog(l)?
        .scalars
        .contains_key(&format!("@{name}")))
}

// A template or declaration may need a static fallback as well as a factory
// slot. Preserve member order for rendering when interning these constants.
#[derive(Clone)]
pub(super) struct Literal(std::rc::Rc<RuntimeAnnotation>);

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Key<'a> {
    Number(u8, i64),
    Text(&'a [u16]),
    Class(&'a str),
    Enum(&'a str, &'a str),
    Annotation(&'a str, Vec<(&'a str, Key<'a>)>),
    Array(Vec<Key<'a>>),
}
fn key(a: &RuntimeAnnotation) -> Key<'_> {
    fn member(v: &AnnotationValue) -> Key<'_> {
        use AnnotationValue::*;
        match v {
            Integer(n) => Key::Number(b'I', i64::from(*n)),
            Narrow(k, n) => Key::Number(*k, i64::from(*n)),
            Boolean(b) => Key::Number(b'Z', i64::from(*b)),
            Long(n) => Key::Number(b'J', *n),
            Float(n) => Key::Number(b'F', i64::from(*n)),
            Double(n) => Key::Number(b'D', *n as i64),
            Class(s) => Key::Class(s),
            String(s) => Key::Text(s),
            Enum { descriptor, name } => Key::Enum(descriptor, name),
            Annotation(a) => key(a),
            Array(items) => Key::Array(items.iter().map(member).collect()),
        }
    }
    Key::Annotation(
        &a.descriptor,
        a.elements
            .iter()
            .map(|(k, v)| (k.as_str(), member(v)))
            .collect(),
    )
}
impl Ord for Literal {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if std::rc::Rc::ptr_eq(&self.0, &other.0) {
            return std::cmp::Ordering::Equal;
        }
        key(&self.0).cmp(&key(&other.0))
    }
}
impl PartialOrd for Literal {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for Literal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}
impl Eq for Literal {}
impl Literal {
    pub(super) fn new(a: &RuntimeAnnotation) -> Self {
        Self(std::rc::Rc::new(a.clone()))
    }
    pub(super) fn emit<R: Read + Seek>(
        &self,
        offset: Option<i32>,
        context: impl Fn(&mut Linker<R>, &mut Code) -> Result<()>,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<()> {
        if offset.is_some() {
            context(l, c)?;
            c.extend([W::RefIsNull, W::If(BlockType::Result(PAYLOAD))]);
        }
        let name = nested_owner(&self.0.descriptor).context("invalid annotation type")?;
        let ty = l.classes.load(name)?;
        let mut instances = std::mem::take(&mut l.annotation_instances);
        let result = instances.emit_with_values(ty, &self.0, &[], l, c);
        l.annotation_instances = instances;
        result?;
        if let Some(offset) = offset {
            c.push(W::Else);
            context(l, c)?;
            c.extend([
                W::I32Const(offset),
                W::I32Const(ty as i32),
                W::Call(descriptor_call("unjwXmlArray", XML_ARRAY, l)?),
                W::End,
            ]);
        }
        Ok(())
    }
}

fn default_value<R: Read + Seek>(
    desc: &str,
    value: &AnnotationValue,
    l: &mut Linker<R>,
    c: &mut Code,
) -> Result<()> {
    let ty = super::super::field_type(desc, |name| l.classes.load(name))?;
    let mut instances = std::mem::take(&mut l.annotation_instances);
    let result = instances.value(desc, ty, value, l, c, 0);
    l.annotation_instances = instances;
    result
}

pub(super) fn read<R: Read + Seek>(
    l: &mut Linker<R>,
    c: &mut Code,
    locals: &mut Vec<ValType>,
) -> Result<()> {
    let catalog = index::mappings::catalog(l)?;
    // Only one type is decoded per invocation. Reuse scratch locals of
    // the same Wasm type, including when a member triggers a recursive call.
    let mut slots: [Vec<u32>; 5] = Default::default();
    for (key, fields) in &catalog.scalars {
        let Some(owner) = key.strip_prefix('@') else {
            continue;
        };
        let ty = l.classes.load(owner)?;
        let file = l
            .classes
            .bean_file(owner)
            .context("missing nested annotation")?;
        c.extend([
            W::LocalGet(2),
            W::I32Const(ty as i32),
            W::I32Eq,
            W::If(EMPTY),
        ]);
        let mut values = Vec::with_capacity(fields.members.len());
        let mut used = [0usize; 5];
        for (i, key) in fields.members.keys().enumerate() {
            let method = file
                .methods
                .iter()
                .find(|m| &m.name == key)
                .context("missing nested member")?;
            let desc = method
                .descriptor
                .strip_prefix("()")
                .context("invalid nested member")?;
            let wasm = super::super::field_type(desc, |name| l.classes.load(name))?.wasm();
            let default = file.annotation_default(method)?;
            let base = 12 * i as i32;
            if default.is_some() {
                xml_array::read_value("I", base, l, c)?;
                c.push(W::If(BlockType::Result(wasm)));
            }
            xml_array::read_value(desc, base + 4, l, c)?;
            if let Some(value) = default {
                c.push(W::Else);
                default_value(desc, &value, l, c)?;
                c.push(W::End);
            }
            let kind = match wasm {
                ValType::I32 => 0,
                ValType::I64 => 1,
                ValType::F32 => 2,
                ValType::F64 => 3,
                _ => 4,
            };
            if slots[kind].len() == used[kind] {
                slots[kind].push(3 + locals.len() as u32);
                locals.push(wasm);
            }
            let slot = slots[kind][used[kind]];
            used[kind] += 1;
            c.push(W::LocalSet(slot));
            values.push((key.as_str(), slot));
        }
        let annotation = RuntimeAnnotation {
            descriptor: format!("L{owner};"),
            elements: Default::default(),
        };
        let mut instances = std::mem::take(&mut l.annotation_instances);
        let result = instances.emit_with_values(ty, &annotation, &values, l, c);
        l.annotation_instances = instances;
        result?;
        c.extend([W::Return, W::End]);
    }
    Ok(())
}
