//! Native JAXP identity transforms over the fastxml DOM.

use unjw_host_wasmtime::MutexExt;
mod serializer;
mod stylesheet;

use std::collections::HashMap;
use unjw::wasm::archive_runtime::transform as tr;

use super::*;
use unjw_host_wasmtime::{bytes_array, string};

#[derive(Clone)]
pub(super) struct Metadata {
    pub(super) version: String,
    pub(super) declared_version: bool,
    pub(super) encoding: Option<String>,
    pub(super) input_encoding: Option<String>,
    pub(super) standalone: Option<bool>,
    pub(super) strict: bool,
    pub(super) uri: Option<String>,
}

impl Default for Metadata {
    fn default() -> Self {
        Self {
            version: "1.0".to_owned(),
            declared_version: false,
            encoding: None,
            input_encoding: None,
            standalone: None,
            strict: true,
            uri: None,
        }
    }
}

#[derive(Default)]
struct Options {
    validator_output: bool,
    text_defaults: bool,
    properties: HashMap<String, String>,
    // Each LS write has a fresh options object scoped to one source tree.
    omitted: std::collections::HashSet<Id>,
}

pub(super) fn schema_input(tree: &Tree, root: Id) -> Option<String> {
    serializer::schema_input(tree, root)
}

impl Options {
    fn standard(key: &str) -> Option<Option<&'static str>> {
        Some(match key {
            "method" => Some("xml"),
            "version" => Some("1.0"),
            "encoding" => Some("UTF-8"),
            "omit-xml-declaration" | "standalone" | "indent" => Some("no"),
            "media-type" => Some("text/xml"),
            "doctype-public" | "doctype-system" | "cdata-section-elements" => None,
            _ if expanded_name(key) => None,
            _ => return None,
        })
    }

    fn set(&mut self, key: String, value: String) -> bool {
        if Self::standard(&key).is_none() {
            return false;
        }
        self.properties.insert(key, value);
        true
    }

    fn explicit(&self, key: &str) -> Option<&str> {
        self.properties.get(key).map(String::as_str)
    }

    fn get(&self, key: &str) -> Option<Option<&str>> {
        let default = if self.text_defaults && key == "media-type" {
            Some("text/plain")
        } else {
            Self::standard(key)?
        };
        Some(self.explicit(key).or(default))
    }
}

fn expanded_name(name: &str) -> bool {
    name.strip_prefix('{')
        .and_then(|name| name.split_once('}'))
        .is_some_and(|(uri, local)| !uri.is_empty() && !local.is_empty())
}

