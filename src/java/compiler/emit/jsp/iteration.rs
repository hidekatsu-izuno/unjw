//! JSTL iteration. Keep cursors and counters in the page frame, without
//! materializing the input or allocating a status object per element.
use super::functions::skip;
use super::*;

const OBJECT: &str = "java/lang/Object";
const ARRAY: &str = "java/lang/reflect/Array";
const ITER: &str = "java/util/Iterator";
const ENUM: &str = "java/util/Enumeration";
const TOKENS: &str = "java/util/StringTokenizer";
const INTEGER: &str = "java/lang/Integer";
pub(super) const HAS: &str = "(Ljava/lang/Object;I)Z";
pub(super) const ITEM: &str = "(Ljava/lang/Object;I)Ljava/lang/Object;";

pub(super) const DEFERRED: &str = "unjw/pages/DeferredLoop";

pub(crate) struct Iteration {
    pub deferred: Option<String>,
    pub var: Option<String>,
    pub status: Option<String>,
    pub items: Option<Value>,
    pub delimiters: Option<Value>,
    pub begin: Option<Value>,
    pub end: Option<Value>,
    pub step: Option<Value>,
}

pub(super) struct Binding {
    var: Option<String>,
    status: Option<String>,
    base: u16,
    supplied: [bool; 3],
    exposed: bool,
    xml: bool,
}

const BEGIN: u16 = 1;
const END: u16 = 2;
const STEP: u16 = 3;
const INDEX: u16 = 4;
const COUNT: u16 = 5;
const FIRST: u16 = 6;
const LAST: u16 = 7;
const CURRENT: u16 = 8;
const STATUS: u16 = 9;
pub(super) const STATUS_IMPL: &str = "unjw/internal/LoopStatus";
pub(super) const STATUS_API: &str = "jakarta/servlet/jsp/jstl/core/LoopTagStatus";

fn box_int(pool: &mut Pool, code: &mut Code) -> Result<()> {
    code.indexed(
        0xb8,
        pool.member(10, INTEGER, "valueOf", "(I)Ljava/lang/Integer;")?,
        1,
        1,
    )
}

impl Helpers<'_> {
    pub(super) fn xml_context(&self) -> Option<u16> {
        self.loops
            .iter()
            .rev()
            .find(|b| b.xml)
            .map(|b| b.base + CURRENT)
            .or(self.script_xml)
    }
    // Direct property reads are lowered by loop_member without a page
    // lookup. Only references to the object need a live status instance.
    pub(super) fn observe_status(&mut self, key: &str) {
        if let Some(binding) = self
            .loops
            .iter_mut()
            .rev()
            .find(|b| b.status.as_deref() == Some(key))
        {
            binding.exposed = true;
        }
    }

    pub(super) fn loop_member(
        &mut self,
        pool: &mut Pool,
        code: &mut Code,
        name: &str,
        key: &str,
    ) -> Result<()> {
        let binding = self
            .loops
            .iter()
            .rev()
            .find(|b| b.status.as_deref() == Some(name) || b.var.as_deref() == Some(name));
        let Some(binding) = binding else {
            return property::read(self, pool, code, &Value::Lookup(name.into()), key);
        };
        // A loop item can be a bean or a map even when the requested
        // property is named key or value. Dispatch on the actual receiver.
        if binding.status.as_deref() != Some(name) {
            return property::read(self, pool, code, &Value::Lookup(name.into()), key);
        }
        let offset = match key {
            "index" => INDEX,
            "count" => COUNT,
            "begin" => BEGIN,
            "end" => END,
            "step" => STEP,
            "first" => FIRST,
            "last" => LAST,
            "current" => return self.load_input(code, binding.base + CURRENT, false),
            // A missing property is an EL evaluation error. The loop may be
            // empty, and c:catch must be able to observe it if evaluated.
            _ => return property::read(self, pool, code, &Value::Lookup(name.into()), key),
        };
        if offset <= STEP && !binding.supplied[(offset - 1) as usize] {
            return code.op(&[0x01], 0, 1);
        }
        self.load_input(code, binding.base + offset, true)?;
        if matches!(offset, FIRST | LAST) {
            code.indexed(
                0xb8,
                pool.member(10, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;")?,
                1,
                1,
            )
        } else {
            box_int(pool, code)
        }
    }
}

