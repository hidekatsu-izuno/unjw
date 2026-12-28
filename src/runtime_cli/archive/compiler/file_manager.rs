//! Package-oriented input lookup over WASI directories and class-path JARs.

use crate::runtime_cli::MutexExt;
use std::{
    collections::HashMap,
    io::Cursor,
    sync::{Arc, Mutex},
};

use unjw::{
    java::{
        JavaVersion, binary_archive::BinaryArchive, compiler::platform,
        identifier::identifier_flags,
    },
    wasm::archive_runtime::{Import, MODULE, compiler_files as abi},
};
use wasmtime::{ArrayRef, ArrayRefPre, Caller, ExternRef, Linker, Result, Rooted, StructRef, Val};
use wasmtime_wasi::p2::bindings::filesystem::types::{DescriptorType, ErrorCode};

use super::{
    super::{filesystem::{compiler_directory_entries, compiler_file_type}, object::PayloadAllocator},
    GuestArray, Runtime, bytes_array, char_array, guest_strings, java_version, read_bytes, units,
};

const EXTENSIONS: [&str; 4] = [".java", ".class", ".html", ""];
type JarView = Arc<Mutex<BinaryArchive<Cursor<Vec<u8>>>>>;
type ArchiveCache = Arc<Mutex<HashMap<String, JarView>>>;

struct InputFile {
    path: String,
    kind: i32,
    member: Option<Member>,
}

#[derive(Clone)]
struct Member {
    source: MemberSource,
    name: String,
}

#[derive(Clone)]
enum MemberSource {
    Jar {
        jar: JarView,
        index: usize,
        stored_name: String,
    },
    System {
        module: String,
        release: JavaVersion,
    },
}

