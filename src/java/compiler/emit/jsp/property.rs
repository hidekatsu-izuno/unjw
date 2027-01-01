//! Resolve public bean accessors from the WAR, then emit only the methods
//! referenced by a page. Maps keep object values and dynamic keys.
use super::VerificationType as Type;
use super::functions::skip;
use super::*;

const OBJECT: &str = "java/lang/Object";
const STRING: &str = "java/lang/String";
const MAP: &str = "java/util/Map";
use crate::java::classfile::{ClassFile, INTERFACE, PRIVATE, PUBLIC, STATIC, SYNTHETIC};
use std::collections::{BTreeMap, BTreeSet};
pub(super) const READ: &str = "(Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;";
const WRITE: &str = "(Ljava/lang/Object;Ljava/lang/String;Ljava/lang/Object;)Ljava/lang/Object;";

pub(super) const NOT_FOUND: &str = "jakarta/el/PropertyNotFoundException";

pub(super) fn read(
    helpers: &mut Helpers<'_>,
    pool: &mut Pool,
    code: &mut Code,
    base: &Value,
    key: &str,
) -> Result<()> {
    base.emit_raw(pool, code, helpers)?;
    read_loaded(helpers, pool, code, base, key)
}

pub(super) fn read_loaded(
    helpers: &mut Helpers<'_>,
    pool: &mut Pool,
    code: &mut Code,
    base: &Value,
    key: &str,
) -> Result<()> {
    literal(pool, code, key)?;
    helpers.properties.read = true;
    helpers.properties.register(base, false, key);
    code.indexed(
        0xb8,
        pool.member(10, helpers.name, "readProperty", READ)?,
        2,
        1,
    )
}

pub(super) fn set(
    target: &Value,
    key: &Value,
    value: Option<&Value>,
    body: &[Part],
    pool: &mut Pool,
    code: &mut Code,
    helpers: &mut Helpers<'_>,
    locals: &[Type],
    max_locals: &mut u16,
) -> Result<()> {
    let base = u16::try_from(locals.len())?;
    *max_locals = (*max_locals).max(u16::try_from(locals.len() + 3)?);
    target.emit_raw(pool, code, helpers)?;
    code.local(0x3a, base, 1, 0)?;
    key.emit(pool, code, helpers)?;
    code.local(0x3a, base + 1, 1, 0)?;
    if let Some(value) = value {
        value.emit_raw(pool, code, helpers)?;
    } else if body.is_empty() {
        code.op(&[0x01], 0, 1)?;
    } else {
        let mut state = locals.to_vec();
        state.push(Type::Object(pool.class(OBJECT)?));
        state.push(Type::Object(pool.class(STRING)?));
        capture::trimmed(body, pool, code, helpers, &state, max_locals)?;
    }
    code.local(0x3a, base + 2, 1, 0)?;
    for offset in 0..3 {
        code.local(0x19, base + offset, 0, 1)?;
    }
    helpers.properties.write = true;
    helpers.properties.register_names(target, true, key);
    code.indexed(
        0xb8,
        pool.member(10, helpers.name, "writeProperty", WRITE)?,
        3,
        1,
    )?;
    code.op(&[0x57], 1, 0)
}

// JSP action values use EL coercion to the setter's formal type. In
// particular, null passed to a String setter becomes the empty string.
pub(super) fn set_jsp(
    id: &str,
    key: &str,
    value: &Value,
    pool: &mut Pool,
    code: &mut Code,
    h: &mut Helpers<'_>,
) -> Result<()> {
    h.lookup_identifier(pool, code, id, false)?;
    literal(pool, code, key)?;
    value.emit_raw(pool, code, h)?;
    h.properties.jsp_keys.insert((true, key.into()));
    code.indexed(
        0xb8,
        pool.member(10, h.name, "setJspProperty", WRITE)?,
        3,
        1,
    )?;
    code.op(&[0x57], 1, 0)
}