fn tokenizer(pool: &mut Pool, code: &mut Code) -> Result<()> {
    code.indexed(0xbb, pool.class(TOKENS)?, 0, 1)?;
    code.op(&[0x59], 1, 2)
}

fn init_tokens(pool: &mut Pool, code: &mut Code) -> Result<()> {
    code.indexed(
        0xb7,
        pool.member(
            10,
            TOKENS,
            "<init>",
            "(Ljava/lang/String;Ljava/lang/String;)V",
        )?,
        3,
        0,
    )
}

// Generated once per page. Arrays stay in place, including primitive arrays.
// Discard consumes skipped elements before the body, up to the inclusive end.
pub(super) fn helper(
    pool: &mut Pool,
    code: &mut Code,
    locals: &[VerificationType],
    name: &str,
) -> Result<()> {
    if name == "cursor" {
        for owner in ["java/lang/String", "java/util/Map", "java/util/Collection"] {
            let class = pool.class(owner)?;
            code.op(&[0x2a], 0, 1)?;
            code.indexed(0xc1, class, 1, 1)?;
            let mut matched = Code::default();
            if owner == "java/lang/String" {
                tokenizer(pool, &mut matched)?;
            }
            matched.op(&[0x2a], 0, 1)?;
            matched.indexed(0xc0, class, 1, 1)?;
            if owner == "java/lang/String" {
                literal(pool, &mut matched, ",")?;
                init_tokens(pool, &mut matched)?;
            } else {
                if owner == "java/util/Map" {
                    interface(
                        &mut matched,
                        pool.member(11, owner, "entrySet", "()Ljava/util/Set;")?,
                        1,
                        1,
                    )?;
                }
                interface(
                    &mut matched,
                    pool.member(
                        11,
                        "java/util/Collection",
                        "iterator",
                        "()Ljava/util/Iterator;",
                    )?,
                    1,
                    1,
                )?;
            }
            matched.op(&[0xb0], 1, 0)?;
            skip(code, 0x99, locals, matched)?;
        }
        code.op(&[0x2a], 0, 1)?;
        code.op(&[0xb0], 1, 0)?;
        return Ok(());
    }
    let discard = name == "discardItems";
    let has = name == "hasItem";
    if has {
        code.op(&[0x2a], 0, 1)?;
        let mut missing = Code::default();
        missing.op(&[0x03], 0, 1)?;
        missing.op(&[0xac], 1, 0)?;
        skip(code, 0xc7, locals, missing)?;
    }
    for (owner, more, next) in [
        (ITER, "hasNext", "next"),
        (ENUM, "hasMoreElements", "nextElement"),
    ] {
        let class = pool.class(owner)?;
        code.op(&[0x2a], 0, 1)?;
        code.indexed(0xc1, class, 1, 1)?;
        let mut matched = Code::default();
        let start = matched.position();
        if discard {
            frame(&mut matched, locals);
            matched.op(&[0x1b], 0, 1)?;
            let mut done = Code::default();
            done.op(&[0x2a], 0, 1)?;
            done.op(&[0xb0], 1, 0)?;
            skip(&mut matched, 0x9d, locals, done)?;
        }
        if discard || has {
            matched.op(&[0x2a], 0, 1)?;
            matched.indexed(0xc0, class, 1, 1)?;
            interface(&mut matched, pool.member(11, owner, more, "()Z")?, 1, 1)?;
            if has {
                matched.op(&[0xac], 1, 0)?;
            } else {
                let mut done = Code::default();
                done.op(&[0x2a], 0, 1)?;
                done.op(&[0xb0], 1, 0)?;
                skip(&mut matched, 0x9a, locals, done)?;
            }
        }
        if !has {
            matched.op(&[0x2a], 0, 1)?;
            matched.indexed(0xc0, class, 1, 1)?;
            interface(
                &mut matched,
                pool.member(11, owner, next, "()Ljava/lang/Object;")?,
                1,
                1,
            )?;
            if discard {
                matched.op(&[0x57, 0x84, 1, 0xff], 1, 0)?;
                let back = jump(&mut matched)?;
                matched.patch_jump(back, back + 1, start)?;
            } else {
                matched.op(&[0xb0], 1, 0)?;
            }
        }
        skip(code, 0x99, locals, matched)?;
    }
    code.op(&[0x2a], 0, 1)?;
    if has {
        code.indexed(
            0xb8,
            pool.member(10, ARRAY, "getLength", "(Ljava/lang/Object;)I")?,
            1,
            1,
        )?;
        code.op(&[0x1b], 0, 1)?;
        code.op(&[0xa4, 0, 5], 2, 0)?;
        code.op(&[0x04], 0, 1)?;
        code.op(&[0xac], 1, 0)?;
        frame(code, locals);
        code.op(&[0x03], 0, 1)?;
        code.op(&[0xac], 1, 0)
    } else {
        if !discard {
            code.op(&[0x1b], 0, 1)?;
            code.indexed(0xb8, pool.member(10, ARRAY, "get", ITEM)?, 2, 1)?;
        }
        code.op(&[0xb0], 1, 0)
    }
}

