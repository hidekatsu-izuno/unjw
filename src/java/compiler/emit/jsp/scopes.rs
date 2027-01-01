//! Only pages with computed keys need an indexed array of page values. The other scopes retain the
//! container's attribute semantics, including binding and removal callbacks.
use super::*;
use crate::java::classfile::{PRIVATE, STATIC};
use anyhow::ensure;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Scope {
    Page,
    Request,
    Session,
    Application,
}

// Candidates for scoped reads and writes. A computed name can match
// any name in the same scope, including another computed name. An
// unqualified EL assignment may update any of the existing scopes.
#[derive(Default)]
pub(super) struct Bindings<T> {
    named: std::collections::BTreeMap<String, Vec<(Option<Scope>, T)>>,
    computed: Vec<(Option<Scope>, T)>,
}

impl<T: Copy + PartialEq> Bindings<T> {
    pub(super) fn insert(&mut self, name: Option<&str>, scope: Option<Scope>, value: T) {
        let entries = match name {
            Some(name) => self.named.entry(name.to_owned()).or_default(),
            None => &mut self.computed,
        };
        if !entries.contains(&(scope, value)) {
            entries.push((scope, value));
        }
    }

    pub(super) fn candidates(
        &self,
        name: Option<&str>,
        scope: Option<Scope>,
    ) -> impl Iterator<Item = T> + '_ {
        use std::ops::Bound::{Included, Unbounded};
        let bound = name.map_or(Unbounded, Included);
        self.named
            .range::<str, _>((bound, bound))
            .flat_map(|(_, entries)| entries)
            .chain(&self.computed)
            .filter_map(move |&(s, v)| (scope.is_none() || s.is_none() || scope == s).then_some(v))
    }
}

pub(super) fn attribute_key(value: &Value) -> Option<(Option<&str>, Scope)> {
    let (key, scope) = match value {
        Value::PageAttribute(key) => (key, Scope::Page),
        Value::Attribute(key) => (key, Scope::Request),
        Value::SessionAttribute(key) => (key, Scope::Session),
        Value::ApplicationAttribute(key) => (key, Scope::Application),
        _ => return None,
    };
    let name = match key.as_ref() {
        Value::Literal(name) => Some(name.as_str()),
        _ => None,
    };
    Some((name, scope))
}

pub(super) const SESSION: &str = "jakarta/servlet/http/HttpSession";
const GET: &str = "(Ljava/lang/String;)Ljava/lang/Object;";
const FIND: &str = "(Ljava/lang/Object;Ljakarta/servlet/http/HttpServletRequest;Ljava/lang/String;)Ljava/lang/Object;";

pub(super) fn receiver(pool: &mut Pool, code: &mut Code, scope: Scope) -> Result<&'static str> {
    code.op(&[0x2b], 0, 1)?;
    let (owner, getter, descriptor) = match scope {
        Scope::Page => unreachable!(),
        Scope::Request => return Ok(REQ),
        Scope::Session => (
            SESSION,
            "getSession",
            "()Ljakarta/servlet/http/HttpSession;",
        ),
        Scope::Application => (
            CONTEXT,
            "getServletContext",
            "()Ljakarta/servlet/ServletContext;",
        ),
    };
    interface(code, pool.member(11, REQ, getter, descriptor)?, 1, 1)?;
    Ok(owner)
}

