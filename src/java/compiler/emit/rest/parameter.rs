//! Convert request text with the Java library's parsers. Only conversion
//! failures belong to the REST binding, not exceptions from the resource.
use super::super::{
    body::{slots, type_offset},
    classfile::{Code, ExceptionHandler, Pool, StackMap, VerificationType},
};
use super::{Input, Result, STRING, emit_if, literal, status};

#[derive(Clone, Copy)]
pub(crate) struct Scalar {
    ty: &'static str,
    owner: &'static str,
    parser: &'static str,
}

pub(super) fn wrapper(ty: &str) -> Option<&'static str> {
    if ty.len() != 1 {
        return None;
    }
    Scalar::from_descriptor(ty).map(|s| s.owner)
}

impl Scalar {
    pub(crate) fn from_descriptor(ty: &str) -> Option<Self> {
        const TYPES: [(&str, &str, &str, &str); 8] = [
            (
                "Z",
                "Ljava/lang/Boolean;",
                "java/lang/Boolean",
                "parseBoolean",
            ),
            ("B", "Ljava/lang/Byte;", "java/lang/Byte", "parseByte"),
            ("S", "Ljava/lang/Short;", "java/lang/Short", "parseShort"),
            ("I", "Ljava/lang/Integer;", "java/lang/Integer", "parseInt"),
            ("J", "Ljava/lang/Long;", "java/lang/Long", "parseLong"),
            ("F", "Ljava/lang/Float;", "java/lang/Float", "parseFloat"),
            ("D", "Ljava/lang/Double;", "java/lang/Double", "parseDouble"),
            (
                "C",
                "Ljava/lang/Character;",
                "java/lang/Character",
                "charAt",
            ),
        ];
        TYPES
            .into_iter()
            .find_map(|(primitive, boxed, owner, parser)| {
                let ty = if ty == primitive {
                    primitive
                } else if ty == boxed {
                    boxed
                } else {
                    return None;
                };
                Some(Self { ty, owner, parser })
            })
    }

    fn convert(
        self,
        pool: &mut Pool,
        code: &mut Code,
        locals: &[VerificationType],
        source: u16,
        failure: u16,
    ) -> Result<()> {
        let boxed = self.ty.starts_with('L');
        code.local(0x19, source, 0, 1)?;
        if self.owner == "java/lang/Character" {
            code.indexed(0xb6, pool.member(10, STRING, "length", "()I")?, 1, 1)?;
            code.op(&[0x04], 0, 1)?;
            emit_if(code, locals, 0xa0, 2, |c| status(pool, c, failure))?;
            code.local(0x19, source, 0, 1)?;
            code.op(&[0x03], 0, 1)?;
            code.indexed(0xb6, pool.member(10, STRING, self.parser, "(I)C")?, 2, 1)?;
            if boxed {
                code.indexed(
                    0xb8,
                    pool.member(10, self.owner, "valueOf", "(C)Ljava/lang/Character;")?,
                    1,
                    1,
                )?;
            }
        } else {
            let name = if boxed { "valueOf" } else { self.parser };
            let desc = format!("(Ljava/lang/String;){}", self.ty);
            code.indexed(
                0xb8,
                pool.member(10, self.owner, name, &desc)?,
                1,
                slots(self.ty),
            )?;
        }
        Ok(())
    }
}

#[derive(Clone)]
pub(crate) enum Converter {
    Scalar(Scalar),
    Required(String),
    Application {
        owner: String,
        method: &'static str,
        interface: bool,
    },
}

impl Converter {
    pub(crate) fn scalar(descriptor: &str) -> Option<Self> {
        Scalar::from_descriptor(descriptor).map(Self::Scalar)
    }

