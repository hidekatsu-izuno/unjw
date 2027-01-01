//! A TLD fixes the overload. Arguments still run in source order at render
//! time and a null result must reach EL before the output conversion.
use super::{ActionValue, Code, Helpers, Pool, Value};
use anyhow::{Result, bail, ensure};

// TLD names use Java source syntax, including trailing array brackets.
// Retain the descriptor so the method and its argument conversions agree.
pub(super) struct Kind(pub(super) String);

impl Kind {
    pub(super) fn parse(name: &str) -> Result<Self> {
        let mut base = name.trim();
        let mut dimensions = 0;
        while let Some(element) = base.strip_suffix("[]") {
            base = element.trim_end();
            dimensions += 1;
        }
        ensure!(dimensions <= 255, "too many TLD array dimensions");
        let mut descriptor = "[".repeat(dimensions);
        let reference;
        descriptor.push_str(match base {
            "boolean" => "Z",
            "byte" => "B",
            "short" => "S",
            "char" => "C",
            "int" => "I",
            "long" => "J",
            "float" => "F",
            "double" => "D",
            "void" => bail!("unsupported TLD type {name}"),
            _ => {
                ensure!(
                    base.split('.').all(|part| {
                        let mut chars = part.chars();
                        let initial = |ch: char| ch.is_alphabetic() || matches!(ch, '_' | '$');
                        chars.next().is_some_and(initial)
                            && chars.all(|ch| initial(ch) || ch.is_alphanumeric())
                    }),
                    "invalid TLD type {name}"
                );
                reference = format!("L{};", base.replace('.', "/"));
                &reference
            }
        });
        Ok(Self(descriptor))
    }

    pub(super) fn emit(
        &self,
        arg: &Value,
        pool: &mut Pool,
        code: &mut Code,
        helpers: &mut Helpers<'_>,
    ) -> Result<()> {
        match self.descriptor() {
            "Ljava/lang/String;" => arg.emit(pool, code, helpers),
            "Ljava/lang/Object;" => arg.emit_raw(pool, code, helpers),
            "I" => arg.emit_integer_argument(pool, code, helpers),
            "Z" => arg.test(pool, code, helpers),
            d => {
                arg.emit_raw(pool, code, helpers)?;
                let method = match d {
                    "B" => "byteArgument",
                    "S" => "shortArgument",
                    "C" => "charArgument",
                    "J" => "longArgument",
                    "F" => "floatArgument",
                    "D" => "doubleArgument",
                    _ => {
                        let class = if d.starts_with('[') {
                            d
                        } else {
                            &d[1..d.len() - 1]
                        };
                        let index = pool.class(class)?;
                        code.indexed(0x13, index, 0, 1)?;
                        code.indexed(
                            0xb8,
                            pool.member(
                                10,
                                "unjw/internal/ElIndex",
                                "coerce",
                                "(Ljava/lang/Object;Ljava/lang/Class;)Ljava/lang/Object;",
                            )?,
                            2,
                            1,
                        )?;
                        return code.indexed(0xc0, index, 1, 1);
                    }
                };
                code.indexed(
                    0xb8,
                    pool.member(
                        10,
                        "unjw/internal/ElIndex",
                        method,
                        &format!("(Ljava/lang/Object;){d}"),
                    )?,
                    1,
                    self.slots(),
                )
            }
        }
    }

    pub(super) fn slots(&self) -> u16 {
        if matches!(self.descriptor(), "J" | "D") {
            2
        } else {
            1
        }
    }
    pub(super) fn is_fragment(&self) -> bool {
        self.descriptor() == "Ljakarta/servlet/jsp/tagext/JspFragment;"
    }
    fn descriptor(&self) -> &str {
        &self.0
    }
}

pub(crate) struct TagFunction {
    owner: String,
    method: String,
    params: Vec<Kind>,
    result: Kind,
}

impl TagFunction {
    pub(crate) fn new(owner: &str, method: &str, params: &str, result: &str) -> Result<Self> {
        let params = if params.trim().is_empty() {
            vec![]
        } else {
            params
                .split(',')
                .map(Kind::parse)
                .collect::<Result<Vec<_>>>()?
        };
        ensure!(
            params.iter().map(|p| usize::from(p.slots())).sum::<usize>() <= 255,
            "too many TLD function parameters"
        );
        Ok(Self {
            owner: owner.replace('.', "/"),
            method: method.into(),
            params,
            result: Kind::parse(result)?,
        })
    }