impl Helpers<'_> {
    pub(super) fn allocate_slots(
        &mut self,
        parts: &[Part],
        dynamic: bool,
        pool: &mut Pool,
        code: &mut Code,
        locals: &mut Vec<VerificationType>,
    ) -> Result<()> {
        let first = u16::try_from(locals.len())?;
        self.collect_slots(parts, if dynamic { 0 } else { first })?;
        if dynamic && !self.slots.is_empty() {
            self.page_array = Some(first);
            code.indexed(0x13, pool.integer(i32::try_from(self.slots.len())?)?, 0, 1)?;
            code.indexed(0xbd, pool.class("java/lang/Object")?, 1, 1)?;
            code.local(0x3a, first, 1, 0)?;
            locals.push(VerificationType::Object(pool.class(PAGE_ARRAY)?));
            self.methods.push(page_finder(pool, &self.slots)?);
        } else {
            for _ in &self.slots {
                let slot = u16::try_from(locals.len())?;
                locals.push(VerificationType::Object(pool.class("java/lang/Object")?));
                code.op(&[0x01], 0, 1)?;
                code.local(0x3a, slot, 1, 0)?;
            }
        }
        Ok(())
    }

    fn collect_slots(&mut self, parts: &[Part], first: u16) -> Result<()> {
        for part in parts {
            if let Part::Element(element) = part {
                for attr in &element.attrs {
                    self.collect_slots(&attr.body, first)?;
                }
                if let Some(body) = &element.body {
                    self.collect_slots(body, first)?;
                }
            }
            if let Part::Dispatch { params, .. } = part {
                for (_, value) in params {
                    if let ActionValue::Body(body) = value {
                        self.collect_slots(body, first)?;
                    }
                }
            }
            if let Part::Dispatch {
                page: ActionValue::Body(body),
                ..
            }
            | Part::SetPropertyBody(_, _, body)
            | Part::Transaction(_, _, body)
            | Part::SqlUpdate(_, body)
            | Part::SqlParam(_, body)
            | Part::XmlTransform(_, body)
            | Part::XmlParam(_, _, body)
            | Part::XmlParse(_, body)
            | Part::Bundle(_, _, body)
            | Part::Message(_, _, _, body)
            | Part::MessageParam(_, body)
            | Part::FormatSpec(_, body)
            | Part::TimeZone(_, body)
            | Part::Capture { body, .. }
            | Part::Catch(_, body)
            | Part::Property { body, .. }
            | Part::Loop(_, body)
            | Part::Url(_, body)
            | Part::Param { body, .. } = part
            {
                self.collect_slots(body, first)?;
            }
            if let Part::XmlParse(spec, _) = part {
                for (key, scope) in spec.var.iter().chain(&spec.dom) {
                    if *scope == Scope::Page && !self.slots.contains_key(key) {
                        let slot = u16::try_from(usize::from(first) + self.slots.len())?;
                        self.slots.insert(key.clone(), slot);
                    }
                }
            }
            let key = match part {
                Part::SetBundle(_, key, Scope::Page)
                | Part::Message(_, _, Some((key, Scope::Page)), _) => Some(key),
                Part::SqlUpdate(spec, _) => spec
                    .var
                    .as_ref()
                    .and_then(|(key, scope)| (*scope == Scope::Page).then_some(key)),
                Part::XmlTransform(spec, _) => spec
                    .var
                    .as_ref()
                    .and_then(|(key, scope)| (*scope == Scope::Page).then_some(key)),
                Part::FormatSpec(spec, _) => spec
                    .var
                    .as_ref()
                    .and_then(|(key, scope)| (*scope == Scope::Page).then_some(key)),
                Part::Url(url, _) => url.var.as_ref().and_then(|(key, scope)| {
                    matches!(scope, None | Some(Scope::Page)).then_some(key)
                }),
                Part::Loop(spec, _) => spec.var.as_ref(),
                Part::Catch(var, _) => var.as_ref(),
                Part::SetLocale {
                    key,
                    scope: Scope::Page,
                    ..
                } => Some(key),
                Part::Capture {
                    target: Capture::Set(key, None | Some(Scope::Page)),
                    ..
                }
                | Part::Variable {
                    key,
                    scope: None | Some(Scope::Page),
                    value: Some(_),
                } => Some(key),
                _ => None,
            };
            let status = match part {
                Part::Loop(spec, _) => spec.status.as_ref(),
                _ => None,
            };
            for key in key.into_iter().chain(status) {
                if self.slots.contains_key(key) {
                    continue;
                }
                let slot = u16::try_from(usize::from(first) + self.slots.len())?;
                self.slots.insert(key.clone(), slot);
            }
            if let Part::Choose {
                branches,
                otherwise,
            } = part
            {
                for (_, _, body) in branches {
                    self.collect_slots(body, first)?;
                }
                if let Some((_, body)) = otherwise {
                    self.collect_slots(body, first)?;
                }
            }
        }
        Ok(())
    }

    fn load_page_array(&mut self, pool: &mut Pool, code: &mut Code, array: u16) -> Result<()> {
        self.load_input(code, array, false)?;
        // Conditional expression helpers capture reference locals as Object.
        if self.captures.is_some() {
            code.indexed(0xc0, pool.class(PAGE_ARRAY)?, 1, 1)?;
        }
        Ok(())
    }

    pub(super) fn store_page(&self, pool: &mut Pool, code: &mut Code, key: &str) -> Result<()> {
        if let Some(slot) = self.page_map {
            return page_map::store(pool, code, slot, key);
        }
        let slot = self.slots[key];
        if let Some(array) = self.page_array {
            code.local(0x19, array, 0, 1)?;
            code.op(&[0x5f], 2, 2)?;
            code.indexed(0x13, pool.integer(slot.into())?, 0, 1)?;
            code.op(&[0x5f], 2, 2)?;
            code.op(&[0x53], 3, 0)
        } else {
            code.local(0x3a, slot, 1, 0)
        }
    }

    pub(super) fn page_attribute(
        &mut self,
        pool: &mut Pool,
        code: &mut Code,
        key: &Value,
    ) -> Result<()> {
        if self.page_map.is_some() {
            self.load_page_map(pool, code)?;
            key.emit(pool, code, self)?;
            return page_map::get(pool, code);
        }
        if let Value::Literal(name) = key {
            return self.page_value(pool, code, name);
        }
        if let Some(array) = self.page_array {
            self.load_page_array(pool, code, array)?;
            key.emit(pool, code, self)?;
            code.indexed(
                0xb8,
                pool.member(10, self.name, "pageAttribute", PAGE_GET)?,
                2,
                1,
            )
        } else {
            // Even a page without any bindings evaluates the key exactly once.
            key.emit_raw(pool, code, self)?;
            code.op(&[0x57, 0x01], 1, 1)
        }
    }

    pub(super) fn page_value(&mut self, pool: &mut Pool, code: &mut Code, key: &str) -> Result<()> {
        self.observe_status(key);
        if self.page_map.is_some() {
            self.load_page_map(pool, code)?;
            literal(pool, code, key)?;
            return page_map::get(pool, code);
        }
        let Some(&slot) = self.slots.get(key) else {
            return code.op(&[0x01], 0, 1);
        };
        if let Some(array) = self.page_array {
            self.load_page_array(pool, code, array)?;
            code.indexed(0x13, pool.integer(slot.into())?, 0, 1)?;
            code.op(&[0x32], 2, 1)
        } else {
            self.load_input(code, slot, false)
        }
    }

    pub(super) fn session_value(
        &mut self,
        pool: &mut Pool,
        code: &mut Code,
        key: &Value,
    ) -> Result<()> {
        if !self.session {
            return code.op(&[0x01], 0, 1);
        }
        let owner = receiver(pool, code, Scope::Session)?;
        key.emit(pool, code, self)?;
        interface(code, pool.member(11, owner, "getAttribute", GET)?, 2, 1)
    }

    pub(super) fn deferred_context(&mut self, pool: &mut Pool, code: &mut Code) -> Result<()> {
        self.load_input(code, self.page_map.expect("deferred loop context") + 2, false)?;
        code.indexed(0xc0, pool.class("jakarta/servlet/jsp/PageContext")?, 1, 1)
    }

    pub(super) fn lookup(&mut self, pool: &mut Pool, code: &mut Code, key: &str) -> Result<()> {
        self.lookup_identifier(pool, code, key, self.strict_el)
    }

    pub(super) fn lookup_identifier(
        &mut self,
        pool: &mut Pool,
        code: &mut Code,
        key: &str,
        strict: bool,
    ) -> Result<()> {
        if self.deferred_names.contains(key) {
            self.deferred_context(pool, code)?;
            literal(pool, code, key)?;
            return code.indexed(
                0xb8,
                pool.member(10, iteration::DEFERRED, if strict { "require" } else { "lookup" }, "(Ljakarta/servlet/jsp/PageContext;Ljava/lang/String;)Ljava/lang/Object;")?,
                2,
                1,
            );
        }
        let name = if strict { "requireAttribute" } else { "findAttribute" };
        if !self.methods.iter().any(|method| method.name == name) {
            self.methods.push(finder(pool, self.session, name, strict)?);
        }
        self.page_value(pool, code, key)?;
        code.op(&[0x2b], 0, 1)?;
        literal(pool, code, key)?;
        code.indexed(
            0xb8,
            pool.member(10, self.name, name, FIND)?,
            3,
            1,
        )
    }

    pub(super) fn variable(
        &mut self,
        pool: &mut Pool,
        code: &mut Code,
        locals: &[VerificationType],
        key: &str,
        scope: Option<Scope>,
        value: Option<&Value>,
    ) -> Result<()> {
        if let Some(value) = value {
            self.properties
                .remember(Some(key), Some(scope.unwrap_or(Scope::Page)), value);
        }
        if let Some(target) = scope
            && target != Scope::Page
        {
            ensure!(
                self.session || target != Scope::Session,
                "session attribute on a sessionless JSP"
            );
            return self.store(pool, code, target, key, value);
        }
        let mut done = None;
        if self.page_map.is_some() || self.slots.contains_key(key) {
            if let Some(value) = value {
                value.emit_raw(pool, code, self)?;
            } else {
                code.op(&[0x01], 0, 1)?;
            }
            self.store_page(pool, code, key)?;
            if matches!(
                value,
                Some(Value::Boolean(_) | Value::Literal(_) | Value::Saved(_))
            ) {
                return Ok(());
            }
            if scope.is_none() && value.is_some() {
                // A null with no explicit scope removes every binding.
                self.page_value(pool, code, key)?;
                code.op(&[0xc6, 0, 8], 1, 0)?;
                done = Some(jump(code)?);
                frame(code, locals);
            }
        }
        if scope.is_none() {
            for target in [Scope::Request, Scope::Session, Scope::Application] {
                if self.session || target != Scope::Session {
                    self.store(pool, code, target, key, None)?;
                }
            }
        }
        if let Some(done) = done {
            code.patch_jump(done, done + 1, code.position())?;
            frame(code, locals);
            code.op(&[0x00], 0, 0)?;
        }
        Ok(())
    }

    fn store(
        &mut self,
        pool: &mut Pool,
        code: &mut Code,
        target: Scope,
        key: &str,
        value: Option<&Value>,
    ) -> Result<()> {
        let owner = receiver(pool, code, target)?;
        literal(pool, code, key)?;
        if let Some(value) = value {
            value.emit_raw(pool, code, self)?;
            interface(
                code,
                pool.member(
                    11,
                    owner,
                    "setAttribute",
                    "(Ljava/lang/String;Ljava/lang/Object;)V",
                )?,
                3,
                0,
            )
        } else {
            interface(
                code,
                pool.member(11, owner, "removeAttribute", "(Ljava/lang/String;)V")?,
                2,
                0,
            )
        }
    }
}

