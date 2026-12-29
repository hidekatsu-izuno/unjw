//! Jakarta WebSocket 2.2 §3.1.1. Each path length has its own root.
//! Node indices keep insertion, lookup and destruction iterative.
use super::servlet_path::{InvalidTarget, canonical_checked, decode_segment};
use anyhow::{Result, ensure};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub struct Routes {
    roots: BTreeMap<usize, usize>,
    nodes: Vec<Node>,
}

#[derive(Default)]
struct Node {
    exact: BTreeMap<String, usize>,
    variable: Option<usize>,
    endpoint: Option<(u32, Vec<String>)>,
}

pub struct Matched<'a> {
    pub endpoint: u32,
    pub parameters: Vec<(&'a str, String)>,
}

fn variable(name: &str) -> bool {
    // RFC 6570 varname, without expansion modifiers.
    name.split('.').all(|piece| {
        if piece.is_empty() {
            return false;
        }
        let mut it = piece.bytes();
        while let Some(b) = it.next() {
            if b == b'%' {
                if !(0..2).all(|_| it.next().is_some_and(|c| c.is_ascii_hexdigit())) {
                    return false;
                }
            } else if !b.is_ascii_alphanumeric() && b != b'_' {
                return false;
            }
        }
        true
    })
}

impl Routes {
    pub fn register(&mut self, path: &str, endpoint: u32) -> Result<()> {
        ensure!(
            path.starts_with('/') && !path.contains("//") && !path.contains(['?', '#']),
            "invalid WebSocket endpoint path {path}"
        );
        let mut names = BTreeSet::new();
        let mut segments = Vec::new();
        let mut captures = Vec::new();
        // Validate before changing the index. A rejected literal prefix must
        // never hide a previously registered variable edge.
        for part in path[1..].split('/') {
            if let Some(key) = part.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
                ensure!(
                    variable(key) && names.insert(key),
                    "invalid or repeated path parameter {key}"
                );
                captures.push(key.to_owned());
                segments.push(None);
            } else {
                ensure!(
                    !part.contains(['{', '}', ';'])
                        && !part.bytes().any(|b| b.is_ascii_whitespace()),
                    "invalid WebSocket path segment {part}"
                );
                let literal = decode_segment(part)
                    .map_err(|_| anyhow::anyhow!("invalid WebSocket path segment {part}"))?;
                ensure!(
                    !matches!(literal.as_ref(), "." | ".."),
                    "relative WebSocket path segment {part}"
                );
                segments.push(Some(literal.into_owned()));
            }
        }
        let mut current = *self.roots.entry(segments.len()).or_insert_with(|| {
            self.nodes.push(Node::default());
            self.nodes.len() - 1
        });
        for part in segments {
            let next = self.nodes.len();
            let node = &mut self.nodes[current];
            current = match part {
                Some(value) => *node.exact.entry(value).or_insert(next),
                None => *node.variable.get_or_insert(next),
            };
            if current == next {
                self.nodes.push(Node::default());
            }
        }
        let slot = &mut self.nodes[current].endpoint;
        ensure!(slot.is_none(), "equivalent WebSocket endpoint path {path}");
        *slot = Some((endpoint, captures));
        Ok(())
    }

    /// The target is relative to the context root and is still percent-encoded.
    pub fn resolve(&self, target: &str) -> Result<Option<Matched<'_>>, InvalidTarget> {
        let path = canonical_checked(target)?;
        let Some(relative) = path.strip_prefix('/') else {
            return Ok(None);
        };
        let parts = relative.split('/');
        let Some(&root) = self.roots.get(&parts.clone().count()) else {
            return Ok(None);
        };
        let mut node = &self.nodes[root];
        let mut values = Vec::new();
        for part in parts {
            if let Some(&child) = node.exact.get(part) {
                node = &self.nodes[child];
            } else if let Some(child) = node.variable.filter(|_| !part.is_empty()) {
                values.push(part);
                node = &self.nodes[child];
            } else {
                return Ok(None);
            }
        }
        Ok(node.endpoint.as_ref().map(|(endpoint, names)| Matched {
            endpoint: *endpoint,
            parameters: names
                .iter()
                .map(String::as_str)
                .zip(values.into_iter().map(str::to_owned))
                .collect(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn literal_priority_depends_on_position_and_length() {
        let mut routes = Routes::default();
        for (path, id) in [
            ("/a/{var}/c", 1),
            ("/a/b/c", 2),
            ("/a/{one}/{two}", 3),
            ("/{x}/d", 4),
            ("/b/{y}", 5),
            ("/b/d/", 6),
            ("/", 7),
        ] {
            routes.register(path, id).unwrap();
        }
        for (target, id) in [
            ("/a/b/c", 2),
            ("/a/d/c", 1),
            ("/a/d/e", 3),
            ("/b/d", 5),
            ("/b/d/", 6),
            ("/", 7),
        ] {
            assert_eq!(routes.resolve(target).unwrap().unwrap().endpoint, id);
        }
        let hit = routes.resolve("/a/a+b/%E6%97%A5?q=1").unwrap().unwrap();
        assert_eq!(
            hit.parameters,
            vec![("one", "a+b".to_owned()), ("two", "日".to_owned())]
        );
        assert!(routes.resolve("/b/").unwrap().is_none());
        assert!(routes.resolve("/a/%2f/c").is_err());
    }
    #[test]
    fn failed_registration_preserves_the_index() {
        let mut routes = Routes::default();
        routes.register("/{room}/chat", 1).unwrap();
        for path in [
            "/{another}/chat",
            "/{room}/chat",
            "/a/{x}/{x}",
            "/a/prefix{x}",
            "/a//b",
            "/a/%2e%2e",
            "/a/{bad*}",
            "/a?b",
            "no",
        ] {
            assert!(routes.register(path, 2).is_err(), "{path}");
        }
        let hit = routes.resolve("/a/chat").unwrap().unwrap();
        assert_eq!(hit.endpoint, 1);
        assert_eq!(hit.parameters[0].0, "room");
    }
}
