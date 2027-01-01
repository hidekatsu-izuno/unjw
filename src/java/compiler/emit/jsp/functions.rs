//! Lower JSTL functions to Java bytecode, preserving typed results in EL.
use super::super::classfile::{StackMap, VerificationType as Type};
use super::{Code, Member, Pool, Value, interface, literal};
use crate::java::classfile::{PRIVATE, STATIC};
use anyhow::{Result, bail, ensure};

const STRING: &str = "java/lang/String";
const UNARY: &str = "()Ljava/lang/String;";
const BINARY: &str = "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;";
const REPLACE: &str = "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Ljava/lang/String;";

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Function {
    Upper,
    Lower,
    Trim,
    Length,
    Index,
    Starts,
    Ends,
    Contains,
    IgnoreCase,
    Before,
    After,
    Substring,
    Replace,
    Split,
    Join,
}

impl Value {
    pub(super) fn emit_integer_argument(
        &self,
        pool: &mut Pool,
        code: &mut Code,
        helpers: &mut Helpers<'_>,
    ) -> Result<()> {
        if let Some(value) = constants::index(self) {
            return code.indexed(0x13, pool.integer(value)?, 0, 1);
        }
        self.emit_raw(pool, code, helpers)?;
        code.indexed(
            0xb8,
            pool.member(
                10,
                "unjw/internal/ElIndex",
                "integerArgument",
                "(Ljava/lang/Object;)I",
            )?,
            1,
            1,
        )
    }

    pub(crate) fn function(prefix: &str, name: &str, mut args: Vec<Value>) -> Result<Self> {
        use Function::*;
        let (function, count) = match name {
            "escapeXml" => {
                ensure!(
                    args.len() == 1 && !args[0].tokens(),
                    "invalid escapeXml argument"
                );
                return Ok(Self::Output {
                    value: Box::new(args.remove(0)),
                    default: None,
                    escape: Box::new(Value::Boolean(true)),
                });
            }
            "toUpperCase" => (Upper, 1),
            "toLowerCase" => (Lower, 1),
            "trim" => (Trim, 1),
            "length" => (Length, 1),
            "indexOf" => (Index, 2),
            "startsWith" => (Starts, 2),
            "endsWith" => (Ends, 2),
            "contains" => (Contains, 2),
            "containsIgnoreCase" => (IgnoreCase, 2),
            "substringBefore" => (Before, 2),
            "substringAfter" => (After, 2),
            "substring" => (Substring, 3),
            "replace" => (Replace, 3),
            "split" => (Split, 2),
            "join" => (Join, 2),
            _ => bail!("unsupported JSTL function {name}"),
        };
        ensure!(args.len() == count, "JSTL {name} expects {count} arguments");
        ensure!(
            !args[1..].iter().any(Value::tokens)
                && match function {
                    Join | Length => true,
                    _ => !args[0].tokens(),
                },
            "invalid split result in JSTL {name}"
        );
        // Resolve pure predicates while the parser can still omit an
        // unreachable conditional arm. Arguments have already been validated.
        if matches!(function, Starts | Ends | Contains)
            && let Some(constants::Constant::Bool(b)) = constants::fold(function, &args, true)
        {
            return Ok(Self::Boolean(b));
        }
        let prefix = if matches!(function, Length | Join | Substring) {
            prefix.into()
        } else {
            Box::default()
        };
        Ok(Self::Function(function, args, prefix))
    }

    // Arithmetic and numeric comparisons widen Integer to long. Keep
    // Integer boxing intact everywhere else, including c:set.
    pub(super) fn numeric_operand(self) -> Self {
        if let Self::Function(op @ (Function::Length | Function::Index), args, _) = &self
            && let Some(constants::Constant::Int(n)) = constants::fold(*op, args, true)
        {
            return Self::Integer(i64::from(n));
        }
        self
    }