    fn convert(
        &self,
        pool: &mut Pool,
        code: &mut Code,
        locals: &[VerificationType],
        source: u16,
        failure: u16,
    ) -> Result<Option<&'static str>> {
        match self {
            Self::Required(_) => unreachable!("provider is checked during initialization"),
            Self::Scalar(scalar) => {
                scalar.convert(pool, code, locals, source, failure)?;
                Ok(
                    (!matches!(scalar.owner, "java/lang/Boolean" | "java/lang/Character"))
                        .then_some("java/lang/NumberFormatException"),
                )
            }
            Self::Application {
                owner,
                method,
                interface,
            } => {
                if *method == "<init>" {
                    code.indexed(0xbb, pool.class(owner)?, 0, 1)?;
                    code.op(&[0x59], 1, 2)?;
                    code.local(0x19, source, 0, 1)?;
                    code.indexed(
                        0xb7,
                        pool.member(10, owner, method, "(Ljava/lang/String;)V")?,
                        2,
                        0,
                    )?;
                } else {
                    code.local(0x19, source, 0, 1)?;
                    let desc = format!("(Ljava/lang/String;)L{owner};");
                    code.indexed(
                        0xb8,
                        pool.member(if *interface { 11 } else { 10 }, owner, method, &desc)?,
                        1,
                        1,
                    )?;
                }
                Ok(Some("java/lang/Exception"))
            }
        }
    }
}

pub(super) struct Argument {
    slot: u16,
    ty: &'static str,
}

impl Argument {
    pub(super) fn reference(slot: u16) -> Self {
        Self {
            slot,
            ty: "Ljava/lang/Object;",
        }
    }

    pub(super) fn load(&self, code: &mut Code) -> Result<u16> {
        let width = slots(self.ty);
        code.local(0x15 + type_offset(self.ty), self.slot, 0, width)?;
        Ok(width)
    }
}

pub(super) fn bind_plan(
    pool: &mut Pool,
    code: &mut Code,
    locals: &mut Vec<VerificationType>,
    next: &mut u16,
    source: u16,
    binding: &super::Binding,
    plan: Option<u16>,
) -> Result<Argument> {
    let converter = binding.converter.as_ref();
    if converter.is_none() && plan.is_none() {
        default_text(pool, code, locals, source, binding)?;
        return Ok(Argument::reference(source));
    }
    let failure = if matches!(
        binding.input,
        Input::Header(_) | Input::Cookie(_) | Input::Form(_) | Input::EncodedForm(_)
    ) {
        400
    } else {
        404
    };
    let (ty, verification) = match converter {
        None => (
            "Ljava/lang/Object;",
            VerificationType::Object(pool.class(STRING)?),
        ),
        Some(Converter::Scalar(scalar)) => {
            (scalar.ty, VerificationType::descriptor(pool, scalar.ty)?)
        }
        Some(Converter::Application { owner, .. } | Converter::Required(owner)) => (
            "Ljava/lang/Object;",
            VerificationType::Object(pool.class(owner)?),
        ),
    };
    let slot = *next;
    let width = slots(ty);
    *next += width;
    let offset = type_offset(ty);
    let zero = [0x03, 0x09, 0x0b, 0x0e, 0x01][offset as usize];
    code.op(&[zero], 0, width)?;
    code.local(0x36 + offset, slot, width, 0)?;
    locals.push(verification);
    let store = 0x36 + offset;
    if let Some(field) = plan {
        code.indexed(0xb2, field, 0, 1)?;
        emit_if(code, locals, 0xc7, 1, |c| {
            let start = c.position();
            c.indexed(0xb2, field, 0, 1)?;
            c.local(0x19, source, 0, 1)?;
            c.indexed(
                0xb8,
                pool.member(
                    10,
                    "unjw/internal/ArchiveServletRequest",
                    "convertRestParameter",
                    "([Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/Object;",
                )?,
                2,
                1,
            )?;
            let end = c.position();
            let owner = match converter {
                Some(Converter::Scalar(s)) => s.owner,
                Some(Converter::Application { owner, .. } | Converter::Required(owner)) => {
                    owner.as_str()
                }
                None => STRING,
            };
            c.indexed(0xc0, pool.class(owner)?, 1, 1)?;
            if let Some(Converter::Scalar(s)) = converter
                && s.ty.len() == 1
            {
                let getter = match s.ty {
                    "Z" => "booleanValue",
                    "C" => "charValue",
                    "I" => "intValue",
                    "S" => "shortValue",
                    "J" => "longValue",
                    "B" => "byteValue",
                    "D" => "doubleValue",
                    "F" => "floatValue",
                    _ => unreachable!(),
                };
                c.indexed(
                    0xb6,
                    pool.member(10, owner, getter, &format!("(){}", s.ty))?,
                    1,
                    width,
                )?;
            }
            c.local(store, slot, width, 0)?;
            handle_failure(
                pool,
                c,
                locals,
                start,
                end,
                "java/lang/RuntimeException",
                failure,
            )
        })?;
    }
    let mut fallback = |c: &mut Code| {
        default_text(pool, c, locals, source, binding)?;
        let Some(converter) = converter else {
            c.local(0x19, source, 0, 1)?;
            return c.local(store, slot, width, 0);
        };
        c.local(0x19, source, 0, 1)?;
        emit_if(c, locals, 0xc7, 1, |c| {
            let start = c.position();
            let exception = converter.convert(pool, c, locals, source, failure)?;
            let end = c.position();
            c.local(store, slot, width, 0)?;
            if let Some(exception) = exception {
                handle_failure(pool, c, locals, start, end, exception, failure)?;
            }
            Ok(())
        })
    };
    if let Some(field) = plan {
        if !matches!(converter, Some(Converter::Required(_))) {
            code.indexed(0xb2, field, 0, 1)?;
            emit_if(code, locals, 0xc6, 1, fallback)?;
        }
    } else {
        fallback(code)?;
    }
    Ok(Argument { slot, ty })
}