type Settings = Arc<Mutex<Options>>;

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    services: crate::DomServices<T>,
) -> Result<()> {
    stylesheet::link(linker, services)?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlOptionsNew.name(),
        |mut caller: Caller<'_, T>| {
            ExternRef::new(&mut caller, Arc::new(Mutex::new(Options::default())))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlFilterOmit.name(),
        |caller: Caller<'_, T>, options: Handle, node: Handle| -> Result<()> {
            let (_, id) = xml(&caller, &node)?.tag_and_id();
            data::<Settings, _>(&caller, &options)?
                .lock_unpoisoned()
                .omitted
                .insert(id);
            Ok(())
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlOptionsSet.name(),
        |mut caller: Caller<'_, T>, options: Handle, key: GuestArray, value: GuestArray| {
            let key = string(&mut caller, &key)?;
            let value = string(&mut caller, &value)?;
            let options = data::<Settings, _>(&caller, &options)?;
            let valid = options.lock_unpoisoned().set(key, value);
            Ok(if valid { tr::OK } else { tr::INVALID })
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlOutputEncoding.name(),
        |mut caller: Caller<'_, T>, options: Handle, template: GuestArray| {
            let options = data::<Settings, _>(&caller, &options)?;
            let encoding = options
                .lock_unpoisoned()
                .explicit("encoding")
                .map(str::to_owned);
            encoding
                .map(|value| char_array(&mut caller, &template, value.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlOptionsGet.name(),
        |mut caller: Caller<'_, T>, options: Handle, key: GuestArray, template: GuestArray| {
            let key = string(&mut caller, &key)?;
            let options = data::<Settings, _>(&caller, &options)?;
            let value = options
                .lock_unpoisoned()
                .get(&key)
                .map(|value| value.map(str::to_owned));
            match value {
                Some(value) => Ok((
                    tr::OK,
                    value
                        .map(|value| char_array(&mut caller, &template, value.encode_utf16()))
                        .transpose()?,
                )),
                None => Ok((tr::INVALID, None)),
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlWrite.name(),
        |mut caller: Caller<'_, T>,
         source: Option<Handle>,
         options: Handle,
         mode: i32,
         template: GuestArray| {
            let options = data::<Settings, _>(&caller, &options)?.clone();
            let mut options = options.lock_unpoisoned();
            let dom_source = mode & 2 != 0;
            options.validator_output = mode & doc::WRITE_VALIDATOR != 0;
            let result = if let Some(source) = source {
                xml(&caller, &source)?.with_tree(|at, tree| {
                    // Each LS call owns its options. An explicit destination
                    // encoding takes precedence over the source document.
                    if mode & doc::WRITE_LS != 0
                        && options.explicit("encoding").is_none()
                        && let Some(label) = tree
                            .metadata
                            .input_encoding
                            .as_ref()
                            .or(tree.metadata.encoding.as_ref())
                    {
                        options.set("encoding".to_owned(), label.clone());
                    }
                    serializer::serialize(tree, at.id, dom_source, &options)
                })
            } else {
                serializer::serialize(&Tree::new(), 0, dom_source, &options)
            };
            let Some((mut text, encoding)) = result else {
                return Ok(None);
            };
            // Java 8 LS separates the XML declaration from the document.
            if mode & doc::WRITE_LS_NEWLINE != 0
                && text.starts_with("<?xml ")
                && let Some(end) = text.find("?>")
            {
                text.insert(end + 2, '\n');
            }
            if mode & 1 != 0 {
                char_array(&mut caller, &template, text.encode_utf16()).map(Some)
            } else {
                bytes_array(&mut caller, &template, &encoding.encode(&text)).map(Some)
            }
        },
    )?;
    for (import, validated) in [(Import::XmlCopy, false), (Import::XmlSchemaCopy, true)] {
        linker.func_wrap(
            abi::MODULE,
            import.name(),
            move |mut caller: Caller<'_, T>,
                  source: Option<Handle>,
                  target: Option<Handle>,
                  next: Option<Handle>| {
                // The validator owns its temporary document. Publish it directly
                // for a new result, preserving schema annotations and ID links.
                if validated && target.is_none() {
                    return Ok((tr::OK, source));
                }
                let source = source
                    .as_ref()
                    .map(|handle| xml(&caller, handle).cloned())
                    .transpose()?;
                let existing = target
                    .as_ref()
                    .map(|handle| xml(&caller, handle).cloned())
                    .transpose()?;
                let next = next
                    .as_ref()
                    .map(|handle| xml(&caller, handle).cloned())
                    .transpose()?;
                let target = existing
                    .clone()
                    .unwrap_or_else(|| Xml::document(Tree::new()));
                if let Some(source) = source
                    && source
                        .transform_copy(&target, next.as_ref(), existing.is_none(), validated)
                        .is_err()
                {
                    return Ok((tr::INVALID, None));
                }
                let result = if existing.is_none() {
                    Some(ExternRef::new(
                        &mut caller,
                        unjw_host_wasmtime::document(Node::Xml(target)),
                    )?)
                } else {
                    None
                };
                Ok((tr::OK, result))
            },
        )?;
    }
    linker.func_wrap(
        abi::MODULE,
        Import::XmlMetadataGet.name(),
        |mut caller: Caller<'_, T>, source: Handle, key: i32, template: GuestArray| {
            let text = xml(&caller, &source)?.with_tree(|_, tree| match key {
                tr::VERSION => Some(tree.metadata.version.clone()),
                tr::ENCODING => tree.metadata.encoding.clone(),
                tr::INPUT_ENCODING => tree.metadata.input_encoding.clone(),
                tr::URI => tree.metadata.uri.clone(),
                _ => None,
            });
            text.map(|value| char_array(&mut caller, &template, value.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlMetadataSet.name(),
        |mut caller: Caller<'_, T>, source: Handle, key: i32, value: Option<GuestArray>| {
            let value = value.map(|value| string(&mut caller, &value)).transpose()?;
            Ok(xml(&caller, &source)?.with_tree(|_, tree| match key {
                tr::VERSION => {
                    if let Some(value) = value
                        && matches!(value.as_str(), "1.0" | "1.1")
                    {
                        tree.metadata.version = value;
                        tr::OK
                    } else {
                        tr::INVALID
                    }
                }
                tr::URI => {
                    tree.metadata.uri = value;
                    tr::OK
                }
                _ => tr::INVALID,
            }))
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::XmlStandalone.name(),
        |caller: Caller<'_, T>, source: Handle, value: i32| {
            Ok(xml(&caller, &source)?.with_tree(|_, tree| {
                if value >= 0 {
                    tree.metadata.standalone = Some(value != 0);
                }
                i32::from(tree.metadata.standalone.unwrap_or(false))
            }))
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ls_filter_preserves_children_and_does_not_change_the_source() {
        let document = parse_characters("<r><a><b/>text</a><c/></r>", true).unwrap();
        document.with_tree(|at, tree| {
            let root = tree.root(at.id).unwrap();
            let wrapper = tree.nodes[root].first.unwrap();
            let mut options = Options::default();
            options.set("omit-xml-declaration".into(), "yes".into());
            options.omitted.insert(wrapper);
            options.omitted.insert(tree.nodes[wrapper].first.unwrap());
            let render =
                |options: &Options| serializer::serialize(tree, root, true, options).unwrap().0;
            assert_eq!(render(&options), "<r>text<c/></r>");
            options.omitted.clear();
            assert_eq!(render(&options), "<r><a><b/>text</a><c/></r>");
        });
    }

    #[test]
    fn serializes_an_element_with_inherited_namespaces_in_the_requested_encoding() {
        let document = parse_characters(
            "<outer xmlns:p='urn:example'><p:child p:attr='a&#xD;b'><![CDATA[café]]>😀</p:child></outer>",
            true,
        )
        .unwrap();
        let mut options = Options::default();
        options.set("encoding".to_owned(), "UTF-16LE".to_owned());
        document.with_tree(|at, tree| {
            let element = tree.root(at.id).unwrap();
            let child = tree.nodes[element].first.unwrap();
            let (text, encoding) = serializer::serialize(tree, child, true, &options).unwrap();
            assert_eq!(
                text,
                "<?xml version=\"1.0\" encoding=\"UTF-16LE\"?><p:child xmlns:p=\"urn:example\" p:attr=\"a&#13;b\"><![CDATA[café]]>😀</p:child>"
            );
            let bytes = encoding.encode(&text);
            assert_eq!(&bytes[..4], b"<\0?\0");
            let parsed = parse(&bytes, true).unwrap();
            parsed.with_tree(|at, tree| {
                assert_eq!(tree.metadata.encoding.as_deref(), Some("UTF-16LE"));
                let child = &tree.nodes[tree.root(at.id).unwrap()];
                assert_eq!(child.name().unwrap().namespace.as_deref(), Some("urn:example"));
                assert!(matches!(tree.nodes[child.first.unwrap()].kind, Kind::Characters(doc::XML_CDATA, _)));
            });
        });
    }

    #[test]
    fn an_invalid_dom_result_recycles_temporary_nodes_and_attribute_children() {
        let source = parse(b"<incoming id='value'><child/></incoming>", true).unwrap();
        let Some(Node::Xml(root)) = source.select(doc::ROOT, None, None) else {
            panic!("missing source element");
        };
        let Some(Node::Xml(attribute)) = root.select(doc::ATTRIBUTE_NODE, Some("id"), None) else {
            panic!("missing source attribute");
        };
        assert!(attribute.select(doc::FIRST_CHILD, None, None).is_some());
        let target = parse(b"<original/>", true).unwrap();
        for _ in 0..2 {
            assert_eq!(
                source.transform_copy(&target, None, false, false),
                Err(doc::DOM_HIERARCHY_ERR)
            );
            target.with_tree(|at, tree| {
                let original = tree.root(at.id).unwrap();
                let name = tree.nodes[original].name().unwrap();
                assert_eq!(&*name.qualified, "original");
                assert_eq!(tree.free.len(), tree.nodes.len() - 2);
            });
        }
    }
}