    // Used only for text written to the page, never for a value that
    // escapes as an Object. Adjacent literals can share one writer call.
    pub(crate) fn rendered_constant(&self) -> Option<String> {
        use constants::Constant;
        match self {
            Self::Function(op, args, _) => match constants::fold(*op, args, false)? {
                Constant::Text(s) => Some(s),
                Constant::Int(n) => Some(n.to_string()),
                Constant::Bool(b) => Some(b.to_string()),
            },
            Self::Output {
                value,
                default: None,
                escape,
            } => {
                let Self::Boolean(enabled) = **escape else {
                    return None;
                };
                let text = match &**value {
                    Self::Literal(s) => s.clone(),
                    Self::Null => String::new(),
                    Self::Integer(n) => n.to_string(),
                    Self::Boolean(b) => b.to_string(),
                    _ => value.rendered_constant()?,
                };
                if !enabled {
                    return Some(text);
                }
                let mut escaped = String::new();
                for ch in text.chars() {
                    if let Some((_, entity)) = super::XML_ESCAPES
                        .iter()
                        .find(|(unit, _)| char::from(*unit) == ch)
                    {
                        escaped.push_str(entity);
                    } else {
                        escaped.push(ch);
                    }
                    if escaped.len() > 30000 {
                        return None;
                    }
                }
                Some(escaped)
            }
            _ => None,
        }
    }

    pub(crate) fn tokens(&self) -> bool {
        matches!(self, Self::Function(Function::Split, _, _))
    }
}

pub(super) struct Helpers<'a> {
    pub strict_el: bool,
    pub deferred_names: &'a std::collections::BTreeSet<String>,
    pub name: &'a str,
    pub methods: Vec<Member>,
    pub release: u16,
    pub invocation: Option<u16>,
    pub wide_numbers: bool,
    pub generated: std::collections::BTreeMap<String, Vec<u8>>,
    pub cookie_map: bool,
    pub request_maps: std::collections::BTreeSet<super::RequestMap>,
    pub page_array: Option<u16>,
    pub page_map: Option<u16>,
    pub custom_tags: bool,
    pub resolve_items: bool,
    pub(super) tag_variables: Option<super::tag_file::Bindings>,
    pub script_control: bool,
    pub script_xml: Option<u16>,
    pub script_beans: std::collections::BTreeMap<String, u16>,
    pub tag_body: Option<u16>,
    pub tag_fragments: std::collections::BTreeMap<String, u16>,
    pub fragment_parent: Option<(u16, bool)>,
    pub classic_tags: &'a std::collections::BTreeSet<String>,
    pub id_consumers: &'a std::collections::BTreeSet<String>,
    pub next_tag_id: usize,
    pub slots: std::collections::BTreeMap<String, u16>,
    pub captures: Option<Vec<super::logical::Input>>,
    pub session: bool,
    pub zone: Option<u16>,
    pub bundle: Option<(u16, u16)>,
    pub transformer: Option<u16>,
    pub transactions: Vec<u16>,
    pub sql_args: Option<u16>,
    pub message_args: Option<u16>,
    pub query: Option<u16>,
    pub readers: Vec<(String, u16)>,
    pub protected: bool,
    pub properties: super::property::Properties,
    pub loops: Vec<super::iteration::Binding>,
}