fn default_text(
    pool: &mut Pool,
    code: &mut Code,
    locals: &[VerificationType],
    source: u16,
    binding: &super::Binding,
) -> Result<()> {
    if let Some(default) = &binding.default {
        code.local(0x19, source, 0, 1)?;
        emit_if(code, locals, 0xc6, 1, |c| {
            literal(pool, c, default)?;
            c.local(0x3a, source, 1, 0)
        })?;
    }
    Ok(())
}

fn handle_failure(
    pool: &mut Pool,
    c: &mut Code,
    locals: &[VerificationType],
    start: usize,
    end: usize,
    exception: &str,
    failure: u16,
) -> Result<()> {
    let jump = c.position();
    c.op(&[0xc8, 0, 0, 0, 0], 0, 0)?;
    // A converter can supply its own HTTP response. Preserve it before
    // mapping other conversion failures to a source-specific status.
    if exception == "java/lang/RuntimeException" {
        let web = "jakarta/ws/rs/WebApplicationException";
        let target = c.position();
        let class = pool.class(web)?;
        c.add_handlers(vec![ExceptionHandler {
            start,
            end,
            target,
            class,
            annotations: Default::default(),
        }]);
        c.add_frames(vec![StackMap {
            offset: target,
            locals: locals.to_vec(),
            stack: vec![VerificationType::Object(class)],
        }]);
        c.enter_block(1);
        c.indexed(
            0xb6,
            pool.member(10, web, "getResponse", "()Ljakarta/ws/rs/core/Response;")?,
            1,
            1,
        )?;
        super::write_response(pool, c, None, None, false)?;
        c.op(&[0xb1], 0, 0)?;
    }
    let target = c.position();
    let class = pool.class(exception)?;
    c.add_handlers(vec![ExceptionHandler {
        start,
        end,
        target,
        class,
        annotations: Default::default(),
    }]);
    c.add_frames(vec![StackMap {
        offset: target,
        locals: locals.to_vec(),
        stack: vec![VerificationType::Object(class)],
    }]);
    c.enter_block(1);
    c.op(&[0x57], 1, 0)?;
    status(pool, c, failure)?;
    c.patch_jump(jump, jump + 1, c.position())?;
    Ok(())
}
