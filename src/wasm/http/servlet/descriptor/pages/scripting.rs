//! Only pages containing Java source need the compiler class path. Compile
//! all such pages together and link the page-specific superclass into the WAR.
use super::{BinaryArchive, Capture, Iteration, Page, Part, Scope, Value};
use crate::java::compiler::emit::jsp::{
    ActionValue, CustomTag, ScriptArguments, ScriptAttribute, ScriptFragment, ScriptValue, script_layout,
};

mod dispatch;
mod element;
mod resolver;
mod setter;
mod tag_file;
use crate::java::compiler::{
    classpath::ClassPath,
    emit::{self, SourceFile},
};
use anyhow::{Context, Result, ensure};
use std::{
    collections::BTreeMap,
    io::{Read, Seek},
};

#[derive(Default)]
pub(super) struct Scripts {
    pub disabled: bool,
    pub imports: Vec<String>,
    declarations: String,
    setters: BTreeMap<(String, String), usize>,
    blocks: Vec<String>,
    loop_count: usize,
    tag_count: usize,
    context: ContextArgs,
    cursor_methods: bool,
    status_methods: bool,
    // A bean fragment returns the typed Java local established by useBean.
    fragments: Vec<(Option<String>, ContextArgs)>,
}

// A control fragment can report early termination to the enclosing script.
// A forward or redirect exits the service. A top-level bean declaration
// needs its own typed callback instead of an ordinary rendering fragment.
fn inlineable(part: &Part, control: bool) -> bool {
    let nested = |part: &Part| inlineable(part, control);
    match part {
        Part::Text(_)
        | Part::Expression(_)
        | Part::Variable { .. }
        | Part::GetProperty(..)
        | Part::SetProperty(..)
        | Part::ParameterProperty(..)
        | Part::AllProperties(..)
        | Part::SqlDate(..)
        | Part::SetBundle(..)
        | Part::SetLocale { .. }
        | Part::RequestEncoding(_) => true,
        Part::TagFile(tag) => control && !tag.scripted_attributes(scripted),
        Part::CustomTag(tag) => !tag.scripted_attributes(scripted) && !tag.body.iter().any(scripted),
        Part::Url(url, body) => (!url.redirect || control) && body.iter().all(nested),
        Part::Element(element) => {
            !element::needs_script(element)
                && element.attrs.iter().all(|a| a.body.iter().all(nested))
                && element.body.iter().flatten().all(nested)
        }
        Part::Dispatch {
            forward,
            page,
            params,
            ..
        } => {
            let safe = |action: &ActionValue| match action {
                ActionValue::Direct(value) => !matches!(value, Value::JavaExpression(_)),
                ActionValue::Body(body) => body.iter().all(nested),
            };
            (!forward || control) && safe(page) && params.iter().all(|(_, value)| safe(value))
        }
        Part::Capture { body, .. }
        | Part::Param { body, .. }
        | Part::Bundle(_, _, body)
        | Part::Message(_, _, _, body)
        | Part::MessageParam(_, body)
        | Part::TimeZone(_, body)
        | Part::FormatSpec(_, body)
        | Part::Transaction(_, _, body)
        | Part::SqlUpdate(_, body)
        | Part::SqlParam(_, body)
        | Part::XmlParse(_, body)
        | Part::XmlTransform(_, body)
        | Part::XmlParam(_, _, body)
        | Part::Loop(_, body)
        | Part::Catch(_, body)
        | Part::Property { body, .. }
        | Part::SetPropertyBody(_, _, body) => body.iter().all(nested),
        Part::Choose {
            branches,
            otherwise,
        } => {
            branches
                .iter()
                .all(|(before, _, body)| before.iter().chain(body).all(nested))
                && otherwise
                    .as_ref()
                    .is_none_or(|(before, body)| before.iter().chain(body).all(nested))
        }
        _ => false,
    }
}

fn java_string(text: &str) -> String {
    let mut quoted = String::from("\"");
    for ch in text.chars() {
        match ch {
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\\' | '"' => {
                quoted.push('\\');
                quoted.push(ch);
            }
            _ => quoted.push(ch),
        }
    }
    quoted.push('"');
    quoted
}

pub(super) fn scripted(part: &Part) -> bool {
    match part {
        Part::ScriptSource(_) => true,
        Part::TagFile(tag) => tag.scripted_attributes(scripted),
        Part::SetPropertyBody(_, _, body) => body.iter().any(scripted),
        Part::Element(node) => element::needs_script(node),
        Part::Dispatch { page, params, .. } => dispatch::scripted(page, params),
        Part::CustomTag(tag) => tag.scripted_attributes(scripted) || tag.body.iter().any(scripted),
        Part::Capture { body, .. } | Part::Loop(_, body) | Part::Catch(_, body) | Part::UseBean(_, _, _, _, body) => {
            body.iter().any(scripted)
        }
        Part::Choose {
            branches,
            otherwise,
        } => {
            branches
                .iter()
                .any(|(_, _, body)| body.iter().any(scripted))
                || otherwise
                    .as_ref()
                    .is_some_and(|(_, body)| body.iter().any(scripted))
        }
        _ => false,
    }
}