    pub(crate) fn call(self, args: Vec<Value>) -> Result<Value> {
        ensure!(
            args.len() == self.params.len(),
            "TLD function {} expects {} arguments",
            self.method,
            self.params.len()
        );
        Ok(Value::TagFunction(Box::new(self), args))
    }

    pub(super) fn emit(
        &self,
        args: &[Value],
        pool: &mut Pool,
        code: &mut Code,
        helpers: &mut Helpers<'_>,
    ) -> Result<()> {
        let mut descriptor = String::from("(");
        for (arg, ty) in args.iter().zip(&self.params) {
            descriptor.push_str(ty.descriptor());
            ty.emit(arg, pool, code, helpers)?;
        }
        descriptor.push(')');
        descriptor.push_str(self.result.descriptor());
        code.indexed(
            0xb8,
            pool.member(10, &self.owner, &self.method, &descriptor)?,
            self.params.iter().map(|p| p.slots()).sum(),
            self.result.slots(),
        )?;
        self.result.box_value(pool, code)
    }
}

impl Kind {
    pub(super) fn box_value(&self, pool: &mut Pool, code: &mut Code) -> Result<()> {
        let wrapper = match self.descriptor() {
            "Z" => "java/lang/Boolean",
            "B" => "java/lang/Byte",
            "S" => "java/lang/Short",
            "C" => "java/lang/Character",
            "I" => "java/lang/Integer",
            "J" => "java/lang/Long",
            "F" => "java/lang/Float",
            "D" => "java/lang/Double",
            _ => return Ok(()),
        };
        let box_desc = format!("({})L{wrapper};", self.descriptor());
        code.indexed(
            0xb8,
            pool.member(10, wrapper, "valueOf", &box_desc)?,
            self.slots(),
            1,
        )
    }
}

const CONTEXT: &str = "unjw/internal/TagContext";
const SIMPLE: &str = "jakarta/servlet/jsp/tagext/SimpleTag";

// Preserve the page's observable mapper state without evaluating the EL twice.
pub(super) fn evaluated_expression(
    pool: &mut Pool,
    code: &mut Code,
    h: &Helpers<'_>,
    locals: &[super::VerificationType],
) -> Result<()> {
    if !h.custom_tags {
        return Ok(());
    }
    let Some(slot) = h.page_map.map(|map| map + 2) else {
        return Ok(());
    };
    if let Some(super::VerificationType::Object(ty)) = locals.get(slot as usize)
        && *ty == pool.class(CONTEXT)?
    {
        code.local(0x19, slot, 0, 1)?;
        code.indexed(
            0xb6,
            pool.member(10, CONTEXT, "evaluatedExpression", "()V")?,
            1,
            0,
        )?;
    }
    Ok(())
}

pub(super) fn init_context(
    pool: &mut Pool,
    code: &mut Code,
    h: &mut Helpers<'_>,
    locals: &mut Vec<super::VerificationType>,
) -> Result<()> {
    let slot = u16::try_from(locals.len())?;
    let ty = pool.class(CONTEXT)?;
    code.indexed(0xbb, ty, 0, 1)?;
    code.op(&[0x59], 1, 2)?;
    h.load_page_map(pool, code)?;
    code.indexed(
        0xb6,
        pool.member(
            10,
            super::page_map::VIEW,
            "localBindings",
            "()Ljava/util/Map;",
        )?,
        1,
        1,
    )?;
    code.local(0x19, slot, 0, 1)?;
    code.indexed(
        0xb7,
        pool.member(10, CONTEXT, "<init>", "(Ljava/util/Map;Ljava/util/Map;)V")?,
        3,
        0,
    )?;
    if h.strict_el {
        code.op(&[0x59], 1, 2)?;
        Value::Boolean(true).emit_raw(pool, code, h)?;
        code.indexed(
            0xb6,
            pool.member(10, CONTEXT, "setStrictEL", "(Ljava/lang/Boolean;)V")?,
            2,
            0,
        )?;
    }
    code.op(&[0x59], 1, 2)?;
    code.local(0x3a, slot, 1, 0)?;
    locals.push(super::VerificationType::Object(ty));
    super::page_map::store(
        pool,
        code,
        h.page_map.unwrap(),
        "jakarta.servlet.jsp.jspPageContext",
    )
}

pub(crate) enum ScriptAttribute {
    Body(Vec<super::Part>),
    Setter { owner: String, setter: String, source: String },
    Dynamic { name: String, uri: Option<String>, source: String },
}