// Only query the next scope after a miss. Local 1 is the request here too.
fn finder(pool: &mut Pool, session: bool, name: &str, strict: bool) -> Result<Member> {
    let mut code = Code::default();
    let locals = ["java/lang/Object", REQ, "java/lang/String"]
        .map(|name| pool.class(name).map(VerificationType::Object))
        .into_iter()
        .collect::<Result<Vec<_>>>()?;
    for scope in [Scope::Request, Scope::Session, Scope::Application] {
        if scope == Scope::Session && !session {
            continue;
        }
        code.op(&[0x2a], 0, 1)?;
        code.op(&[0xc6, 0, 5], 1, 0)?;
        code.op(&[0x2a], 0, 1)?;
        code.op(&[0xb0], 1, 0)?;
        frame(&mut code, &locals);
        let owner = receiver(pool, &mut code, scope)?;
        code.op(&[0x2c], 0, 1)?;
        interface(
            &mut code,
            pool.member(11, owner, "getAttribute", GET)?,
            2,
            1,
        )?;
        code.op(&[0x4b], 1, 0)?;
    }
    code.op(&[0x2a], 0, 1)?;
    if strict {
        // Only a miss in every scope is an unknown identifier. A property
        // read from an existing object may legitimately produce null.
        code.op(&[0xc6, 0, 5], 1, 0)?;
        code.op(&[0x2a], 0, 1)?;
        code.op(&[0xb0], 1, 0)?;
        frame(&mut code, &locals);
        let err = property::NOT_FOUND;
        code.indexed(0xbb, pool.class(err)?, 0, 1)?;
        code.op(&[0x59], 1, 2)?;
        let concat = pool.member(10, "java/lang/String", "concat", "(Ljava/lang/String;)Ljava/lang/String;")?;
        literal(pool, &mut code, "Unknown identifier [")?;
        code.op(&[0x2c], 0, 1)?;
        code.indexed(0xb6, concat, 2, 1)?;
        literal(pool, &mut code, "]")?;
        code.indexed(0xb6, concat, 2, 1)?;
        code.indexed(0xb7, pool.member(10, err, "<init>", "(Ljava/lang/String;)V")?, 2, 0)?;
        code.op(&[0xbf], 1, 0)?;
    } else {
        code.op(&[0xb0], 1, 0)?;
    }
    Ok(Member {
        name: name.into(),
        descriptor: FIND.into(),
        access: PRIVATE | STATIC,
        body: Some(code.body(3, vec![], vec![])?),
        annotations: Default::default(),
        exceptions: vec![],
        parameters: vec![],
        signature: None,
    })
}