// Implicit tag and XPath context travels with each rendering callback.
// Keeping it in locals also works for loops with no exposed var attribute.
#[derive(Clone, Copy, Default)]
struct ContextArgs {
    attributes: ScriptArguments,
    parent: Option<usize>,
    xml: Option<usize>,
}

impl ContextArgs {
    fn first_argument(self) -> u16 {
        // Receiver, seven fixed parameters and optional parent / XML context.
        8 + u16::from(self.parent.is_some()) + u16::from(self.xml.is_some())
    }

    fn arguments(self) -> String {
        let mut args = String::new();
        if let Some(id) = self.parent {
            args.push_str(&format!(", _unjwTag{id}"));
        }
        if let Some(id) = self.xml {
            args.push_str(&format!(", _unjwCurrent{id}"));
        }
        args
    }

    fn parameters(self) -> String {
        let mut params = String::new();
        if self.parent.is_some() {
            params.push_str(", jakarta.servlet.jsp.tagext.Tag parent");
        }
        if self.xml.is_some() {
            params.push_str(", Object node");
        }
        match self.attributes {
            ScriptArguments::None => {}
            ScriptArguments::Direct(count) => {
                for i in 0..count {
                    params.push_str(&format!(", java.lang.String _unjwAttr{i}"));
                }
            }
            ScriptArguments::TagFile => params.push_str(", java.lang.Object[] _unjwValues"),
            ScriptArguments::TagAttribute { text } => {
                params.push_str(", java.lang.Object _unjwHandler");
                if text {
                    params.push_str(", java.lang.String _unjwValue");
                }
            }
            ScriptArguments::Array => params.push_str(", java.lang.String[] _unjwAttrs"),
        }
        params
    }
}