pub(crate) struct CustomTag {
    // A scripted named attribute temporarily returns to the enclosing
    // Java block. Resume the same instance at the following setter.
    resume: Option<u16>,
    partial: bool,
    owner: String,
    attributes: Vec<(String, Option<Kind>, Option<String>, ActionValue)>,
    pub(crate) body: Vec<super::Part>,
}

impl CustomTag {
    pub(crate) fn new(
        owner: &str,
        attrs: Vec<(String, Option<String>, Option<String>, ActionValue)>,
    ) -> Result<Self> {
        let mut attributes = vec![];
        for (name, ty, uri, value) in attrs {
            let Some(ty) = ty else {
                attributes.push((name, None, uri, value));
                continue;
            };
            let mut chars = name.chars();
            let first = chars.next().unwrap().to_uppercase();
            attributes.push((
                format!("set{first}{}", chars.as_str()),
                Some(Kind::parse(&ty)?),
                None,
                value,
            ));
        }
        Ok(Self {
            owner: owner.replace('.', "/"),
            attributes,
            resume: None,
            partial: false,
            body: vec![],
        })
    }

    pub(crate) fn scripted_attributes(&self, scripted: fn(&super::Part) -> bool) -> bool {
        self.attributes.iter().any(|(_, _, _, value)| match value {
            ActionValue::Direct(v) => matches!(v, Value::JavaExpression(_)),
            ActionValue::Body(parts) => parts.iter().any(scripted),
        })
    }

    // Each stage leaves its handler on the stack. Only the last stage
    // assigns the JSP ID and invokes the tag body.
    pub(crate) fn split_attributes(
        &mut self,
        slot: u16,
        scripted: fn(&super::Part) -> bool,
    ) -> Vec<(Self, ScriptAttribute)> {
        let mut stages = Vec::new();
        for (name, ty, uri, value) in std::mem::take(&mut self.attributes) {
            let arg = match value {
                ActionValue::Body(parts) if parts.iter().any(scripted) => ScriptAttribute::Body(parts),
                ActionValue::Direct(Value::JavaExpression(source)) if ty.is_some() => {
                    ScriptAttribute::Setter { owner: self.owner.replace('/', "."), setter: name.clone(), source }
                }
                ActionValue::Direct(Value::JavaExpression(source)) => {
                    ScriptAttribute::Dynamic { name: name.clone(), uri: uri.clone(), source }
                }
                other => {
                    self.attributes.push((name, ty, uri, other));
                    continue;
                }
            };
            let stage = Self {
                owner: self.owner.clone(),
                attributes: std::mem::take(&mut self.attributes),
                resume: self.resume.replace(slot),
                partial: true,
                body: vec![],
            };
            if matches!(arg, ScriptAttribute::Body(_)) {
                self.attributes.push((name, ty, uri, ActionValue::Direct(Value::Saved(slot + 1))));
            }
            stages.push((stage, arg));
        }
        stages
    }

    fn start(&self, pool: &mut Pool, code: &mut Code, h: &mut Helpers<'_>) -> Result<()> {
        const TAG: &str = "jakarta/servlet/jsp/tagext/Tag";
        let classic = h.classic_tags.contains(&self.owner);
        code.indexed(0xbb, pool.class(&self.owner)?, 0, 1)?;
        code.op(&[0x59], 1, 2)?;
        code.indexed(0xb7, pool.member(10, &self.owner, "<init>", "()V")?, 1, 0)?;
        code.op(&[0x59], 1, 2)?;
        code.local(0x19, h.page_map.expect("tag context") + 2, 0, 1)?;
        if classic {
            super::interface(
                code,
                pool.member(
                    11,
                    TAG,
                    "setPageContext",
                    "(Ljakarta/servlet/jsp/PageContext;)V",
                )?,
                2,
                0,
            )?;
        } else {
            super::interface(
                code,
                pool.member(
                    11,
                    SIMPLE,
                    "setJspContext",
                    "(Ljakarta/servlet/jsp/JspContext;)V",
                )?,
                2,
                0,
            )?;
        }
        if classic || h.fragment_parent.is_some() {
            code.op(&[0x59], 1, 2)?;
            match h.fragment_parent {
                Some((parent, false)) if classic => {
                    let adapter = "jakarta/servlet/jsp/tagext/TagAdapter";
                    code.indexed(0xbb, pool.class(adapter)?, 0, 1)?;
                    code.op(&[0x59], 1, 2)?;
                    code.local(0x19, parent, 0, 1)?;
                    code.indexed(
                        0xb7,
                        pool.member(
                            10,
                            adapter,
                            "<init>",
                            "(Ljakarta/servlet/jsp/tagext/SimpleTag;)V",
                        )?,
                        2,
                        0,
                    )?;
                }
                Some((parent, _)) => code.local(0x19, parent, 0, 1)?,
                None => code.op(&[0x01], 0, 1)?,
            }
            let method = if classic {
                pool.member(11, TAG, "setParent", "(Ljakarta/servlet/jsp/tagext/Tag;)V")?
            } else {
                pool.member(
                    11,
                    SIMPLE,
                    "setParent",
                    "(Ljakarta/servlet/jsp/tagext/JspTag;)V",
                )?
            };
            super::interface(code, method, 2, 0)?;
        }
        Ok(())
    }