const PAGE_ARRAY: &str = "[Ljava/lang/Object;";
const PAGE_GET: &str = "([Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;";

// Bind names once during translation. One lookup switch serves every
// computed key in the page, with equals checks for Java hash collisions.
fn page_finder(pool: &mut Pool, slots: &std::collections::BTreeMap<String, u16>) -> Result<Member> {
    let string = "java/lang/String";
    let locals = [
        VerificationType::Object(pool.class(PAGE_ARRAY)?),
        VerificationType::Object(pool.class(string)?),
    ];
    let mut buckets = std::collections::BTreeMap::<i32, Vec<_>>::new();
    for (name, &slot) in slots {
        let hash = name.encode_utf16().fold(0i32, |hash, c| {
            hash.wrapping_mul(31).wrapping_add(i32::from(c))
        });
        buckets.entry(hash).or_default().push((name, slot));
    }
    let mut code = Code::default();
    code.op(&[0x2b], 0, 1)?;
    code.indexed(0xb6, pool.member(10, string, "hashCode", "()I")?, 1, 1)?;
    let start = code.position();
    let mut table = vec![0xab];
    table.resize(1 + (4 - (start + 1) % 4) % 4, 0);
    let default = start + table.len();
    table.extend([0; 4]);
    table.extend(i32::try_from(buckets.len())?.to_be_bytes());
    let mut targets = Vec::new();
    for hash in buckets.keys() {
        table.extend(hash.to_be_bytes());
        targets.push(start + table.len());
        table.extend([0; 4]);
    }
    code.op(&table, 1, 0)?;
    for (offset, bucket) in targets.into_iter().zip(buckets.values()) {
        code.patch_jump(start, offset, code.position())?;
        frame(&mut code, &locals);
        for &(name, slot) in bucket {
            code.op(&[0x2b], 0, 1)?;
            literal(pool, &mut code, name)?;
            code.indexed(
                0xb6,
                pool.member(10, string, "equals", "(Ljava/lang/Object;)Z")?,
                2,
                1,
            )?;
            let mut found = Code::default();
            found.op(&[0x2a], 0, 1)?;
            found.indexed(0x13, pool.integer(slot.into())?, 0, 1)?;
            found.op(&[0x32], 2, 1)?;
            found.op(&[0xb0], 1, 0)?;
            functions::skip(&mut code, 0x99, &locals, found)?;
        }
        code.op(&[0x01, 0xb0], 0, 0)?;
    }
    code.patch_jump(start, default, code.position())?;
    frame(&mut code, &locals);
    code.op(&[0x01, 0xb0], 0, 0)?;
    Ok(Member {
        name: "pageAttribute".into(),
        descriptor: PAGE_GET.into(),
        access: PRIVATE | STATIC,
        body: Some(code.body(2, vec![], vec![])?),
        annotations: Default::default(),
        exceptions: vec![],
        parameters: vec![],
        signature: None,
    })
}