pub(super) fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: fn(&mut T) -> &mut Runtime,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::ExpandJavaCompilerClassPath.name(),
        move |mut caller: Caller<'_, T>, paths: GuestArray, release: i32,
              chars: GuestArray, string: Rooted<StructRef>| {
            let roots = path_list(&mut caller, Some(paths))?;
            let expanded = expand_class_path(runtime(caller.data_mut()), release, &roots);
            if expanded == roots {
                return Ok(paths);
            }
            string_array(&mut caller, paths, chars, string, expanded)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JavaCompilerResolveServices.name(),
        move |caller: Caller<'_, T>, paths: GuestArray, release: i32,
              chars: GuestArray, string: Rooted<StructRef>| {
            resolve_services(caller, runtime, paths, release, chars, string)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::NewJavaCompilerArchiveCache.name(),
        |mut caller: Caller<'_, T>| ExternRef::new(&mut caller, ArchiveCache::default()),
    )?;
    linker.func_wrap(
        MODULE,
        Import::SearchJavaCompilerFiles.name(),
        move |mut caller: Caller<'_, T>,
              paths: Option<GuestArray>,
              name: GuestArray,
              resource: Option<GuestArray>,
              request: i32,
              flags: i32,
              release: i32,
              jar_release: i32,
              cache: Rooted<ExternRef>| {
            Search {
                paths,
                name,
                resource,
                request,
                flags,
                release,
                jar_release,
                cache,
                module: None,
            }
            .submit(&mut caller, runtime)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::SearchJavaCompilerFilesInModule.name(),
        move |mut caller: Caller<'_, T>,
              paths: Option<GuestArray>,
              name: GuestArray,
              resource: Option<GuestArray>,
              request: i32,
              flags: i32,
              release: i32,
              jar_release: i32,
              cache: Rooted<ExternRef>,
              module: Option<GuestArray>| {
            Search {
                paths,
                name,
                resource,
                request,
                flags,
                release,
                jar_release,
                cache,
                module,
            }
            .submit(&mut caller, runtime)
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JavaCompilerFileAt.name(),
        move |mut caller: Caller<'_, T>,
              files: Rooted<ExternRef>,
              index: i32,
              chars: GuestArray| {
            let batch = crate::runtime_cli::archive::host_ref::<Vec<InputFile>, _>(&caller, &files, "invalid compiler input search results")?;
            let Some(file) = batch.get(index as usize) else {
                return Ok((-1, None, None, None, None, None));
            };
            let kind = file.kind;
            let path = file.path.clone();
            let member = file.member.clone();
            let key = char_array(&mut caller, &chars, path.encode_utf16())?;
            if let Some(member) = member {
                let uri = match &member.source {
                    MemberSource::Jar { stored_name, .. } => {
                        let state = runtime(caller.data_mut());
                        let file_uri = escaped_uri_path(&absolute(state, &path));
                        let entry_uri = escaped_uri_path(stored_name);
                        format!("jar:file:{file_uri}!/{entry_uri}")
                    }
                    MemberSource::System { .. } => {
                        format!("{path}/{}", escaped_uri_path(&member.name))
                    }
                };
                let basename = member.name.rsplit('/').next().unwrap_or(&member.name);
                let base = char_array(&mut caller, &chars, basename.encode_utf16())?;
                let logical = char_array(&mut caller, &chars, member.name.encode_utf16())?;
                let uri = char_array(&mut caller, &chars, uri.encode_utf16())?;
                let token = ExternRef::new(&mut caller, member)?;
                Ok((
                    kind,
                    Some(key),
                    Some(logical),
                    Some(uri),
                    Some(base),
                    Some(token),
                ))
            } else {
                Ok((kind, Some(key), None, None, None, None))
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadJavaCompilerArchiveMember.name(),
        |mut caller: Caller<'_, T>, token: Rooted<ExternRef>, bytes: GuestArray| {
            let member = crate::runtime_cli::archive::host_ref::<Member, _>(&caller, &token, "invalid compiler input file")?;
            let data = match &member.source {
                MemberSource::Jar { jar, index, .. } => jar
                    .lock_unpoisoned()
                    .read_entry(0, *index)
                    .ok(),
                MemberSource::System { module, release } => {
                    let class = member.name.strip_suffix(".class").expect("class file name");
                    platform::read(*release, module, class).ok().flatten()
                }
            };
            data.map(|contents| bytes_array(&mut caller, &bytes, &contents))
                .transpose()
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::InferJavaCompilerBinaryName.name(),
        move |mut caller: Caller<'_, T>,
              paths: Option<GuestArray>,
              file: GuestArray,
              member: Option<GuestArray>| {
            let paths = path_list(&mut caller, paths)?;
            let path = read_string(&mut caller, &file)?;
            let member = member
                .map(|member| read_string(&mut caller, &member))
                .transpose()?;
            let state = runtime(caller.data_mut());
            let file_path = absolute(state, &path);
            let relative = paths.into_iter().find_map(|root| {
                let root = absolute(state, &root);
                if let Some(member) = member.as_deref() {
                    return (root == file_path).then_some(member);
                }
                let suffix = file_path.strip_prefix(root.trim_end_matches('/'))?;
                suffix
                    .strip_prefix('/')
                    .filter(|relative| !relative.is_empty())
            });
            relative
                .map(|path| {
                    let filename = path.rsplit('/').next().unwrap_or(path);
                    let stem = filename.rsplit_once('.').map_or(filename, |(stem, _)| stem);
                    let name = &path[..path.len() - filename.len() + stem.len()];
                    char_array(&mut caller, &file, name.replace('/', ".").encode_utf16())
                })
                .transpose()
        },
    )?;
    Ok(())
}

struct Search {
    paths: Option<GuestArray>,
    name: GuestArray,
    resource: Option<GuestArray>,
    request: i32,
    flags: i32,
    release: i32,
    jar_release: i32,
    cache: Rooted<ExternRef>,
    module: Option<GuestArray>,
}

type SearchReply = (i32, Option<GuestArray>, Option<Rooted<ExternRef>>);

impl Search {
    fn submit<T>(
        self,
        caller: &mut Caller<'_, T>,
        runtime: fn(&mut T) -> &mut Runtime,
    ) -> Result<SearchReply> {
        let text = read_string(caller, &self.name)?;
        let resource = self
            .resource
            .map(|array| read_string(caller, &array))
            .transpose()?;
        let query = match Query::new(self.request, self.flags, &text, resource.as_deref()) {
            Ok(query) => query,
            Err(reason) => {
                let message = char_array(caller, &self.name, reason.encode_utf16())?;
                return Ok((abi::BAD_NAME, Some(message), None));
            }
        };
        let result = if let Some(module) = self.module {
            let module = read_string(caller, &module)?;
            Ok(system_files(java_version(self.release)?, &module, &query))
        } else {
            let paths = path_list(caller, self.paths)?;
            let cache = crate::runtime_cli::archive::host_ref::<ArchiveCache, _>(
                &*caller,
                &self.cache,
                "invalid compiler archive cache",
            )?
            .clone();
            search(
                runtime(caller.data_mut()),
                &paths,
                &query,
                self.release,
                self.jar_release,
                &mut cache.lock_unpoisoned(),
            )
        };
        match result {
            Ok(files) if files.is_empty() => Ok((0, None, None)),
            Ok(files) => Ok((0, None, Some(ExternRef::new(caller, files)?))),
            Err(error) => {
                let message = char_array(caller, &self.name, format!("{error:#}").encode_utf16())?;
                let status = if error.is::<InvalidRelease>() {
                    abi::BAD_NAME
                } else {
                    abi::IO_ERROR
                };
                Ok((status, Some(message), None))
            }
        }
    }
}

fn read_string<T>(caller: &mut Caller<'_, T>, value: &GuestArray) -> Result<String> {
    Ok(String::from_utf16_lossy(&units(caller, value)?))
}

// Use guest URLs for relative links, including escaped names. Resolve every
// entry before publishing any children, then push in reverse for depth-first lookup.
pub(super) fn extend_class_path(
    pending: &mut Vec<String>,
    path: &str,
    absolute: &[u16],
    links: &[String],
    release: i32,
) -> anyhow::Result<()> {
    if links.is_empty() {
        return Ok(());
    }
    // JDK 8 javac resolves manifest tokens as File(parent, token).
    // Preserve literal percent escapes and relative path spelling for getLocation.
    // The application class loader still resolves these tokens as URLs.
    if release == 8 {
        let parent = path.rsplit_once('/').map(|(parent, _)| parent);
        pending.extend(links.iter().rev().map(|entry| match parent {
            Some(parent) => format!("{parent}/{}", entry.trim_start_matches('/')),
            None => entry.clone(),
        }));
        return Ok(());
    }
    let base = url::Url::from_file_path(String::from_utf16(absolute)?)
        .map_err(|_| anyhow::anyhow!("invalid class path"))?;
    let mut children = Vec::new();
    for entry in links {
        let url = base.join(entry)?;
        if url.scheme() != "file" || url.has_host() {
            continue;
        }
        anyhow::ensure!(url.query().is_none() && url.fragment().is_none(),
            "invalid manifest Class-Path entry: {entry}");
        let path = url.to_file_path()
            .map_err(|_| anyhow::anyhow!("invalid manifest Class-Path entry: {entry}"))?;
        children.push(path.into_os_string().into_string()
            .map_err(|_| anyhow::anyhow!("invalid class path encoding: {entry}"))?);
    }
    pending.extend(children.into_iter().rev());
    Ok(())
}

fn expand_class_path(runtime: &Runtime, release: i32, roots: &[String]) -> Vec<String> {
    use super::super::filesystem::{settings_identity, settings_path};
    let mut seen = std::collections::HashSet::new();
    let mut pending: Vec<_> = roots.iter().rev().cloned().collect();
    let mut paths = Vec::new();
    while let Some(path) = pending.pop() {
        let absolute = settings_path(runtime, &path);
        if !seen.insert(settings_identity(runtime, &absolute)) {
            continue;
        }
        // Keep missing roots visible in getLocation. An unreadable archive
        // cannot add links and will report its error at lookup or compilation.
        if matches!(compiler_file_type(runtime, &path, release), Ok(DescriptorType::RegularFile))
            && let Ok(file) = super::super::filesystem::compiler_archive(runtime, &absolute, release)
            && let Ok(links) = BinaryArchive::read_class_path_links(
                std::io::BufReader::new(file.as_ref()), release as u16,
            )
        {
            let _ = extend_class_path(&mut pending, &path, &absolute, &links, release);
        }
        paths.push(path);
    }
    paths
}

fn string_array<T>(
    caller: &mut Caller<'_, T>, paths: GuestArray, chars: GuestArray,
    string: Rooted<StructRef>, expanded: Vec<String>,
) -> Result<GuestArray> {
    let ty = paths.ty(&*caller)?;
    let array = ArrayRefPre::new(&mut *caller, ty);
    let ty = string.ty(&*caller)?;
    let strings = PayloadAllocator::new(&mut *caller, ty);
    let mut values = Vec::with_capacity(expanded.len());
    for path in expanded {
        let text = char_array(&mut *caller, &chars, path.encode_utf16())?;
        let value = PayloadAllocator::allocate(
            &mut *caller,
            &strings,
            &[Val::AnyRef(Some(text.to_anyref().into()))],
        )?;
        values.push(Val::AnyRef(Some(value.to_anyref().into())));
    }
    ArrayRef::new_fixed(&mut *caller, &array, &values)
}

type ServiceResult = (
    Option<GuestArray>, Option<GuestArray>, Option<GuestArray>, Option<GuestArray>, i32,
);

fn resolve_services<T: 'static>(
    mut caller: Caller<'_, T>, runtime: fn(&mut T) -> &mut Runtime,
    paths: GuestArray, release: i32, chars: GuestArray, string: Rooted<StructRef>,
) -> Result<ServiceResult> {
    use unjw::java::compiler::classpath::services::BindingFailure;
    use unjw::wasm::archive_runtime::compiler_modules as modules;
    let roots = path_list(&mut caller, Some(paths))?;
    let service = read_string(&mut caller, &chars)?;
    match module_services(runtime(caller.data_mut()), release, &roots, &service) {
        Ok(binding) => Ok((
            Some(string_array(&mut caller, paths, chars, string, binding.paths)?),
            Some(string_array(&mut caller, paths, chars, string, binding.providers)?),
            Some(string_array(&mut caller, paths, chars, string, binding.explicit)?),
            None, 0,
        )),
        Err(error) => {
            let kind = match error.downcast_ref::<BindingFailure>() {
                Some(BindingFailure::Resolution(_)) => modules::RESOLUTION_ERROR,
                Some(BindingFailure::Layer(_)) => modules::LAYER_ERROR,
                None => 0,
            };
            let message = char_array(&mut caller, &chars, format!("{error:#}").encode_utf16())?;
            Ok((None, None, None, Some(message), kind))
        }
    }
}

fn module_services(
    runtime: &Runtime, release: i32, roots: &[String], service: &str,
) -> anyhow::Result<unjw::java::compiler::classpath::services::Bindings> {
    use unjw::java::compiler::classpath::services::ServiceModule;
    use super::super::filesystem::compiler_archive;
    let version = JavaVersion::from_release_i32(release)
        .ok_or_else(|| anyhow::anyhow!("unsupported compiler release {release}"))?;
    let mut modules = Vec::new();
    for (name, path) in super::modules::binary_module_entries(runtime, roots, version)? {
        let module = if matches!(compiler_file_type(runtime, &path, release), Ok(DescriptorType::Directory)) {
            let file = join(&path, "module-info.class").encode_utf16().collect::<Vec<_>>();
            let data = read_bytes(runtime, &file, release)
                .map_err(|err| anyhow::anyhow!("cannot read module {name}: {err:?}"))?;
            let mut module = ServiceModule::exploded(&data, version)?;
            let query = Query::List { package: String::new(), kinds: 1 << 1, recurse: true };
            let mut files = Vec::new();
            directory(runtime, &path, &query, release, &mut files)?;
            let prefix = join(&path, "");
            for file in files {
                if let Some((package, _)) = file.path.strip_prefix(&prefix).and_then(|p| p.rsplit_once('/')) {
                    module.add_package(package.replace('/', "."));
                }
            }
            module
        } else {
            let file = compiler_archive(runtime, &path.encode_utf16().collect::<Vec<_>>(), release)
                .map_err(|err| anyhow::anyhow!("cannot open module {name}: {err:?}"))?;
            let jar = BinaryArchive::open_class_path(std::io::BufReader::new(file.as_ref()), version)?;
            ServiceModule::archive(jar, name, version)?
        };
        modules.push((module, path));
    }
    let (parents, uses, application) = runtime.defined_classes.boot_module_bindings();
    ServiceModule::bind_with_graph(&modules, service, version, parents, uses, application)
}

fn path_list<T>(caller: &mut Caller<'_, T>, paths: Option<GuestArray>) -> Result<Vec<String>> {
    let Some(paths) = paths else {
        return Ok(Vec::new());
    };
    Ok(guest_strings(caller, &paths)?
        .iter()
        .map(|text| String::from_utf16_lossy(text))
        .collect())
}

enum Query {
    List {
        package: String,
        kinds: i32,
        recurse: bool,
    },
    Find(String),
}

impl Query {
    fn new(
        mode: i32,
        flags: i32,
        name: &str,
        resource: Option<&str>,
    ) -> std::result::Result<Self, &'static str> {
        let name = name.replace('.', "/");
        if (!name.is_empty() && !relative_name(&name))
            || (mode == abi::FIND_JAVA && name.is_empty())
        {
            return Err("invalid Java package or class name");
        }
        match mode {
            abi::LIST => Ok(Self::List {
                package: name,
                kinds: flags & 15,
                recurse: (flags & abi::RECURSE) != 0,
            }),
            abi::FIND_JAVA => {
                let extension = EXTENSIONS
                    .get(flags as usize)
                    .filter(|_| flags < 2)
                    .ok_or("expected a source or class file kind")?;
                Ok(Self::Find(format!("{name}{extension}")))
            }
            abi::FIND_RESOURCE => {
                let relative = resource
                    .filter(|path| relative_name(path))
                    .ok_or("invalid relative file name")?;
                Ok(Self::Find(join(&name, relative)))
            }
            _ => Err("invalid compiler file query"),
        }
    }

    fn matches(&self, name: &str, release: i32) -> bool {
        match self {
            Self::Find(path) => name == path,
            Self::List {
                package,
                kinds,
                recurse,
            } => {
                let name = if package.is_empty() {
                    name
                } else {
                    let Some(name) = name
                        .strip_prefix(package)
                        .and_then(|name| name.strip_prefix('/'))
                    else {
                        return false;
                    };
                    name
                };
                if let Some((parent, _)) = name.rsplit_once('/') {
                    if !recurse || !parent.split('/').all(|part| identifier(part, release)) {
                        return false;
                    }
                }
                (kinds & (1 << kind(name))) != 0
            }
        }
    }
}

fn kind(name: &str) -> i32 {
    EXTENSIONS
        .iter()
        .position(|extension| name.ends_with(extension))
        .unwrap() as i32
}

fn identifier(name: &str, release: i32) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|ch| identifier_flags(ch as i32, release) & 1 != 0)
        && chars.all(|ch| identifier_flags(ch as i32, release) & 2 != 0)
}

