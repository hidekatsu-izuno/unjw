//! Per-deployment servlet URL mapping index.

use std::collections::HashMap;

use wasmtime::component::Linker;

use crate::Host;

const NOT_FOUND: i32 = -1;
const INCOMPLETE: i32 = -2;

// Binary WAR dispatch borrows UTF-8 bytes. The component ABI and Java
// strings retain UTF-16 code units, including isolated surrogates. ASCII
// routing delimiters cannot occur inside a multibyte UTF-8 sequence.
#[derive(Default)]
pub struct Mappings<U = u16> {
    root: Option<i32>,
    exact: HashMap<Box<[U]>, i32>,
    prefix: Prefix<U>,
    extension: HashMap<Box<[U]>, i32>,
    default: Option<i32>,
}

impl<U: Copy + Default + Eq + std::hash::Hash + From<u8>> Mappings<U> {
    pub fn insert(&mut self, pattern: &[U], slot: i32) {
        if pattern.is_empty() {
            self.root.get_or_insert(slot);
        } else if pattern == [U::from(b'/')] {
            self.default.get_or_insert(slot);
        } else if let Some(prefix) = pattern.strip_suffix(&[U::from(b'/'), U::from(b'*')]) {
            self.prefix.insert(prefix, slot);
        } else if let Some(suffix) = pattern.strip_prefix(&[U::from(b'*')]) {
            self.extension.entry(suffix.into()).or_insert(slot);
        } else {
            self.exact.entry(pattern.into()).or_insert(slot);
        }
    }

    pub fn select(&self, path: &[U]) -> Option<i32> {
        if path == [U::from(b'/')]
            && let Some(root) = self.root
        {
            return Some(root);
        }
        if let Some(&exact) = self.exact.get(path) {
            return Some(exact);
        }
        if let Some(prefix) = self.prefix.select(path) {
            return Some(prefix);
        }
        if !self.extension.is_empty()
            && let Some(segment) = path.rsplit(|&unit| unit == U::from(b'/')).next()
            && let Some(dot) = segment.iter().rposition(|&unit| unit == U::from(b'.'))
            && let Some(&slot) = self.extension.get(&segment[dot..])
        {
            return Some(slot);
        }
        self.default
    }
}

#[derive(Default)]
struct Prefix<U> {
    nodes: Vec<PrefixNode<U>>,
}

#[derive(Default)]
struct PrefixNode<U> {
    slot: Option<i32>,
    children: HashMap<Box<[U]>, usize>,
}

impl<U: Copy + Default + Eq + std::hash::Hash + From<u8>> Prefix<U> {
    fn insert(&mut self, pattern: &[U], slot: i32) {
        if self.nodes.is_empty() {
            self.nodes.push(PrefixNode::default());
        }
        let mut node = 0;
        if let Some(relative) = pattern.strip_prefix(&[U::from(b'/')]) {
            for segment in relative.split(|&unit| unit == U::from(b'/')) {
                node = if let Some(&child) = self.nodes[node].children.get(segment) {
                    child
                } else {
                    let child = self.nodes.len();
                    self.nodes[node].children.insert(segment.into(), child);
                    self.nodes.push(PrefixNode::default());
                    child
                };
            }
        }
        self.nodes[node].slot.get_or_insert(slot);
    }

    fn select(&self, path: &[U]) -> Option<i32> {
        let mut node = self.nodes.first()?;
        if path.is_empty() {
            return node.slot;
        }
        let relative = path.strip_prefix(&[U::from(b'/')])?;
        let mut selected = node.slot;
        for segment in relative.split(|&unit| unit == U::from(b'/')) {
            let Some(&child) = node.children.get(segment) else {
                break;
            };
            node = &self.nodes[child];
            selected = node.slot.or(selected);
        }
        selected
    }
}

#[derive(Default)]
pub struct Routing {
    mappings: Mappings,
    // Keep the Java string in UTF-16 so comparing mapping names needs no
    // replacement or normalization of individual code units.
    text: Vec<u16>,
    remaining: Option<usize>,
}

impl Routing {
    fn begin(&mut self, length: i32) {
        self.text.clear();
        self.remaining = usize::try_from(length).ok();
    }

    fn append(&mut self, mut word: u64) {
        if let Some(remaining) = &mut self.remaining {
            let count = (*remaining).min(4);
            for _ in 0..count {
                self.text.push(word as u16);
                word >>= 16;
            }
            *remaining -= count;
        }
    }

    fn process(&mut self, slot: i32) -> i32 {
        if self.remaining.take() != Some(0) {
            return INCOMPLETE;
        }
        if slot >= 0 {
            self.mappings.insert(&self.text, slot);
            slot
        } else {
            self.mappings.select(&self.text).unwrap_or(NOT_FOUND)
        }
    }

    fn select_incoming(&mut self, path: &str) -> i32 {
        self.remaining = None;
        self.text.clear();
        self.text.extend(path.encode_utf16());
        self.mappings.select(&self.text).unwrap_or(NOT_FOUND)
    }
}

pub fn link<T: Host + 'static>(linker: &mut Linker<T>) -> anyhow::Result<()> {
    let mut root = linker.root();
    root.func_wrap("unjw-servlet-routes-reset", |mut store, ()| {
        *store.data_mut().routes().0 = Routing::default();
        Ok(())
    })?;
    root.func_wrap(
        "unjw-servlet-routes-begin",
        |mut store, (length,): (i32,)| {
            store.data_mut().routes().0.begin(length);
            Ok(())
        },
    )?;
    root.func_wrap(
        "unjw-servlet-routes-append",
        |mut store, (word,): (i64,)| {
            store.data_mut().routes().0.append(word as u64);
            Ok(())
        },
    )?;
    root.func_wrap(
        "unjw-servlet-routes-process",
        |mut store, (slot,): (i32,)| Ok((store.data_mut().routes().0.process(slot),)),
    )?;
    root.func_wrap("unjw-servlet-routes-incoming", |mut store, ()| {
        let (routing, connection) = store.data_mut().routes();
        let route = connection
            .canonical_path()
            .map_or(INCOMPLETE, |path| {
                routing.select_incoming(path)
            });
        Ok((route,))
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Mappings;

    #[test]
    fn binary_and_component_url_precedence() {
        let mut bytes = Mappings::<u8>::default();
        let mut units = Mappings::<u16>::default();
        for (i, pattern) in [
            "",
            "/",
            "*.文",
            "/店/*",
            "/店/📚/*",
            "/店/📚/本.文",
            "/店/*",
        ]
        .iter()
        .enumerate()
        {
            bytes.insert(pattern.as_bytes(), i as i32);
            units.insert(&pattern.encode_utf16().collect::<Vec<_>>(), i as i32);
        }
        for (path, expected) in [
            ("/", 0),
            ("/店舗", 1),
            ("/本.文", 2),
            ("/店", 3),
            ("/店/本.文", 3),
            ("/店/📚/本", 4),
            ("/店/📚/本.文", 5),
            ("/店/📚/本.文/", 4),
        ] {
            assert_eq!(bytes.select(path.as_bytes()), Some(expected), "{path}");
            assert_eq!(
                units.select(&path.encode_utf16().collect::<Vec<_>>()),
                Some(expected),
                "{path}"
            );
        }
        units.insert(&[47, 0xd800], 7);
        assert_eq!(units.select(&[47, 0xd800]), Some(7));
        assert_eq!(units.select(&[47, 0xfffd]), Some(1));
    }
}