fn map_call(pool: &mut Pool, code: &mut Code, method: &str) -> Result<()> {
    code.op(&[0x2a], 0, 1)?;
    code.indexed(0xc0, pool.class(MAP)?, 1, 1)?;
    code.op(&[0x2b], 0, 1)?;
    if method == "put" {
        code.op(&[0x2c], 0, 1)?;
        interface(
            code,
            pool.member(
                11,
                MAP,
                method,
                "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            )?,
            3,
            1,
        )?;
    } else {
        interface(
            code,
            pool.member(11, MAP, method, "(Ljava/lang/Object;)Ljava/lang/Object;")?,
            2,
            1,
        )?;
    }
    code.op(&[0xb0], 1, 0)
}

fn helper(
    properties: &Properties,
    beans: Option<&Beans>,
    pool: &mut Pool,
    code: &mut Code,
    locals: &mut [Type],
    write: bool,
    mut jsp: Option<&mut Helpers<'_>>,
) -> Result<()> {
    locals[0] = Type::Object(pool.class(OBJECT)?);
    if write {
        locals[2] = locals[0];
    } else {
        code.op(&[0x2a], 0, 1)?;
        let mut missing = Code::default();
        missing.op(&[0x01], 0, 1)?;
        missing.op(&[0xb0], 1, 0)?;
        skip(code, 0xc7, locals, missing)?;
    }
    code.op(&[0x2a], 0, 1)?;
    code.indexed(0xc1, pool.class(MAP)?, 1, 1)?;
    let mut map = Code::default();
    if write {
        map.op(&[0x2c], 0, 1)?;
        let mut remove = Code::default();
        map_call(pool, &mut remove, "remove")?;
        skip(&mut map, 0xc7, locals, remove)?;
        map_call(pool, &mut map, "put")?;
    } else {
        map_call(pool, &mut map, "get")?;
    }
    skip(code, 0x99, locals, map)?;
    if !write {
        super::messages::read_entry(pool, code, locals)?;
    }

    // Dynamic names must not make every accessor in every dependency reachable.
    let mut keys: BTreeSet<_> = properties.keys.union(&properties.cookie_keys).collect();
    keys.extend(&properties.servlet_keys);
    if !properties.dynamic[write as usize].is_empty()
        && let Some(beans) = beans
    {
        for (entry, candidates) in &beans.accessors {
            if entry.0 == write
                && candidates
                    .iter()
                    .any(|a| properties.dynamic[write as usize].contains(&a.owner))
            {
                keys.insert(entry);
            }
        }
    }
    for entry @ (setter, key) in keys {
        if *setter != write {
            continue;
        }
        let builtin = if properties.cookies {
            cookie_accessor(write, key)
        } else {
            None
        };
        let candidates = beans
            .and_then(|beans| beans.accessors.get(entry))
            .into_iter()
            .flatten()
            .filter(|a| {
                properties.keys.contains(entry)
                    || properties.dynamic[write as usize].contains(&a.owner)
            });
        let mut named = Code::default();
        if properties.servlet && !write {
            for getter in servlet_properties::named(key) {
                if !properties.keys.contains(entry)
                    && !properties.servlet_owners.contains(getter.owner())
                {
                    continue;
                }
                let class = pool.class(getter.owner())?;
                named.op(&[0x2a], 0, 1)?;
                named.indexed(0xc1, class, 1, 1)?;
                let mut matched = Code::default();
                matched.op(&[0x2a], 0, 1)?;
                matched.indexed(0xc0, class, 1, 1)?;
                getter.invoke(pool, &mut matched)?;
                matched.op(&[0xb0], 1, 0)?;
                skip(&mut named, 0x99, locals, matched)?;
                named.op(&[0x00], 0, 0)?;
            }
        }
        if !write && properties.keys.contains(entry) {
            iteration::read_status(pool, &mut named, locals, Some(key))?;
        }
        let general = properties.keys.contains(entry);
        let zone = general.then(|| formatting_accessor(write, key)).flatten();
        let readonly = (general && !write)
            .then(|| {
                entry_accessor(key)
                    .or_else(|| error_accessor(key))
                    .or_else(|| dom_accessor(key))
                    .or_else(|| sql_accessor(key))
                    .or_else(|| throwable_accessor(key))
            })
            .flatten();
        for candidate in builtin
            .iter()
            .chain(zone.iter())
            .chain(readonly.iter())
            .chain(candidates)
        {
            named.op(&[0x2a], 0, 1)?;
            let class = pool.class(&candidate.owner)?;
            named.indexed(0xc1, class, 1, 1)?;
            let mut matched = Code::default();
            matched.op(&[0x2a], 0, 1)?;
            matched.indexed(0xc0, class, 1, 1)?;
            let primitive = primitive(&candidate.ty);
            let width = if matches!(candidate.ty.as_str(), "J" | "D") {
                2
            } else {
                1
            };
            if let Some(h) = jsp.as_deref_mut() {
                tag_function::Kind(candidate.ty.clone()).emit(
                    &Value::Saved(2),
                    pool,
                    &mut matched,
                    h,
                )?;
            } else if write {
                matched.op(&[0x2c], 0, 1)?;
                if let Some((wrapper, method)) = primitive {
                    matched.indexed(
                        0xb8,
                        pool.member(
                            10,
                            STRING,
                            "valueOf",
                            "(Ljava/lang/Object;)Ljava/lang/String;",
                        )?,
                        1,
                        1,
                    )?;
                    if candidate.ty == "C" {
                        // The first UTF-16 code unit, or NUL for empty text.
                        literal(pool, &mut matched, "\0")?;
                        matched.indexed(
                            0xb6,
                            pool.member(
                                10,
                                STRING,
                                "concat",
                                "(Ljava/lang/String;)Ljava/lang/String;",
                            )?,
                            2,
                            1,
                        )?;
                        matched.op(&[0x03], 0, 1)?;
                        matched.indexed(0xb6, pool.member(10, STRING, method, "(I)C")?, 2, 1)?;
                    } else {
                        matched.indexed(
                            0xb8,
                            pool.member(
                                10,
                                wrapper,
                                method,
                                &format!("(Ljava/lang/String;){}", candidate.ty),
                            )?,
                            1,
                            width,
                        )?;
                    }
                } else {
                    let ty = candidate
                        .ty
                        .strip_prefix('L')
                        .and_then(|s| s.strip_suffix(';'))
                        .unwrap_or(&candidate.ty);
                    matched.indexed(0xc0, pool.class(ty)?, 1, 1)?;
                }
            }
            if candidate.interface {
                let member =
                    pool.member(11, &candidate.owner, &candidate.name, &candidate.descriptor)?;
                interface(&mut matched, member, 1, width)?;
            } else {
                let member =
                    pool.member(10, &candidate.owner, &candidate.name, &candidate.descriptor)?;
                matched.indexed(
                    0xb6,
                    member,
                    if write { 1 + width } else { 1 },
                    if write { 0 } else { width },
                )?;
            }
            if write {
                matched.op(&[0x01], 0, 1)?;
            } else if let Some((wrapper, _)) = primitive {
                matched.indexed(
                    0xb8,
                    pool.member(
                        10,
                        wrapper,
                        "valueOf",
                        &format!("({})L{wrapper};", candidate.ty),
                    )?,
                    width,
                    1,
                )?;
            }
            matched.op(&[0xb0], 1, 0)?;
            skip(&mut named, 0x99, locals, matched)?;
            named.op(&[0x00], 0, 0)?;
        }
        // Test a literal property name once, then dispatch on the receiver.
        if named.position() != 0 {
            code.op(&[0x2b], 0, 1)?;
            literal(pool, code, key)?;
            code.indexed(
                0xb6,
                pool.member(10, STRING, "equals", "(Ljava/lang/Object;)Z")?,
                2,
                1,
            )?;
            skip(code, 0x99, locals, named)?;
        }
    }
    let err = if write { "java/lang/IllegalArgumentException" } else { NOT_FOUND };
    code.indexed(0xbb, pool.class(err)?, 0, 1)?;
    code.op(&[0x59, 0x2b], 1, 3)?;
    code.indexed(
        0xb7,
        pool.member(10, err, "<init>", "(Ljava/lang/String;)V")?,
        2,
        0,
    )?;
    code.op(&[0xbf], 1, 0)
}

fn primitive(ty: &str) -> Option<(&'static str, &'static str)> {
    Some(match ty {
        "Z" => ("java/lang/Boolean", "parseBoolean"),
        "I" => ("java/lang/Integer", "parseInt"),
        "B" => ("java/lang/Byte", "parseByte"),
        "S" => ("java/lang/Short", "parseShort"),
        "F" => ("java/lang/Float", "parseFloat"),
        "C" => ("java/lang/Character", "charAt"),
        "J" => ("java/lang/Long", "parseLong"),
        "D" => ("java/lang/Double", "parseDouble"),
        _ => return None,
    })
}

struct Accessor {
    interface: bool,
    owner: String,
    name: String,
    descriptor: String,
    ty: String,
}

fn error_accessor(key: &str) -> Option<Accessor> {
    let (suffix, ty) = match key {
        "throwable" => ("Throwable", "Ljava/lang/Throwable;"),
        "statusCode" => ("StatusCode", "I"),
        "method" => ("Method", "Ljava/lang/String;"),
        "requestURI" => ("RequestURI", "Ljava/lang/String;"),
        "servletName" => ("ServletName", "Ljava/lang/String;"),
        "queryString" => ("QueryString", "Ljava/lang/String;"),
        _ => return None,
    };
    Some(Accessor::bean(
        "jakarta/servlet/jsp/ErrorData",
        "get",
        suffix,
        ty,
    ))
}

fn throwable_accessor(key: &str) -> Option<Accessor> {
    let (suffix, ty) = match key {
        "cause" => ("Cause", "Ljava/lang/Throwable;"),
        "message" => ("Message", "Ljava/lang/String;"),
        "localizedMessage" => ("LocalizedMessage", "Ljava/lang/String;"),
        "suppressed" => ("Suppressed", "[Ljava/lang/Throwable;"),
        "stackTrace" => ("StackTrace", "[Ljava/lang/StackTraceElement;"),
        _ => return None,
    };
    Some(Accessor::bean("java/lang/Throwable", "get", suffix, ty))
}

fn entry_accessor(key: &str) -> Option<Accessor> {
    let suffix = match key {
        "key" => "Key",
        "value" => "Value",
        _ => return None,
    };
    Some(Accessor {
        interface: true,
        ..Accessor::bean("java/util/Map$Entry", "get", suffix, "Ljava/lang/Object;")
    })
}

fn sql_accessor(key: &str) -> Option<Accessor> {
    let (prefix, suffix, ty) = match key {
        "rows" => ("get", "Rows", "[Ljava/util/SortedMap;"),
        "rowsByIndex" => ("get", "RowsByIndex", "[[Ljava/lang/Object;"),
        "columnNames" => ("get", "ColumnNames", "[Ljava/lang/String;"),
        "rowCount" => ("get", "RowCount", "I"),
        "limitedByMaxRows" => ("is", "LimitedByMaxRows", "Z"),
        _ => return None,
    };
    Some(Accessor {
        interface: true,
        ..Accessor::bean("jakarta/servlet/jsp/jstl/sql/Result", prefix, suffix, ty)
    })
}

fn dom_accessor(key: &str) -> Option<Accessor> {
    let node = "org/w3c/dom/Node";
    let (owner, ty) = match key {
        "nodeName" | "localName" | "namespaceURI" | "prefix" | "nodeValue" | "textContent" => {
            (node, "Ljava/lang/String;")
        }
        "nodeType" => (node, "S"),
        "firstChild" | "lastChild" | "previousSibling" | "nextSibling" | "parentNode" => {
            (node, "Lorg/w3c/dom/Node;")
        }
        "childNodes" => (node, "Lorg/w3c/dom/NodeList;"),
        "attributes" => (node, "Lorg/w3c/dom/NamedNodeMap;"),
        "tagName" => ("org/w3c/dom/Element", "Ljava/lang/String;"),
        "documentElement" => ("org/w3c/dom/Document", "Lorg/w3c/dom/Element;"),
        "length" => ("org/w3c/dom/NodeList", "I"),
        _ => return None,
    };
    let mut suffix = key.to_owned();
    suffix[..1].make_ascii_uppercase();
    Some(Accessor {
        interface: true,
        ..Accessor::bean(owner, "get", &suffix, ty)
    })
}

fn formatting_accessor(write: bool, key: &str) -> Option<Accessor> {
    if !write {
        if matches!(key, "locale" | "resourceBundle") {
            let (suffix, ty) = if key == "locale" {
                ("Locale", "Ljava/util/Locale;")
            } else {
                ("ResourceBundle", "Ljava/util/ResourceBundle;")
            };
            return Some(Accessor::bean(
                super::messages::CONTEXT_CLASS,
                "get",
                suffix,
                ty,
            ));
        }
        let getter = match key {
            "language" => Some("Language"),
            "country" => Some("Country"),
            "variant" => Some("Variant"),
            "script" => Some("Script"),
            _ => None,
        };
        if let Some(suffix) = getter {
            return Some(Accessor::bean(
                "java/util/Locale",
                "get",
                suffix,
                "Ljava/lang/String;",
            ));
        }
    }
    if key == "time" {
        return Some(Accessor::bean(
            "java/util/Date",
            if write { "set" } else { "get" },
            "Time",
            "J",
        ));
    }
    let (suffix, ty) = match key {
        "ID" => ("ID", "Ljava/lang/String;"),
        "rawOffset" => ("RawOffset", "I"),
        "DSTSavings" if !write => ("DSTSavings", "I"),
        _ => return None,
    };
    Some(Accessor::bean(
        formatting::ZONE,
        if write { "set" } else { "get" },
        suffix,
        ty,
    ))
}

// Keep computed cookie keys and fixed property access on the same list.
const COOKIE_PROPERTIES: &[(&str, &str, &str)] = &[
    ("name", "Name", "Ljava/lang/String;"),
    ("value", "Value", "Ljava/lang/String;"),
    ("comment", "Comment", "Ljava/lang/String;"),
    ("domain", "Domain", "Ljava/lang/String;"),
    ("path", "Path", "Ljava/lang/String;"),
    ("maxAge", "MaxAge", "I"),
    ("version", "Version", "I"),
    ("secure", "Secure", "Z"),
    ("httpOnly", "HttpOnly", "Z"),
    ("attributes", "Attributes", "Ljava/util/Map;"),
];

fn cookie_accessor(write: bool, key: &str) -> Option<Accessor> {
    if write && matches!(key, "name" | "attributes") {
        return None;
    }
    let &(_, suffix, ty) = COOKIE_PROPERTIES.iter().find(|(name, _, _)| *name == key)?;
    let prefix = if write {
        "set"
    } else if key == "httpOnly" {
        "is"
    } else {
        "get"
    };
    Some(Accessor::bean(cookies::COOKIE, prefix, suffix, ty))
}

impl Accessor {
    fn bean(owner: &str, prefix: &str, suffix: &str, ty: &str) -> Self {
        Self {
            interface: false,
            owner: owner.into(),
            name: format!("{prefix}{suffix}"),
            descriptor: if prefix == "set" {
                format!("({ty})V")
            } else {
                format!("(){ty}")
            },
            ty: ty.into(),
        }
    }
}

#[derive(Default)]
pub(crate) struct Beans {
    accessors: BTreeMap<(bool, String), Vec<Accessor>>,
    parents: BTreeMap<String, String>,
    origins: origins::Origins,
}

impl Beans {
    pub(crate) fn finish_fields(&mut self) {
        self.origins.finish_fields();
    }

    pub(crate) fn setter(&self, owner: &str, key: &str) -> Result<(&str, &str)> {
        if let Some(candidates) = self.accessors.get(&(true, key.to_owned())) {
            for ty in self.hierarchy(owner)? {
                if let Some(method) = candidates.iter().find(|m| m.owner == ty) {
                    return Ok((&method.name, &method.ty));
                }
            }
        }
        anyhow::bail!("no unambiguous public JSP setter for {owner}.{key}")
    }

    fn hierarchy<'a>(&'a self, owner: &'a str) -> Result<Vec<&'a str>> {
        let mut hierarchy = vec![owner];
        while let Some(parent) = self.parents.get(*hierarchy.last().unwrap()) {
            anyhow::ensure!(
                !hierarchy.contains(&parent.as_str()),
                "cyclic JSP bean hierarchy"
            );
            hierarchy.push(parent);
        }
        Ok(hierarchy)
    }

    fn receiver_types(
        &self,
        owners: BTreeSet<String>,
        keys: &[String],
    ) -> Result<BTreeSet<String>> {
        let mut next = BTreeSet::new();
        let mut add = |getter: &Accessor| {
            if let Some(declared) = getter
                .ty
                .strip_prefix('L')
                .and_then(|t| t.strip_suffix(';'))
            {
                next.insert(declared.to_owned());
                self.origins.getter(getter, &mut next);
            }
        };
        if keys.is_empty() {
            // A computed intermediate key can select any readable property
            // of these types. Scan once per step, not once per path.
            let mut hierarchy = BTreeSet::new();
            for owner in &owners {
                hierarchy.extend(self.hierarchy(owner)?);
            }
            if !hierarchy.is_empty() {
                for ((setter, _), accessors) in &self.accessors {
                    if !setter {
                        for getter in accessors {
                            if hierarchy.contains(getter.owner.as_str()) {
                                add(getter);
                            }
                        }
                    }
                }
            }
        } else {
            for key in keys {
                let Some(accessors) = self.accessors.get(&(false, key.clone())) else {
                    continue;
                };
                for owner in &owners {
                    if let Some(getter) = self
                        .hierarchy(owner)?
                        .into_iter()
                        .find_map(|ty| accessors.iter().find(|a| a.owner == ty))
                    {
                        add(getter);
                    }
                }
            }
        }
        Ok(next)
    }

    pub(crate) fn add(
        &mut self,
        class: ClassFile,
        attributes: bool,
        classes: &std::collections::HashSet<String>,
    ) {
        self.origins.collect(&class, attributes, classes);
        if class.access & (PUBLIC | INTERFACE) != PUBLIC {
            return;
        }
        if let Some(parent) = class.super_class.as_ref()
            && parent != "java/lang/Object"
        {
            self.parents.insert(class.name.clone(), parent.clone());
        }
        let mut methods = BTreeMap::<(bool, String), Vec<Accessor>>::new();
        for method in &class.methods {
            if method.access & (PUBLIC | STATIC | SYNTHETIC) != PUBLIC {
                continue;
            }
            let descriptor = method.descriptor.as_str();
            let (setter, suffix, ty) = if let Some(name) = method.name.strip_prefix("get")
                && let Some(ty) = descriptor.strip_prefix("()")
            {
                (false, name, ty)
            } else if let Some(name) = method.name.strip_prefix("is")
                && descriptor == "()Z"
            {
                (false, name, "Z")
            } else if let Some(name) = method.name.strip_prefix("set")
                && let Some(ty) = descriptor
                    .strip_prefix('(')
                    .and_then(|s| s.strip_suffix(")V"))
            {
                (true, name, ty)
            } else {
                continue;
            };
            let Some(first) = suffix.chars().next() else {
                continue;
            };
            let element = ty.trim_start_matches('[');
            if primitive(element).is_none()
                && !(element.starts_with('L')
                    && element.ends_with(';')
                    && !element[..element.len() - 1].contains(';'))
            {
                continue;
            }
            let mut chars = suffix.chars();
            chars.next();
            let key = if chars.clone().next().is_some_and(char::is_uppercase) {
                suffix.to_owned()
            } else {
                format!("{}{}", first.to_lowercase(), chars.as_str())
            };
            methods.entry((setter, key)).or_default().push(Accessor {
                interface: false,
                owner: class.name.clone(),
                name: method.name.clone(),
                ty: ty.into(),
                descriptor: method.descriptor.clone(),
            });
        }
        // Prefer isX for boolean properties. Resolve overloaded setters only
        // when their parameter type agrees with an unambiguous getter.
        for ((setter, _), list) in &mut methods {
            if !setter && list.iter().any(|a| a.name.starts_with("is")) {
                list.retain(|a| a.name.starts_with("is"));
            }
        }
        let reads: BTreeMap<_, _> = methods
            .iter()
            .filter(|((setter, _), list)| !setter && list.len() == 1)
            .map(|((_, key), list)| (key.clone(), list[0].ty.clone()))
            .collect();
        for ((setter, key), mut list) in methods {
            if setter && list.len() > 1 {
                list.retain(|a| reads.get(&key) == Some(&a.ty));
            }
            if list.len() == 1 {
                self.accessors
                    .entry((setter, key))
                    .or_default()
                    .append(&mut list);
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Properties {
    dynamic: [BTreeSet<String>; 2],
    receivers: receivers::Receivers,
    bindings: BTreeMap<String, String>,
    pub read: bool,
    pub write: bool,
    pub cookies: bool,
    pub servlet: bool,
    keys: BTreeSet<(bool, String)>,
    jsp_keys: BTreeSet<(bool, String)>,
    cookie_keys: BTreeSet<(bool, String)>,
    pub(super) aliases: servlet_properties::Aliases,
    servlet_keys: BTreeSet<(bool, String)>,
    servlet_owners: BTreeSet<&'static str>,
}

// Keep the typed index path if even one possible key is a number or
// unknown. Visiting the AST must never evaluate the condition or the key.
pub(super) fn property_names<'a>(key: &'a Value, names: &mut Vec<&'a str>) -> bool {
    match key {
        Value::Literal(name)
            if name.starts_with(|c: char| c.is_alphabetic() || matches!(c, '_' | '$')) =>
        {
            names.push(name);
            true
        }
        Value::Select(_, yes, no) => property_names(yes, names) && property_names(no, names),
        Value::Sequence(values) => values.last().is_some_and(|v| property_names(v, names)),
        Value::Assign(_, value) => property_names(value, names),
        _ => false,
    }
}

pub(super) fn indexed_read(
    helpers: &mut Helpers<'_>,
    pool: &mut Pool,
    code: &mut Code,
    base: &Value,
    key: &Value,
) -> Result<bool> {
    match helpers.properties.register_names(base, false, key) {
        Names::Unknown => return Ok(false),
        Names::Dynamic => {
            helpers.properties.read = true;
            helpers.call(pool, code, "readBeanIndex", super::index::READ, 2)?;
            return Ok(true);
        }
        Names::Fixed => helpers.properties.read = true,
    }
    code.indexed(0xc0, pool.class(STRING)?, 1, 1)?;
    code.indexed(
        0xb8,
        pool.member(10, helpers.name, "readProperty", READ)?,
        2,
        1,
    )?;
    Ok(true)
}

pub(super) enum Names {
    Fixed,
    Dynamic,
    Unknown,
}

impl Properties {
    pub(super) fn register_names(&mut self, base: &Value, write: bool, key: &Value) -> Names {
        let mut names = Vec::new();
        if !property_names(key, &mut names) {
            let mut known = false;
            if !write {
                for owner in self.aliases.receivers(base) {
                    known = true;
                    self.servlet = true;
                    if self.servlet_owners.insert(owner) {
                        self.servlet_keys.extend(
                            servlet_properties::keys(owner).map(|name| (false, name.into())),
                        );
                    }
                }
            }
            if matches!(base, Value::Cookie(_)) {
                self.cookie_keys.extend(
                    COOKIE_PROPERTIES
                        .iter()
                        .map(|(name, _, _)| (write, (*name).into())),
                );
            } else if !self.receivers.register(base, write) && !known {
                return Names::Unknown;
            }
            return Names::Dynamic;
        }
        for name in names {
            self.register(base, write, name);
        }
        Names::Fixed
    }

    pub(super) fn register(&mut self, base: &Value, write: bool, key: &str) {
        // The implicit cookie object has a known receiver. Do not link
        // unrelated application accessors with common names like getValue.
        let keys = if matches!(base, Value::Cookie(_)) {
            &mut self.cookie_keys
        } else {
            &mut self.keys
        };
        keys.insert((write, key.into()));
    }

    pub(super) fn needs_beans(&self) -> bool {
        !self.keys.is_empty()
            || !self.jsp_keys.is_empty()
            || !self.bindings.is_empty()
            || !self.receivers.is_empty()
    }

    pub(super) fn emit(
        mut self,
        pool: &mut Pool,
        beans: Option<&Beans>,
        helpers: &mut Helpers<'_>,
    ) -> Result<()> {
        if let Some(beans) = beans {
            self.receivers.resolve(beans, &mut self.dynamic)?;
        }
        let jsp = Properties {
            keys: std::mem::take(&mut self.jsp_keys),
            ..Default::default()
        };
        for (enabled, write, name, desc, action) in [
            (!jsp.keys.is_empty(), true, "setJspProperty", WRITE, true),
            (self.read, false, "readProperty", READ, false),
            (self.write, true, "writeProperty", WRITE, false),
        ] {
            if !enabled {
                continue;
            }
            let mut code = Code::default();
            let mut locals = vec![Type::Object(pool.class(STRING)?); if write { 3 } else { 2 }];
            helper(
                if action { &jsp } else { &self },
                beans,
                pool,
                &mut code,
                &mut locals,
                write,
                action.then_some(&mut *helpers),
            )?;
            helpers.methods.push(Member {
                name: name.into(),
                descriptor: desc.into(),
                access: PRIVATE | STATIC,
                body: Some(code.body(locals.len() as u16, vec![], vec![])?),
                annotations: Default::default(),
                exceptions: vec![],
                parameters: vec![],
                signature: None,
            });
        }
        Ok(())
    }
}

mod bean;
mod origins;
mod receivers;
pub(super) use bean::{emit_parameters, lookup_bean, parameter, parameters, use_bean};
