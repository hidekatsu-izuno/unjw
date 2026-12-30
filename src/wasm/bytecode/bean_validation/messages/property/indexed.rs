//! Compile EL keys and indexes at link time. Read one element
//! directly from Java array storage or dispatch through List/Map on demand.
use super::*;
use interpolation::arithmetic::NumberExpr;
use crate::wasm::bytecode::arrays::Component;

#[derive(Clone, PartialEq)]
pub(super) enum Key {
    Name(String),
    Number(i64),
    Int(i32),
    Computed(Rc<Arg>),
}

enum Segment<'a> {
    Name(&'a str),
    Subscript(&'a str),
}

// Recognize the outer path without evaluating or recursively parsing keys.
// Whitespace is valid around a suffix, never inside an identifier.
fn segment(rest: &str) -> Option<(Segment<'_>, &str)> {
    if let Some(tail) = rest.strip_prefix('.') {
        let tail = tail.trim_start();
        let end = tail
            .find(|ch: char| !ch.is_alphanumeric() && !matches!(ch, '_' | '$'))
            .unwrap_or(tail.len());
        return (end != 0).then(|| (Segment::Name(&tail[..end]), tail[end..].trim_start()));
    }
    let tail = rest.strip_prefix('[')?;
    let end = interpolation::condition::top(tail)
        .find(|&(_, ch)| ch == ']')?
        .0;
    let key = tail[..end].trim();
    (!key.is_empty()).then(|| (Segment::Subscript(key), tail[end + 1..].trim_start()))
}

pub(super) fn is_path(tail: &str) -> bool {
    let mut rest = tail.trim_start();
    if rest.is_empty() {
        return false;
    }
    while !rest.is_empty() {
        let Some((_, next)) = segment(rest) else {
            return false;
        };
        rest = next;
    }
    true
}

pub(super) fn parse(
    mut rest: &str,
    attrs: &[(&str, String)],
    annotation: &TemplateAnnotation<'_>,
    ty: &str,
    depth: u8,
) -> Option<Vec<Key>> {
    let mut path = vec![];
    rest = rest.trim_start();
    while !rest.is_empty() {
        let (part, next) = segment(rest)?;
        rest = next;
        path.push(match part {
            Segment::Name("class") => return None,
            Segment::Name(name) => Key::Name(name.into()),
            Segment::Subscript(expr) => {
                // A literal is Long while an int annotation member is Integer.
                // Keep the fixed-key code path for both, including constant choices.
                match Arg::parse(expr, attrs, annotation, ty, false, depth + 1)? {
                    Arg::Text(name) if name == "class" => return None,
                    Arg::Text(name) => Key::Name(name),
                    Arg::Number(NumberExpr::Constant(n)) => Key::Number(n),
                    Arg::Attribute(Attribute(Primitive::Long, n)) => Key::Number(n),
                    Arg::Attribute(Attribute(Primitive::Int, n)) => Key::Int(n as i32),
                    value => Key::Computed(Rc::new(value)),
                }
            }
        });
    }
    (!path.is_empty()).then_some(path)
}

pub(super) enum Indexed {
    Map(Key),
    List(i32),
    Array(String, i32),
}

impl Key {
    fn index(&self) -> Option<i32> {
        match self {
            Self::Number(n) => Some(*n as i32),
            Self::Int(n) => Some(*n),
            Self::Name(name) => name.parse().ok(),
            Self::Computed(_) => None,
        }
    }

    // Map and List elements have erased types. A subsequent subscript
    // therefore needs a runtime check, including for primitive arrays.
    pub(super) fn read_dynamic<R: Read + Seek>(
        self,
        l: &mut Linker<R>,
        c: &mut Code,
    ) -> Result<()> {
        let index = self.index();
        c.push(W::LocalGet(TEMP));
        let map = l.classes.load_builtin(J(C::Map));
        l.type_test(map, c);
        c.push(W::If(EMPTY));
        Indexed::Map(self).read(l, c)?;
        c.extend([W::Br(1), W::End]);
        if let Some(n) = index {
            c.push(W::LocalGet(TEMP));
            let list = l.classes.load_builtin(J(C::List));
            l.type_test(list, c);
            c.push(W::If(EMPTY));
            Indexed::List(n).read(l, c)?;
            c.extend([W::Br(1), W::End]);
            // getLength rejects non-arrays. The expression handler then
            // preserves the original template, just as for a missing getter.
            let engine = l.builtin_instance(B(Engine));
            let array = Builtin::ReflectArray;
            c.extend([
                W::I32Const(n),
                W::LocalGet(TEMP),
                W::Call(static_call(
                    engine,
                    array,
                    "getLength",
                    "(Ljava/lang/Object;)I",
                    l,
                )?),
                W::I32LtU,
                W::If(BlockType::Result(PAYLOAD)),
                W::LocalGet(TEMP),
                W::I32Const(n),
                W::Call(static_call(
                    engine,
                    array,
                    "get",
                    "(Ljava/lang/Object;I)Ljava/lang/Object;",
                    l,
                )?),
                W::Else,
                W::RefNull(NULL_REF),
                W::End,
                W::Br(0),
            ]);
        }
        Ok(())
    }

    pub(super) fn resolve<R: Read + Seek>(
        &self,
        ty: &str,
        l: &mut Linker<R>,
    ) -> Option<(Indexed, String)> {
        if let Some(element) = ty.strip_prefix('[') {
            return Some((Indexed::Array(ty.into(), self.index()?), element.into()));
        }
        let name = ty.strip_prefix('L')?.strip_suffix(';')?;
        if name == "java/lang/Object" {
            return None;
        }
        let owner = l.classes.load(name).ok()?;
        let map = l.classes.load_builtin(J(C::Map));
        let list = l.classes.load_builtin(J(C::List));
        let access = if l.classes.is_assignable(owner, map) {
            Indexed::Map(self.clone())
        } else if l.classes.is_assignable(owner, list) {
            Indexed::List(self.index()?)
        } else {
            return None;
        };
        Some((access, "Ljava/lang/Object;".into()))
    }
}

impl Indexed {
    pub(super) fn read<R: Read + Seek>(self, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        match self {
            Self::Map(key) => {
                c.push(W::LocalGet(TEMP));
                match key {
                    Key::Computed(_) => unreachable!("separate computed step"),
                    Key::Name(name) => c.push(W::Call(concat::word(&name, l))),
                    Key::Int(n) => {
                        c.extend([W::I32Const(n), W::Call(l.wrapper_factory(Primitive::Int))])
                    }
                    Key::Number(n) => {
                        c.extend([W::I64Const(n), W::Call(l.wrapper_factory(Primitive::Long))])
                    }
                }
                c.push(W::Call(virtual_call(
                    J(C::Map),
                    "get",
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    l,
                )?));
            }
            Self::List(n) => {
                c.extend([
                    W::I32Const(n),
                    W::LocalGet(TEMP),
                    W::Call(virtual_call(J(C::List), "size", "()I", l)?),
                    W::I32LtU,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::LocalGet(TEMP),
                    W::I32Const(n),
                    W::Call(virtual_call(J(C::List), "get", "(I)Ljava/lang/Object;", l)?),
                    W::Else,
                    W::RefNull(NULL_REF),
                    W::End,
                ]);
            }
            Self::Array(ty, n) => {
                let class = l.classes.load(&ty)?;
                let component = l.classes.component(class).unwrap();
                let heap = if matches!(component, Component::Reference(_)) {
                    // Object[] is a concrete Java array class. All reference
                    // array classes share a separate Wasm storage supertype.
                    l.classes.reference_array().unwrap()
                } else {
                    class
                };
                c.extend([
                    W::I32Const(n),
                    W::LocalGet(TEMP),
                    cast(heap),
                    W::ArrayLen,
                    W::I32LtU,
                    W::If(BlockType::Result(PAYLOAD)),
                    W::LocalGet(TEMP),
                    cast(heap),
                    W::I32Const(n),
                    component.get(heap),
                ]);
                if let Component::Primitive(kind) = component {
                    c.push(W::Call(l.wrapper_factory(Primitive::of(kind).unwrap())));
                }
                c.extend([W::Else, W::RefNull(NULL_REF), W::End]);
            }
        }
        Ok(())
    }
}
