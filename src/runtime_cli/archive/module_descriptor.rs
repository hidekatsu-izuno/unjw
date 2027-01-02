use unjw::{
    java::{
        JavaVersion,
        module_descriptor::{
            DirectiveKind, ParsedModule,
            version::{Version, compare_recorded, hash_recorded},
        },
    },
    wasm::archive_runtime::{Import, MODULE},
};
use wasmtime::{
    ArrayRef, ArrayRefPre, Caller, ExternRef, Linker, Result, Rooted, StructRef, Val,
    error::Context,
};

use super::{
    http::{GuestArray, char_array, units},
    object::PayloadAllocator,
};

pub(super) fn link_version<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::IsModuleVersion.name(),
        |mut caller: Caller<'_, T>, text: GuestArray| {
            Ok(i32::from(
                Version::parse(&units(&mut caller, &text)?).is_ok(),
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::HashModuleVersion.name(),
        |mut caller: Caller<'_, T>, text: GuestArray| {
            Ok(hash_recorded(&units(&mut caller, &text)?))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CompareModuleVersions.name(),
        |mut caller: Caller<'_, T>, left: Option<GuestArray>, right: Option<GuestArray>| {
            let left = left
                .as_ref()
                .map(|text| units(&mut caller, text))
                .transpose()?;
            let right = right
                .as_ref()
                .map(|text| units(&mut caller, text))
                .transpose()?;
            Ok(compare_recorded(left.as_deref(), right.as_deref()) as i32)
        },
    )?;
    Ok(())
}

pub(super) fn link_read<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ReadModuleDescriptor.name(),
        |mut caller: Caller<'_, T>,
         input: GuestArray,
         chars: GuestArray,
         release: i32,
         preview: i32| {
            let target = release
                .to_string()
                .parse::<JavaVersion>()
                .map_err(|error| wasmtime::format_err!("{error}"))?;
            let bytes: Vec<_> = input
                .elems(&mut caller)?
                .map(|value| value.unwrap_i32() as u8)
                .collect();
            match ParsedModule::read(&bytes, target, preview != 0) {
                Ok((module, consumed)) => {
                    let text = char_array(&mut caller, &chars, module.name().encode_utf16())?;
                    let flags = (i32::from(module.is_open()) << 1)
                        | (i32::from(!module.has_package_list()) << 2)
                        | i32::from(module.file_flags());
                    let token = ExternRef::new(&mut caller, module)?;
                    Ok((
                        Some(token),
                        i32::try_from(consumed)
                            .context("module descriptor length exceeds JVM array limits")?,
                        flags,
                        text,
                    ))
                }
                Err(error) => {
                    let message =
                        char_array(&mut caller, &chars, error.to_string().encode_utf16())?;
                    Ok((None, 0, 0, message))
                }
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ModuleDescriptorText.name(),
        |mut caller: Caller<'_, T>, token: Rooted<ExternRef>, main: i32, chars: GuestArray| {
            let module = descriptor(&caller, &token)?;
            let text = if main == 0 {
                module.version().map(str::to_owned)
            } else {
                module.main_class().map(|name| name.replace('/', "."))
            };
            text.map(|text| char_array(&mut caller, &chars, text.encode_utf16()))
                .transpose()
        },
    )?;
    Ok(())
}

pub(super) fn link_names<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ModuleDescriptorNames.name(),
        |mut caller: Caller<'_, T>,
         token: Rooted<ExternRef>,
         uses: i32,
         chars: GuestArray,
         string: Rooted<StructRef>,
         array: GuestArray| {
            let module = descriptor(&caller, &token)?;
            let names: Vec<String> = if uses == 0 {
                module.packages().iter().cloned().collect()
            } else {
                module
                    .uses()
                    .iter()
                    .map(|name| name.replace('/', "."))
                    .collect()
            };
            let string_type = string.ty(&caller)?;
            let allocator = PayloadAllocator::new(&mut caller, string_type);
            let mut values = Vec::with_capacity(names.len());
            for name in names {
                values.push(java_string(&mut caller, &chars, &allocator, &name)?);
            }
            let array_type = array.ty(&caller)?;
            let allocator = ArrayRefPre::new(&mut caller, array_type);
            ArrayRef::new_fixed(&mut caller, &allocator, &values)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ModuleDescriptorDirectives.name(),
        |mut caller: Caller<'_, T>,
         token: Rooted<ExternRef>,
         kind: i32,
         chars: GuestArray,
         string: Rooted<StructRef>,
         array: GuestArray,
         entry: Rooted<StructRef>| {
            let kind = DirectiveKind::from_id(kind).context("invalid module directive kind")?;
            let directives = descriptor(&caller, &token)?.directives(kind);
            let string_type = string.ty(&caller)?;
            let string = PayloadAllocator::new(&mut caller, string_type);
            let array_type = array.ty(&caller)?;
            let array = ArrayRefPre::new(&mut caller, array_type);
            let entry_type = entry.ty(&caller)?;
            let entry = PayloadAllocator::new(&mut caller, entry_type);
            let mut values = Vec::with_capacity(directives.len());
            for directive in directives {
                let name = java_string(&mut caller, &chars, &string, &directive.name)?;
                let version = match directive.version {
                    Some(version) => java_string(&mut caller, &chars, &string, &version)?,
                    None => Val::AnyRef(None),
                };
                let members = directive
                    .members
                    .iter()
                    .map(|member| java_string(&mut caller, &chars, &string, member))
                    .collect::<Result<Vec<_>>>()?;
                let members = ArrayRef::new_fixed(&mut caller, &array, &members)?;
                let value = PayloadAllocator::allocate(
                    &mut caller,
                    &entry,
                    &[
                        name,
                        Val::I32(i32::from(directive.flags)),
                        version,
                        Val::AnyRef(Some(members.to_anyref().into())),
                        Val::AnyRef(None),
                    ],
                )?;
                values.push(Val::AnyRef(Some(value.to_anyref().into())));
            }
            ArrayRef::new_fixed(&mut caller, &array, &values)
        },
    )?;
    Ok(())
}

fn java_string<T>(
    caller: &mut Caller<'_, T>,
    chars: &GuestArray,
    allocator: &PayloadAllocator,
    text: &str,
) -> Result<Val> {
    let chars = super::http::string_storage(&mut *caller, chars, text.encode_utf16())?;
    let string =
        PayloadAllocator::allocate(caller, allocator, &[Val::AnyRef(Some(chars.to_anyref().into()))])?;
    Ok(Val::AnyRef(Some(string.to_anyref().into())))
}

fn descriptor<'a, T>(
    caller: &'a Caller<'_, T>,
    token: &Rooted<ExternRef>,
) -> Result<&'a ParsedModule> {
    crate::runtime_cli::archive::host_ref::<ParsedModule, _>(caller, &token, "invalid parsed module descriptor")
}