fn relative_name(path: &str) -> bool {
    !path.contains(['\\', '\0', ':', '?', '#'])
        && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

pub(super) fn join(directory: &str, name: &str) -> String {
    if directory.is_empty() {
        return name.to_owned();
    }
    format!("{}/{name}", directory.trim_end_matches('/'))
}

fn search(
    runtime: &Runtime,
    paths: &[String],
    query: &Query,
    release: i32,
    jar_release: i32,
    cache: &mut HashMap<String, JarView>,
) -> anyhow::Result<Vec<InputFile>> {
    let mut result = Vec::new();
    for root in paths {
        match compiler_file_type(runtime, root, release) {
            Ok(DescriptorType::Directory) => directory(runtime, root, query, release, &mut result)?,
            Ok(DescriptorType::RegularFile) => {
                let jar = archive_view(runtime, root, release, jar_release, cache)?;
                let archive = jar.lock_unpoisoned();
                result.extend(
                    archive.units()[0]
                        .entries
                        .iter()
                        .enumerate()
                        .filter(|(_, entry)| query.matches(&entry.name, release))
                        .map(|(index, entry)| InputFile {
                            path: root.clone(),
                            kind: kind(&entry.name),
                            member: Some(Member {
                                source: MemberSource::Jar {
                                    jar: jar.clone(),
                                    index,
                                    stored_name: entry.archive_name.clone(),
                                },
                                name: entry.name.clone(),
                            }),
                        }),
                );
            }
            Ok(_) | Err(ErrorCode::NoEntry | ErrorCode::NotDirectory) => {}
            Err(error) => anyhow::bail!("cannot examine {root}: {error:?}"),
        }
        if !result.is_empty() && matches!(query, Query::Find(_)) {
            break;
        }
    }
    Ok(result)
}

fn system_files(version: JavaVersion, module: &str, query: &Query) -> Vec<InputFile> {
    if !platform::modules(version).any(|name| name == module) {
        return Vec::new();
    }
    let release = i32::from(version.release());
    std::iter::once("module-info")
        .chain(platform::classes(version, module))
        .map(|class| format!("{class}.class"))
        .filter(|name| query.matches(name, release))
        .map(|name| InputFile {
            path: format!("jrt:/{module}"),
            kind: kind(&name),
            member: Some(Member {
                source: MemberSource::System {
                    module: module.into(),
                    release: version,
                },
                name,
            }),
        })
        .collect()
}

#[derive(Debug)]
struct InvalidRelease;

impl std::fmt::Display for InvalidRelease {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Invalid runtime version")
    }
}

