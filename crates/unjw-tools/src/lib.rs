//! Runtime entry point for the Rust Java source-to-classfile compiler.

use unjw_host_wasmtime::object::RootedGcExt as _;
mod doclint;
mod documentation;
mod file_manager;
mod implicit;
mod modules;
mod print;
mod processing;
mod trace;

use std::io::Cursor;
use unjw::java::encoding::Encoding;

use unjw::{
    java::{
        JavaVersion,
        binary_archive::BinaryArchive,
        compiler::{
            classpath::{ClassPath, Location},
            emit::{self, ClassOutput, CompileError, SourceFile},
        },
    },
    wasm::archive_runtime::{Import, MODULE},
};
use wasmtime::{Caller, ExternRef, Linker, Result, Rooted, error::Context};
use wasmtime_wasi::p2::bindings::filesystem::types::{self, DescriptorType, ErrorCode};

use unjw::java::compiler::classpath::services::{Bindings, ServiceModule};
use unjw_host_wasmtime::{GuestArray, bytes_array, char_array, object, object::Payload, units};

/// Access to guest files and module bindings for javax.tools and javadoc.
pub trait Environment {
    fn property(&self, key: &str) -> Option<&str>;
    fn bind_services(
        &self,
        modules: &[(ServiceModule, String)],
        service: &str,
        version: JavaVersion,
    ) -> anyhow::Result<Bindings>;
    fn compiler_file_type(
        &self,
        path: &str,
        release: i32,
    ) -> std::result::Result<DescriptorType, ErrorCode>;
    fn read_bytes(&self, path: &[u16], release: i32) -> std::result::Result<Vec<u8>, ErrorCode>;
    fn read_class_directory(
        &self,
        root: &str,
        release: i32,
    ) -> std::result::Result<Vec<(String, Vec<u8>)>, ErrorCode>;
    fn validate_compiler_destination(
        &self,
        path: &str,
        release: i32,
    ) -> std::result::Result<(), ErrorCode>;
    fn write_compiler_output(
        &self,
        path: &str,
        release: i32,
        bytes: Vec<u8>,
    ) -> std::result::Result<(), ErrorCode>;
    fn settings_identity(&self, path: &[u16]) -> String;
    fn settings_path(&self, name: &str) -> Vec<u16>;
    fn compiler_archive(
        &self,
        path: &[u16],
        release: i32,
    ) -> std::result::Result<std::sync::Arc<std::fs::File>, ErrorCode>;
    fn compiler_modified(&self, path: &str, release: i32) -> Option<u128>;
    fn compiler_directory_entries(
        &self,
        path: &str,
        release: i32,
    ) -> std::result::Result<Vec<types::DirectoryEntry>, ErrorCode>;
}

pub use documentation::link as link_documentation;
pub use file_manager::link as link_file_manager;
pub use modules::link as link_modules;
type Runtime = dyn Environment;

pub fn link_options<T: 'static>(linker: &mut Linker<T>) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::JavaCompilerOption.name(),
        |mut caller: Caller<'_, T>, option: GuestArray, release: i32| {
            let option = String::from_utf16_lossy(&units(&mut caller, &option)?);
            let count = if matches!(
                option.as_str(),
                "-proc:none"
                    | "-parameters"
                    | "-implicit:none"
                    | "-implicit:class"
                    | "-nowarn"
                    | "-Werror"
            ) || DebugOptions::parse(&option).is_some()
                || (release >= 25 && option.starts_with("--debug="))
                || Lints::default().apply(&option, release)
                || matches!(
                    option.as_str(),
                    "-Xprefer:source" | "-Xprefer:newer" | "-O" | "-doe" | "-Xprint"
                )
                || doclint::Options::parse(&option).is_some()
                || option == "-Xjcov"
                || (release >= 12 && option == "--enable-preview")
            {
                0
            } else if matches!(option.as_str(), "-source" | "-target")
                || (release >= 25 && option == "--debug")
            {
                1
            } else if release >= 9
                && (option == "-m"
                    || [
                        "--source",
                        "--target",
                        "--release",
                        "--add-modules",
                        "--module",
                    ]
                    .iter()
                    .any(|name| {
                        option == *name
                            || option
                                .strip_prefix(name)
                                .is_some_and(|suffix| suffix.starts_with('='))
                    }))
            {
                1
            } else {
                -1
            };
            Ok(count)
        },
    )?;
    Ok(())
}

