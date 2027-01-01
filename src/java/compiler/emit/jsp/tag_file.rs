//! Attributes and the body fragment belong to the caller. The tag template
//! receives a separate page scope and shares request and response objects.
use super::{
    ActionValue, Code, Helpers, Part, Pool, Scope, Sink, Value, VerificationType as Type,
    tag_function::Kind,
};
use anyhow::Result;

pub(crate) struct BodyInvocation {
    pub fragment: Option<String>,
    pub var: Option<(String, Scope)>,
    pub reader: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Visibility {
    Nested,
    Begin,
    End,
}

#[derive(Clone)]
pub(crate) struct TagVariable {
    pub local: String,
    pub exported: String,
    pub visibility: Visibility,
}

// The caller and tag scopes are distinct even when their variable names coincide.
pub(super) struct Bindings {
    caller: u16,
    page: u16,
    entries: Vec<(TagVariable, Option<u16>)>,
}
fn read(pool: &mut Pool, code: &mut Code, slot: u16, key: &str) -> Result<()> {
    code.local(0x19, slot, 0, 1)?;
    super::literal(pool, code, key)?;
    super::page_map::get(pool, code)
}
impl Bindings {
    fn sync(&self, pool: &mut Pool, code: &mut Code, exit: bool) -> Result<()> {
        for (var, saved) in &self.entries {
            if !exit && var.visibility == Visibility::End {
                continue;
            }
            if exit && let Some(slot) = saved {
                code.local(0x19, *slot, 0, 1)?;
            } else {
                read(pool, code, self.page, &var.local)?;
            }
            super::page_map::store(pool, code, self.caller, &var.exported)?;
        }
        Ok(())
    }
}

pub(crate) struct TagFile {
    variables: Vec<TagVariable>,
    attrs: Vec<(String, Option<Kind>, ActionValue, bool)>,
    dynamic: Option<String>,
    template: Vec<Part>,
    strict_el: bool,
    body: Vec<Part>,
}
const SIMPLE: &str = "jakarta/servlet/jsp/tagext/SimpleTagSupport";
const FRAGMENT: &str = "jakarta/servlet/jsp/tagext/JspFragment";

impl TagFile {
    pub(crate) fn new(
        attrs: Vec<(String, Option<String>, ActionValue)>,
        dynamic: Option<String>,
        variables: Vec<TagVariable>,
        template: Vec<Part>,
        strict_el: bool,
        body: Vec<Part>,
    ) -> Result<Self> {
        let attrs = attrs
            .into_iter()
            .map(|(name, ty, value)| Ok((name, ty.as_deref().map(Kind::parse).transpose()?, value, false)))
            .collect::<Result<_>>()?;
        Ok(Self {
            attrs,
            dynamic,
            variables,
            template,
            strict_el,
            body,
        })
    }
    pub(crate) fn scripted_attributes(&self, scripted: fn(&Part) -> bool) -> bool {
        self.attrs.iter().any(|(_, _, value, _)| match value {
            ActionValue::Direct(v) => matches!(v, Value::JavaExpression(_)),
            ActionValue::Body(parts) => parts.iter().any(scripted),
        })
    }

    // Preserve the calling page's evaluation order. Fragments stay lazy
    // and literal values do not need to cross the callback boundary.
    pub(crate) fn take_arguments(&mut self, slot: u16) -> Result<Vec<(ActionValue, Option<String>)>> {
        let mut args = Vec::new();
        for (_, kind, value, typed) in &mut self.attrs {
            if kind.as_ref().is_some_and(Kind::is_fragment)
                || matches!(value, ActionValue::Direct(Value::Literal(_)))
            {
                continue;
            }
            *typed = matches!(value, ActionValue::Direct(Value::JavaExpression(_)));
            let descriptor = if *typed { kind.as_ref().map(|k| k.0.clone()) } else { None };
            let saved = Value::SavedElement(slot, u16::try_from(args.len())?);
            let original = std::mem::replace(value, ActionValue::Direct(saved));
            args.push((original, descriptor));
        }
        Ok(args)
    }

