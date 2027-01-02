//! RFC 6901 traversal and immutable JSON-P pointer updates.

pub(crate) mod retained;

use unjw::wasm::archive_runtime::{Import, MODULE, document as doc, json_pointer as abi};
use wasmtime::{Caller, ExternRef, Linker, Result};

use super::{Builder, GuestArray, Json, string};

#[derive(PartialEq, Eq)]
pub(super) struct Pointer(Vec<String>);

impl Pointer {
    pub(super) fn parse(path: &str) -> Option<Self> {
        if path.is_empty() {
            return Some(Self(Vec::new()));
        }
        path.strip_prefix('/')?
            .split('/')
            .map(decode)
            .collect::<Option<_>>()
            .map(Self)
    }

    pub(super) fn is_ancestor_of(&self, other: &Self) -> bool {
        self.0.len() < other.0.len() && other.0.starts_with(&self.0)
    }

    pub(super) fn value(&self, target: &Json) -> Option<Json> {
        match self.apply(target, abi::GET, None)? {
            Outcome::Target => Some(target.clone()),
            Outcome::Value(value) => Some(value),
            _ => None,
        }
    }

    pub(super) fn edit_document(
        &self,
        target: &Json,
        op: i32,
        value: Option<&Json>,
    ) -> Option<Json> {
        if self.0.is_empty() && matches!(op, abi::ADD | abi::REPLACE) {
            return value
                .filter(|value| matches!(value.kind(), doc::ARRAY | doc::OBJECT))
                .cloned();
        }
        match self.apply(target, op, value)? {
            Outcome::Value(value) => Some(value),
            _ => None,
        }
    }

    fn apply(&self, target: &Json, mode: i32, value: Option<&Json>) -> Option<Outcome> {
        let Some((last, ancestors)) = self.0.split_last() else {
            return match mode {
                abi::GET => Some(Outcome::Target),
                abi::CONTAINS => Some(Outcome::Contains(true)),
                abi::ADD if target.kind() == value?.kind() => Some(Outcome::Replacement),
                _ => None,
            };
        };
        let mut parent = target.clone();
        let modifying = !matches!(mode, abi::GET | abi::CONTAINS);
        let mut chain = Vec::new();
        for token in ancestors {
            let slot = Slot::new(&parent, token)?;
            let child = slot.get(&parent)?;
            if modifying {
                chain.push((parent, slot));
            }
            parent = child;
        }
        let slot = Slot::new(&parent, last)?;
        if !modifying {
            let found = slot.get(&parent);
            return if mode == abi::CONTAINS {
                Some(Outcome::Contains(found.is_some()))
            } else {
                found.map(Outcome::Value)
            };
        }

        let operation = edit_operation(mode)?;
        let mut changed = slot.edit(&parent, operation, value.cloned())?;
        for (parent, slot) in chain.into_iter().rev() {
            changed = slot.edit(&parent, doc::JSON_SET, Some(changed))?;
        }
        Some(Outcome::Value(changed))
    }
}

fn edit_operation(mode: i32) -> Option<i32> {
    match mode {
        abi::ADD => Some(doc::JSON_INSERT),
        abi::REPLACE => Some(doc::JSON_SET),
        abi::REMOVE => Some(doc::JSON_REMOVE),
        _ => None,
    }
}

fn decode(token: &str) -> Option<String> {
    let mut characters = token.chars();
    let mut decoded = String::with_capacity(token.len());
    while let Some(character) = characters.next() {
        decoded.push(if character == '~' {
            match characters.next()? {
                '0' => '~',
                '1' => '/',
                _ => return None,
            }
        } else {
            character
        });
    }
    Some(decoded)
}

enum Outcome {
    Target,
    Replacement,
    Contains(bool),
    Value(Json),
}

enum Slot<'a> {
    Member(&'a str),
    Item(i32),
}

impl<'a> Slot<'a> {
    fn new(parent: &Json, token: &'a str) -> Option<Self> {
        match parent.kind() {
            doc::OBJECT => Some(Self::Member(token)),
            doc::ARRAY if token == "-" => i32::try_from(parent.size()).ok().map(Self::Item),
            doc::ARRAY
                if !token.is_empty()
                    && (token.len() == 1 || !token.starts_with('0'))
                    && token.bytes().all(|byte| byte.is_ascii_digit()) =>
            {
                token.parse::<i32>().ok().map(Self::Item)
            }
            _ => None,
        }
    }

    fn get(&self, parent: &Json) -> Option<Json> {
        match self {
            Self::Member(name) => parent.member(name),
            Self::Item(index) => parent.item(*index as usize),
        }
    }

    fn edit(&self, parent: &Json, operation: i32, value: Option<Json>) -> Option<Json> {
        if let Self::Member(name) = self
            && operation != doc::JSON_INSERT
            && parent.member(name).is_none()
        {
            return None;
        }
        let mut builder = Builder::new(parent.kind()).ok()?;
        builder.merge(parent).ok()?;
        let (name, index) = match self {
            Self::Member(name) => (Some((*name).to_owned()), 0),
            Self::Item(index) => (None, *index),
        };
        (builder.update(operation, name, index, value).ok()? == 0).then(|| builder.build())
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    retained::link(linker)?;
    linker.func_wrap(
        MODULE,
        Import::JsonPointerNew.name(),
        |mut caller: Caller<'_, T>, path: GuestArray| {
            let path = string(&mut caller, &path)?;
            Pointer::parse(&path)
                .map(|pointer| ExternRef::new(&mut caller, pointer))
                .transpose()
        },
    )?;
    Ok(())
}