impl std::error::Error for InvalidRelease {}

fn archive_view(
    runtime: &Runtime,
    root: &str,
    release: i32,
    version: i32,
    cache: &mut HashMap<String, JarView>,
) -> anyhow::Result<JarView> {
    let path = absolute(runtime, root);
    if let Some(jar) = cache.get(&path) {
        return Ok(jar.clone());
    }
    let contents = read_bytes(runtime, &root.encode_utf16().collect::<Vec<_>>(), release)
        .map_err(|error| anyhow::anyhow!("cannot read {root}: {error:?}"))?;
    let target = JavaVersion::from_release_i32(release)
        .ok_or_else(|| anyhow::anyhow!("unsupported compiler release {release}"))?;
    let jar = BinaryArchive::open_compiler_path(Cursor::new(contents), target, version as u32)
        .map_err(|error| anyhow::anyhow!("cannot open {root}: {error:#}"))?;
    // ZipFS validates the option only when opening a multi-release JAR.
    if version <= 0 && jar.is_multi_release_jar() {
        return Err(InvalidRelease.into());
    }
    let jar = Arc::new(Mutex::new(jar));
    cache.insert(path, jar.clone());
    Ok(jar)
}

/// A source JAR stays open while the compiler resolves references.
/// The index contains names only until a source is requested.
#[derive(Clone)]
pub(super) struct SourceMember {
    jar: JarView,
    index: usize,
}