// Use the parsed EL tree so escaped keys, quoted brackets and folded string
// constants have the same meaning at cursor creation and on later reads.
fn reference_parts(items: &Value) -> Option<(&str, Option<&Value>)> {
    let (root, key) = match items {
        Value::Lookup(name) => return Some((name, None)),
        Value::Parameter(key) => ("param", key),
        Value::ParameterValues(key) => ("paramValues", key),
        Value::Header(key) => ("header", key),
        Value::HeaderValues(key) => ("headerValues", key),
        Value::Cookie(key) => ("cookie", key),
        Value::InitParameter(key) => ("initParam", key),
        Value::Attribute(key) => ("requestScope", key),
        Value::SessionAttribute(key) => ("sessionScope", key),
        Value::ApplicationAttribute(key) => ("applicationScope", key),
        Value::PageAttribute(key) => ("pageScope", key),
        _ => return None,
    };
    Some((root, Some(key.as_ref())))
}

// Accept a single level of indirection. Capture variable bindings at loop
// entry, but leave evaluation of the key to each access through the mapper.
struct Reference<'a> {
    outer: Option<&'a str>,
    root: &'a str,
    key: Option<&'a str>,
}

fn reference(items: &Value) -> Option<Reference<'_>> {
    let (root, key) = reference_parts(items)?;
    let (outer, root, key) = match key {
        None | Some(Value::Literal(_)) => (None, root, key),
        Some(expr) => {
            let (inner, key) = reference_parts(expr)?;
            (Some(root), inner, key)
        }
    };
    let key = match key {
        None => None,
        Some(Value::Literal(key)) => Some(key.as_str()),
        _ => return None,
    };
    Some(Reference { outer, root, key })
}

impl Iteration {
    pub(crate) fn binds_variable(&self) -> bool {
        self.deferred.is_some() && self.var.is_some()
    }