impl Function {
    pub(super) fn emit(
        self,
        prefix: &str,
        args: &[Value],
        pool: &mut Pool,
        code: &mut Code,
        helpers: &mut Helpers<'_>,
        raw: bool,
    ) -> Result<()> {
        use Function::*;
        if let Some(constant) = constants::fold(self, args, raw) {
            return match constant {
                constants::Constant::Text(s) => literal(pool, code, &s),
                constants::Constant::Int(n) if raw => {
                    code.indexed(0x13, pool.integer(n)?, 0, 1)?;
                    number(pool, code, true)
                }
                constants::Constant::Int(n) => literal(pool, code, &n.to_string()),
                constants::Constant::Bool(b) if raw => {
                    Value::Boolean(b).emit_raw(pool, code, helpers)
                }
                constants::Constant::Bool(b) => {
                    literal(pool, code, if b { "true" } else { "false" })
                }
            };
        }
        if let Value::Function(Split, parts, _) = &args[0] {
            if self == Length {
                for part in parts {
                    part.emit(pool, code, helpers)?;
                }
                helpers.call(
                    pool,
                    code,
                    "splitLength",
                    "(Ljava/lang/String;Ljava/lang/String;)I",
                    2,
                )?;
                return number(pool, code, raw);
            }
        } else if self == Length
            && !matches!(
                &args[0],
                Value::Literal(_)
                    | Value::Composite(_)
                    | Value::Output { .. }
                    | Value::Parameter(_)
                    | Value::Header(_)
                    | Value::InitParameter(_)
                    | Value::Function(
                        Upper | Lower | Trim | Before | After | Substring | Replace | Join,
                        ..
                    )
            )
        {
            // length takes Object. Coercing a number or boolean to String
            // here would silently count its printed representation.
            if matches!(args[0], Value::Cookies) {
                super::cookies::request_array(pool, code)?;
            } else {
                args[0].emit_raw(pool, code, helpers)?;
            }
            literal(
                pool,
                code,
                &format!("Problems calling function [{prefix}:length]"),
            )?;
            code.indexed(
                0xb8,
                pool.member(
                    10,
                    "unjw/internal/JstlFormat",
                    "length",
                    "(Ljava/lang/Object;Ljava/lang/String;)I",
                )?,
                2,
                1,
            )?;
            return number(pool, code, raw);
        } else if self == Join {
            args[0].emit_raw(pool, code, helpers)?;
            args[1].emit(pool, code, helpers)?;
            literal(
                pool,
                code,
                &format!("Problems calling function [{prefix}:join]"),
            )?;
            return code.indexed(
                0xb8,
                pool.member(
                    10,
                    "unjw/internal/JstlFormat",
                    "join",
                    "(Ljava/lang/Object;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                )?,
                3,
                1,
            );
        }
        for (i, arg) in args.iter().enumerate() {
            if self == Substring && i > 0 {
                if let Some(value) = constants::index(arg) {
                    code.indexed(0x13, pool.integer(value)?, 0, 1)?;
                } else {
                    arg.emit_raw(pool, code, helpers)?;
                    literal(
                        pool,
                        code,
                        &format!("Problems calling function [{prefix}:substring]"),
                    )?;
                    code.indexed(
                        0xb8,
                        pool.member(
                            10,
                            "unjw/internal/ElIndex",
                            "substringIndex",
                            "(Ljava/lang/Object;Ljava/lang/String;)I",
                        )?,
                        2,
                        1,
                    )?;
                }
                continue;
            }
            if self == Join && i == 0 {
                arg.emit_raw(pool, code, helpers)?;
            } else {
                arg.emit(pool, code, helpers)?;
            }
            if self == IgnoreCase {
                string_method(pool, code, "toUpperCase", UNARY, 1)?;
            }
        }
        let (method, desc) =
            match self {
                Upper => ("toUpperCase", UNARY),
                Lower => ("toLowerCase", UNARY),
                Trim => ("trim", UNARY),
                Length => ("length", "()I"),
                Index => ("indexOf", "(Ljava/lang/String;)I"),
                Starts => ("startsWith", "(Ljava/lang/String;)Z"),
                Ends => ("endsWith", "(Ljava/lang/String;)Z"),
                Contains | IgnoreCase => ("contains", "(Ljava/lang/CharSequence;)Z"),
                Before => return helpers.call(pool, code, "before", BINARY, 2),
                After => return helpers.call(pool, code, "after", BINARY, 2),
                Replace => return helpers.call(
                    pool,
                    code,
                    "replace",
                    "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                    3,
                ),
                Substring => {
                    return helpers.call(
                        pool,
                        code,
                        "substring",
                        "(Ljava/lang/String;II)Ljava/lang/String;",
                        3,
                    );
                }
                Split => {
                    helpers.call(
                        pool,
                        code,
                        "split",
                        "(Ljava/lang/String;Ljava/lang/String;)[Ljava/lang/String;",
                        2,
                    )?;
                    if !raw {
                        code.indexed(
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
                    }
                    return Ok(());
                }
                Join => {
                    code.op(&[0x5f], 2, 2)?; // String.join takes the delimiter first
                    return code.indexed(
                        0xb8,
                        pool.member(
                            10,
                            STRING,
                            "join",
                            "(Ljava/lang/CharSequence;[Ljava/lang/CharSequence;)Ljava/lang/String;",
                        )?,
                        2,
                        1,
                    );
                }
            };
        string_method(pool, code, method, desc, args.len() as u16)?;
        if desc.ends_with('I') {
            number(pool, code, raw)?;
        } else if desc.ends_with('Z') && raw {
            return code.indexed(
                0xb8,
                pool.member(10, "java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;")?,
                1,
                1,
            );
        } else if desc.ends_with('Z') {
            code.indexed(
                0xb8,
                pool.member(10, "java/lang/Boolean", "toString", "(Z)Ljava/lang/String;")?,
                1,
                1,
            )?;
        }
        Ok(())
    }
}

fn number(pool: &mut Pool, code: &mut Code, raw: bool) -> Result<()> {
    if raw {
        return code.indexed(
            0xb8,
            pool.member(10, "java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;")?,
            1,
            1,
        );
    }
    code.indexed(
        0xb8,
        pool.member(10, "java/lang/Integer", "toString", "(I)Ljava/lang/String;")?,
        1,
        1,
    )
}

fn string_method(
    pool: &mut Pool,
    code: &mut Code,
    name: &str,
    desc: &str,
    args: u16,
) -> Result<()> {
    code.indexed(0xb6, pool.member(10, STRING, name, desc)?, args, 1)
}

// Each branch skips a small block which either returns or updates a local.
// The operand stack is empty at the join, irrespective of the enclosing EL.
pub(super) fn skip(code: &mut Code, opcode: u8, locals: &[Type], block: Code) -> Result<()> {
    let [hi, lo] = i16::try_from(block.position() + 3)?.to_be_bytes();
    code.op(&[opcode, hi, lo], 1, 0)?;
    code.append(block)?;
    code.add_frames(vec![StackMap {
        offset: code.position(),
        locals: locals.to_vec(),
        stack: vec![],
    }]);
    Ok(())
}

impl Helpers<'_> {
    // c:out and fn:escapeXml share one runtime implementation across pages.
    pub(super) fn escape_xml(
        &mut self,
        pool: &mut Pool,
        code: &mut Code,
        escape: &Value,
        saved: Option<u16>,
    ) -> Result<()> {
        if matches!(escape, Value::Boolean(false)) {
            return Ok(());
        }
        if let Some(slot) = saved {
            code.local(0x15, slot, 0, 1)?;
        } else {
            escape.test(pool, code, self)?;
        }
        code.indexed(
            0xb8,
            pool.member(
                10,
                "unjw/internal/JstlFormat",
                "escapeXml",
                "(Ljava/lang/String;Z)Ljava/lang/String;",
            )?,
            2,
            1,
        )
    }

    pub(super) fn call(
        &mut self,
        pool: &mut Pool,
        code: &mut Code,
        name: &str,
        desc: &str,
        count: u16,
    ) -> Result<()> {
        if !self.methods.iter().any(|method| method.name == name) {
            if name == "fmtDateFactory" && !self.methods.iter().any(|m| m.name == "fmtStyle") {
                self.methods.push(helper(
                    self.name,
                    pool,
                    "fmtStyle",
                    super::formatting::STYLE_DESC,
                    3,
                )?);
            }
            let arithmetic = super::arithmetic::is_helper(name);
            if matches!(
                name,
                "elEqual" | "elLess" | "elLessEqual" | "elGreater" | "elGreaterEqual"
            ) || arithmetic
            {
                for (method, desc) in [
                    ("elLong", "(Ljava/lang/Object;)J"),
                    ("elDouble", "(Ljava/lang/Object;)D"),
                    ("elFloating", "(Ljava/lang/Object;)Z"),
                ] {
                    if method == "elFloating" && (!arithmetic || name == "elDivide") {
                        continue;
                    }
                    if !self.methods.iter().any(|m| m.name == method) {
                        self.methods.push(helper(self.name, pool, method, desc, 1)?);
                    }
                }
            }
            self.methods
                .push(helper(self.name, pool, name, desc, count)?);
        }
        code.indexed(0xb8, pool.member(10, self.name, name, desc)?, count, 1)
    }
}

pub(super) fn helper(
    owner: &str,
    pool: &mut Pool,
    name: &str,
    desc: &str,
    count: u16,
) -> Result<Member> {
    let mut code = Code::default();
    let mut locals = vec![Type::Object(pool.class(STRING)?); count as usize];
    let mut fallback = Code::default();
    match name {
        "dispatchStart" => super::dispatch::start(pool, &mut code, &locals)?,
        "findCookie" => super::cookies::lookup(pool, &mut code, &mut locals, false)?,
        "headerValues" => {
            let values = "java/util/Enumeration";
            locals[0] = Type::Object(pool.class(values)?);
            code.op(&[0x2a], 0, 1)?;
            code.op(&[0xc7, 0, 5], 1, 0)?;
            code.op(&[0x01, 0xb0], 0, 0)?;
            super::frame(&mut code, &locals);
            code.op(&[0x2a], 0, 1)?;
            interface(
                &mut code,
                pool.member(11, values, "hasMoreElements", "()Z")?,
                1,
                1,
            )?;
            // A missing header has an empty enumeration. Keep the resulting
            // String[] distinct from a null attribute without creating a list.
            let mut empty = Code::default();
            empty.op(&[0x03], 0, 1)?;
            empty.indexed(0xbd, pool.class(STRING)?, 1, 1)?;
            empty.op(&[0xb0], 1, 0)?;
            skip(&mut code, 0x9a, &locals, empty)?;
            code.op(&[0x2a], 0, 1)?;
            code.indexed(
                0xb8,
                pool.member(
                    10,
                    "java/util/Collections",
                    "list",
                    "(Ljava/util/Enumeration;)Ljava/util/ArrayList;",
                )?,
                1,
                1,
            )?;
            code.op(&[0x03], 0, 1)?;
            code.indexed(0xbd, pool.class(STRING)?, 1, 1)?;
            code.indexed(
                0xb6,
                pool.member(
                    10,
                    "java/util/ArrayList",
                    "toArray",
                    "([Ljava/lang/Object;)[Ljava/lang/Object;",
                )?,
                2,
                1,
            )?;
            code.indexed(0xc0, pool.class("[Ljava/lang/String;")?, 1, 1)?;
            code.op(&[0xb0], 1, 0)?;
        }
        "fmtStyle" | "fmtDateFactory" | "fmtNumberFactory" => {
            super::formatting::factory(owner, name, pool, &mut code, &mut locals)?;
        }
        "fmtNumber" => super::formatting::numeric(pool, &mut code, &mut locals)?,
        "sqlDate" => super::sql::convert_date(pool, &mut code, &mut locals)?,
        "sqlUpdate" | "sqlQuery" | "txUpdate" | "txQuery" => super::sql::execute(
            pool,
            &mut code,
            &mut locals,
            name.ends_with("Query"),
            name.starts_with("tx"),
        )?,
        "xmlSource" => super::xml_tags::source(pool, &mut code, &mut locals)?,
        "xmlParse" | "xmlFilter" => super::xml_tags::parse(pool, &mut code, &mut locals)?,
        "importOpen" => super::imports::remote::open(pool, &mut code, &mut locals)?,
        "importRead" => super::imports::remote::read(pool, &mut code, &mut locals)?,
        "importLocal" => super::imports::local(pool, &mut code, &mut locals)?,
        "fmtSelect" => super::messages::select(owner, pool, &mut code, &mut locals)?,
        "fmtBundle" => super::messages::load(pool, &mut code, &mut locals)?,
        "fmtMessage" => super::messages::lookup(pool, &mut code, &mut locals)?,
        "fmtLocale" => {
            locals[0] = Type::Object(pool.class("java/lang/Object")?);
            super::formatting::resolve_locale(pool, &mut code, &mut locals)?;
        }
        "fmtTimeZone" => {
            locals[0] = Type::Object(pool.class("java/lang/Object")?);
            super::formatting::resolve_zone(pool, &mut code, &locals)?;
        }
        "readIndex" | "readBeanIndex" => {
            locals.fill(Type::Object(pool.class("java/lang/Object")?));
            super::index::read(
                pool,
                &mut code,
                &mut locals,
                (name == "readBeanIndex").then_some(owner),
            )?;
        }
        "cursor" | "hasItem" | "takeItem" | "discardItems" => {
            locals[0] = Type::Object(pool.class("java/lang/Object")?);
            if locals.len() == 2 {
                locals[1] = Type::Integer;
            }
            super::iteration::helper(pool, &mut code, &locals, name)?;
        }
        "elDecimal" | "elInteger" => {
            locals.fill(Type::Object(pool.class("java/lang/Object")?));
            super::wide::convert(pool, &mut code, &locals, name == "elDecimal")?;
        }
        "elLong" | "elDouble" | "elFloating" => {
            locals.fill(Type::Object(pool.class("java/lang/Object")?));
            super::arithmetic::conversion(pool, &mut code, &locals, name)?;
        }
        name if super::arithmetic::is_helper(name) => {
            locals.fill(Type::Object(pool.class("java/lang/Object")?));
            super::arithmetic::helper(owner, pool, &mut code, &locals, name)?;
        }
        "elEqual" | "elLess" | "elLessEqual" | "elGreater" | "elGreaterEqual" => {
            locals.fill(Type::Object(pool.class("java/lang/Object")?));
            super::comparison::helper(owner, pool, &mut code, &locals, name)?;
        }
        "before" | "after" => {
            code.op(&[0x2a, 0x2b], 0, 2)?;
            string_method(pool, &mut code, "indexOf", "(Ljava/lang/String;)I", 2)?;
            code.op(&[0x3d], 1, 0)?; // istore_2
            locals.push(Type::Integer);
            code.op(&[0x1c], 0, 1)?;
            literal(pool, &mut fallback, "")?;
            fallback.op(&[0xb0], 1, 0)?;
            skip(&mut code, 0x9c, &locals, fallback)?; // ifge
            if name == "before" {
                code.op(&[0x2a, 0x03, 0x1c], 0, 3)?;
                string_method(pool, &mut code, "substring", "(II)Ljava/lang/String;", 3)?;
            } else {
                code.op(&[0x2a, 0x1c, 0x2b], 0, 3)?;
                string_method(pool, &mut code, "length", "()I", 1)?;
                code.op(&[0x60], 2, 1)?;
                string_method(pool, &mut code, "substring", "(I)Ljava/lang/String;", 2)?;
            }
            code.op(&[0xb0], 1, 0)?;
        }
        "substring" => {
            locals[1..].fill(Type::Integer);
            let min = pool.member(10, "java/lang/Math", "min", "(II)I")?;
            let max = pool.member(10, "java/lang/Math", "max", "(II)I")?;
            // A negative end denotes the full length. Clamp end to [0,len]
            // and start to [0,end], including reversed intervals.
            code.op(&[0x1c], 0, 1)?;
            fallback.op(&[0x2a], 0, 1)?;
            string_method(pool, &mut fallback, "length", "()I", 1)?;
            fallback.op(&[0x3d], 1, 0)?;
            skip(&mut code, 0x9c, &locals, fallback)?;
            code.op(&[0x1c, 0x2a], 0, 2)?;
            string_method(pool, &mut code, "length", "()I", 1)?;
            code.indexed(0xb8, min, 2, 1)?;
            code.op(&[0x3d], 1, 0)?;
            code.op(&[0x2a, 0x1b, 0x03], 0, 3)?;
            code.indexed(0xb8, max, 2, 1)?;
            code.op(&[0x1c], 0, 1)?;
            code.indexed(0xb8, min, 2, 1)?;
            code.op(&[0x1c], 0, 1)?;
            string_method(pool, &mut code, "substring", "(II)Ljava/lang/String;", 3)?;
            code.op(&[0xb0], 1, 0)?;
        }
        "replace" => {
            code.op(&[0x2b], 0, 1)?;
            string_method(pool, &mut code, "isEmpty", "()Z", 1)?;
            fallback.op(&[0x2a], 0, 1)?;
            fallback.op(&[0xb0], 1, 0)?;
            skip(&mut code, 0x99, &locals, fallback)?;
            code.op(&[0x2a, 0x2b, 0x2c], 0, 3)?;
            string_method(pool, &mut code, "replace", REPLACE, 3)?;
            code.op(&[0xb0], 1, 0)?;
        }
        "split" | "splitLength" => {
            // JSTL returns one empty string for empty input. A nonempty
            // string made solely of delimiters instead has zero tokens.
            let count_only = name == "splitLength";
            code.op(&[0x2a], 0, 1)?;
            string_method(pool, &mut code, "isEmpty", "()Z", 1)?;
            fallback.op(&[0x04], 0, 1)?;
            if count_only {
                fallback.op(&[0xac], 1, 0)?;
            } else {
                fallback.indexed(0xbd, pool.class(STRING)?, 1, 1)?;
                fallback.op(&[0x59, 0x03, 0x2a], 1, 4)?;
                fallback.op(&[0x53], 3, 0)?;
                fallback.op(&[0xb0], 1, 0)?;
            }
            skip(&mut code, 0x99, &locals, fallback)?;
            let tokenizer = "java/util/StringTokenizer";
            let class = pool.class(tokenizer)?;
            code.indexed(0xbb, class, 0, 1)?;
            code.op(&[0x59, 0x2a, 0x2b], 1, 4)?;
            code.indexed(
                0xb7,
                pool.member(
                    10,
                    tokenizer,
                    "<init>",
                    "(Ljava/lang/String;Ljava/lang/String;)V",
                )?,
                3,
                0,
            )?;
            if !count_only {
                code.op(&[0x59], 1, 2)?;
                code.op(&[0x4b], 1, 0)?; // reuse input local for the cursor
            }
            code.indexed(
                0xb6,
                pool.member(10, tokenizer, "countTokens", "()I")?,
                1,
                1,
            )?;
            if count_only {
                code.op(&[0xac], 1, 0)?;
            } else {
                code.indexed(0xbd, pool.class(STRING)?, 1, 1)?;
                code.op(&[0x4c], 1, 0)?;
                code.op(&[0x03], 0, 1)?;
                code.op(&[0x3d], 1, 0)?;
                locals = vec![
                    Type::Object(class),
                    Type::Object(pool.class("[Ljava/lang/String;")?),
                    Type::Integer,
                ];
                let start = code.position();
                super::frame(&mut code, &locals);
                code.op(&[0x1c, 0x2b], 0, 2)?;
                code.op(&[0xbe], 1, 1)?;
                code.op(&[0xa1, 0, 5], 2, 0)?; // if_icmplt over return
                code.op(&[0x2b], 0, 1)?;
                code.op(&[0xb0], 1, 0)?;
                super::frame(&mut code, &locals);
                code.op(&[0x2b, 0x1c, 0x2a], 0, 3)?;
                code.indexed(0xb6, pool.member(10, tokenizer, "nextToken", UNARY)?, 1, 1)?;
                code.op(&[0x53, 0x84, 2, 1], 3, 0)?;
                let back = super::jump(&mut code)?;
                code.patch_jump(back, back + 1, start)?;
            }
        }
        _ => unreachable!(),
    }
    let max_locals = match name {
        _ => locals.len() as u16,
    };
    Ok(Member {
        name: name.into(),
        descriptor: desc.into(),
        access: PRIVATE | STATIC,
        body: Some(code.body(max_locals, vec![], vec![])?),
        annotations: Default::default(),
        exceptions: vec![],
        parameters: vec![],
        signature: None,
    })
}

mod constants;