impl SourceMember {
    pub(super) fn read(&self) -> anyhow::Result<Vec<u8>> {
        self.jar.lock_unpoisoned().read_entry(0, self.index)
    }
}

pub(super) fn source_members(
    runtime: &Runtime,
    path: &str,
    release: i32,
    target: JavaVersion,
) -> anyhow::Result<Vec<(String, SourceMember)>> {
    let query = Query::List { package: String::new(), kinds: 1, recurse: true };
    let jar = archive_view(runtime, path, release, i32::from(target.release()), &mut HashMap::new())?;
    let archive = jar.lock_unpoisoned();
    Ok(archive.units()[0].entries.iter().enumerate()
        .filter(|(_, entry)| query.matches(&entry.name, release))
        .map(|(index, entry)| (entry.name.clone(), SourceMember { jar: jar.clone(), index }))
        .collect())
}

pub(super) fn source_files(runtime: &Runtime, root: &str, release: i32) -> anyhow::Result<Vec<String>> {
    let mut files = Vec::new();
    directory(runtime, root, &Query::List {
        package: String::new(),
        kinds: 1, // JavaFileObject.Kind.SOURCE
        recurse: true,
    }, release, &mut files)?;
    Ok(files.into_iter().map(|file| file.path).collect())
}

fn directory(
    runtime: &Runtime,
    root: &str,
    query: &Query,
    release: i32,
    result: &mut Vec<InputFile>,
) -> anyhow::Result<()> {
    if let Query::Find(name) = query {
        let path = join(root, name);
        match compiler_file_type(runtime, &path, release) {
            Ok(DescriptorType::RegularFile) => result.push(InputFile {
                path,
                kind: kind(name),
                member: None,
            }),
            Ok(_) | Err(ErrorCode::NoEntry | ErrorCode::NotDirectory) => {}
            Err(error) => anyhow::bail!("cannot examine {path}: {error:?}"),
        }
        return Ok(());
    }
    let Query::List {
        package, recurse, ..
    } = query
    else {
        unreachable!()
    };
    let mut pending = vec![package.clone()];
    while let Some(package) = pending.pop() {
        let path = join(root, &package);
        let mut entries = match compiler_directory_entries(runtime, &path, release) {
            Ok(entries) => entries,
            Err(ErrorCode::NoEntry | ErrorCode::NotDirectory) => continue,
            Err(error) => anyhow::bail!("cannot list {path}: {error:?}"),
        };
        entries.sort_by(|first, second| first.name.cmp(&second.name));
        for entry in entries {
            let name = join(&package, &entry.name);
            if entry.type_ == DescriptorType::Directory {
                if *recurse && identifier(&entry.name, release) {
                    pending.push(name);
                }
            } else if query.matches(&name, release) {
                let path = join(root, &name);
                if matches!(
                    compiler_file_type(runtime, &path, release),
                    Ok(DescriptorType::RegularFile)
                ) {
                    result.push(InputFile {
                        path,
                        kind: kind(&name),
                        member: None,
                    });
                }
            }
        }
    }
    Ok(())
}

pub(super) fn absolute(runtime: &Runtime, path: &str) -> String {
    let path = if path.starts_with('/') {
        path.to_owned()
    } else {
        join(
            runtime
                .properties
                .get("user.dir")
                .map_or("/", String::as_str),
            path,
        )
    };
    let mut parts = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    format!("/{}", parts.join("/"))
}

fn escaped_uri_path(path: &str) -> String {
    use std::fmt::Write;
    let mut result = String::new();
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-' | b'.' | b'_' | b'~') {
            result.push(char::from(byte));
        } else {
            write!(result, "%{byte:02X}").unwrap();
        }
    }
    result
}
