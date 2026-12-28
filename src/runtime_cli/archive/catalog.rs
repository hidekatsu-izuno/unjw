//! OASIS catalogs. All resource reads are issued by the guest's URL handlers.
//! The host parser only receives already-authorized content and identifiers.
use super::http::{GuestArray, char_array, string};
use crate::runtime_cli::http_io::GuestBytes;
use fastxml::{Parser, event::XmlEvent};
use unjw::wasm::archive_runtime::{self as abi, Import};
use url::Url;
use wasmtime::{Caller, ExternRef, Linker, Result, Rooted};

const XMLNS: &str = "urn:oasis:names:tc:entity:xmlns:xml:catalog";

#[derive(Default)]
struct Catalog {
    rules: Vec<Rule>,
    next: Vec<String>,
    resolve: Option<String>,
}

struct Rule {
    kind: i32,
    form: Form,
    key: String,
    value: String,
    public: bool,
}
#[derive(Clone, Copy)]
enum Form {
    Exact,
    Rewrite,
    Suffix,
    Delegate,
}

fn absolute(base: &str, value: &str) -> Option<String> {
    let url = Url::parse(value)
        .or_else(|_| Url::parse(base)?.join(value))
        .ok()?;
    // java.net.URL external form omits an empty file authority.
    let text = url.as_str();
    Some(if let Some(path) = text.strip_prefix("file:///") {
        format!("file:/{path}")
    } else {
        text.to_owned()
    })
}

fn public_id(value: &str) -> String {
    let Some(id) = value.strip_prefix("urn:publicid:") else {
        return value.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    };
    let mut out = id.replace('+', " ").replace(':', "//").replace(';', "::");
    for (escape, ch) in [
        ("%2B", "+"),
        ("%3A", ":"),
        ("%3B", ";"),
        ("%27", "'"),
        ("%3F", "?"),
        ("%23", "#"),
        ("%2F", "/"),
        ("%25", "%"),
    ] {
        out = out.replace(escape, ch);
    }
    out
}

impl Catalog {
    fn parse(bytes: &[u8], base: &str, prefer: bool) -> Option<Self> {
        let mut result = Self::default();
        if base.is_empty() {
            return Some(result);
        }
        let mut stack = Vec::<(String, bool, bool)>::new();
        let mut invalid = false;
        let mut root = false;
        Parser::from_reader(super::structured::xml_reader(bytes)?)
            .for_each_event(|event| {
                match event {
                    XmlEvent::StartElement {
                        name,
                        prefix,
                        attributes,
                        namespace_decls,
                        ..
                    } => {
                        let attr = |key: &str| {
                            attributes
                                .iter()
                                .find(|(k, _)| k.as_str() == key)
                                .map(|(_, v)| v.as_str())
                        };
                        let (parent, public, active) = stack
                            .last()
                            .map(|(b, p, a)| (b.as_str(), *p, *a))
                            .unwrap_or((base, prefer, true));
                        let base = if let Some(next) = attr("xml:base") {
                            absolute(parent, next).unwrap_or_else(|| {
                                invalid = true;
                                String::new()
                            })
                        } else {
                            parent.to_owned()
                        };
                        let public = match attr("prefer") {
                            Some("public") => true,
                            Some("system") => false,
                            None => public,
                            _ => {
                                invalid = true;
                                false
                            }
                        };
                        let namespace = namespace_decls
                            .iter()
                            .find(|n| n.prefix() == prefix.as_deref().unwrap_or_default())
                            .map(|n| n.uri());
                        let active = active && namespace.is_none_or(|n| n == XMLNS);
                        if stack.is_empty() {
                            invalid |=
                                root || name.as_ref() != "catalog" || namespace != Some(XMLNS);
                            root = true;
                            result.resolve = attr("resolve").map(str::to_owned);
                            invalid |= !matches!(
                                result.resolve.as_deref(),
                                None | Some("strict" | "ignore" | "continue")
                            );
                        }
                        stack.push((base.clone(), public, active));
                        if !active {
                            return Ok(());
                        }
                        let (kind, form, key, target) = match name.as_ref() {
                            "system" => (0, Form::Exact, "systemId", "uri"),
                            "public" => (1, Form::Exact, "publicId", "uri"),
                            "uri" => (2, Form::Exact, "name", "uri"),
                            "rewriteSystem" => {
                                (0, Form::Rewrite, "systemIdStartString", "rewritePrefix")
                            }
                            "rewriteURI" => (2, Form::Rewrite, "uriStartString", "rewritePrefix"),
                            "systemSuffix" => (0, Form::Suffix, "systemIdSuffix", "uri"),
                            "uriSuffix" => (2, Form::Suffix, "uriSuffix", "uri"),
                            "delegateSystem" => {
                                (0, Form::Delegate, "systemIdStartString", "catalog")
                            }
                            "delegatePublic" => {
                                (1, Form::Delegate, "publicIdStartString", "catalog")
                            }
                            "delegateURI" => (2, Form::Delegate, "uriStartString", "catalog"),
                            "nextCatalog" => {
                                if let Some(url) = attr("catalog").and_then(|v| absolute(&base, v))
                                {
                                    result.next.push(url);
                                } else {
                                    invalid = true;
                                }
                                return Ok(());
                            }
                            _ => return Ok(()),
                        };
                        if let (Some(key), Some(value)) =
                            (attr(key), attr(target).and_then(|v| absolute(&base, v)))
                        {
                            let key = if kind == 1 {
                                public_id(key)
                            } else {
                                key.replace(' ', "%20")
                            };
                            result.rules.push(Rule {
                                kind,
                                form,
                                key,
                                value,
                                public,
                            });
                        } else {
                            invalid = true;
                        }
                    }
                    XmlEvent::EndElement { .. } => {
                        invalid |= stack.pop().is_none();
                    }
                    _ => {}
                }
                Ok(())
            })
            .ok()?;
        (root && !invalid && stack.is_empty()).then_some(result)
    }

