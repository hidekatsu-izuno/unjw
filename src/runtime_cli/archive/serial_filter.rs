//! Compile ObjectInputFilter rules once per Java filter instance.
use crate::runtime_cli::archive::object::RootedGcExt as _;
use unjw::wasm::archive_runtime::{self as abi, Import};
use wasmtime::{Caller, ExternRef, Linker, Result, Rooted, Val, error::Context};

use super::{
    http::{string_storage, units},
    object::{Payload, PayloadAllocator},
};

use crate::runtime_cli::archive::Object;
use crate::runtime_cli::archive::Handle;

struct Filter {
    limits: [i64; 4],
    rules: Vec<Rule>,
}

struct Rule {
    module: Option<Vec<u16>>,
    name: Vec<u16>,
    kind: Kind,
    reject: bool,
}

enum Kind {
    Exact,
    Prefix,
    Package,
    Recursive,
}

impl Rule {
    fn matches(&self, class: &[u16], module: Option<&[u16]>) -> bool {
        if self
            .module
            .as_deref()
            .is_some_and(|expected| Some(expected) != module)
        {
            return false;
        }
        match self.kind {
            Kind::Exact => class == self.name,
            Kind::Prefix => class.starts_with(&self.name),
            Kind::Package => class
                .iter()
                .rposition(|&c| c == DOT)
                .is_some_and(|i| class[..i] == self.name),
            Kind::Recursive => class
                .strip_prefix(self.name.as_slice())
                .is_some_and(|tail| tail.starts_with(&[DOT])),
        }
    }
}

const DOT: u16 = b'.' as u16;
const STAR: u16 = b'*' as u16;

fn split_once(text: &[u16], separator: u8) -> Option<(&[u16], &[u16])> {
    let i = text.iter().position(|&c| c == u16::from(separator))?;
    Some((&text[..i], &text[i + 1..]))
}

fn message(prefix: &str, value: &[u16], suffix: &str) -> Vec<u16> {
    prefix
        .encode_utf16()
        .chain(value.iter().copied())
        .chain(suffix.encode_utf16())
        .collect()
}

impl Filter {
    fn parse(pattern: &[u16], release: i32) -> Result<Option<Self>, (i32, Vec<u16>)> {
        let mut filter = Self {
            limits: [i64::MAX; 4],
            rules: Vec::new(),
        };
        let mut has_limit = false;
        for part in pattern
            .split(|&c| c == u16::from(b';'))
            .filter(|s| !s.is_empty())
        {
            if let Some((key, text)) = split_once(part, b'=') {
                let index = ["maxdepth", "maxrefs", "maxbytes", "maxarray"]
                    .iter()
                    .position(|name| name.encode_utf16().eq(key.iter().copied()))
                    .ok_or_else(|| (1, message("unknown limit: ", key, "")))?;
                let value = super::integer_parse::parse(text, 10, release, true)
                    .ok_or_else(|| (2, message("For input string: \"", text, "\"")))?;
                if value < 0 {
                    return Err((1, message("negative limit: ", text, "")));
                }
                filter.limits[index] = value;
                has_limit = true;
                continue;
            }
            let invalid = |reason: &str| (1, message(&format!("{reason} in: \""), pattern, "\""));
            let reject = part.starts_with(&[u16::from(b'!')]);
            let body = &part[usize::from(reject)..];
            let (module, name) = match split_once(body, b'/') {
                Some(([], _)) => return Err(invalid("module name is missing")),
                Some((module, name)) => (Some(module.to_vec()), name),
                None => (None, body),
            };
            let (name, kind) = match name {
                [] => return Err(invalid("class or package missing")),
                [DOT, STAR] | [DOT, STAR, STAR] => return Err(invalid("package missing")),
                [pkg @ .., DOT, STAR, STAR] => (pkg, Kind::Recursive),
                [pkg @ .., DOT, STAR] => (pkg, Kind::Package),
                [prefix @ .., STAR] => (prefix, Kind::Prefix),
                _ => (name, Kind::Exact),
            };
            filter.rules.push(Rule {
                module,
                name: name.to_owned(),
                kind,
                reject,
            });
        }
        Ok((!filter.rules.is_empty() || has_limit).then_some(filter))
    }
}

fn contents<T>(caller: &mut Caller<'_, T>, object: &Object) -> Result<Rooted<wasmtime::ArrayRef>> {
    object
        .payload_field(&mut *caller, 0)?
        .unwrap_anyref()
        .context("missing string contents")?
        .unwrap_rooted_array(&mut *caller)
}

fn text<T>(caller: &mut Caller<'_, T>, object: &Object) -> Result<Vec<u16>> {
    let chars = contents(caller, object)?;
    units(caller, &chars)
}

fn new_string<T>(caller: &mut Caller<'_, T>, template: Object, text: &[u16]) -> Result<Object> {
    let chars = contents(caller, &template)?;
    let chars = string_storage(caller, &chars, text.iter().copied())?;
    let ty = template.ty(&*caller)?;
    let allocator = PayloadAllocator::new(&mut *caller, ty);
    PayloadAllocator::allocate(caller, &allocator, &[Val::AnyRef(Some(chars.to_anyref().into()))])
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
) -> Result<()> {
    linker.func_wrap(
        abi::MODULE,
        Import::ParseSerialFilter.name(),
        |mut caller: Caller<'_, T>,
         pattern: Object,
         release: i32|
         -> Result<(Option<Handle>, Option<Object>, i32)> {
            match Filter::parse(&text(&mut caller, &pattern)?, release) {
                Ok(Some(filter)) => Ok((Some(ExternRef::new(&mut caller, filter)?), None, 0)),
                Ok(None) => Ok((None, None, 0)),
                Err((kind, message)) => {
                    let error = new_string(&mut caller, pattern, &message)?;
                    Ok((None, Some(error), kind))
                }
            }
        },
    )?;
    linker.func_wrap(
        abi::MODULE,
        Import::CheckSerialFilter.name(),
        |mut caller: Caller<'_, T>,
         handle: Handle,
         class: Option<Object>,
         module: Option<Object>,
         depth: i64,
         refs: i64,
         bytes: i64,
         length: i64|
         -> Result<i32> {
            let class = class.map(|c| text(&mut caller, &c)).transpose()?;
            let module = module.map(|m| text(&mut caller, &m)).transpose()?;
            let filter = crate::runtime_cli::archive::host_ref::<Filter, _>(&caller, &handle, "invalid serial filter")?;
            let limits = filter.limits;
            if depth < 0
                || refs < 0
                || bytes < 0
                || depth > limits[0]
                || refs > limits[1]
                || bytes > limits[2]
                || length > limits[3]
            {
                return Ok(-1);
            }
            if let Some(class) = class {
                for rule in &filter.rules {
                    if rule.matches(&class, module.as_deref()) {
                        return Ok(if rule.reject { -1 } else { 1 });
                    }
                }
            }
            Ok(0)
        },
    )?;
    Ok(())
}
