//! Runtime ModuleFinder on the guest filesystem. Keep the release-selected
//! resource names, leaving file reads to the normal URL handlers.
use super::*;
use unjw_host_wasmtime::host_ref;
use unjw::java::module_descriptor::ParsedModule;
use std::collections::{BTreeMap, BTreeSet};
use url::Url;

struct Entry {
    descriptor: ParsedModule,
    resources: Arc<Resources>,
}
struct Resources {
    location: String,
    jar: bool,
    members: BTreeMap<String, String>,
}

impl Resources {
    fn find(&self, name: &str) -> Option<String> {
        let member = self.members.get(name)?;
        let mut url = Url::parse(&self.location).ok()?;
        if self.jar {
            let mut path = Url::parse("file:///").ok()?;
            // Treat percent signs in ZIP names as literals. Never let URL
            // normalization select a different member for a dot segment.
            if member.split('/').any(|part| matches!(part, "." | "..")) {
                return None;
            }
            path.path_segments_mut().ok()?.extend(member.split('/'));
            Some(format!("jar:{}!/{}", url, &path.path()[1..]))
        } else {
            url.path_segments_mut()
                .ok()?
                .pop_if_empty()
                .extend(member.split('/'));
            Some(url.into())
        }
    }
}

fn scan(
    runtime: &Runtime,
    path: &str,
    target: JavaVersion,
    preview: bool,
) -> anyhow::Result<Vec<Entry>> {
    let release = i32::from(target.release());
    let path = absolute(runtime, path);
    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();
    let read = |file: &str| {
        runtime.read_bytes(&file.encode_utf16().collect::<Vec<_>>(), release)
            .map_err(|e| anyhow::anyhow!("cannot read {file}: {e:?}"))
    };
    let kind = |file: &str| match runtime.compiler_file_type(file, release) {
        Ok(ty) => Ok(Some(ty)),
        Err(ErrorCode::NoEntry | ErrorCode::NotDirectory) => Ok(None),
        Err(e) => anyhow::bail!("cannot examine {file}: {e:?}"),
    };
    let Some(root) = kind(&path)? else {
        return Ok(entries);
    };
    let exploded = |file: &str| -> anyhow::Result<bool> {
        Ok(kind(&join(file, "module-info.class"))? == Some(DescriptorType::RegularFile))
    };
    let container = root == DescriptorType::Directory && !exploded(&path)?;
    let paths = if container {
        directory_children(runtime, &path, release)?
    } else {
        vec![path]
    };
    for file in paths {
        let mut members = BTreeMap::new();
        let (descriptor, jar, location) = match kind(&file)? {
            Some(DescriptorType::RegularFile) if file.ends_with(".jar") => {
                let mut archive =
                    BinaryArchive::open_class_path(Cursor::new(read(&file)?), target)?;
                let descriptor = archive.runtime_module(file_name(&file), target, preview)?;
                for e in &archive.units()[0].entries {
                    members.insert(e.name.clone(), e.archive_name.clone());
                }
                (descriptor, true, Url::from_file_path(&file))
            }
            Some(DescriptorType::Directory) if exploded(&file)? => {
                let (mut descriptor, _) =
                    ParsedModule::read(&read(&join(&file, "module-info.class"))?, target, preview)?;
                let mut packages = BTreeSet::new();
                let mut pending = vec![String::new()];
                while let Some(prefix) = pending.pop() {
                    let dir = join(&file, &prefix);
                    let files = runtime.compiler_directory_entries(&dir, release)
                        .map_err(|e| anyhow::anyhow!("cannot list {dir}: {e:?}"))?;
                    for entry in files {
                        let mut name = format!("{prefix}{}", entry.name);
                        if entry.type_ == DescriptorType::Directory {
                            name.push('/');
                            pending.push(name.clone());
                        } else if entry.type_ != DescriptorType::RegularFile {
                            continue;
                        } else if name.ends_with(".class")
                            && name != "module-info.class"
                            && !name.starts_with("META-INF/")
                        {
                            let (pkg, _) = name.rsplit_once('/').ok_or_else(|| {
                                anyhow::anyhow!("class in unnamed package: {name}")
                            })?;
                            let pkg = pkg.replace('/', ".");
                            if valid_name(&pkg, release) {
                                packages.insert(pkg);
                            }
                        }
                        members.insert(name.clone(), name);
                    }
                }
                if !descriptor.has_package_list() {
                    descriptor = descriptor.with_packages(packages)?;
                }
                (descriptor, false, Url::from_directory_path(&file))
            }
            _ if container => continue,
            _ => anyhow::bail!("Module format not recognized: {file}"),
        };
        anyhow::ensure!(
            seen.insert(descriptor.name().to_owned()),
            "duplicate module {}",
            descriptor.name()
        );
        let location = location
            .map_err(|_| anyhow::anyhow!("invalid module path"))?
            .to_string();
        entries.push(Entry {
            descriptor,
            resources: Arc::new(Resources {
                location,
                jar,
                members,
            }),
        });
    }
    Ok(entries)
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: impl Fn(&mut T) -> &Runtime + Copy + Send + Sync + 'static,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ScanModulePath.name(),
        move |mut caller: Caller<'_, T>, text: GuestArray, release: i32, preview: i32| {
            let name = String::from_utf16_lossy(&units(&mut caller, &text)?);
            let version = release
                .to_string()
                .parse::<JavaVersion>()
                .map_err(|e| wasmtime::format_err!("{e}"))?;
            match scan(runtime(caller.data_mut()), &name, version, preview != 0) {
                Ok(entries) => {
                    let count = entries.len() as i32;
                    Ok((Some(ExternRef::new(&mut caller, entries)?), count, None))
                }
                Err(e) => Ok((
                    None,
                    0,
                    Some(char_array(
                        &mut caller,
                        &text,
                        format!("{e:#}").encode_utf16(),
                    )?),
                )),
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::PathModuleEntry.name(),
        |mut caller: Caller<'_, T>, token: Rooted<ExternRef>, index: i32, chars: GuestArray| {
            let entry = host_ref::<Vec<Entry>, _>(&caller, &token, "invalid module path")?
                .get(index as usize)
                .context("invalid module index")?;
            let descriptor = entry.descriptor.clone();
            let resources = entry.resources.clone();
            let flags = i32::from(descriptor.is_automatic())
                | (i32::from(descriptor.is_open()) << 1)
                | i32::from(descriptor.file_flags());
            let name = char_array(&mut caller, &chars, descriptor.name().encode_utf16())?;
            let location = char_array(&mut caller, &chars, resources.location.encode_utf16())?;
            Ok((
                ExternRef::new(&mut caller, descriptor)?,
                ExternRef::new(&mut caller, resources)?,
                flags,
                name,
                location,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::PathModuleResource.name(),
        |mut caller: Caller<'_, T>, token: Rooted<ExternRef>, text: GuestArray| {
            let name = String::from_utf16_lossy(&units(&mut caller, &text)?);
            let uri = host_ref::<Arc<Resources>, _>(&caller, &token, "invalid module resources")?
                .find(&name);
            uri.map(|s| char_array(&mut caller, &text, s.encode_utf16()))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::PathModuleNames.name(),
        |mut caller: Caller<'_, T>,
         token: Rooted<ExternRef>,
         chars: GuestArray,
         string: Rooted<StructRef>,
         array: GuestArray| {
            let resources =
                host_ref::<Arc<Resources>, _>(&caller, &token, "invalid module resources")?.clone();
            let ty = string.ty(&caller)?;
            let strings = PayloadAllocator::new(&mut caller, ty);
            let mut values = Vec::with_capacity(resources.members.len());
            for name in resources.members.keys() {
                let data = char_array(&mut caller, &chars, name.encode_utf16())?;
                let value = PayloadAllocator::allocate(
                    &mut caller,
                    &strings,
                    &[Val::AnyRef(Some(data.to_anyref().into()))],
                )?;
                values.push(Val::AnyRef(Some(value.to_anyref().into())));
            }
            let ty = array.ty(&caller)?;
            let pre = ArrayRefPre::new(&mut caller, ty);
            ArrayRef::new_fixed(&mut caller, &pre, &values)
        },
    )?;
    Ok(())
}