pub fn link<T: 'static>(
    linker: &mut Linker<T>,
    runtime: impl Fn(&mut T) -> &Runtime + Copy + Send + Sync + 'static,
) -> Result<()> {
    linker.func_wrap(
        MODULE,
        Import::RunJavaCompiler.name(),
        move |mut caller: Caller<'_, T>, args: GuestArray, release: i32, chars: GuestArray| {
            let release = java_version(release)?;
            let arguments = unjw_host_wasmtime::object::rooted_elems(&args, &mut caller)?
                .into_iter()
                .map(|entry| {
                    entry
                        .unwrap_anyref()
                        .cloned()
                        .context("missing compiler argument")
                })
                .collect::<Result<Vec<_>>>()?;
            let arguments = arguments
                .into_iter()
                .map(|entry| {
                    let text = entry.unwrap_rooted_array(&mut caller)?;
                    Ok(String::from_utf16(&units(&mut caller, &text)?))
                })
                .collect::<Result<std::result::Result<Vec<_>, _>>>()?;
            let result = match arguments {
                Ok(arguments) => run(runtime(caller.data_mut()), release, &arguments, false, None),
                Err(_) => Err(Failure::usage("invalid Unicode in compiler arguments")),
            };
            match result {
                Ok(()) => Ok((0, None)),
                Err(error) => {
                    let message = format!("error: {}", error.message);
                    let output = char_array(&mut caller, &chars, message.encode_utf16())?;
                    Ok((error.status, Some(output)))
                }
            }
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JavaCompilationTaskTarget.name(),
        |mut caller: Caller<'_, T>, arguments: GuestArray, version: i32| {
            let arguments: Vec<_> = guest_strings(&mut caller, &arguments)?
                .iter()
                .map(|text| String::from_utf16_lossy(text))
                .collect();
            let options = Arguments::parse(java_version(version)?, &arguments, false)
                .map_err(|error| wasmtime::Error::msg(error.message))?;
            Ok(i32::from(options.target.release()))
        },
    )?;
    // javac validates option syntax when creating the task, but checks
    // compatibility between source and target when the task is called.
    for (import, check_levels) in [
        (Import::ValidateJavaCompilationTask, false),
        (Import::JavaCompilationLevelError, true),
    ] {
        linker.func_wrap(
            MODULE,
            import.name(),
            move |mut caller: Caller<'_, T>,
                  arguments: GuestArray,
                  version: i32,
                  chars: GuestArray| {
                let arguments: Vec<_> = guest_strings(&mut caller, &arguments)?
                    .iter()
                    .map(|text| String::from_utf16_lossy(text))
                    .collect();
                let result =
                    Arguments::parse(java_version(version)?, &arguments, false).and_then(|args| {
                        if check_levels {
                            args.validate_levels()
                        } else {
                            Ok(())
                        }
                    });
                result
                    .err()
                    .map(|error| char_array(&mut caller, &chars, error.message.encode_utf16()))
                    .transpose()
            },
        )?;
    }
    linker.func_wrap(
        MODULE,
        Import::AnalyzeJavaTask.name(),
        move |mut caller: Caller<'_, T>,
              args: GuestArray,
              texts: GuestArray,
              version: i32,
              chars: GuestArray,
              classes: Option<GuestArray>,
              modules: Option<GuestArray>,
              patches: Option<GuestArray>| {
            let mut strings = |array: Option<GuestArray>| -> Result<Vec<String>> {
                let values = array
                    .map(|a| guest_strings(&mut caller, &a))
                    .transpose()?
                    .unwrap_or_default();
                Ok(values.iter().map(|s| String::from_utf16_lossy(s)).collect())
            };
            let options = strings(Some(args))?;
            let paths = strings(classes)?;
            let modules = strings(modules)?;
            let patches = strings(patches)?;
            let texts = guest_strings(&mut caller, &texts)?;
            let names: Vec<_> = texts
                .iter()
                .step_by(3)
                .map(|s| String::from_utf16_lossy(s))
                .collect();
            let files: Vec<_> = names
                .iter()
                .zip(texts.chunks_exact(3))
                .map(|(name, row)| SourceFile {
                    file_name: file_name(name),
                    text: &row[1],
                })
                .collect();
            let mut analyze = || -> anyhow::Result<String> {
                let opts = Arguments::parse(java_version(version)?, &options, false)
                    .map_err(|e| anyhow::anyhow!(e.message))?;
                let cp = load_class_path(
                    runtime(caller.data_mut()),
                    version,
                    &opts,
                    &paths,
                    &modules,
                    &patches,
                    Some(&mut ProcessorModel::default()),
                )?;
                processing::task_model(&files, &opts, &cp)
            };
            let (failed, text) = match analyze() {
                Ok(model) => (0, model),
                Err(e) => (1, format!("{e:#}")),
            };
            Ok((
                failed,
                char_array(&mut caller, &chars, text.encode_utf16())?,
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::CompileJavaTaskWithEncoding.name(),
        move |mut caller: Caller<'_, T>,
              arguments: GuestArray,
              sources: GuestArray,
              version,
              custom_output,
              chars: GuestArray,
              location_paths,
              output_path,
              module_paths,
              patch_paths,
              source_modules,
              source_table,
              encoding| {
            compile_guest_task(
                &mut caller,
                runtime,
                TaskRequest {
                    arguments,
                    sources,
                    version,
                    custom_output,
                    chars,
                    locations: Some((location_paths, output_path)),
                    module_paths,
                    patch_paths,
                    source_modules,
                    source_table,
                    encoding,
                },
            )
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JavaCompilationSourcePath.name(),
        |mut caller: Caller<'_, T>, token: Rooted<ExternRef>, index: i32, chars: GuestArray| {
            let path = if let Some(path) =
                unjw_host_wasmtime::host_ref_opt::<String, _>(&caller, &token)?
            {
                path.clone()
            } else {
                let batch = unjw_host_wasmtime::host_ref::<implicit::Batch, _>(
                    &caller,
                    &token,
                    "invalid compiler batch",
                )?;
                batch
                    .classes
                    .get(index as usize)
                    .and_then(|class| class.source_index.checked_sub(batch.explicit))
                    .and_then(|i| batch.paths.get(i))
                    .context("missing implicit source for compiler output")?
                    .clone()
            };
            char_array(&mut caller, &chars, path.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JavaCompilationOutputModule.name(),
        |mut caller: Caller<'_, T>, token: Rooted<ExternRef>, index: i32, chars: GuestArray| {
            let batch = unjw_host_wasmtime::host_ref::<implicit::Batch, _>(
                &caller,
                &token,
                "invalid compiler batch",
            )?;
            let module = batch
                .classes
                .get(index as usize)
                .and_then(|class| batch.modules.get(class.source_index))
                .cloned()
                .context("missing module for compiler output")?;
            char_array(&mut caller, &chars, module.encode_utf16())
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::JavaCompilationOutput.name(),
        |mut caller: Caller<'_, T>,
         outputs: Rooted<ExternRef>,
         index: i32,
         chars: GuestArray,
         bytes: GuestArray| {
            let outputs = unjw_host_wasmtime::host_ref::<implicit::Batch, _>(
                &caller,
                &outputs,
                "invalid Java compiler output batch",
            )?;
            let Some(output) = outputs.classes.get(index as usize) else {
                return Ok((-1, None, None));
            };
            let source = if output.source_index < outputs.explicit {
                output.source_index as i32
            } else {
                -2
            };
            let binary_name = output.internal_name.replace('/', ".");
            let contents = output.bytes.clone();
            let bytes = bytes_array(&mut caller, &bytes, &contents)?;
            let name = char_array(&mut caller, &chars, binary_name.encode_utf16())?;
            Ok((source, Some(name), Some(bytes)))
        },
    )?;
    linker.func_wrap(
        MODULE,
        Import::ReadJavaCompilerFile.name(),
        move |mut caller: Caller<'_, T>, path: GuestArray, release: i32, bytes: GuestArray| {
            let path = units(&mut caller, &path)?;
            match runtime(caller.data_mut()).read_bytes(&path, release) {
                Ok(contents) => Ok((0, Some(bytes_array(&mut caller, &bytes, &contents)?))),
                Err(ErrorCode::NoEntry | ErrorCode::NotDirectory) => Ok((1, None)),
                Err(_) => Ok((2, None)),
            }
        },
    )?;
    Ok(())
}

struct TaskRequest {
    arguments: GuestArray,
    sources: GuestArray,
    version: i32,
    custom_output: i32,
    chars: GuestArray,
    locations: Option<(Option<GuestArray>, Option<GuestArray>)>,
    module_paths: Option<GuestArray>,
    patch_paths: Option<GuestArray>,
    source_modules: Option<GuestArray>,
    source_table: Option<Rooted<ExternRef>>,
    encoding: Option<GuestArray>,
}

type TaskReply = (
    i32,
    i64,
    i64,
    i64,
    i64,
    Option<GuestArray>,
    Option<Rooted<ExternRef>>,
);

fn compile_guest_task<T>(
    caller: &mut Caller<'_, T>,
    runtime: impl Fn(&mut T) -> &Runtime + Copy + Send + Sync + 'static,
    request: TaskRequest,
) -> Result<TaskReply> {
    let TaskRequest {
        arguments,
        sources,
        version,
        custom_output,
        chars,
        locations,
        module_paths,
        patch_paths,
        source_modules,
        source_table,
        encoding,
    } = request;
    let encoding = encoding
        .map(|name| units(&mut *caller, &name))
        .transpose()?
        .map(|name| String::from_utf16_lossy(&name));
    let width = if locations.is_some() { 3 } else { 2 };
    let (location_paths, output_path) = locations.unwrap_or_default();
    let arguments = guest_strings(&mut *caller, &arguments)?;
    let arguments: Vec<_> = arguments
        .iter()
        .map(|text| String::from_utf16_lossy(text))
        .collect();
    let sources = guest_strings(&mut *caller, &sources)?;
    wasmtime::ensure!(
        sources.len().is_multiple_of(width),
        "invalid Java compilation task source table"
    );
    let names: Vec<_> = sources
        .iter()
        .step_by(width)
        .map(|text| String::from_utf16_lossy(text))
        .collect();
    let files: Vec<_> = names
        .iter()
        .zip(sources.iter().skip(1).step_by(width))
        .map(|(name, text)| SourceFile {
            file_name: file_name(name),
            text,
        })
        .collect();
    let source_paths: Vec<_> = if width == 3 {
        sources
            .iter()
            .skip(2)
            .step_by(width)
            .map(|path| String::from_utf16_lossy(path))
            .collect()
    } else {
        Vec::new()
    };
    let source_paths: Vec<_> = source_paths.iter().map(String::as_str).collect();
    let location_paths = location_paths
        .map(|paths| guest_strings(&mut *caller, &paths))
        .transpose()?
        .unwrap_or_default();
    let location_paths: Vec<_> = location_paths
        .iter()
        .map(|path| String::from_utf16_lossy(path))
        .collect();
    let module_paths: Vec<_> = module_paths
        .map(|paths| guest_strings(&mut *caller, &paths))
        .transpose()?
        .unwrap_or_default()
        .iter()
        .map(|path| String::from_utf16_lossy(path))
        .collect();
    let patch_paths: Vec<_> = patch_paths
        .map(|paths| guest_strings(&mut *caller, &paths))
        .transpose()?
        .unwrap_or_default()
        .iter()
        .map(|path| String::from_utf16_lossy(path))
        .collect();
    let source_modules: Vec<_> = source_modules
        .map(|paths| guest_strings(&mut *caller, &paths))
        .transpose()?
        .unwrap_or_default()
        .iter()
        .map(|path| String::from_utf16_lossy(path))
        .collect();
    let output_path = output_path
        .map(|path| units(&mut *caller, &path))
        .transpose()?
        .map(|path| String::from_utf16_lossy(&path));
    let roots = source_table
        .map(|token| modules::source_roots(caller, &token))
        .transpose()?
        .unwrap_or_default();
    let result = compile_task(
        runtime(caller.data_mut()),
        java_version(version)?,
        &arguments,
        &files,
        custom_output != 0,
        Locations {
            source_paths: &source_paths,
            class_path: &location_paths,
            module_path: &module_paths,
            patch_paths: &patch_paths,
            source_modules: &source_modules,
            roots: &roots,
            encoding: encoding.as_deref(),
            output: output_path.as_deref(),
        },
    );
    match result {
        Ok(outputs) => {
            let outputs = outputs
                .map(|outputs| ExternRef::new(&mut *caller, outputs))
                .transpose()?;
            Ok((-1, -1, -1, -1, -1, None, outputs))
        }
        Err(error) => {
            // -1 has no source. -2 identifies an implicit path in the reply handle.
            let message = char_array(&mut *caller, &chars, format!("{error:#}").encode_utf16())?;
            if let Some(diagnostic) = error.downcast_ref::<implicit::Diagnostic>() {
                let (_, start, end, line, column) = diagnostic.location;
                let path = ExternRef::new(&mut *caller, diagnostic.path.clone())?;
                return Ok((-2, start, end, line, column, Some(message), Some(path)));
            }
            let (source, start, end, line, column) = diagnostic_location(&error, &files);
            Ok((source, start, end, line, column, Some(message), None))
        }
    }
}

fn java_version(release: i32) -> Result<JavaVersion> {
    JavaVersion::from_release_i32(release)
        .ok_or_else(|| wasmtime::Error::msg("expected a Java version of 8, 11, 17, 21, or 25"))
}

fn guest_strings<T>(caller: &mut Caller<'_, T>, array: &GuestArray) -> Result<Vec<Vec<u16>>> {
    let entries: Vec<_> = unjw_host_wasmtime::object::rooted_elems(&array, &mut *caller)?;
    entries
        .into_iter()
        .map(|entry| {
            let string = entry
                .unwrap_anyref()
                .context("missing Java compiler text")?
                .unwrap_rooted_struct(&mut *caller)?;
            let value = string.payload_field(&mut *caller, 0)?;
            let text = value
                .unwrap_anyref()
                .context("missing Java String value")?
                .unwrap_rooted_array(&mut *caller)?;
            units(caller, &text)
        })
        .collect()
}

fn diagnostic_location(
    error: &anyhow::Error,
    files: &[SourceFile<'_>],
) -> (i32, i64, i64, i64, i64) {
    let Some(error) = error.downcast_ref::<CompileError>() else {
        return (-1, -1, -1, -1, -1);
    };
    if error.source_index >= files.len() {
        // Implicit files have no corresponding JavaFileObject in the caller's unit array.
        return (-1, -1, -1, -1, -1);
    }
    let index = error.source_index as i32;
    let Some(span) = error.span else {
        return (index, -1, -1, -1, -1);
    };
    let source = files[error.source_index].text;
    let mut line = 1;
    let mut column = 1;
    let mut cr = false;
    for &unit in source.iter().take(span.start) {
        match unit {
            13 => {
                line += 1;
                column = 1;
            }
            10 => {
                line += i64::from(!cr);
                column = 1;
            }
            9 => column += 8 - (column - 1) % 8,
            _ => column += 1,
        }
        cr = unit == 13;
    }
    (index, span.start as i64, span.end as i64, line, column)
}

struct Failure {
    status: i32,
    message: String,
}

impl Failure {
    fn usage(message: impl Into<String>) -> Self {
        Self {
            status: 2,
            message: message.into(),
        }
    }

    fn compilation(message: impl Into<String>) -> Self {
        Self {
            status: 1,
            message: message.into(),
        }
    }
}

fn source_encoding(name: &str) -> anyhow::Result<Encoding> {
    Encoding::open(name).ok_or_else(|| anyhow::anyhow!("unsupported encoding: {name}"))
}

fn decode_source(bytes: &[u8], encoding: Encoding, path: &str) -> anyhow::Result<Vec<u16>> {
    let text = encoding
        .decode_strict(bytes)
        .ok_or_else(|| anyhow::anyhow!("{path}: invalid {} source", encoding.name()))?;
    Ok(text.encode_utf16().collect())
}

#[derive(Default)]
struct Lints(std::collections::HashSet<&'static str>);

impl Lints {
    fn for_compiler(release: JavaVersion) -> Self {
        let mut flags = Self::default();
        flags.0.insert("options");
        if release >= JavaVersion::Java11 {
            flags.0.insert("dep-ann");
        }
        flags
    }

    fn enabled(&self, key: &str) -> bool {
        self.0.contains(key)
    }

    // Both JavaCompiler.isSupportedOption and the command line use this parser.
    fn apply(&mut self, option: &str, release: i32) -> bool {
        const KEYS: &[(&str, i32)] = &[
            ("options", 8),
            ("dep-ann", 8),
            ("rawtypes", 8),
            ("cast", 8),
            ("unchecked", 8),
            ("deprecation", 8),
            ("missing-explicit-ctor", 16),
            ("serial", 8),
            ("try", 8),
            ("auxiliaryclass", 8),
            ("dangling-doc-comments", 23),
        ];
        let categories = match option {
            "-Xlint" => "all",
            _ => match option.strip_prefix("-Xlint:") {
                Some(categories) => categories,
                None => return false,
            },
        };
        for entry in categories.split(',') {
            match entry {
                "none" => self.0.clear(),
                "all" => self.0.extend(
                    KEYS.iter()
                        .filter(|(_, since)| release >= *since)
                        .map(|p| p.0),
                ),
                _ => {
                    let key = entry.strip_prefix('-').unwrap_or(entry);
                    let Some(&(name, _)) = KEYS
                        .iter()
                        .find(|&&(name, since)| name == key && release >= since)
                    else {
                        return false;
                    };
                    if entry.starts_with('-') {
                        self.0.remove(name);
                    } else {
                        self.0.insert(name);
                    }
                }
            }
        }
        true
    }
}

struct Arguments<'a> {
    encoding: Encoding,
    source: JavaVersion,
    platform: JavaVersion,
    target: JavaVersion,
    options: emit::Options,
    destination: Option<&'a str>,
    headers: Option<&'a str>,
    class_path: Option<&'a str>,
    source_path: Option<&'a str>,
    implicit_classes: Option<bool>,
    prefer_source: bool,
    doclint: Option<doclint::Options>,
    coverage: bool,
    debug: DebugOptions,
    trace: trace::Settings<'a>,
    dump_on_error: bool,
    print_declarations: bool,
    quiet: bool,
    lint: Lints,
    preview: bool,
    warnings_as_errors: bool,
    module_path: Option<&'a str>,
    module_roots: Vec<&'a str>,
    module_sources: Vec<&'a str>,
    selected_modules: Vec<&'a str>,
    patches: Vec<(&'a str, &'a str)>,
    sources: Vec<&'a str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DebugOptions {
    source: bool,
    lines: bool,
    vars: bool,
}

impl DebugOptions {
    fn parse(option: &str) -> Option<Self> {
        let flags = match option {
            "-g" => "source,lines,vars",
            "-g:none" => {
                return Some(Self {
                    source: false,
                    lines: false,
                    vars: false,
                });
            }
            _ => option.strip_prefix("-g:")?,
        };
        let mut debug = Self {
            source: false,
            lines: false,
            vars: false,
        };
        for flag in flags.split(',') {
            match flag {
                "source" => debug.source = true,
                "lines" => debug.lines = true,
                "vars" => debug.vars = true,
                _ => return None,
            }
        }
        Some(debug)
    }
}

impl<'a> Arguments<'a> {
    fn check_obsolete_levels(&self) -> std::result::Result<(), Failure> {
        if self.quiet
            || !self.lint.enabled("options")
            || self.options.compiler_release < JavaVersion::Java21
        {
            return Ok(());
        }
        let mut warned = false;
        for (name, level) in [("source", self.source), ("target", self.target)] {
            if level == JavaVersion::Java8 {
                eprintln!(
                    "warning: [options] {name} value 8 is obsolete and will be removed in a future release"
                );
                warned = true;
            }
        }
        if warned {
            eprintln!(
                "warning: [options] To suppress warnings about obsolete options, use -Xlint:-options."
            );
            if self.warnings_as_errors {
                return Err(Failure::compilation("warnings found and -Werror specified"));
            }
        }
        Ok(())
    }

    fn validate_levels(&self) -> std::result::Result<(), Failure> {
        if self.source > self.target {
            return Err(Failure::usage(format!(
                "specified target release {} is too old for the specified source release {}",
                self.target.release(),
                self.source.release()
            )));
        }
        Ok(())
    }

    fn parse(
        release: JavaVersion,
        args: &'a [String],
        command: bool,
    ) -> std::result::Result<Self, Failure> {
        let mut arguments = Self {
            source: release,
            platform: release,
            target: release,
            encoding: Encoding::Utf8,
            options: emit::Options {
                compiler_release: release,
                parameter_names: false,
                source_file: true,
            },
            destination: None,
            headers: None,
            class_path: None,
            source_path: None,
            implicit_classes: None,
            prefer_source: false,
            doclint: None,
            coverage: false,
            trace: trace::Settings::default(),
            debug: DebugOptions {
                source: true,
                lines: true,
                vars: false,
            },
            dump_on_error: false,
            print_declarations: false,
            quiet: false,
            lint: Lints::for_compiler(release),
            preview: false,
            warnings_as_errors: false,
            module_path: None,
            module_roots: Vec::new(),
            module_sources: Vec::new(),
            selected_modules: Vec::new(),
            patches: Vec::new(),
            sources: Vec::new(),
        };
        let mut explicit_release = false;
        let mut explicit_levels = false;
        let mut source_paths = std::collections::HashSet::new();
        let mut args = args.iter().map(String::as_str);
        while let Some(arg) = args.next() {
            let (option, inline) = if arg.starts_with("--") {
                arg.split_once('=')
                    .map_or((arg, None), |(name, value)| (name, Some(value)))
            } else {
                (arg, None)
            };
            let mut value = || {
                inline
                    .or_else(|| args.next())
                    .ok_or_else(|| Failure::usage(format!("option {option} requires an argument")))
            };
            match option {
                "-encoding" if command => {
                    arguments.encoding = source_encoding(value()?)
                        .map_err(|error| Failure::usage(error.to_string()))?;
                }
                "-d" => arguments.destination = Some(value()?),
                "-h" => arguments.headers = Some(value()?),
                "-classpath" | "-cp" => arguments.class_path = Some(value()?),
                "--class-path" if release >= JavaVersion::Java11 => {
                    arguments.class_path = Some(value()?)
                }
                "--module" | "-m" if release >= JavaVersion::Java11 => {
                    let modules = value()?;
                    if modules.is_empty() {
                        return Err(Failure::usage("missing module name"));
                    }
                    arguments.selected_modules = modules.split(',').collect();
                }
                "-sourcepath" | "--source-path" if command => {
                    arguments.source_path = Some(value()?);
                }
                "--module-source-path" if command && release >= JavaVersion::Java11 => {
                    arguments.module_sources.push(value()?);
                }
                "--module-path" | "-p" if release >= JavaVersion::Java11 => {
                    arguments.module_path = Some(value()?);
                }
                "--patch-module" if release >= JavaVersion::Java11 => {
                    let (name, paths) = value()?
                        .split_once('=')
                        .filter(|(name, paths)| {
                            !name.is_empty() && !paths.is_empty() && !name.contains('/')
                        })
                        .ok_or_else(|| Failure::usage("invalid --patch-module argument"))?;
                    if arguments
                        .patches
                        .iter()
                        .any(|(existing, _)| *existing == name)
                    {
                        return Err(Failure::usage("duplicate --patch-module argument"));
                    }
                    arguments.patches.push((name, paths));
                }
                "--add-modules" if release >= JavaVersion::Java11 => {
                    arguments.module_roots.extend(value()?.split(','));
                }
                "-source" | "-target" | "--source" | "--target"
                    if !option.starts_with("--") || release >= JavaVersion::Java11 =>
                {
                    explicit_levels = true;
                    let raw = value()?;
                    let level = match raw {
                        "1.8" => Some(JavaVersion::Java8),
                        _ => raw
                            .parse::<JavaVersion>()
                            .ok()
                            .filter(|level| level.release().to_string() == raw),
                    }
                    .filter(|&level| level <= release)
                    .ok_or_else(|| Failure::usage(format!("invalid {option} release: {raw}")))?;
                    if option.ends_with("source") {
                        arguments.source = level;
                    } else {
                        arguments.target = level;
                    }
                }
                "--release" if release >= JavaVersion::Java11 => {
                    explicit_release = true;
                    let target = value()?;
                    arguments.target = target
                        .parse::<u16>()
                        .ok()
                        .and_then(JavaVersion::compiler_release)
                        .filter(|&target| target <= release)
                        .ok_or_else(|| {
                            Failure::usage(format!("release version {target} not supported"))
                        })?;
                    arguments.source = arguments.target;
                    arguments.platform = arguments.target;
                }
                "--enable-preview" if release.release() >= 12 && inline.is_none() => {
                    arguments.preview = true;
                }
                "-proc:none" => {}
                "-implicit:none" => arguments.implicit_classes = Some(false),
                "-implicit:class" => arguments.implicit_classes = Some(true),
                "-Xprefer:source" => arguments.prefer_source = true,
                "-Xprefer:newer" => arguments.prefer_source = false,
                "-Xjcov" => arguments.coverage = true,
                // javac accepts the obsolete optimization switch as a no-op.
                "-O" => {}
                "-doe" => arguments.dump_on_error = true,
                "-Xprint" => arguments.print_declarations = true,
                "--debug" if release >= JavaVersion::Java25 => arguments.trace.parse(value()?)?,
                _ if doclint::Options::parse(arg).is_some() => {
                    arguments.doclint = doclint::Options::parse(arg);
                }
                "-nowarn" => arguments.quiet = true,
                _ if arguments.lint.apply(option, release.release().into()) => {}
                "-Werror" => arguments.warnings_as_errors = true,
                _ if option.starts_with("-g:") || option == "-g" => {
                    arguments.debug = DebugOptions::parse(option)
                        .ok_or_else(|| Failure::usage(format!("invalid flag: {option}")))?;
                    arguments.options.source_file = arguments.debug.source;
                }
                "-parameters" => arguments.options.parameter_names = true,
                _ if command && arg.ends_with(".java") && !arg.starts_with('-') => {
                    // javac enters a repeated command-line path once. Distinct
                    // files defining the same type still reach attribution.
                    if source_paths.insert(arg) {
                        arguments.sources.push(arg);
                    }
                }
                _ => return Err(Failure::usage(format!("invalid flag: {arg}"))),
            }
        }
        if explicit_release && explicit_levels {
            return Err(Failure::usage(
                "--release cannot be combined with -source or -target",
            ));
        }
        if arguments.preview && arguments.source != release {
            return Err(Failure::usage(format!(
                "invalid source release {} with --enable-preview\n  (preview language features are only supported for release {})",
                arguments.source.release(),
                release.release()
            )));
        }
        if command {
            arguments.validate_levels()?;
        }
        if command && arguments.sources.is_empty() && arguments.selected_modules.is_empty() {
            return Err(Failure::usage("no source files"));
        }
        if arguments.target < JavaVersion::Java10
            && (!arguments.selected_modules.is_empty()
                || arguments.module_path.is_some()
                || !arguments.module_roots.is_empty()
                || !arguments.patches.is_empty())
        {
            return Err(Failure::usage(
                "module options require a modular Java release",
            ));
        }
        if arguments.source_path.is_some() && !arguments.module_sources.is_empty() {
            return Err(Failure::usage(
                "cannot specify both --source-path and --module-source-path",
            ));
        }
        Ok(arguments)
    }

    fn source_roots(&self) -> impl Iterator<Item = &str> {
        self.source_path
            .into_iter()
            .flat_map(|s| s.split(':'))
            .filter(|s| !s.is_empty())
    }
}

// Only the CLI's built-in tools use the host working directory. Never pass
// these handles to guest code, including build-time annotation processors.
#[cfg(feature = "cli")]
pub fn compile_sources(runtime: &Runtime, args: &[String], processed: bool, output: &mut ProjectOutput) -> anyhow::Result<()> {
    run(runtime, JavaVersion::Java25, args, processed, Some(output))
        .map_err(|e| anyhow::anyhow!("{}", e.message))
}

#[derive(Default)]
pub struct ProjectOutput {
    pub incremental: Option<emit::Incremental>,
    pub classes: Vec<(usize, String, Vec<u8>)>,
}

#[cfg(feature = "cli")]
pub fn source_model(
    runtime: &Runtime,
    args: &[String],
    processor_path: &std::ffi::OsStr,
) -> anyhow::Result<ProcessorModel> {
    let mut model = ProcessorModel::default();
    model.declarations = processing::model(runtime, args, Some((&mut model, processor_path)))?;
    Ok(model)
}

/// Collect trusted input paths during the compiler's own resolution pass.
/// Only the numeric indices and logical names are exposed to the guest.
#[derive(Default)]
pub struct ProcessorModel {
    pub declarations: String,
    pub files: Vec<String>,
    pub index: String,
}

impl ProcessorModel {
    fn input(&mut self, module: &str, path: &str, entries: &[unjw::java::binary_archive::Entry]) {
        use std::fmt::Write;
        use unjw::java::compiler::classpath::processing::escape;
        self.files.push(path.to_owned());
        writeln!(self.index, "I\t{}", escape(module)).unwrap();
        for entry in entries {
            if entry.release.is_some() {
                writeln!(
                    self.index,
                    "V\t{}\t{}",
                    escape(&entry.name),
                    escape(&entry.archive_name)
                )
                .unwrap();
            }
        }
    }
}

#[cfg(feature = "cli")]
pub fn document_sources(runtime: &Runtime, args: &[String]) -> anyhow::Result<()> {
    documentation::generate(runtime, JavaVersion::Java25, args, Vec::new())
        .map_err(anyhow::Error::msg)
}

fn run(
    runtime: &Runtime,
    release: JavaVersion,
    args: &[String],
    processed: bool,
    mut project: Option<&mut ProjectOutput>,
) -> std::result::Result<(), Failure> {
    // Parse generated units in the same Wasm instance without loading or
    // running processors inside the compiler. The ordinary WASI grants apply.
    #[cfg(feature = "cli")]
    if args.first().is_some_and(|s| s == "-XDunjw-round")
        && runtime.property("unjw.processor.host").is_some()
    {
        return processing::round(runtime, &args[1..])
            .map_err(|error| Failure::compilation(format!("{error:#}")));
    }
    let arguments = Arguments::parse(release, args, true)?;
    arguments.check_obsolete_levels()?;
    let release = i32::from(release.release());
    check_destination(runtime, release, arguments.destination)?;
    let read = |path: &str| runtime.read_bytes(&path.encode_utf16().collect::<Vec<_>>(), release);
    let mut class_path = load_class_path(runtime, release, &arguments, &[], &[], &[], None)
        .map_err(|error| Failure::compilation(format!("{error:#}")))?;
    let (paths, source_modules, roots) = modules::command_sources(
        runtime,
        release,
        &arguments.module_sources,
        &arguments.selected_modules,
        &arguments.sources,
        arguments.destination,
    )
    .map_err(|error| Failure::compilation(format!("{error:#}")))?;
    if paths.is_empty() && !arguments.selected_modules.is_empty() {
        return Ok(());
    }
    let mut paths: Vec<_> = paths.iter().map(String::as_str).collect();
    let sources = paths
        .iter()
        .map(|&path| {
            let bytes = read(path).map_err(|error| match error {
                ErrorCode::NoEntry | ErrorCode::NotDirectory => {
                    Failure::usage(format!("file not found: {path}"))
                }
                _ => Failure::compilation(format!("cannot read {path}: {error:?}")),
            })?;
            decode_source(&bytes, arguments.encoding, path)
                .map_err(|error| Failure::compilation(error.to_string()))
        })
        .collect::<std::result::Result<Vec<_>, Failure>>()?;
    let files: Vec<_> = paths
        .iter()
        .zip(&sources)
        .map(|(&path, text)| SourceFile {
            file_name: file_name(path),
            text,
        })
        .collect();
    if arguments.print_declarations {
        return print::write_declarations(&files, arguments.source, &class_path)
            .map_err(|error| Failure::compilation(format!("{error:#}")));
    }
    let batch = implicit::compile(
        runtime,
        &arguments,
        &mut class_path,
        &files,
        &source_modules,
        &roots,
        arguments.destination,
        project.as_deref_mut().and_then(|p| p.incremental.as_mut()),
    )
    .map_err(|error| Failure::compilation(format!("{error:#}")))?;
    write_headers(runtime, release, &arguments, &batch)
        .map_err(|error| Failure::compilation(format!("{error:#}")))?;
    // Only files actually requested during attribution count. Merely
    // indexing a source path or entering a generated root does not count.
    let warn_implicit = processed
        && !arguments.quiet
        && arguments.implicit_classes.is_none()
        && !batch.paths.is_empty();
    paths.extend(batch.paths.iter().map(String::as_str));
    if let Some(project) = project {
        for class in batch.classes {
            let mut entry = format!("{}.class", class.internal_name);
            if let Some(module) = batch.modules.get(class.source_index) {
                entry = format!("{module}/{entry}");
            }
            project.classes.push((class.source_index, entry, class.bytes));
        }
    } else {
        write_outputs(runtime, release, arguments.destination, &paths, &batch.modules, batch.classes)
            .map_err(|error| Failure::compilation(format!("{error:#}")))?;
    }
    if warn_implicit {
        eprintln!("warning: Implicitly compiled files were not subject to annotation processing.");
        eprintln!("  Use -implicit to specify a policy for implicit compilation.");
        if arguments.warnings_as_errors {
            return Err(Failure::compilation(
                "error: warnings found and -Werror specified",
            ));
        }
    }
    Ok(())
}

struct Locations<'a> {
    encoding: Option<&'a str>,
    source_paths: &'a [&'a str],
    class_path: &'a [String],
    module_path: &'a [String],
    patch_paths: &'a [String],
    source_modules: &'a [String],
    roots: &'a modules::SourceRoots,
    output: Option<&'a str>,
}

fn compile_task(
    runtime: &Runtime,
    version: JavaVersion,
    options: &[String],
    files: &[SourceFile<'_>],
    custom_output: bool,
    locations: Locations<'_>,
) -> anyhow::Result<Option<implicit::Batch>> {
    let mut arguments = Arguments::parse(version, options, false)
        .map_err(|error| anyhow::anyhow!(error.message))?;
    arguments
        .check_obsolete_levels()
        .map_err(|error| anyhow::anyhow!(error.message))?;
    let release = i32::from(version.release());
    if let Some(name) = locations.encoding {
        arguments.encoding = source_encoding(name)?;
    }
    anyhow::ensure!(!files.is_empty(), "no source files");
    let destination = arguments.destination.or(locations.output);
    if !custom_output {
        check_destination(runtime, release, destination)
            .map_err(|error| anyhow::anyhow!(error.message))?;
    }
    let mut class_path = load_class_path(
        runtime,
        release,
        &arguments,
        locations.class_path,
        locations.module_path,
        locations.patch_paths,
        None,
    )?;
    if arguments.print_declarations {
        print::write_declarations(files, arguments.source, &class_path)?;
        return Ok(None);
    }
    let batch = implicit::compile(
        runtime,
        &arguments,
        &mut class_path,
        files,
        locations.source_modules,
        locations.roots,
        destination,
        None,
    )?;
    write_headers(runtime, release, &arguments, &batch)?;
    if custom_output {
        return Ok(Some(batch));
    }
    write_outputs(
        runtime,
        release,
        destination,
        locations.source_paths,
        &batch.modules,
        batch.classes,
    )?;
    Ok(None)
}

fn check_destination(
    runtime: &Runtime,
    release: i32,
    destination: Option<&str>,
) -> std::result::Result<(), Failure> {
    if let Some(destination) = destination {
        runtime
            .validate_compiler_destination(destination, release)
            .map_err(|error| {
                Failure::usage(format!(
                    "cannot use output directory {destination}: {error:?}"
                ))
            })?;
    }
    Ok(())
}

fn load_class_path(
    runtime: &Runtime,
    release: i32,
    arguments: &Arguments<'_>,
    fallback: &[String],
    module_locations: &[String],
    patch_paths: &[String],
    mut processing: Option<&mut ProcessorModel>,
) -> anyhow::Result<ClassPath> {
    // The compiler's reader accepts dependencies up to its own release.
    // --release still selects the platform API, multi-release archive
    // entries and output class version, including during processing.
    let reader = JavaVersion::from_release_i32(release)
        .ok_or_else(|| anyhow::anyhow!("unsupported compiler release {release}"))?;
    let mut class_path = ClassPath::with_platform(arguments.platform);
    if processing.is_some() {
        class_path.retain_processor_metadata();
    }
    let paths: Vec<_> = match arguments.class_path {
        Some(class_path) => class_path
            .split(':')
            .filter(|path| !path.is_empty())
            .collect(),
        None => fallback.iter().map(String::as_str).collect(),
    };
    // A compiler class path contains ordinary JAR roots, even when a JAR
    // happens to contain a Spring Boot launcher. Follow manifest links in
    // depth-first order before registering the next explicit path.
    let mut pending: Vec<_> = paths.into_iter().rev().map(str::to_owned).collect();
    let mut seen = std::collections::HashSet::new();
    while let Some(path) = pending.pop() {
        let absolute = runtime.settings_path(&path);
        if !seen.insert(runtime.settings_identity(&absolute)) {
            continue;
        }
        let file = match runtime.compiler_archive(&absolute, release) {
            Ok(file) => file,
            Err(ErrorCode::NoEntry | ErrorCode::NotDirectory) => continue,
            Err(ErrorCode::IsDirectory) => {
                let files = runtime
                    .read_class_directory(&path, release)
                    .map_err(|error| anyhow::anyhow!("cannot read {path}: {error:?}"))?;
                if let Some(model) = &mut processing {
                    model.input("", &path, &[]);
                }
                class_path
                    .add_class_directory(&files, reader, arguments.preview)
                    .map_err(|error| anyhow::anyhow!("cannot read {path}: {error:#}"))?;
                continue;
            }
            Err(error) => anyhow::bail!("cannot read {path}: {error:?}"),
        };
        let archive = BinaryArchive::open_class_path(
            std::io::BufReader::new(file.as_ref()),
            arguments.target,
        )
        .map_err(|error| anyhow::anyhow!("cannot read {path}: {error:#}"))?;
        file_manager::extend_class_path(
            &mut pending,
            &path,
            &absolute,
            archive.manifest_class_path(),
            release,
        )?;
        if let Some(model) = &mut processing {
            model.input("", &path, &archive.units()[0].entries);
        }
        class_path
            .add_archive(archive, Location::ClassPath, reader, arguments.preview)
            .map_err(|error| anyhow::anyhow!("cannot read {path}: {error:#}"))?;
    }
    let module_paths: Vec<_> = match arguments.module_path {
        Some(path) => path
            .split(':')
            .filter(|path| !path.is_empty())
            .map(str::to_owned)
            .collect(),
        None => module_locations.to_vec(),
    };
    anyhow::ensure!(
        arguments.target >= JavaVersion::Java10 || module_paths.is_empty(),
        "a module path requires a modular Java release"
    );
    let entries = modules::binary_module_entries(runtime, &module_paths, arguments.target)?;
    let patches = patch_paths
        .iter()
        .filter_map(|entry| entry.split_once('='))
        .chain(
            arguments
                .patches
                .iter()
                .flat_map(|&(name, paths)| paths.split(':').map(move |path| (name, path))),
        );
    for (name, path) in patches {
        anyhow::ensure!(
            arguments.target >= JavaVersion::Java10,
            "patches require a modular Java release"
        );
        if path.is_empty()
            || !(class_path.has_module(name) || entries.iter().any(|(m, _)| m == name))
        {
            continue;
        }
        let files = match runtime.compiler_file_type(path, release) {
            Ok(DescriptorType::Directory) => {
                if let Some(model) = &mut processing {
                    model.input(&format!("patch/{name}"), path, &[]);
                }
                runtime
                    .read_class_directory(path, release)
                    .map_err(|error| anyhow::anyhow!("cannot read {path}: {error:?}"))?
            }
            Ok(DescriptorType::RegularFile) => {
                let bytes = runtime
                    .read_bytes(&path.encode_utf16().collect::<Vec<_>>(), release)
                    .map_err(|error| anyhow::anyhow!("cannot read {path}: {error:?}"))?;
                let mut archive =
                    BinaryArchive::open_class_path(Cursor::new(bytes), arguments.target)?;
                if let Some(model) = &mut processing {
                    model.input(&format!("patch/{name}"), path, &archive.units()[0].entries);
                }
                let mut files = Vec::new();
                for index in 0..archive.units()[0].entries.len() {
                    let entry = &archive.units()[0].entries[index].name;
                    if entry.ends_with(".class")
                        && !entry.starts_with("META-INF/")
                        && entry != "module-info.class"
                    {
                        files.push((entry.clone(), archive.read_entry(0, index)?));
                    }
                }
                files
            }
            Err(ErrorCode::NoEntry | ErrorCode::NotDirectory) => continue,
            other => anyhow::bail!("cannot open module patch {path}: {other:?}"),
        };
        class_path.add_module_patch(name, &files, arguments.target)?;
    }
    for (name, path) in entries {
        let read = |path: &str| {
            runtime
                .read_bytes(&path.encode_utf16().collect::<Vec<_>>(), release)
                .map_err(|error| anyhow::anyhow!("cannot read {path}: {error:?}"))
        };
        let file_type = runtime
            .compiler_file_type(&path, release)
            .map_err(|error| anyhow::anyhow!("cannot examine {path}: {error:?}"))?;
        if file_type == DescriptorType::RegularFile {
            let archive =
                BinaryArchive::open_class_path(Cursor::new(read(&path)?), arguments.target)?;
            if let Some(model) = &mut processing {
                model.input(&name, &path, &archive.units()[0].entries);
            }
            class_path.add_module_archive(archive, &name, arguments.target)?;
        } else {
            let descriptor = format!("{}/module-info.class", path.trim_end_matches('/'));
            let files = runtime
                .read_class_directory(&path, release)
                .map_err(|error| anyhow::anyhow!("cannot read {path}: {error:?}"))?;
            if let Some(model) = &mut processing {
                model.input(&name, &path, &[]);
            }
            class_path.add_module_directory(&read(&descriptor)?, &files, arguments.target)?;
        }
    }
    if !module_paths.is_empty() || !arguments.module_roots.is_empty() {
        class_path.set_module_roots(&arguments.module_roots, arguments.target)?;
    }
    Ok(class_path)
}

// The source resolver prefers declarations in this invocation. Previously
// emitted classes supply the rest of each selected module, including modules
// with no new source units at all.
fn load_previous_modules(
    runtime: &Runtime,
    release: i32,
    target: JavaVersion,
    selected: &[&str],
    destination: Option<&str>,
    class_path: &mut ClassPath,
) -> anyhow::Result<()> {
    let Some(output) = destination else {
        return Ok(());
    };
    let mut seen = std::collections::HashSet::new();
    for &module in selected {
        anyhow::ensure!(modules::valid_name(module, release), "invalid module name");
        if !seen.insert(module) || class_path.has_module(module) {
            continue;
        }
        let root = file_manager::join(output, module);
        match runtime.compiler_file_type(&root, release) {
            Ok(DescriptorType::Directory) => {}
            Err(ErrorCode::NoEntry) => continue,
            other => anyhow::bail!("cannot open module output {root}: {other:?}"),
        }
        let files = runtime
            .read_class_directory(&root, release)
            .map_err(|error| anyhow::anyhow!("cannot read {root}: {error:?}"))?;
        let descriptor = file_manager::join(&root, "module-info.class");
        match runtime.read_bytes(&descriptor.encode_utf16().collect::<Vec<_>>(), release) {
            Ok(bytes) => {
                anyhow::ensure!(
                    ClassPath::module_name(&bytes, target)? == module,
                    "wrong module descriptor in {root}"
                );
                class_path.add_module_directory(&bytes, &files, target)?;
            }
            // The descriptor itself may be one of the missing outputs.
            Err(ErrorCode::NoEntry) => class_path.add_module_patch(module, &files, target)?,
            Err(error) => anyhow::bail!("cannot read {descriptor}: {error:?}"),
        }
    }
    Ok(())
}

fn validate_modules(
    modules: &[String],
    target: JavaVersion,
    output: Option<&str>,
) -> anyhow::Result<()> {
    if modules.is_empty() {
        return Ok(());
    }
    anyhow::ensure!(
        target >= JavaVersion::Java10,
        "module source path requires a modular Java release"
    );
    anyhow::ensure!(output.is_some(), "no class output directory specified");
    // Names provided by a guest file manager become output path components.
    for name in modules {
        anyhow::ensure!(
            modules::valid_name(name, i32::from(target.release())),
            "source is not in a valid module on the module source path"
        );
    }
    Ok(())
}

fn write_headers(
    runtime: &Runtime,
    release: i32,
    arguments: &Arguments<'_>,
    batch: &implicit::Batch,
) -> anyhow::Result<()> {
    let Some(root) = arguments.headers else {
        return Ok(());
    };
    for class in &batch.classes {
        let Some((name, bytes)) = class.native_header(arguments.target)? else {
            continue;
        };
        let path = format!("{root}/{name}.h");
        runtime
            .write_compiler_output(&path, release, bytes)
            .map_err(|error| anyhow::anyhow!("cannot write {path}: {error:?}"))?;
    }
    Ok(())
}

fn write_outputs(
    runtime: &Runtime,
    release: i32,
    destination: Option<&str>,
    source_paths: &[&str],
    source_modules: &[String],
    classes: Vec<ClassOutput>,
) -> anyhow::Result<()> {
    for class in classes {
        let path = if let Some(destination) = destination {
            let destination = if destination.is_empty() {
                "."
            } else {
                destination
            };
            if let Some(module) = source_modules.get(class.source_index) {
                format!("{destination}/{module}/{}.class", class.internal_name)
            } else {
                format!("{destination}/{}.class", class.internal_name)
            }
        } else {
            let source = source_paths
                .get(class.source_index)
                .copied()
                .unwrap_or_default();
            let parent = &source[..source.len() - file_name(source).len()];
            format!("{parent}{}.class", file_name(&class.internal_name))
        };
        runtime
            .write_compiler_output(&path, release, class.bytes)
            .map_err(|error| anyhow::anyhow!("cannot write {path}: {error:?}"))?;
    }
    Ok(())
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().expect("path has a last component")
}

#[cfg(test)]
#[test]
fn dangling_doc_comments_can_be_opted_in_or_suppressed() {
    let key = "dangling-doc-comments";
    let mut flags = Lints::for_compiler(JavaVersion::Java25);
    assert!(!flags.enabled(key));
    assert!(!flags.apply("-Xlint:dangling-doc-comments", 21));
    assert!(flags.apply("-Xlint:dangling-doc-comments", 25));
    assert!(flags.enabled(key));
    assert!(flags.apply("-Xlint:all,-dangling-doc-comments", 25));
    assert!(!flags.enabled(key));
    assert!(flags.apply("-Xlint", 25));
    assert!(flags.enabled(key));
    assert!(flags.apply("-Xlint:-dangling-doc-comments", 25));
    assert!(!flags.enabled(key));
}

#[cfg(test)]
#[test]
fn debug_options_select_individual_tables() {
    for (flags, expected) in [
        (vec![], (true, true, false)),
        (vec!["-g"], (true, true, true)),
        (vec!["-g:none"], (false, false, false)),
        (vec!["-g:vars,lines"], (false, true, true)),
        (vec!["-g:none", "-g:source"], (true, false, false)),
    ] {
        let args = flags.into_iter().map(str::to_owned).collect::<Vec<_>>();
        let parsed = Arguments::parse(JavaVersion::Java25, &args, false)
            .unwrap_or_else(|error| panic!("{}", error.message));
        assert_eq!(
            (
                parsed.options.source_file,
                parsed.debug.lines,
                parsed.debug.vars
            ),
            expected
        );
    }
    for invalid in ["-g:", "-g:source,none", "-g:unknown"] {
        assert!(Arguments::parse(JavaVersion::Java25, &[invalid.to_owned()], false).is_err());
    }
}

#[cfg(test)]
#[test]
fn obsolete_release_respects_options_lint_and_werror() {
    let check = |flags: &[&str]| {
        let args = ["--release", "8", "-Werror"]
            .into_iter()
            .chain(flags.iter().copied())
            .map(str::to_owned)
            .collect::<Vec<_>>();
        Arguments::parse(JavaVersion::Java25, &args, false)
            .unwrap_or_else(|error| panic!("{}", error.message))
            .check_obsolete_levels()
    };
    assert!(check(&[]).is_err());
    assert!(check(&["-Xlint:-options"]).is_ok());
    assert!(check(&["-Xlint:-options", "-Xlint:options"]).is_err());
    assert!(check(&["-Xlint:none"]).is_ok());
    assert!(check(&["-Xlint:missing-explicit-ctor,-options"]).is_ok());
    let mut flags = Lints::default();
    assert!(!flags.apply("-Xlint:missing-explicit-ctor,invalid", 25));
    assert!(!flags.apply("-Xlint:missing-explicit-ctor", 11));
    assert!(flags.apply("-Xlint:all,-cast", 25));
    assert!(flags.enabled("unchecked"));
    assert!(!flags.enabled("cast"));
}
