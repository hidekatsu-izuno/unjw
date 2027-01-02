//! Java nominal descriptors. No class loader or runtime mirrors are involved.
use unjw::wasm::archive_runtime::{Import, MODULE, symbol::*};
use unjw_host_wasmtime::object::RootedGcExt as _;
use unjw_host_wasmtime::{GuestArray, Handle, char_array, host_ref, units};
use wasmtime::{Caller, Linker, Result};

pub fn link<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ParseDeclaration.name(),
        |mut caller: Caller<'_, T>, chars: GuestArray, kind: i32| {
            let text = String::from_utf16(&units(&mut caller, &chars)?).ok();
            text.and_then(|s| SignatureParts::parse(kind, &s))
                .map(|parts| wasmtime::ExternRef::new(&mut caller, parts))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::DeclarationPart.name(),
        |mut caller: Caller<'_, T>,
         h: Handle,
         group: i32,
         index: i32,
         template: GuestArray|
         -> Result<(i32, Option<GuestArray>)> {
            let parts = host_ref::<SignatureParts, _>(&caller, &h, "invalid signature handle")?;
            let Some(items) = parts.group(group) else {
                return Ok((0, None));
            };
            let count = items.len() as i32;
            let value = items
                .get(index as usize)
                .cloned()
                .map(|s| char_array(&mut caller, &template, s.encode_utf16()))
                .transpose()?;
            Ok((count, value))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::SymbolicDescriptor.name(),
        |mut caller: Caller<'_, T>,
         chars: GuestArray,
         operation: i32,
         arg: i32,
         release: i32|
         -> Result<(i32, Option<GuestArray>)> {
            let Ok(text) = String::from_utf16(&units(&mut caller, &chars)?) else {
                return Ok((INVALID, None));
            };
            let Some((number, result)) = evaluate(&text, operation, arg, release) else {
                return Ok((INVALID, None));
            };
            let value = result
                .map(|s| char_array(&mut caller, &chars, s.encode_utf16()))
                .transpose()?;
            Ok((number, value))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ComposeDescriptor.name(),
        |mut caller: Caller<'_, T>,
         base: GuestArray,
         single: Option<GuestArray>,
         extra: Option<GuestArray>,
         operation: i32,
         start: i32,
         end: i32|
         -> Result<(i32, Option<GuestArray>)> {
            let mut read = |array: &GuestArray| -> Result<Option<String>> {
                Ok(String::from_utf16(&units(&mut caller, array)?).ok())
            };
            let Some(text) = read(&base)? else {
                return Ok((INVALID, None));
            };
            let single = match single {
                Some(array) => match read(&array)? {
                    Some(s) => s,
                    None => return Ok((INVALID, None)),
                },
                None => String::new(),
            };
            let mut args = Vec::new();
            if let Some(extra) = extra {
                for i in 0..extra.len(&caller)? {
                    let value = extra.get(&mut caller, i)?;
                    let Some(item) = value.anyref().flatten() else {
                        return Ok((INVALID, None));
                    };
                    let Some(array) = item.rooted_array(&mut caller)? else {
                        return Ok((INVALID, None));
                    };
                    let Ok(s) = String::from_utf16(&units(&mut caller, &array)?) else {
                        return Ok((INVALID, None));
                    };
                    args.push(s);
                }
            }
            match compose(
                &text,
                &single,
                &args,
                operation,
                start as usize,
                end as usize,
            ) {
                Ok(s) => Ok((0, Some(char_array(&mut caller, &base, s.encode_utf16())?))),
                Err(status) => Ok((status, None)),
            }
        },
    )?;
    Ok(())
}

fn primitive(name: &str) -> Option<&'static str> {
    Some(match name {
        "B" => "byte",
        "C" => "char",
        "D" => "double",
        "F" => "float",
        "I" => "int",
        "J" => "long",
        "S" => "short",
        "Z" => "boolean",
        "V" => "void",
        _ => return None,
    })
}

fn valid_name(name: &str) -> bool {
    !name.contains(['.', ';', '[']) && name.split('/').all(|s| !s.is_empty())
}

fn take_type<'a>(text: &mut &'a str, allow_void: bool) -> Option<&'a str> {
    let start = *text;
    let base = start.trim_start_matches('[');
    let rank = start.len() - base.len();
    if rank > 255 {
        return None;
    }
    let n = if let Some(rest) = base.strip_prefix('L') {
        let (name, _) = rest.split_once(';')?;
        if !valid_name(name) {
            return None;
        }
        name.len() + 2
    } else {
        let tag = base.get(..1)?;
        primitive(tag)?;
        if tag == "V" && (!allow_void || rank != 0) {
            return None;
        }
        1
    };
    let (ty, rest) = start.split_at(rank + n);
    *text = rest;
    Some(ty)
}

fn display(ty: &str) -> String {
    let base = ty.trim_start_matches('[');
    let name =
        primitive(base).unwrap_or_else(|| base[1..base.len() - 1].rsplit('/').next().unwrap());
    format!("{name}{}", "[]".repeat(ty.len() - base.len()))
}