    // Both runClassic and scripted bodies must see the same context,
    // parent, attribute evaluation order and translation-site identifier.
    pub(super) fn prepare(
        &self,
        pool: &mut Pool,
        code: &mut Code,
        h: &mut Helpers<'_>,
        locals: &[super::VerificationType],
        max_locals: &mut u16,
    ) -> Result<()> {
        const BUFFER: &str = "java/io/StringWriter";
        let classic = h.classic_tags.contains(&self.owner);
        if let Some(slot) = self.resume {
            code.local(0x19, slot, 0, 1)?;
            code.indexed(0xc0, pool.class(&self.owner)?, 1, 1)?;
        } else {
            self.start(pool, code, h)?;
        }
        for (setter, ty, uri, value) in &self.attributes {
            code.op(&[0x59], 1, 2)?;
            let saved;
            let value = match value {
                ActionValue::Direct(value) => {
                    if !matches!(value, Value::Literal(_) | Value::Saved(_)) {
                        evaluated_expression(pool, code, h, locals)?;
                    }
                    value
                }
                ActionValue::Body(parts) => {
                    super::fragment::create(parts, classic, pool, code, h, locals, max_locals)?;
                    if ty.as_ref().is_some_and(Kind::is_fragment) {
                        code.indexed(
                            0xb6,
                            pool.member(
                                10,
                                &self.owner,
                                setter,
                                "(Ljakarta/servlet/jsp/tagext/JspFragment;)V",
                            )?,
                            2,
                            0,
                        )?;
                        continue;
                    }
                    // Non-fragment attributes are evaluated once, in setter order.
                    code.indexed(0xbb, pool.class(BUFFER)?, 0, 1)?;
                    code.op(&[0x59], 1, 2)?;
                    code.indexed(0xb7, pool.member(10, BUFFER, "<init>", "()V")?, 1, 0)?;
                    code.op(&[0x5a], 2, 3)?;
                    code.indexed(
                        0xb6,
                        pool.member(
                            10,
                            "jakarta/servlet/jsp/tagext/JspFragment",
                            "invoke",
                            "(Ljava/io/Writer;)V",
                        )?,
                        2,
                        0,
                    )?;
                    code.indexed(
                        0xb6,
                        pool.member(10, BUFFER, "toString", "()Ljava/lang/String;")?,
                        1,
                        1,
                    )?;
                    let slot = u16::try_from(locals.len())?;
                    code.local(0x3a, slot, 1, 0)?;
                    saved = Value::Saved(slot);
                    &saved
                }
            };
            let Some(ty) = ty else {
                if let Some(uri) = uri {
                    super::literal(pool, code, uri)?;
                } else {
                    code.op(&[0x01], 0, 1)?;
                }
                super::literal(pool, code, setter)?;
                value.emit_raw(pool, code, h)?;
                super::interface(
                    code,
                    pool.member(
                        11,
                        "jakarta/servlet/jsp/tagext/DynamicAttributes",
                        "setDynamicAttribute",
                        "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/Object;)V",
                    )?,
                    4,
                    0,
                )?;
                continue;
            };
            ty.emit(value, pool, code, h)?;
            code.indexed(
                0xb6,
                pool.member(10, &self.owner, setter, &format!("({})V", ty.descriptor()))?,
                1 + ty.slots(),
                0,
            )?;
        }
        // IDs identify translation sites. A loop reuses the same literal
        // on each invocation, while a second occurrence gets its own ID.
        if !self.partial && h.id_consumers.contains(&self.owner) {
            code.op(&[0x59], 1, 2)?;
            super::literal(pool, code, &format!("{}:{}", h.name, h.next_tag_id))?;
            h.next_tag_id += 1;
            super::interface(
                code,
                pool.member(
                    11,
                    "jakarta/servlet/jsp/tagext/JspIdConsumer",
                    "setJspId",
                    "(Ljava/lang/String;)V",
                )?,
                2,
                0,
            )?;
        }
        Ok(())
    }