    pub(crate) fn binding_method(&self) -> &'static str {
        if self.items.as_ref().and_then(reference).is_some() {
            "bindFixed"
        } else {
            "bind"
        }
    }

    pub(super) fn cursor(
        &self,
        pool: &mut Pool,
        code: &mut Code,
        helpers: &mut Helpers<'_>,
    ) -> Result<()> {
        if let Some(items) = &self.items {
            if let (Some(expression), Some(var)) = (&self.deferred, &self.var) {
                code.indexed(0xbb, pool.class(DEFERRED)?, 0, 1)?;
                code.op(&[0x59], 1, 2)?;
                helpers.deferred_context(pool, code)?;
                literal(pool, code, var)?;
                helpers.deferred_context(pool, code)?;
                literal(pool, code, expression)?;
                if let Some(Reference { outer, root, key }) = reference(items) {
                    let (method, signature, count) = if let Some(map) = outer {
                        literal(pool, code, map)?;
                        (
                            "computed",
                            "(Ljakarta/servlet/jsp/PageContext;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljakarta/el/ValueExpression;",
                            5,
                        )
                    } else {
                        (
                            "fixed",
                            "(Ljakarta/servlet/jsp/PageContext;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljakarta/el/ValueExpression;",
                            4,
                        )
                    };
                    literal(pool, code, root)?;
                    if let Some(key) = key {
                        literal(pool, code, key)?;
                    } else {
                        code.op(&[0x01], 0, 1)?;
                    }
                    code.indexed(
                        0xb8,
                        pool.member(10, DEFERRED, method, signature)?,
                        count,
                        1,
                    )?;
                } else {
                    code.indexed(
                        0xb8,
                        pool.member(10, DEFERRED, "dynamic", "(Ljakarta/servlet/jsp/PageContext;Ljava/lang/String;)Ljakarta/el/ValueExpression;")?,
                        2,
                        1,
                    )?;
                }
                if let Some(delims) = &self.delimiters {
                    delims.emit(pool, code, helpers)?;
                } else {
                    code.op(&[0x01], 0, 1)?;
                }
                return code.indexed(
                    0xb7,
                    pool.member(10, DEFERRED, "<init>", "(Ljakarta/servlet/jsp/PageContext;Ljava/lang/String;Ljakarta/el/ValueExpression;Ljava/lang/String;)V")?,
                    5,
                    0,
                );
            }
            if self.delimiters.is_some() {
                tokenizer(pool, code)?;
            }
            if helpers.resolve_items && let Some(expression) = &self.deferred {
                helpers.deferred_context(pool, code)?;
                literal(pool, code, expression)?;
                code.indexed(
                    0xb8,
                    pool.member(10, DEFERRED, "evaluate", "(Ljakarta/servlet/jsp/PageContext;Ljava/lang/String;)Ljava/lang/Object;")?,
                    2,
                    1,
                )?;
                if self.delimiters.is_some() {
                    code.indexed(0xb8, el_string(pool)?, 1, 1)?;
                }
            } else if self.delimiters.is_some() {
                items.emit(pool, code, helpers)?;
            } else {
                items.emit_raw(pool, code, helpers)?;
            }
            if let Some(delims) = &self.delimiters {
                delims.emit(pool, code, helpers)?;
                init_tokens(pool, code)?;
            } else {
                helpers.call(
                    pool,
                    code,
                    "cursor",
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    1,
                )?;
            }
        } else {
            code.op(&[0x01], 0, 1)?;
        }
        Ok(())
    }

    pub(super) fn emit(
        &self,
        body: &[Part],
        pool: &mut Pool,
        code: &mut Code,
        helpers: &mut Helpers<'_>,
        locals: &[VerificationType],
        max_locals: &mut u16,
        sink: Sink,
    ) -> Result<()> {
        let mut cleanup = locals.to_vec();
        let object = VerificationType::Object(pool.class(OBJECT)?);
        self.cursor(pool, code, helpers)?;
        let binding_slot = u16::try_from(locals.len())?;
        let deferred = self.binds_variable();
        if deferred {
            code.op(&[0x59], 1, 2)?;
            code.local(0x3a, binding_slot, 1, 0)?;
            cleanup.push(VerificationType::Object(pool.class(DEFERRED)?));
            code.indexed(0xb4, pool.member(9, DEFERRED, "cursor", "Ljava/lang/Object;")?, 1, 1)?;
        }
        let base = u16::try_from(cleanup.len())?;
        *max_locals = (*max_locals).max(u16::try_from(cleanup.len() + 9)?);
        let mut state = cleanup.clone();
        code.local(0x3a, base, 1, 0)?;
        state.push(object);
        let load = |code: &mut Code, n| code.local(0x15, base + n, 0, 1);
        let store = |code: &mut Code, n| code.local(0x36, base + n, 1, 0);
        let cursor = |code: &mut Code| code.local(0x19, base, 0, 1);
        let bounds = [&self.begin, &self.end, &self.step];
        for (slot, value, default) in [
            (BEGIN, &self.begin, 0),
            (END, &self.end, i32::MAX),
            (STEP, &self.step, 1),
        ] {
            if let Some(value) = value
                && !matches!(value, Value::Literal(_))
            {
                value.emit_integer_argument(pool, code, helpers)?;
                store(code, slot)?;
                state.push(VerificationType::Integer);
                load(code, slot)?;
                let mut fail = Code::default();
                let error = "jakarta/servlet/jsp/JspTagException";
                let message = match slot {
                    BEGIN => "'begin' < 0",
                    END => "'end' < 0",
                    STEP => "'step' <= 0",
                    _ => unreachable!(),
                };
                fail.indexed(0xbb, pool.class(error)?, 0, 1)?;
                fail.op(&[0x59], 1, 2)?;
                literal(pool, &mut fail, message)?;
                fail.indexed(
                    0xb7,
                    pool.member(10, error, "<init>", "(Ljava/lang/String;)V")?,
                    2,
                    0,
                )?;
                fail.op(&[0xbf], 1, 0)?;
                skip(code, if slot == STEP { 0x9d } else { 0x9c }, &state, fail)?;
            } else {
                let n = if let Some(Value::Literal(text)) = value {
                    text.parse()?
                } else {
                    default
                };
                code.indexed(0x13, pool.integer(n)?, 0, 1)?;
                store(code, slot)?;
                state.push(VerificationType::Integer);
            }
        }
        load(code, BEGIN)?;
        store(code, INDEX)?;
        for slot in [COUNT, FIRST, LAST] {
            code.op(&[0x04], 0, 1)?;
            store(code, slot)?;
        }
        code.op(&[0x01], 0, 1)?;
        code.local(0x3a, base + CURRENT, 1, 0)?;
        state.extend([VerificationType::Integer; 4]);
        state.push(object);
        let protected_start = code.position();
        // Check the bounds before consuming a one-shot iterator.
        load(code, BEGIN)?;
        load(code, END)?;
        code.op(&[0xa4, 0, 8], 2, 0)?;
        let mut exits = vec![jump(code)?];
        if self.items.is_some() {
            frame(code, &state);
            if self.begin.is_some() {
                cursor(code)?;
                load(code, BEGIN)?;
                helpers.call(pool, code, "discardItems", ITEM, 2)?;
                code.op(&[0x57], 1, 0)?;
            }
            cursor(code)?;
            load(code, INDEX)?;
            helpers.call(pool, code, "hasItem", HAS, 2)?;
            code.op(&[0x9a, 0, 8], 1, 0)?;
            exits.push(jump(code)?);
        }
        // Translate the body once before emitting the loop header. A
        // reference to the whole status may occur inside a nested action.
        let mut body_state = state.clone();
        if self.status.is_some() {
            body_state.push(object);
            *max_locals = (*max_locals).max(u16::try_from(body_state.len())?);
        }
        helpers.loops.push(Binding {
            var: self.var.clone(),
            status: self.status.clone(),
            base,
            supplied: bounds.map(Option::is_some),
            xml: matches!(&self.items, Some(Value::XPath(_))),
            exposed: helpers.page_map.is_some() || helpers.page_array.is_some(),
        });
        let mut rendered = Code::default();
        let continues = render(
            pool,
            &mut rendered,
            helpers,
            body,
            &body_state,
            max_locals,
            sink,
        )?;
        let binding = helpers.loops.pop().expect("active loop");
        let expose = self.status.as_ref().filter(|_| binding.exposed);
        if self.status.is_some() {
            frame(code, &state);
            if expose.is_some() {
                code.indexed(0xbb, pool.class(STATUS_IMPL)?, 0, 1)?;
                code.op(&[0x59], 1, 2)?;
                for (slot, supplied) in [BEGIN, END, STEP].into_iter().zip(binding.supplied) {
                    if supplied {
                        load(code, slot)?;
                        box_int(pool, code)?;
                    } else {
                        code.op(&[0x01], 0, 1)?;
                    }
                }
                code.indexed(
                    0xb7,
                    pool.member(
                        10,
                        STATUS_IMPL,
                        "<init>",
                        "(Ljava/lang/Integer;Ljava/lang/Integer;Ljava/lang/Integer;)V",
                    )?,
                    4,
                    0,
                )?;
            } else {
                code.op(&[0x01], 0, 1)?;
            }
            code.local(0x3a, base + STATUS, 1, 0)?;
            state = body_state;
        }
        // The first item is available. Check availability of the next item
        // before entering the body, so last never needs a second traversal.
        let start = code.position();
        frame(code, &state);
        if self.items.is_some() {
            cursor(code)?;
            load(code, INDEX)?;
            helpers.call(pool, code, "takeItem", ITEM, 2)?;
        } else {
            load(code, INDEX)?;
            box_int(pool, code)?;
        }
        code.local(0x3a, base + CURRENT, 1, 0)?;
        if deferred {
            code.local(0x19, binding_slot, 0, 1)?;
            load(code, INDEX)?;
            code.indexed(0xb6, pool.member(10, DEFERRED, self.binding_method(), "(I)V")?, 2, 0)?;
        } else if let Some(var) = &self.var {
            code.local(0x19, base + CURRENT, 0, 1)?;
            helpers.store_page(pool, code, var)?;
        }
        let remaining = |code: &mut Code| -> Result<()> {
            load(code, END)?;
            load(code, INDEX)?;
            code.op(&[0x64], 2, 1)
        };
        if self.items.is_some() && self.step.is_some() {
            cursor(code)?;
            remaining(code)?;
            load(code, STEP)?;
            code.op(&[0x04], 0, 1)?;
            code.op(&[0x64], 2, 1)?;
            code.indexed(
                0xb8,
                pool.member(10, "java/lang/Math", "min", "(II)I")?,
                2,
                1,
            )?;
            helpers.call(pool, code, "discardItems", ITEM, 2)?;
            code.op(&[0x57], 1, 0)?;
        }
        // LoopTagSupport checks hasNext before the inclusive end. The
        // result may change between calibrateLast and doAfterBody.
        let check_last =
            |pool: &mut Pool, helpers: &mut Helpers<'_>, code: &mut Code| -> Result<()> {
                if self.items.is_some() {
                    cursor(code)?;
                    load(code, INDEX)?;
                    load(code, STEP)?;
                    code.op(&[0x60], 2, 1)?;
                    helpers.call(pool, code, "hasItem", HAS, 2)?;
                    code.op(&[0x04], 0, 1)?;
                    code.op(&[0x82], 2, 1)?;
                } else {
                    code.op(&[0x03], 0, 1)?;
                }
                store(code, LAST)?;
                remaining(code)?;
                load(code, STEP)?;
                let mut end = Code::default();
                end.op(&[0x04], 0, 1)?;
                store(&mut end, LAST)?;
                code.op(&[0x64], 2, 1)?;
                skip(code, 0x9c, &state, end)
            };
        check_last(pool, helpers, code)?;
        if let Some(name) = expose {
            update_status(pool, code, base, false)?;
            code.local(0x19, base + STATUS, 0, 1)?;
            helpers.store_page(pool, code, name)?;
        }
        code.append(rendered)?;
        if continues {
            if expose.is_some() {
                // doAfterBody advances count and the skipped part of step
                // even when there is no next item. Aliases can observe this.
                update_status(pool, code, base, true)?;
            }
            if self.items.is_some() {
                check_last(pool, helpers, code)?;
            }
            load(code, LAST)?;
            code.op(&[0x99, 0, 8], 1, 0)?;
            exits.push(jump(code)?);
            frame(code, &state);
            load(code, INDEX)?;
            load(code, STEP)?;
            code.op(&[0x60], 2, 1)?;
            store(code, INDEX)?;
            load(code, COUNT)?;
            code.op(&[0x04], 0, 1)?;
            code.op(&[0x60], 2, 1)?;
            store(code, COUNT)?;
            code.op(&[0x03], 0, 1)?;
            store(code, FIRST)?;
            let back = jump(code)?;
            code.patch_jump(back, back + 1, start)?;
        }
        // A surrounding c:catch can resume after this loop fails. Remove
        // the exposed page variable before the outer handler sees it.
        let names = || self.var.iter().chain(&self.status);
        let restore = |pool: &mut Pool, code: &mut Code| -> Result<()> {
            if deferred {
                code.local(0x19, binding_slot, 0, 1)?;
                code.indexed(0xb6, pool.member(10, DEFERRED, "restore", "()V")?, 1, 0)?;
            }
            Ok(())
        };
        if deferred || (helpers.protected && names().next().is_some()) {
            catching::handler(pool, code, &cleanup, protected_start, code.position())?;
            restore(pool, code)?;
            for var in names() {
                code.op(&[0x01], 0, 1)?;
                helpers.store_page(pool, code, var)?;
            }
            code.op(&[0xbf], 1, 0)?;
        }
        for exit in exits {
            code.patch_jump(exit, exit + 1, code.position())?;
        }
        frame(code, &cleanup);
        restore(pool, code)?;
        for var in names() {
            code.op(&[0x01], 0, 1)?;
            helpers.store_page(pool, code, var)?;
        }
        code.op(&[0x00], 0, 0)
    }
}