impl Page<'_> {
    fn script_value(&mut self, value: ScriptValue) -> Result<String> {
        let context = self.scripts.context;
        self.script_call(value, context, context.arguments())
    }

    fn script_call(&mut self, value: ScriptValue, context: ContextArgs, args: String) -> Result<String> {
        let Some(Part::Script(_, _, fragments)) = self.parts.last_mut() else {
            anyhow::bail!("missing JSP script context")
        };
        let index = self.scripts.fragments.len();
        let ty = match value {
            ScriptValue::Attribute(_) => "java.lang.String",
            ScriptValue::Test(_) => "boolean",
            ScriptValue::Bound(_) => "int",
            ScriptValue::Raw(_) | ScriptValue::BeanLookup(..) | ScriptValue::Classic(_) => "Object",
            ScriptValue::Loop(ref spec) => {
                self.scripts.cursor_methods |= spec.items.is_some();
                self.scripts.status_methods |= spec.status.is_some();
                "Object"
            }
        };
        self.scripts.fragments.push((Some(ty.into()), context));
        fragments.push(ScriptFragment {
            arguments: context.attributes,
            parent: context.parent.is_some(),
            xml: context.xml.is_some(),
            id: index,
            parts: Vec::new(),
            control: false,
            value: Some(value),
        });
        Ok(format!(
            "_unjwRender{index}(request, response, out, _unjwScope, _unjwProperties, pageContext, _unjwInvocation{args})"
        ))
    }

    // A classic tag can evaluate its body repeatedly. Java locals from the
    // surrounding method remain writable, so a JspFragment cannot capture it.
    pub(super) fn push_custom(&mut self, mut handler: Box<CustomTag>) -> Result<()> {
        let script_body = handler.body.iter().any(scripted);
        if !self.open.is_empty() || !(script_body || handler.scripted_attributes(scripted)) {
            self.parts.push(Part::CustomTag(handler));
            return Ok(());
        }
        let mut context = self.scripts.context;
        let mut args = context.arguments();
        let slot = context.first_argument();
        for (stage, attr) in handler.split_attributes(slot, scripted) {
            let index = self.scripts.tag_count;
            self.scripts.tag_count += 1;
            self.script("scriptlet", "")?;
            let call = self.script_call(ScriptValue::Classic(Box::new(stage)), context, args)?;
            self.script("scriptlet", &format!("Object _unjwHandler{index} = {call};"))?;
            args = format!("{}, _unjwHandler{index}", context.arguments());
            context.attributes = ScriptArguments::TagAttribute {
                text: matches!(attr, ScriptAttribute::Body(_)),
            };
            match attr {
                ScriptAttribute::Body(parts) => {
                    args.push_str(", ");
                    args.push_str(&self.named_text(parts)?);
                }
                ScriptAttribute::Setter { owner, setter, source } => {
                    self.script("scriptlet", &format!(
                        "(({owner})_unjwHandler{index}).{setter}(({source}\n));"
                    ))?;
                }
                ScriptAttribute::Dynamic { name, uri, source } => {
                    let name = java_string(&name);
                    let uri = uri.as_deref().map(java_string).unwrap_or_else(|| "null".into());
                    self.script("scriptlet", &format!(
                        "((jakarta.servlet.jsp.tagext.DynamicAttributes)_unjwHandler{index}).setDynamicAttribute({uri}, {name}, ({source}\n));"
                    ))?;
                }
            }
        }
        if !script_body {
            return self.emit_action(Part::CustomTag(handler), context, args, false);
        }
        let body = std::mem::take(&mut handler.body);
        let id = self.scripts.tag_count;
        self.scripts.tag_count += 1;
        self.script("scriptlet", "{")?;
        let call = self.script_call(ScriptValue::Classic(handler), context, args)?;
        self.script("scriptlet", &format!(r#"
            jakarta.servlet.jsp.tagext.Tag _unjwTag{id} = (jakarta.servlet.jsp.tagext.Tag){call};
            boolean _unjwStop{id} = false;
            try {{
                int _unjwStart{id} = _unjwTag{id}.doStartTag();
                if (_unjwStart{id} != 0) {{
                    boolean _unjwPushed{id} = false;
                    try {{
                        if (_unjwStart{id} == 2) {{
                            if (!(_unjwTag{id} instanceof jakarta.servlet.jsp.tagext.BodyTag))
                                throw new jakarta.servlet.jsp.JspException();
                            jakarta.servlet.jsp.tagext.BodyTag _unjwBody{id} = (jakarta.servlet.jsp.tagext.BodyTag)_unjwTag{id};
                            jakarta.servlet.jsp.tagext.BodyContent _unjwBuffer{id} = pageContext.pushBody();
                            _unjwPushed{id} = true;
                            out = _unjwBuffer{id};
                            _unjwBody{id}.setBodyContent(_unjwBuffer{id});
                            _unjwBody{id}.doInitBody();
                        }}
                        boolean _unjwAgain{id} = true;
                        while (_unjwAgain{id}) {{
        "#))?;
        let outer = self.scripts.context.parent.replace(id);
        self.script_parts(body)?;
        self.script("scriptlet", "")?;
        self.scripts.context.parent = outer;
        self.script("scriptlet", &format!(r#"
                            _unjwAgain{id} = _unjwTag{id} instanceof jakarta.servlet.jsp.tagext.IterationTag
                                && ((jakarta.servlet.jsp.tagext.IterationTag)_unjwTag{id}).doAfterBody() == 2;
                        }}
                    }} finally {{
                        if (_unjwPushed{id}) out = pageContext.popBody();
                    }}
                }}
                _unjwStop{id} = _unjwTag{id}.doEndTag() == 5;
            }} catch (Throwable _unjwFailure{id}) {{
                if (_unjwTag{id} instanceof jakarta.servlet.jsp.tagext.TryCatchFinally)
                    ((jakarta.servlet.jsp.tagext.TryCatchFinally)_unjwTag{id}).doCatch(_unjwFailure{id});
                else throw _unjwFailure{id};
            }} finally {{
                if (_unjwTag{id} instanceof jakarta.servlet.jsp.tagext.TryCatchFinally)
                    ((jakarta.servlet.jsp.tagext.TryCatchFinally)_unjwTag{id}).doFinally();
                _unjwTag{id}.release();
            }}
            if (_unjwStop{id}) throw new jakarta.servlet.jsp.SkipPageException();
        }}"#))
    }

    pub(super) fn push_bean(
        &mut self,
        id: String,
        scope: Scope,
        class: Option<String>,
        ty: String,
        body: Vec<Part>,
    ) -> Result<()> {
        if !self.open.is_empty() || !body.iter().any(scripted) {
            self.parts.push(Part::UseBean(id, scope, class, ty, body));
            return Ok(());
        }
        // Look up once. The typed Java local must survive replacement or
        // removal of the attribute by the initialization body.
        self.script("scriptlet", "")?;
        let lookup = self.script_value(ScriptValue::BeanLookup(
            id.clone(),
            scope,
            class.clone(),
            ty.clone(),
        ))?;
        let ty = ty.replace('/', ".");
        self.script("scriptlet", &format!("{ty} {id} = ({ty}){lookup};"))?;
        if let Some(class) = class {
            let class = class.replace('/', ".");
            let key = java_string(&id);
            let field = match scope {
                Scope::Page => "PAGE_SCOPE",
                Scope::Request => "REQUEST_SCOPE",
                Scope::Session => "SESSION_SCOPE",
                Scope::Application => "APPLICATION_SCOPE",
            };
            self.script(
                "scriptlet",
                &format!(
                    "if ({id} == null) {{
                    {id} = new {class}();
                    pageContext.setAttribute({key}, {id}, PageContext.{field});"
                ),
            )?;
        } else {
            // A type-only declaration cannot instantiate a bean. Compile its
            // body for Java diagnostics, but never initialize an existing one.
            self.script("scriptlet", &format!(
                "if ({id} == null) throw new java.lang.InstantiationException(\"bean {id} not found within scope\");
                 if (false) {{"
            ))?;
        }
        self.script_branch(body)
    }

    // Keep Java statements and surrounding Java locals in the same frame.
    // All generated locals include the loop id for nested and sibling tags.
    pub(super) fn push_loop(&mut self, mut spec: Box<Iteration>, body: Vec<Part>) -> Result<()> {
        let deferred = spec.binds_variable();
        self.unbound_deferred |= spec.deferred.is_some() && !deferred;
        let bind = spec.binding_method();
        if deferred {
            self.custom_tags = true;
            self.deferred_names.insert(spec.var.clone().context("missing deferred loop variable")?);
        }
        if !self.open.is_empty() || !body.iter().any(scripted) {
            self.parts.push(Part::Loop(spec, body));
            return Ok(());
        }
        let xml = matches!(spec.items, Some(Value::XPath(_)));
        let id = self.scripts.loop_count;
        self.scripts.loop_count += 1;
        let items = spec.items.is_some();
        let name = spec.var.as_deref().map(java_string);
        let status = spec.status.as_deref().map(java_string);
        let bounds = [
            ("begin", spec.begin.take(), 0, 0),
            ("end", spec.end.take(), i32::MAX, 0),
            ("step", spec.step.take(), 1, 1),
        ];
        let skip = bounds[0].1.is_some();
        let stride = bounds[2].1.is_some();
        self.script("scriptlet", "{")?;
        if items || status.is_some() {
            let cursor = self.script_value(ScriptValue::Loop(spec))?;
            if deferred {
                self.script("scriptlet", &format!(
                    "DeferredLoop _unjwLoop{id} = (DeferredLoop){cursor}; Object _unjwCursor{id} = _unjwLoop{id}.cursor;"
                ))?;
            } else {
                self.script("scriptlet", &format!("Object _unjwCursor{id} = {cursor};"))?;
            }
        }
        let mut supplied = Vec::new();
        for (key, value, default, min) in bounds {
            supplied.push(if value.is_some() {
                format!("java.lang.Integer.valueOf(_unjw{key}{id})")
            } else {
                "null".to_string()
            });
            let mut check = String::new();
            let expression = match value {
                None => default.to_string(),
                Some(Value::Literal(n)) => n.parse::<i32>()?.to_string(),
                Some(value) => {
                    let error = if min == 1 { "<= 0" } else { "< 0" };
                    check = format!(
                        "if (_unjw{key}{id} < {min}) throw new jakarta.servlet.jsp.JspTagException(\"'{key}' {error}\");"
                    );
                    self.script_value(ScriptValue::Bound(Box::new(value)))?
                }
            };
            self.script(
                "scriptlet",
                &format!("int _unjw{key}{id} = {expression}; {check}"),
            )?;
        }
        let scoped = name.is_some() || status.is_some();
        if scoped {
            self.script("scriptlet", "try {")?;
        }
        // Don't advance one-shot iterators for an empty interval.
        if items && skip {
            self.script(
                "scriptlet",
                &format!(
                    "if (_unjwbegin{id} <= _unjwend{id}) _unjwSkip(_unjwCursor{id}, _unjwbegin{id});"
                ),
            )?;
        }
        let var = format!("_unjwIndex{id}");
        let condition = if items || status.is_some() {
            let mut initial = format!("_unjwbegin{id} <= _unjwend{id}");
            if items {
                initial.push_str(&format!(" && _unjwHas(_unjwCursor{id}, _unjwbegin{id})"));
            }
            self.script("scriptlet", &format!("boolean _unjwMore{id} = {initial};"))?;
            if items {
                // The body can exhaust the same iterator. doAfterBody checks
                // it again, even if the previously computed last was false.
                format!(
                    "_unjwMore{id} && ({var} == _unjwbegin{id} || (_unjwHas(_unjwCursor{id}, (int){var}) && {var} <= _unjwend{id}))"
                )
            } else {
                format!("{var} <= _unjwend{id}")
            }
        } else {
            format!("{var} <= _unjwend{id}")
        };
        if status.is_some() {
            self.script(
                "scriptlet",
                &format!(
                    "Object _unjwStatus{id} = null; int _unjwCount{id} = 0;
                 if (_unjwMore{id}) _unjwStatus{id} = _unjwNewStatus({});",
                    supplied.join(", ")
                ),
            )?;
        }
        // A long counter also terminates when end is Integer.MAX_VALUE.
        self.script(
            "scriptlet",
            &format!("for (long {var} = _unjwbegin{id}; {condition}; {var} += _unjwstep{id}) {{"),
        )?;
        let current = if items {
            format!("_unjwTake(_unjwCursor{id}, (int){var})")
        } else {
            format!("java.lang.Integer.valueOf((int){var})")
        };
        if items || scoped {
            self.script("scriptlet", &format!("Object _unjwCurrent{id} = {current};"))?;
        }
        if deferred {
            self.script("scriptlet", &format!("_unjwLoop{id}.{bind}((int){var});"))?;
        } else if let Some(name) = &name {
            self.script(
                "scriptlet",
                &format!("pageContext.setAttribute({name}, _unjwCurrent{id});"),
            )?;
        }
        if items && stride {
            self.script("scriptlet", &format!("_unjwSkip(_unjwCursor{id}, java.lang.Math.min(_unjwstep{id} - 1, _unjwend{id} - (int){var}));"))?;
        }
        // calibrateLast checks the iterator before the inclusive end.
        let next = format!("{var} + _unjwstep{id}");
        let probe = format!("_unjwHas(_unjwCursor{id}, (int)({next}))");
        if let Some(status) = &status {
            let mut last = format!("{next} > _unjwend{id}");
            if items {
                last = format!("!{probe} || {last}");
            }
            self.script("scriptlet", &format!(
                "_unjwCount{id}++;
                 boolean _unjwLast{id} = {last};
                 _unjwUpdate(_unjwStatus{id}, _unjwCurrent{id}, (int){var}, _unjwCount{id}, _unjwCount{id} == 1, _unjwLast{id});
                 pageContext.setAttribute({status}, _unjwStatus{id});"
            ))?;
        } else if items {
            self.script("scriptlet", &format!("{probe};"))?;
        }
        let outer = self.scripts.context.xml;
        if xml {
            self.scripts.context.xml = Some(id);
        }
        self.script_parts(body)?;
        if xml {
            // Flush trailing actions before restoring the enclosing node.
            self.script("scriptlet", "")?;
            self.scripts.context.xml = outer;
        }
        if status.is_some() {
            // Aliases observe the increment before the next hasNext call.
            self.script("scriptlet", &format!(
                "_unjwUpdate(_unjwStatus{id}, _unjwCurrent{id}, (int){var} + _unjwstep{id} - 1,
                            _unjwCount{id} + 1, _unjwCount{id} == 1 && _unjwstep{id} == 1, _unjwLast{id});"
            ))?;
        }
        self.script("scriptlet", "}")?;
        if scoped {
            self.script("scriptlet", "} finally {")?;
            if deferred {
                self.script("scriptlet", &format!("_unjwLoop{id}.restore();"))?;
            }
            for key in name.iter().chain(&status) {
                self.script(
                    "scriptlet",
                    &format!("pageContext.removeAttribute({key}, PageContext.PAGE_SCOPE);"),
                )?;
            }
            self.script("scriptlet", "}")?;
        }
        self.script("scriptlet", "}")
    }

    pub(super) fn push_capture(&mut self, target: Capture, body: Vec<Part>) -> Result<()> {
        if !self.open.is_empty() || !body.iter().any(scripted) {
            self.parts.push(Part::Capture { target, body });
            return Ok(());
        }
        let id = self.scripts.tag_count;
        self.scripts.tag_count += 1;
        self.script("scriptlet", "{")?;
        let finish = match target {
            Capture::Set(name, scope) => {
                let field = match scope.unwrap_or(Scope::Page) {
                    Scope::Page => "PAGE_SCOPE",
                    Scope::Request => "REQUEST_SCOPE",
                    Scope::Session => "SESSION_SCOPE",
                    Scope::Application => "APPLICATION_SCOPE",
                };
                let key = java_string(&name);
                format!("pageContext.setAttribute({key}, _unjwText{id}, PageContext.{field});")
            }
            Capture::Output(value, escape) => {
                // A non-null value suppresses the body, including an empty
                // string. Both attributes are evaluated before any body code.
                let raw = match value {
                    Some(value) => self.script_value(ScriptValue::Raw(Box::new(value)))?,
                    None => "null".into(),
                };
                let flag = match escape {
                    Value::Boolean(flag) => flag.to_string(),
                    value => self.script_value(ScriptValue::Test(Box::new(value)))?,
                };
                self.script("scriptlet", &format!(
                    "Object _unjwValue{id} = {raw};
                     boolean _unjwEscape{id} = {flag};
                     if (_unjwValue{id} == null) {{"
                ))?;
                format!(
                    "_unjwValue{id} = _unjwText{id};
                     }}
                     unjw.internal.JstlFormat.writeOut(out, _unjwValue{id}, null, _unjwEscape{id});"
                )
            }
        };
        self.capture_text(id, body, true)?;
        self.script("scriptlet", &format!("{finish} }}"))
    }

    // JSTL trims the rendered value. jsp:attribute trims only template
    // whitespace at translation time and must preserve spaces written by Java.
    fn capture_text(&mut self, id: usize, body: Vec<Part>, trim: bool) -> Result<()> {
        self.script("scriptlet", &format!(
            "jakarta.servlet.jsp.tagext.BodyContent _unjwCapture{id} = pageContext.pushBody();
             out = _unjwCapture{id};
             String _unjwText{id};
             try {{"
        ))?;
        self.script_parts(body)?;
        let suffix = if trim { ".trim()" } else { "" };
        self.script("scriptlet", &format!(
            "_unjwText{id} = _unjwCapture{id}.getString(){suffix};
             }} finally {{ out = pageContext.popBody(); }}"
        ))
    }

    fn named_text(&mut self, body: Vec<Part>) -> Result<String> {
        if !body.iter().any(scripted) {
            return self.script_value(ScriptValue::Attribute(Box::new(ActionValue::Body(body))));
        }
        let id = self.scripts.tag_count;
        self.scripts.tag_count += 1;
        self.capture_text(id, body, false)?;
        Ok(format!("_unjwText{id}"))
    }

    pub(super) fn push_catch(&mut self, var: Option<String>, body: Vec<Part>) -> Result<()> {
        if !self.open.is_empty() || !body.iter().any(scripted) {
            self.parts.push(Part::Catch(var, body));
            return Ok(());
        }
        let id = self.scripts.tag_count;
        self.scripts.tag_count += 1;
        // Keep the previous page value visible until the body finishes.
        // Finally also runs when a nested action exits the service early.
        let (start, end) = if let Some(name) = var {
            let key = java_string(&name);
            (
                format!("{{ boolean _unjwCaught{id} = false; try {{"),
                format!(
                    "}} catch (Throwable _unjwThrown{id}) {{
                        pageContext.setAttribute({key}, _unjwThrown{id}, PageContext.PAGE_SCOPE);
                        _unjwCaught{id} = true;
                    }} finally {{
                        if (!_unjwCaught{id}) pageContext.removeAttribute({key}, PageContext.PAGE_SCOPE);
                    }} }}"
                ),
            )
        } else {
            ("try {".into(), format!("}} catch (Throwable _unjwThrown{id}) {{}}"))
        };
        self.script("scriptlet", &start)?;
        self.script_parts(body)?;
        self.script("scriptlet", &end)
    }

    // Keep ordinary choices in the bytecode emitter. A choice containing
    // Java must instead branch in the source method to preserve its locals.
    pub(super) fn push_choice(&mut self, part: Part) -> Result<()> {
        if !self.open.is_empty() || !scripted(&part) {
            self.parts.push(part);
            return Ok(());
        }
        let Part::Choose {
            branches,
            otherwise,
        } = part
        else {
            unreachable!()
        };
        let selected = format!("_unjwChosen{}", self.scripts.fragments.len());
        self.script("scriptlet", &format!("{{ boolean {selected} = false;"))?;
        for (space, test, body) in branches {
            // Inter-branch whitespace is output even after a previous match.
            self.parts.extend(space);
            self.script("scriptlet", "")?;
            let call = self.script_value(ScriptValue::Test(Box::new(test)))?;
            self.script(
                "scriptlet",
                &format!("if (!{selected} && {call}) {{ {selected} = true;"),
            )?;
            self.script_branch(body)?;
        }
        if let Some((space, body)) = otherwise {
            self.parts.extend(space);
            self.script("scriptlet", &format!("if (!{selected}) {{"))?;
            self.script_branch(body)?;
        }
        self.script("scriptlet", "}")
    }

    fn script_branch(&mut self, body: Vec<Part>) -> Result<()> {
        self.script_parts(body)?;
        self.script("scriptlet", "}")
    }

    fn script_parts(&mut self, body: Vec<Part>) -> Result<()> {
        for part in body {
            match part {
                Part::ScriptSource(source) => self.script("scriptlet", &source)?,
                dispatch @ Part::Dispatch { .. } => self.push_dispatch(dispatch)?,
                Part::Element(node) => self.push_element(node)?,
                Part::SetPropertyBody(id, key, body) => self.push_setter_body(id, key, body)?,
                Part::TagFile(tag) => self.push_tag_file(tag)?,
                Part::CustomTag(handler) => self.push_custom(handler)?,
                Part::Catch(var, body) => self.push_catch(var, body)?,
                Part::Capture { target, body } => self.push_capture(target, body)?,
                choice @ Part::Choose { .. } => self.push_choice(choice)?,
                Part::Loop(spec, body) => self.push_loop(spec, body)?,
                Part::UseBean(id, scope, class, ty, body) => {
                    self.push_bean(id, scope, class, ty, body)?
                }
                part if inlineable(&part, true) => self.parts.push(part),
                _ => anyhow::bail!("unsupported action in a JSP branch containing Java source"),
            }
        }
        Ok(())
    }

    pub(super) fn script(&mut self, kind: &str, body: &str) -> Result<()> {
        ensure!(
            !self.scripts.disabled && self.tag_file.is_none(),
            "JSP scripting disabled"
        );
        ensure!(
            super::conditional::Open::accepts_script(&self.open, self.catalog),
            "unsupported JSP scripting inside a tag"
        );
        if kind == "declaration" {
            self.scripts.declarations.push_str(body);
            self.scripts.declarations.push('\n');
            return Ok(());
        }
        self.custom_tags = true;
        if !self.open.is_empty() {
            // Keep the source until the complete conditional is available.
            // The outer block supplies the lexical scope of the scriptlet.
            let source = if kind == "expression" {
                format!("out.print({body}\n);")
            } else {
                body.to_owned()
            };
            self.parts.push(Part::ScriptSource(source));
            return Ok(());
        }
        // A block spans Java statements separated by precompiled actions.
        let start = self.parts.iter().rposition(|part| match part {
            Part::UseBean(_, _, _, _, body) => !body.iter().all(|p| inlineable(p, false)),
            _ => !inlineable(part, true),
        });
        if let Some(i) = start
            && matches!(self.parts[i], Part::Script(..))
        {
            let gap = self.parts.split_off(i + 1);
            let Part::Script(id, _, fragments) = &mut self.parts[i] else {
                unreachable!()
            };
            let block = &mut self.scripts.blocks[*id];
            if gap.iter().any(|part| !matches!(part, Part::Text(_))) {
                let mut emit = |parts: Vec<Part>| {
                    if parts.is_empty() {
                        return;
                    }
                    let fragment = self.scripts.fragments.len();
                    let control = !matches!(parts.as_slice(), [Part::UseBean(..)])
                        && parts.iter().any(|part| !inlineable(part, false));
                    let result = if let [Part::UseBean(name, _, _, ty, _)] = parts.as_slice() {
                        let ty = ty.replace('/', ".");
                        block.push_str(&format!("{ty} {name} = "));
                        Some(ty)
                    } else if control {
                        block.push_str("if (");
                        Some("boolean".into())
                    } else {
                        None
                    };
                    let context = self.scripts.context;
                    self.scripts.fragments.push((result, context));
                    let args = context.arguments();
                    fragments.push(ScriptFragment {
                        arguments: ScriptArguments::None,
                        parent: context.parent.is_some(),
                        xml: context.xml.is_some(),
                        id: fragment,
                        parts,
                        control,
                        value: None,
                    });
                    block.push_str(&format!("_unjwRender{fragment}(request, response, out, _unjwScope, _unjwProperties, pageContext, _unjwInvocation{args})"));
                    if control {
                        block.push_str(") { _unjwStopped[0] = true; return; }\n");
                    } else {
                        block.push_str(";\n");
                    }
                };
                let mut pending = Vec::new();
                for part in gap {
                    if matches!(part, Part::UseBean(..)) {
                        emit(std::mem::take(&mut pending));
                        emit(vec![part]);
                    } else {
                        pending.push(part);
                    }
                }
                emit(pending);
            } else {
                for part in gap {
                    let Part::Text(text) = part else {
                        unreachable!()
                    };
                    block.push_str(&format!("out.write({});\n", java_string(&text)));
                }
            }
        } else {
            // Java locals retain the original object even if a later action
            // replaces or removes its page attribute.
            let mut beans = vec![];
            for part in &self.parts {
                if let Part::UseBean(name, _, _, ty, _) = part {
                    beans.push((name.clone(), ty.clone()));
                }
            }
            self.parts
                .push(Part::Script(self.scripts.blocks.len(), beans, Vec::new()));
            self.scripts.blocks.push(String::new());
        }
        let block = self.scripts.blocks.last_mut().unwrap();
        if kind == "expression" {
            block.push_str("out.print(");
            block.push_str(body);
            block.push_str("\n);\n");
        } else {
            block.push_str(body);
            block.push('\n');
        }
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Sources {
    files: Vec<(String, String, Vec<u16>)>,
    deferred_loop: bool,
    resolver_registration: Option<bool>,
    resolver_candidates: Vec<usize>,
}

impl Sources {
    fn scan_sources(&mut self, release: crate::java::JavaVersion) {
        if self.resolver_registration != Some(true)
            && self.resolver_candidates.drain(..)
                .any(|i| resolver::in_source(&self.files[i].2, release))
        {
            self.resolver_registration = Some(true);
        }
    }

    // Only unbound deferred loops need this information before script compilation.
    pub(super) fn has_resolver<R: Read + Seek>(
        &mut self,
        archive: &mut BinaryArchive<R>,
    ) -> Result<bool> {
        let release = crate::java::JavaVersion::from_release(archive.target_release())
            .context("unsupported JSP Java release")?;
        self.scan_sources(release);
        if let Some(found) = self.resolver_registration {
            return Ok(found);
        }
        for (unit, entry) in super::application_classes(archive).1 {
            if resolver::in_class(&archive.read_entry(unit, entry)?) {
                self.resolver_registration = Some(true);
                return Ok(true);
            }
        }
        self.resolver_registration = Some(false);
        Ok(false)
    }

    pub(super) fn deferred_loop(&mut self) {
        self.deferred_loop = true;
    }

    pub(super) fn add(
        &mut self,
        page: &str,
        path: &str,
        scripts: Scripts,
        parts: &[Part],
        session: bool,
    ) -> Option<String> {
        if scripts.declarations.is_empty() && scripts.blocks.is_empty() {
            return None;
        }
        let parent = format!("{page}Scripts");
        let name = parent.rsplit('/').next().unwrap();
        let mut text = String::from(
            "package unjw.pages;\nimport jakarta.servlet.*;\nimport jakarta.servlet.http.*;\nimport jakarta.servlet.jsp.*;\n",
        );
        for import in scripts.imports {
            text.push_str(&format!("import {import};\n"));
        }
        text.push_str(&format!(
            "public abstract class {name} extends unjw.internal.HttpJspBase {{\n{}\n",
            scripts.declarations
        ));
        if scripts.cursor_methods {
            text.push_str("protected abstract boolean _unjwHas(Object cursor, int index);\nprotected abstract Object _unjwTake(Object cursor, int index);\nprotected abstract Object _unjwSkip(Object cursor, int count);\n");
        }
        if scripts.status_methods {
            text.push_str("protected abstract Object _unjwNewStatus(java.lang.Integer begin, java.lang.Integer end, java.lang.Integer step);\nprotected abstract void _unjwUpdate(Object status, Object current, int index, int count, boolean first, boolean last);\n");
        }
        for (id, (result, context)) in scripts.fragments.iter().enumerate() {
            let ty = result.as_deref().unwrap_or("void");
            let args = context.parameters();
            text.push_str(&format!("protected abstract {ty} _unjwRender{id}(HttpServletRequest request, HttpServletResponse response, JspWriter out, Object scope, Object properties, PageContext pageContext, Object invocation{args}) throws Throwable;\n"));
        }
        for part in parts {
            let Part::Script(id, beans, fragments) = part else {
                continue;
            };
            let body = &scripts.blocks[*id];
            let (control, packed) = script_layout(beans.len(), fragments);
            let mut parameters = String::new();
            if packed {
                parameters.push_str(", java.lang.Object[] _unjwBeans");
            } else {
                for (name, ty) in beans {
                    parameters.push_str(&format!(", {} {name}", ty.replace('/', ".")));
                }
            }
            if !fragments.is_empty() {
                parameters.push_str(", Object _unjwScope, Object _unjwProperties, Object _unjwInvocation");
            }
            if control {
                parameters.push_str(", boolean[] _unjwStopped");
            }
            text.push_str(&format!("protected final void _unjwBlock{id}(HttpServletRequest request, HttpServletResponse response, JspWriter out, PageContext pageContext{parameters}) throws Throwable {{\nObject page=this;\nServletConfig config=getServletConfig();\nServletContext application=getServletContext();\n"));
            if session {
                text.push_str("HttpSession session=request.getSession();\n");
            }
            if packed {
                for (index, (name, ty)) in beans.iter().enumerate() {
                    let ty = ty.replace('/', ".");
                    text.push_str(&format!("{ty} {name} = ({ty}) _unjwBeans[{index}];\n"));
                }
            }
            text.push_str(body);
            text.push_str("}\n");
        }
        text.push_str("}\n");
        // Do not tokenize unrelated scriptlets a second time. Unicode escapes
        // may spell part of a method name, including inside a string literal.
        if text.contains("ELResolver") || text.contains("JspApplicationContext") || text.contains('\\') {
            self.resolver_candidates.push(self.files.len());
        }
        self.files.push((
            path.into(),
            format!("{name}.java"),
            text.encode_utf16().collect(),
        ));
        Some(parent)
    }
    pub(super) fn compile<R: Read + Seek>(
        mut self,
        archive: &mut BinaryArchive<R>,
        classes: &mut BTreeMap<String, Vec<u8>>,
        provider: bool,
    ) -> Result<()> {
        if self.files.is_empty() && !self.deferred_loop {
            return Ok(());
        }
        let release = crate::java::JavaVersion::from_release(archive.target_release())
            .context("unsupported JSP Java release")?;
        let mut cp = ClassPath::with_platform(release);
        // Keep the full resolver chain reachable for application registrations,
        // including those in JSP declarations and scriptlets.
        if self.deferred_loop {
            self.scan_sources(release);
        }
        for (unit, entry) in super::application_classes(archive).1 {
            let name = archive.units()[unit].entries[entry].name.clone();
            let bytes = archive.read_entry(unit, entry)?;
            if self.deferred_loop
                && self.resolver_registration.is_none()
                && resolver::in_class(&bytes)
            {
                self.resolver_registration = Some(true);
            }
            cp.add_class_directory(&[(name, bytes)], release, false)?;
        }
        if self.deferred_loop {
            for (name, bytes) in emit::jsp::deferred::generate(
                release.release(),
                self.resolver_registration == Some(true) || provider,
                provider,
            )? {
                if !self.files.is_empty() {
                    cp.add_class_directory(&[(format!("{name}.class"), bytes.clone())], release, false)?;
                }
                ensure!(classes.insert(name.into(), bytes).is_none(), "duplicate JSP class {name}");
            }
            if self.files.is_empty() {
                return Ok(());
            }
        }
        // Compiler-only declaration. The implementation is a runtime builtin.
        let base:Vec<u16>="package unjw.internal; public abstract class HttpJspBase extends jakarta.servlet.http.HttpServlet implements jakarta.servlet.jsp.HttpJspPage { public void jspInit() {} public void jspDestroy() {} }".encode_utf16().collect();
        let mut files: Vec<_> = self
            .files
            .iter()
            .map(|(_, name, text)| SourceFile {
                file_name: name,
                text,
            })
            .collect();
        files.push(SourceFile {
            file_name: "HttpJspBase.java",
            text: &base,
        });
        let format: Vec<u16> = "package unjw.internal; public final class JstlFormat { public static native void writeOut(Object sink, Object value, String fallback, boolean escape); }".encode_utf16().collect();
        files.push(SourceFile {
            file_name: "JstlFormat.java",
            text: &format,
        });
        let outputs = emit::compile(&files, release, &cp).map_err(|err| {
            let path = err
                .downcast_ref::<emit::CompileError>()
                .and_then(|e| self.files.get(e.source_index))
                .map_or("JSP", |entry| entry.0.as_str());
            err.context(format!("compiling Java source in {path}"))
        })?;
        for out in outputs {
            if out.source_index >= self.files.len() {
                continue;
            }
            let prefix = self
                .files
                .get(out.source_index)
                .context("unknown JSP source")?
                .1
                .trim_end_matches(".java");
            let expected = format!("unjw/pages/{prefix}");
            ensure!(
                out.internal_name == expected
                    || out.internal_name.starts_with(&format!("{expected}$")),
                "unexpected JSP class {}",
                out.internal_name
            );
            ensure!(
                classes.insert(out.internal_name, out.bytes).is_none(),
                "duplicate JSP class"
            );
        }
        Ok(())
    }
}