    pub(super) fn emit(
        &self,
        pool: &mut Pool,
        code: &mut Code,
        h: &mut Helpers<'_>,
        locals: &[Type],
        max: &mut u16,
        sink: Sink,
    ) -> Result<bool> {
        let mut state = locals.to_vec();
        let owner = u16::try_from(state.len())?;
        code.indexed(0xbb, pool.class(SIMPLE)?, 0, 1)?;
        code.op(&[0x59], 1, 2)?;
        code.indexed(0xb7, pool.member(10, SIMPLE, "<init>", "()V")?, 1, 0)?;
        code.op(&[0x59], 1, 2)?;
        code.local(0x19, h.page_map.expect("tag context") + 2, 0, 1)?;
        code.indexed(
            0xb6,
            pool.member(
                10,
                SIMPLE,
                "setJspContext",
                "(Ljakarta/servlet/jsp/JspContext;)V",
            )?,
            2,
            0,
        )?;
        if let Some((parent, _)) = h.fragment_parent {
            code.op(&[0x59], 1, 2)?;
            code.local(0x19, parent, 0, 1)?;
            code.indexed(
                0xb6,
                pool.member(
                    10,
                    SIMPLE,
                    "setParent",
                    "(Ljakarta/servlet/jsp/tagext/JspTag;)V",
                )?,
                2,
                0,
            )?;
        }
        code.local(0x3a, owner, 1, 0)?;
        state.push(Type::Object(pool.class(SIMPLE)?));
        let fragment = if self.body.is_empty() {
            None
        } else {
            let slot = u16::try_from(state.len())?;
            code.local(0x19, owner, 0, 1)?;
            super::fragment::create(&self.body, false, pool, code, h, &state, max)?;
            code.local(0x3a, slot, 1, 0)?;
            code.op(&[0x57], 1, 0)?;
            state.push(Type::Object(pool.class(FRAGMENT)?));
            Some(slot)
        };
        let first = state.len();
        let mut fragments = std::collections::BTreeMap::new();
        for (name, kind, arg, typed) in &self.attrs {
            let slot = u16::try_from(state.len())?;
            if kind.as_ref().is_some_and(Kind::is_fragment)
                && let ActionValue::Body(parts) = arg
            {
                code.local(0x19, owner, 0, 1)?;
                super::fragment::create(parts, false, pool, code, h, &state, max)?;
                code.local(0x3a, slot, 1, 0)?;
                code.op(&[0x57], 1, 0)?;
                state.push(Type::Object(pool.class(FRAGMENT)?));
                fragments.insert(name.clone(), slot);
                continue;
            }
            let saved;
            let arg = match arg {
                ActionValue::Direct(value) => value,
                ActionValue::Body(parts) => {
                    super::capture::rendered(parts, pool, code, h, &state, max)?;
                    code.local(0x3a, slot, 1, 0)?;
                    saved = Value::Saved(slot);
                    &saved
                }
            };
            if let Some(kind) = kind && !*typed {
                kind.emit(arg, pool, code, h)?;
                kind.box_value(pool, code)?;
            } else {
                arg.emit_raw(pool, code, h)?;
            }
            code.local(0x3a, slot, 1, 0)?;
            state.push(Type::Object(pool.class("java/lang/Object")?));
        }
        let outer = h.page_map;
        let invocation = h.invocation;
        let parent = h.fragment_parent.replace((owner, false));
        let old_fragments = std::mem::replace(&mut h.tag_fragments, fragments);
        let old_body = std::mem::replace(&mut h.tag_body, fragment);
        let loops = std::mem::take(&mut h.loops);
        // Arguments and body fragments above belong to the caller.
        let outer_strict = std::mem::replace(&mut h.strict_el, self.strict_el);
        h.init_page_map(pool, code, &mut state, false, true)?;
        super::tag_function::init_context(pool, code, h, &mut state)?;
        if invocation.is_some() {
            h.init_invocation(pool, code, &mut state)?;
        }
        *max = (*max).max(u16::try_from(state.len())?);
        // Fill the map only after evaluating all values in the calling page.
        let map = "java/util/HashMap";
        if self.dynamic.is_some() {
            code.indexed(0xbb, pool.class(map)?, 0, 1)?;
            code.op(&[0x59], 1, 2)?;
            code.indexed(0xb7, pool.member(10, map, "<init>", "()V")?, 1, 0)?;
        }
        for (index, (name, kind, _, _)) in self.attrs.iter().enumerate() {
            let slot = u16::try_from(first + index)?;
            if kind.is_some() {
                code.local(0x19, slot, 0, 1)?;
                super::page_map::store(pool, code, h.page_map.unwrap(), name)?;
            } else if !name.contains(':') {
                // JSP tag files evaluate qualified values in order, but only
                // dynamic attributes without a URI enter the page-scoped Map.
                code.op(&[0x59], 1, 2)?;
                super::literal(pool, code, name)?;
                code.local(0x19, slot, 0, 1)?;
                code.indexed(
                    0xb6,
                    pool.member(
                        10,
                        map,
                        "put",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                    )?,
                    3,
                    1,
                )?;
                code.op(&[0x57], 1, 0)?;
            }
        }
        if let Some(name) = &self.dynamic {
            super::page_map::store(pool, code, h.page_map.unwrap(), name)?;
        }
        let script_beans = std::mem::take(&mut h.script_beans);
        let previous = h.tag_variables.take();
        if !self.variables.is_empty() {
            let caller = outer.expect("tag caller");
            let mut entries = Vec::new();
            for var in &self.variables {
                let saved = if var.visibility == Visibility::Nested {
                    let slot = u16::try_from(state.len())?;
                    read(pool, code, caller, &var.exported)?;
                    code.local(0x3a, slot, 1, 0)?;
                    state.push(Type::Object(pool.class("java/lang/Object")?));
                    Some(slot)
                } else {
                    None
                };
                entries.push((var.clone(), saved));
            }
            *max = (*max).max(u16::try_from(state.len())?);
            h.tag_variables = Some(Bindings {
                caller,
                page: h.page_map.unwrap(),
                entries,
            });
        }
        let start = code.position();
        let protected = h.protected;
        h.protected |= h.tag_variables.is_some();
        let continued = super::render(pool, code, h, &self.template, &state, max, sink)?;
        h.protected = protected;
        let end = code.position();
        if let Some(bindings) = &h.tag_variables {
            if start != end {
                let done = continued.then(|| super::jump(code)).transpose()?;
                super::catching::handler(pool, code, &state, start, end)?;
                bindings.sync(pool, code, true)?;
                code.op(&[0xbf], 1, 0)?;
                if let Some(done) = done {
                    code.patch_jump(done, done + 1, code.position())?;
                    super::frame(code, &state);
                }
            }
            if continued {
                bindings.sync(pool, code, true)?;
            }
        }
        h.script_beans = script_beans;
        h.tag_variables = previous;
        h.page_map = outer;
        h.strict_el = outer_strict;
        h.invocation = invocation;
        h.fragment_parent = parent;
        h.tag_body = old_body;
        h.tag_fragments = old_fragments;
        h.loops = loops;
        Ok(continued)
    }
}

pub(super) fn do_body(
    pool: &mut Pool,
    code: &mut Code,
    h: &mut Helpers<'_>,
    locals: &[Type],
    max: &mut u16,
    sink: Sink,
    spec: &BodyInvocation,
) -> Result<()> {
    if let Some(bindings) = &h.tag_variables {
        bindings.sync(pool, code, false)?;
    }
    let var = spec.var.as_ref();
    let fragment = match &spec.fragment {
        Some(name) => h.tag_fragments.get(name).copied(),
        None => h.tag_body,
    };
    let capture = var.is_some() || !matches!(sink, Sink::Response);
    if capture && var.is_none() {
        sink.load(code)?;
    }
    if let Some(slot) = fragment {
        code.local(0x19, slot, 0, 1)?;
        let buffer = "java/io/StringWriter";
        if capture {
            code.indexed(0xbb, pool.class(buffer)?, 0, 1)?;
            code.op(&[0x59], 1, 2)?;
            code.indexed(0xb7, pool.member(10, buffer, "<init>", "()V")?, 1, 0)?;
            code.op(&[0x5a], 2, 3)?;
        } else {
            code.op(&[0x01], 0, 1)?;
        }
        code.indexed(
            0xb6,
            pool.member(10, FRAGMENT, "invoke", "(Ljava/io/Writer;)V")?,
            2,
            0,
        )?;
        if capture {
            code.indexed(
                0xb6,
                pool.member(10, buffer, "toString", "()Ljava/lang/String;")?,
                1,
                1,
            )?;
        }
    } else if capture {
        super::literal(pool, code, "")?;
    }
    if let Some((key, scope)) = var {
        if spec.reader {
            let reader = "java/io/StringReader";
            code.indexed(0xbb, pool.class(reader)?, 0, 1)?;
            code.op(&[0x5a, 0x5f], 2, 3)?;
            code.indexed(
                0xb7,
                pool.member(10, reader, "<init>", "(Ljava/lang/String;)V")?,
                2,
                0,
            )?;
        }
        let slot = u16::try_from(locals.len())?;
        *max = (*max).max(slot + 1);
        code.local(0x3a, slot, 1, 0)?;
        h.variable(
            pool,
            code,
            locals,
            key,
            Some(*scope),
            Some(&Value::Saved(slot)),
        )?;
    } else if capture {
        sink.write(pool, code)?;
    }
    Ok(())
}
