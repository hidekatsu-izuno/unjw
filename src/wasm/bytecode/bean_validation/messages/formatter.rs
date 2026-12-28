//! Resolve the pattern and annotation arguments once. Only the validated
//! value and the factory locale need to be read at validation time.
use super::interpolation::arithmetic;
use super::*;
use crate::wasm::bytecode::{bean_validation::index::CURRENT, exceptions};

#[derive(PartialEq)]
pub(super) struct Format {
    original: String,
    pattern: String,
    args: Vec<Arg>,
}

#[derive(PartialEq)]
enum Arg {
    Current,
    Number(arithmetic::NumberExpr),
    Property(property::Property),
    Text(String),
    Attribute(Attribute),
    Long(i64),
    Boolean(bool),
}

fn quoted(input: &str) -> Option<(&str, &str)> {
    let quote = input.chars().next()?;
    if !matches!(quote, '\'' | '"') {
        return None;
    }
    let (text, rest) = input[1..].split_once(quote)?;
    (!text.contains('\\')).then_some((text, rest.trim_start()))
}

impl Format {
    pub(super) fn parse(
        expr: &str,
        attributes: &[(&str, String)],
        annotation: &TemplateAnnotation<'_>,
        ty: &str,
    ) -> Option<Self> {
        let call = expr
            .trim()
            .strip_prefix("formatter.format")?
            .trim_start()
            .strip_prefix('(')?
            .strip_suffix(')')?;
        let (pattern, mut rest) = quoted(call.trim())?;
        let mut args = Vec::new();
        while !rest.is_empty() {
            let input = rest.strip_prefix(',')?.trim_start();
            if let Some((value, tail)) = quoted(input) {
                args.push(Arg::Text(value.into()));
                rest = tail;
                continue;
            }
            let end = super::interpolation::condition::top(input)
                .find(|(_, ch)| *ch == ',')
                .map_or(input.len(), |(i, _)| i);
            let key = input[..end].trim();
            rest = &input[end..];
            if let Some(path) = property::Property::parse(key, ty, attributes, annotation) {
                args.push(Arg::Property(path));
                continue;
            }
            let arg = match key {
                "validatedValue" => Arg::Current,
                "true" | "false" => Arg::Boolean(key == "true"),
                _ if key.parse::<i64>().is_ok() => Arg::Long(key.parse().ok()?),
                _ => {
                    let Some((_, value)) = attributes.iter().find(|(name, _)| *name == key) else {
                        args.push(Arg::Number(arithmetic::number(
                            key, attributes, annotation, ty, 0,
                        )?));
                        continue;
                    };
                    if let Some(bound) = annotation.bound(key, value) {
                        Arg::Number(arithmetic::NumberExpr::Bound(bound))
                    } else if let Some(attribute) = Attribute::read(annotation, key, value) {
                        Arg::Attribute(attribute)
                    } else {
                        Arg::Text(value.clone())
                    }
                }
            };
            args.push(arg);
        }
        Some(Self {
            original: format!("${{{expr}}}"),
            pattern: pattern.into(),
            args,
        })
    }

    pub(super) fn emit<R: Read + Seek>(&self, l: &mut Linker<R>, c: &mut Code) -> Result<()> {
        let start = c.len();
        let mut steps = Vec::new();
        for arg in &self.args {
            if let Arg::Property(path) = arg {
                let Some(methods) = path.resolve(l) else {
                    c.push(W::Call(concat::word(&self.original, l)));
                    return Ok(());
                };
                steps.push(methods);
            }
        }
        let mut steps = steps.into_iter();
        let engine = l.builtin_instance(B(Engine));
        c.push(W::Block(BlockType::Result(PAYLOAD)));
        exceptions::open_catch(c);
        field(engine, 3, 0, c);
        c.push(W::Call(concat::word(&self.pattern, l)));
        for arg in &self.args {
            let (value, primitive) = match arg {
                Arg::Number(value) => {
                    if !value.boxed(l, c)? {
                        c.truncate(start);
                        c.push(W::Call(concat::word(&self.original, l)));
                        return Ok(());
                    }
                    continue;
                }
                Arg::Property(_) => {
                    property::read(steps.next().unwrap(), l, c)?;
                    continue;
                }
                Arg::Current => {
                    c.push(W::LocalGet(CURRENT));
                    continue;
                }
                Arg::Text(text) => {
                    c.push(W::Call(concat::word(text, l)));
                    continue;
                }
                Arg::Attribute(value) => value.constant(),
                Arg::Long(n) => (W::I64Const(*n), Primitive::Long),
                Arg::Boolean(v) => (W::I32Const(i32::from(*v)), Primitive::Boolean),
            };
            c.extend([
                value,
                W::Call(static_call(
                    engine,
                    Builtin::Wrapper(primitive),
                    "valueOf",
                    &primitive.factory_descriptor(),
                    l,
                )?),
            ]);
        }
        c.extend([
            W::ArrayNewFixed {
                array_type_index: l.classes.load("[Ljava/lang/Object;")?,
                array_size: self.args.len() as u32,
            },
            W::Call(static_call(
                engine,
                Builtin::String,
                "format",
                "(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;)Ljava/lang/String;",
                l,
            )?),
            W::Br(2),
        ]);
        super::interpolation::fallback(&self.original, l, c);
        Ok(())
    }
}