fn update_status(pool: &mut Pool, code: &mut Code, base: u16, finished: bool) -> Result<()> {
    let load = |code: &mut Code, slot| code.local(0x15, base + slot, 0, 1);
    code.local(0x19, base + STATUS, 0, 1)?;
    code.indexed(0xc0, pool.class(STATUS_IMPL)?, 1, 1)?;
    code.local(0x19, base + CURRENT, 0, 1)?;
    load(code, INDEX)?;
    if finished {
        load(code, STEP)?;
        code.op(&[0x60], 2, 1)?;
        code.op(&[0x04], 0, 1)?;
        code.op(&[0x64], 2, 1)?;
    }
    load(code, COUNT)?;
    if finished {
        code.op(&[0x04], 0, 1)?;
        code.op(&[0x60], 2, 1)?;
    }
    load(code, FIRST)?;
    if finished {
        // first stays true for a one-item loop only when step == 1.
        load(code, STEP)?;
        // FIRST is 0 or 1, STEP is guaranteed positive.
        code.op(&[0x6c], 2, 1)?;
    }
    load(code, LAST)?;
    code.indexed(
        0xb6,
        pool.member(10, STATUS_IMPL, "update", "(Ljava/lang/Object;IIZZ)V")?,
        6,
        0,
    )
}