    pub(super) fn emit(
        &self,
        pool: &mut Pool,
        code: &mut Code,
        h: &mut Helpers<'_>,
        locals: &[super::VerificationType],
        max_locals: &mut u16,
        sink: super::Sink,
    ) -> Result<()> {
        const BUFFER: &str = "java/io/StringWriter";
        let classic = h.classic_tags.contains(&self.owner);
        let captured = !matches!(sink, super::Sink::Response);
        if captured {
            sink.load(code)?;
        }
        if classic {
            code.local(0x19, h.page_map.expect("tag context") + 2, 0, 1)?;
            if captured {
                code.indexed(0xbb, pool.class(BUFFER)?, 0, 1)?;
                code.op(&[0x59], 1, 2)?;
                code.indexed(0xb7, pool.member(10, BUFFER, "<init>", "()V")?, 1, 0)?;
                code.op(&[0x5a], 2, 3)?;
            }
        }
        self.prepare(pool, code, h, locals, max_locals)?;
        if !self.body.is_empty() {
            if !classic {
                code.op(&[0x59], 1, 2)?;
            }
            if let [super::Part::Text(text)] = self.body.as_slice()
                && text.len() <= 30000
            {
                const FRAGMENT: &str = "unjw/internal/TextFragment";
                code.indexed(0xbb, pool.class(FRAGMENT)?, 0, 1)?;
                code.op(&[0x59], 1, 2)?;
                code.local(0x19, h.page_map.expect("tag context") + 2, 0, 1)?;
                super::literal(pool, code, text)?;
                code.indexed(
                    0xb7,
                    pool.member(
                        10,
                        FRAGMENT,
                        "<init>",
                        "(Ljakarta/servlet/jsp/JspContext;Ljava/lang/String;)V",
                    )?,
                    3,
                    0,
                )?;
            } else {
                super::fragment::create(&self.body, classic, pool, code, h, locals, max_locals)?;
            }
            if !classic {
                super::interface(
                    code,
                    pool.member(
                        11,
                        SIMPLE,
                        "setJspBody",
                        "(Ljakarta/servlet/jsp/tagext/JspFragment;)V",
                    )?,
                    2,
                    0,
                )?;
            }
        } else if classic {
            code.op(&[0x01], 0, 1)?;
        }
        if classic {
            if captured {
                code.indexed(0xb6,pool.member(10,CONTEXT,"runCaptured","(Ljava/io/Writer;Ljakarta/servlet/jsp/tagext/Tag;Ljakarta/servlet/jsp/tagext/JspFragment;)V")?,4,0)?;
                code.indexed(
                    0xb6,
                    pool.member(10, BUFFER, "toString", "()Ljava/lang/String;")?,
                    1,
                    1,
                )?;
                return sink.write(pool, code);
            }
            return code.indexed(
                0xb6,
                pool.member(
                    10,
                    CONTEXT,
                    "runClassic",
                    "(Ljakarta/servlet/jsp/tagext/Tag;Ljakarta/servlet/jsp/tagext/JspFragment;)V",
                )?,
                3,
                0,
            );
        }
        if !captured {
            return super::interface(code, pool.member(11, SIMPLE, "doTag", "()V")?, 1, 0);
        }
        code.local(0x19, h.page_map.expect("tag context") + 2, 0, 1)?;
        code.op(&[0x5f], 2, 2)?;
        code.indexed(0xbb, pool.class(BUFFER)?, 0, 1)?;
        code.op(&[0x59], 1, 2)?;
        code.indexed(0xb7, pool.member(10, BUFFER, "<init>", "()V")?, 1, 0)?;
        // Keep the writer beneath the context, handler and writer argument.
        code.op(&[0x5b], 3, 4)?;
        code.indexed(
            0xb6,
            pool.member(
                10,
                CONTEXT,
                "capture",
                "(Ljakarta/servlet/jsp/tagext/SimpleTag;Ljava/io/Writer;)V",
            )?,
            3,
            0,
        )?;
        code.indexed(
            0xb6,
            pool.member(10, BUFFER, "toString", "()Ljava/lang/String;")?,
            1,
            1,
        )?;
        sink.write(pool, code)
    }
}