fn evaluate(text: &str, operation: i32, arg: i32, release: i32) -> Option<(i32, Option<String>)> {
    let string = |s: String| Some((0, Some(s)));
    let number = |n| Some((n, None));
    if operation == ENTRY && text.starts_with('[') {
        evaluate(text, CLASS, 0, release)?;
        return string(text.to_owned());
    }
    if matches!(operation, BINARY | INTERNAL | ENTRY) {
        if operation == BINARY && text.contains('/') {
            return None;
        }
        let name = if operation == BINARY {
            text.replace('.', "/")
        } else {
            text.to_owned()
        };
        return valid_name(&name).then(|| (0, Some(format!("L{name};"))));
    }
    if matches!(
        operation,
        METHOD | COUNT | PARAMETER | RETURN | METHOD_DISPLAY | METHOD_STRING
    ) {
        let mut rest = text.strip_prefix('(')?;
        let mut parameters = Vec::new();
        while !rest.starts_with(')') {
            parameters.push(take_type(&mut rest, false)?);
        }
        rest = &rest[1..];
        let result = take_type(&mut rest, true)?;
        if !rest.is_empty() {
            return None;
        }
        return match operation {
            METHOD => number(0),
            COUNT => number(parameters.len() as i32),
            PARAMETER => match parameters.get(arg as usize) {
                Some(ty) => string(ty.to_string()),
                None => number(BOUNDS),
            },
            RETURN => string(result.to_owned()),
            _ => {
                let args = parameters
                    .iter()
                    .map(|s| display(s))
                    .collect::<Vec<_>>()
                    .join(",");
                let desc = format!("({args}){}", display(result));
                string(if operation == METHOD_STRING {
                    format!("MethodTypeDesc[{desc}]")
                } else {
                    desc
                })
            }
        };
    }
    let mut rest = text;
    let ty = take_type(&mut rest, true)?;
    if !rest.is_empty() {
        return None;
    }
    let base = ty.trim_start_matches('[');
    let rank = ty.len() - base.len();
    match operation {
        CLASS => number(0),
        PRIMITIVE => number(i32::from(ty.len() == 1)),
        IS_ARRAY => number(i32::from(rank > 0)),
        REFERENCE => number(i32::from(ty.starts_with('L'))),
        COMPONENT => Some((0, ty.strip_prefix('[').map(str::to_owned))),
        ARRAY if ty != "V" && arg > 0 && arg as usize + rank <= 255 => {
            string(format!("{}{ty}", "[".repeat(arg as usize)))
        }
        PACKAGE => string(
            ty.strip_prefix('L')
                .and_then(|s| s.rsplit_once('/'))
                .map_or_else(String::new, |(package, _)| package.replace('/', ".")),
        ),
        DISPLAY => string(display(ty)),
        CLASS_STRING => string(if ty.len() == 1 {
            format!("PrimitiveClassDesc[{}]", display(ty))
        } else if release < 25 {
            format!("ClassDesc[{}]", display(ty))
        } else if rank > 0 {
            format!("ArrayClassDesc[{}, {rank}]", display(base))
        } else {
            format!("ClassOrInterfaceDesc[{}]", display(ty))
        }),
        _ => None,
    }
}

fn compose(
    base: &str,
    single: &str,
    args: &[String],
    op: i32,
    start: usize,
    end: usize,
) -> Result<String, i32> {
    let member = |s: &str| !s.is_empty() && !s.contains(['.', '/', ';', '[']);
    if op == QUALIFIED {
        if !member(single) || !base.is_empty() && !base.split('.').all(member) {
            return Err(INVALID);
        }
        let prefix = if base.is_empty() {
            String::new()
        } else {
            format!("{}/", base.replace('.', "/"))
        };
        return Ok(format!("L{prefix}{single};"));
    }
    if matches!(op, NESTED | NESTED_PATH) {
        let mut text = base
            .strip_suffix(';')
            .filter(|_| base.starts_with('L'))
            .ok_or(BAD_OWNER)?
            .to_owned();
        for name in std::iter::once(single).chain(args.iter().map(String::as_str)) {
            if !member(name) {
                return Err(INVALID);
            }
            text.push('$');
            text.push_str(name);
        }
        text.push(';');
        return Ok(text);
    }
    // Consume full descriptors so parentheses inside legal binary names do
    // not terminate the parameter list. No loading or slot limit applies here.
    let mut params = Vec::new();
    let mut result = base;
    if !matches!(op, FACTORY | FACTORY_EMPTY | FACTORY_LIST) {
        result = base.strip_prefix('(').ok_or(INVALID)?;
        while !result.starts_with(')') {
            params.push(take_type(&mut result, false).ok_or(INVALID)?);
        }
        result = &result[1..];
    }
    match op {
        FACTORY | FACTORY_EMPTY | FACTORY_LIST => params.extend(args.iter().map(String::as_str)),
        REBUILD => {
            params.clear();
            params.extend(args.iter().map(String::as_str));
        }
        CHANGE_RETURN => result = single,
        CHANGE_PARAMETER => *params.get_mut(start).ok_or(BOUNDS)? = single,
        INSERT if start <= params.len() => {
            params.splice(start..start, args.iter().map(String::as_str));
        }
        DROP if start < params.len() && start <= end && end <= params.len() => {
            params.drain(start..end);
        }
        DROP | INSERT => return Err(BAD_RANGE),
        _ => return Err(INVALID),
    }
    if params.contains(&"V") {
        return Err(INVALID);
    }
    Ok(format!("({}){result}", params.concat()))
}