// Aliases and computed keys must observe the same live object as Java code.
// A literal key emits only its getter, while a dynamic key needs all eight.
pub(super) fn read_status(
    pool: &mut Pool,
    code: &mut Code,
    locals: &[VerificationType],
    key: Option<&str>,
) -> Result<()> {
    const METHODS: [(&str, &str, &str); 8] = [
        ("current", "getCurrent", "()Ljava/lang/Object;"),
        ("index", "getIndex", "()I"),
        ("count", "getCount", "()I"),
        ("first", "isFirst", "()Z"),
        ("last", "isLast", "()Z"),
        ("begin", "getBegin", "()Ljava/lang/Integer;"),
        ("end", "getEnd", "()Ljava/lang/Integer;"),
        ("step", "getStep", "()Ljava/lang/Integer;"),
    ];
    if let Some(key) = key
        && !METHODS.iter().any(|m| m.0 == key)
    {
        return Ok(());
    }
    let class = pool.class(STATUS_API)?;
    code.op(&[0x2a], 0, 1)?;
    code.indexed(0xc1, class, 1, 1)?;
    let mut status = Code::default();
    for (name, getter, desc) in METHODS {
        if key.is_some_and(|k| k != name) {
            continue;
        }
        let mut read = Code::default();
        read.op(&[0x2a], 0, 1)?;
        read.indexed(0xc0, class, 1, 1)?;
        interface(&mut read, pool.member(11, STATUS_API, getter, desc)?, 1, 1)?;
        match desc {
            "()I" => box_int(pool, &mut read)?,
            "()Z" => read.indexed(
                0xb8,
                pool.member(10, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;")?,
                1,
                1,
            )?,
            _ => {}
        }
        read.op(&[0xb0], 1, 0)?;
        if key.is_some() {
            status.append(read)?;
        } else {
            literal(pool, &mut status, name)?;
            status.op(&[0x2b], 0, 1)?;
            status.indexed(
                0xb6,
                pool.member(10, "java/lang/String", "equals", "(Ljava/lang/Object;)Z")?,
                2,
                1,
            )?;
            skip(&mut status, 0x99, locals, read)?;
        }
    }
    if key.is_none() {
        let error = pool.class(property::NOT_FOUND)?;
        status.indexed(0xbb, error, 0, 1)?;
        status.op(&[0x59], 1, 2)?;
        status.indexed(
            0xb7,
            pool.member(10, property::NOT_FOUND, "<init>", "()V")?,
            1,
            0,
        )?;
        status.op(&[0xbf], 1, 0)?;
    }
    skip(code, 0x99, locals, status)?;
    code.op(&[0x00], 0, 0)
}