    fn lookup(&self, kind: i32, query: &str, has_system: bool) -> Option<String> {
        let mut rewrite: Option<&Rule> = None;
        let mut suffix: Option<&Rule> = None;
        for rule in &self.rules {
            if rule.kind != kind
                && !(kind == 1 && rule.kind == 2 && matches!(rule.form, Form::Exact))
            {
                continue;
            }
            if kind == 1 && has_system && !rule.public {
                continue;
            }
            match rule.form {
                Form::Exact if query == rule.key => return Some(rule.value.clone()),
                Form::Rewrite
                    if query.starts_with(&rule.key)
                        && query.len() > rule.key.len()
                        && rewrite.is_none_or(|r| r.key.len() < rule.key.len()) =>
                {
                    rewrite = Some(rule)
                }
                Form::Suffix
                    if query.ends_with(&rule.key)
                        && suffix.is_none_or(|r| r.key.len() < rule.key.len()) =>
                {
                    suffix = Some(rule)
                }
                _ => {}
            }
        }
        rewrite
            .map(|r| {
                // OpenJDK consumes the separator after a prefix without '/'.
                let mut tail = query[r.key.len()..].chars();
                if !r.key.ends_with('/') {
                    tail.next();
                }
                let slash = if r.value.ends_with('/') { "" } else { "/" };
                format!("{}{slash}{}", r.value, tail.as_str())
            })
            .or_else(|| suffix.map(|r| r.value.clone()))
    }

    fn delegate(&self, op: i32, id: &str, aux: &str) -> Option<String> {
        let public = public_id(if op == 1 { id } else { aux });
        let mut best: Option<&Rule> = None;
        for rule in &self.rules {
            if !matches!(rule.form, Form::Delegate) {
                continue;
            }
            let key = match (op, rule.kind) {
                (0 | 3 | 4, 0) | (2 | 3 | 4, 2) => id,
                (1, 1) => &public,
                (8, 1) if !aux.is_empty() => &public,
                (3, 1) if id.is_empty() || rule.public => &public,
                _ => continue,
            };
            if key.starts_with(&rule.key) && best.is_none_or(|prev| prev.key.len() < rule.key.len())
            {
                best = Some(rule);
            }
        }
        best.map(|rule| rule.value.clone())
    }

    fn query(&self, op: i32, id: &str, aux: &str) -> Option<String> {
        if op >= 10 {
            return self.delegate(op - 10, id, aux);
        }
        if op == 1 {
            return self.lookup(1, &public_id(id), false);
        }
        let normalized = id.trim().replace(' ', "%20");
        let id = normalized.as_str();
        match op {
            0 | 2 => self.lookup(op, id, false),
            3 | 4 => {
                let id = if op == 4 { id.split('#').next()? } else { id };
                if id.starts_with("urn:publicid:") {
                    return self.lookup(
                        1,
                        &public_id(if op == 3 && !aux.is_empty() { aux } else { id }),
                        false,
                    );
                }
                self.lookup(0, id, false)
                    .or_else(|| {
                        if op == 3 && !aux.is_empty() {
                            self.lookup(1, &public_id(aux), !id.is_empty())
                        } else {
                            None
                        }
                    })
                    .or_else(|| self.lookup(2, id, false))
            }
            5 => absolute(aux, id.split('#').next()?),
            6 => self.resolve.clone(),
            7 => self.next.get(id.parse::<usize>().ok()?).cloned(),
            // LSResourceResolver without a system ID still follows nextCatalog.
            8 if !aux.is_empty() => self.lookup(1, &public_id(aux), false),
            _ => None,
        }
    }
}

pub(super) fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::CatalogOpen.name(),
        |mut caller: Caller<'_, T>, input: GuestArray, base: GuestArray, prefer: i32| {
            let base = string(&mut caller, &base)?;
            let bytes = GuestBytes::new(&caller, &input, 0, input.len(&caller)? as i32)?;
            let catalog = bytes.with_range(&mut caller, 0, bytes.len(), |data| {
                Catalog::parse(data, &base, prefer != 0)
            })?;
            catalog.map(|v| ExternRef::new(&mut caller, v)).transpose()
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CatalogQuery.name(),
        |mut caller: Caller<'_, T>,
         handle: Rooted<ExternRef>,
         op: i32,
         input: GuestArray,
         aux: GuestArray| {
            let id = string(&mut caller, &input)?;
            let other = string(&mut caller, &aux)?;
            let catalog = crate::runtime_cli::archive::host_ref::<Catalog, _>(&caller, &handle, "expected an XML catalog")?;
            catalog
                .query(op, &id, &other)
                .map(|value| char_array(&mut caller, &input, value.encode_utf16()))
                .transpose()
        },
    )?;
    Ok(())
}
