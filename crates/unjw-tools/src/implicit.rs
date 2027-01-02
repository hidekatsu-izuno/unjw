//! Source-module discovery shared by JavaCompiler.run and CompilationTask.
use super::*;
use file_manager::join;
use std::collections::HashSet;
use unjw::java::compiler::{
    syntax::{self, Directive, UnitDeclaration},
    tokenize,
};

fn binary_current(prefer_source: bool, source: Option<u128>, class: Option<u128>) -> bool {
    !prefer_source && matches!((source, class), (Some(s), Some(c)) if s <= c)
}

pub(super) struct Batch {
    pub classes: Vec<ClassOutput>,
    pub modules: Vec<String>,
    pub explicit: usize,
    pub paths: Vec<String>,
}

#[derive(Debug)]
pub(super) struct Diagnostic {
    pub path: String,
    pub location: (i32, i64, i64, i64, i64),
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.path)
    }
}

#[derive(Clone)]
pub(super) struct Candidate {
    module: String,
    pub(super) path: String,
    member: Option<file_manager::SourceMember>,
}

impl Candidate {
    pub(super) fn read(
        &self,
        runtime: &Runtime,
        release: i32,
        encoding: Encoding,
    ) -> anyhow::Result<Vec<u16>> {
        if let Some(member) = &self.member {
            return decode_source(&member.read()?, encoding, &self.path);
        }
        let bytes = runtime.read_bytes(&self.path.encode_utf16().collect::<Vec<_>>(),
            release,
        )
        .map_err(|error| anyhow::anyhow!("cannot read {}: {error:?}", self.path))?;
        decode_source(&bytes, encoding, &self.path)
    }
}

fn module_descriptor(text: &[u16], version: JavaVersion) -> Option<syntax::Module> {
    let tokens = tokenize(text, version);
    let tree = syntax::parse_compilation_unit(&tokens).ok()?;
    let UnitDeclaration::Modular(module) = tree.declaration else {
        return None;
    };
    Some(module)
}

fn source_path_module(inputs: &[SourceFile<'_>], version: JavaVersion) -> String {
    inputs.iter()
        .find(|file| file.file_name == "module-info.java")
        .and_then(|file| module_descriptor(file.text, version))
        .map(|module| module.name.iter().map(|part| part.text.as_str()).collect::<Vec<_>>().join("."))
        .unwrap_or_default()
}

fn dependencies(text: &[u16], version: JavaVersion) -> Vec<String> {
    let Some(module) = module_descriptor(text, version) else {
        return Vec::new();
    };
    module
        .directives
        .iter()
        .filter_map(|directive| {
            let Directive::Requires { module, .. } = &directive.directive else {
                return None;
            };
            Some(
                module
                    .iter()
                    .map(|part| part.text.as_str())
                    .collect::<Vec<_>>()
                    .join("."),
            )
        })
        .collect()
}

pub(super) fn source_candidates(
    runtime: &Runtime,
    arguments: &Arguments<'_>,
    release: i32,
) -> anyhow::Result<Vec<(String, Candidate)>> {
    let mut result = Vec::new();
    let explicit: HashSet<_> = arguments
        .sources
        .iter()
        .map(|p| file_manager::absolute(runtime, p))
        .collect();
    let mut seen = HashSet::new();
    for root in arguments.source_roots() {
        match runtime.compiler_file_type(root, release) {
            Ok(DescriptorType::Directory) => {}
            Ok(DescriptorType::RegularFile) => {
                for (entry, member) in
                    file_manager::source_members(runtime, root, release, arguments.target)?
                {
                    if matches!(file_name(&entry), "module-info.java" | "package-info.java") {
                        continue;
                    }
                    let name = entry.trim_end_matches(".java").replace('/', ".");
                    if seen.insert(name.clone()) {
                        result.push((
                            name,
                            Candidate {
                                module: String::new(),
                                path: format!("{root}!/{entry}"),
                                member: Some(member),
                            },
                        ));
                    }
                }
                continue;
            }
            _ => continue,
        }
        for path in file_manager::source_files(runtime, root, release)? {
            if explicit.contains(&file_manager::absolute(runtime, &path))
                || matches!(file_name(&path), "module-info.java" | "package-info.java")
            {
                continue;
            }
            let relative = path
                .strip_prefix(root.trim_end_matches('/'))
                .unwrap_or(&path)
                .trim_start_matches('/')
                .trim_end_matches(".java")
                .replace('/', ".");
            if seen.insert(relative.clone()) {
                result.push((
                    relative,
                    Candidate {
                        module: String::new(),
                        path,
                        member: None,
                    },
                ));
            }
        }
    }
    Ok(result)
}

pub(super) fn compile(
    runtime: &Runtime,
    arguments: &Arguments<'_>,
    class_path: &mut ClassPath,
    inputs: &[SourceFile<'_>],
    names: &[String],
    roots: &modules::SourceRoots,
    output: Option<&str>,
    mut incremental: Option<&mut emit::Incremental>,
) -> anyhow::Result<Batch> {
    let release = i32::from(arguments.options.compiler_release.release());
    validate_modules(names, arguments.target, output)?;
    let mut modules = names.to_vec();
    let mut pending = modules.clone();
    let mut visited = HashSet::new();
    let mut implicit = Vec::new();
    let mut candidates = Vec::new();
    let mut prior = Vec::new();
    while let Some(name) = pending.pop() {
        let Some(paths) = roots.get(&name) else {
            continue;
        };
        if !visited.insert(name.clone()) {
            continue;
        }
        anyhow::ensure!(
            modules::valid_name(&name, release),
            "invalid source module {name}"
        );
        prior.push(name.clone());
        let descriptor = names.iter().zip(inputs).find_map(|(owner, file)| {
            (owner == &name && file.file_name == "module-info.java").then_some(file.text)
        });
        if let Some(text) = descriptor {
            pending.extend(dependencies(text, arguments.source));
        }
        let mut found = descriptor.is_some();
        for root in paths {
            for path in file_manager::source_files(runtime, root, release)? {
                let relative = path
                    .strip_prefix(root.trim_end_matches('/'))
                    .unwrap_or(&path)
                    .trim_start_matches('/')
                    .trim_end_matches(".java");
                let dest = join(
                    output.unwrap_or_default(),
                    &format!("{name}/{relative}.class"),
                );
                let current = binary_current(
                    arguments.prefer_source,
                    runtime.compiler_modified(&path, release),
                    runtime.compiler_modified(&dest, release),
                );
                if relative == "module-info" {
                    if found {
                        continue;
                    }
                    found = true;
                    let candidate = Candidate {
                        path,
                        member: None,
                        module: name.clone(),
                    };
                    let text = candidate.read(runtime, release, arguments.encoding)?;
                    pending.extend(dependencies(&text, arguments.source));
                    if !current {
                        modules.push(name.clone());
                        implicit.push((candidate, text));
                    }
                } else if !current && relative != "package-info" {
                    class_path.index_source(&name, relative.replace('/', "."), candidates.len());
                    candidates.push(Candidate {
                        path,
                        member: None,
                        module: name.clone(),
                    });
                }
            }
        }
    }
    // An ordinary source path supplies dependencies on demand. Files
    // discovered here are never explicit annotation-processing roots.
    // With a single module-info.java, enter() assigns every source to that
    // module. Index implicit sources there as well, without setting per-file
    // module hints (which would change the single-module output layout).
    let source_path = source_candidates(runtime, arguments, release)?;
    let source_module = if names.is_empty() && !source_path.is_empty() {
        source_path_module(inputs, arguments.source)
    } else {
        String::new()
    };
    for (name, candidate) in source_path {
        if !arguments.prefer_source && candidate.member.is_none() && arguments.class_path.is_some() {
            let relative = format!("{}.class", name.replace('.', "/"));
            let binary = arguments.class_path.into_iter().flat_map(|p| p.split(':'))
                .filter(|root| !root.is_empty())
                .find_map(|root| runtime.compiler_modified(&join(root, &relative), release));
            if binary.is_some() && binary_current(
                arguments.prefer_source, runtime.compiler_modified(&candidate.path, release), binary)
            {
                continue;
            }
        }
        class_path.index_source(&source_module, name, candidates.len());
        candidates.push(candidate);
    }
    let mut previous = arguments.selected_modules.clone();
    previous.extend(prior.iter().map(String::as_str));
    load_previous_modules(
        runtime,
        release,
        arguments.target,
        &previous,
        output,
        class_path,
    )?;
    let mut parsed =
        emit::ParsedSources::new(arguments.source, arguments.target, arguments.options)?;
    if arguments.coverage {
        parsed.enable_character_ranges();
    }
    if arguments.preview { parsed.enable_preview(); }
    parsed.enable_debug_info(arguments.debug.lines, arguments.debug.vars);
    if arguments.lint.enabled("dangling-doc-comments") && !arguments.quiet {
        parsed.enable_dangling_doc_warnings();
    }
    if arguments.lint.enabled("auxiliaryclass") && !arguments.quiet {
        parsed.enable_auxiliary_class_warnings();
    }
    if arguments.lint.enabled("serial") && !arguments.quiet {
        parsed.enable_serial_warnings();
    }
    if arguments.lint.enabled("deprecation") && !arguments.quiet {
        parsed.enable_deprecation_warnings();
    }
    if arguments.lint.enabled("unchecked") && !arguments.quiet {
        parsed.enable_unchecked_warnings();
    }
    if arguments.lint.enabled("cast") && !arguments.quiet {
        parsed.enable_cast_warnings();
    }
    if arguments.lint.enabled("rawtypes") && !arguments.quiet {
        parsed.enable_raw_type_warnings();
    }
    let mut first_new = 0;
    // Resolution can discover another dependency in an implicitly loaded
    // source. Each indexed candidate is requested at most once.
    loop {
        if let Some(options) = arguments.trace.options() {
            parsed.enable_tracing(options);
        }
        let files = inputs
            .iter()
            .map(|file| SourceFile {
                file_name: file.file_name,
                text: file.text,
            })
            .chain(implicit.iter().map(|(file, text)| SourceFile {
                file_name: file_name(&file.path),
                text,
            }))
            .collect::<Vec<_>>();
        // A compiler call from Wasm runs on a bounded guest execution stack.
        // Give recursive parsing and attribution their own native stack.
        let result = std::thread::scope(|scope| -> anyhow::Result<_> {
            let worker = std::thread::Builder::new()
                .name("java-compiler".into())
                .stack_size(64 * 1024 * 1024)
                .spawn_scoped(scope, || {
                    if first_new == 0 && let Some(options) = arguments.doclint {
                        options.check(inputs, names, arguments.source, class_path,
                            arguments.quiet, arguments.warnings_as_errors)?;
                    }
                    Ok(parsed.compile_incremental(
                        &files[first_new..], class_path, &modules, incremental.as_deref_mut(),
                    ))
                })?;
            worker.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
        })?;
        first_new = files.len();
        let requests = class_path.take_source_requests();
        if requests.is_empty() {
            // Compute offsets while the implicit UTF-16 source is still available.
            let mut classes = result.map_err(|error| {
                if arguments.dump_on_error {
                    eprintln!("{error:#}\n{}", std::backtrace::Backtrace::force_capture());
                }
                let location = diagnostic_location(&error, &files);
                let Some((file, _)) = (location.0 as usize)
                    .checked_sub(inputs.len())
                    .and_then(|index| implicit.get(index))
                else {
                    return error;
                };
                error.context(Diagnostic {
                    path: file.path.clone(),
                    location,
                })
            })?;
            if let Some(report) = parsed.take_trace() {
                arguments.trace.write(runtime, release, &files, report)?;
            }
            let mut warned = false;
            let missing_ctors = if arguments.lint.enabled("missing-explicit-ctor") && !arguments.quiet {
                parsed.missing_explicit_constructors(&modules)
            } else {
                Vec::new()
            };
            let explicit_closes = if arguments.lint.enabled("try") && !arguments.quiet {
                parsed.explicit_close_warnings()
            } else {
                Vec::new()
            };
            let resources = if arguments.lint.enabled("try") && !arguments.quiet {
                parsed.resource_warnings()
            } else {
                Vec::new()
            };
            for (locations, message) in [
                (parsed.dangling_doc_warnings(), "[dangling-doc-comments] documentation comment is not attached to any declaration"),
                (parsed.auxiliary_class_uses(), "[auxiliaryclass] auxiliary class accessed from outside its source file"),
                (parsed.serial_warnings(), "[serial] serializable class has no valid serialVersionUID"),
                (explicit_closes.as_slice(), "[try] explicit call to close() on an auto-closeable resource"),
                (resources.as_slice(), "[try] auto-closeable resource is never referenced in body of corresponding try statement"),
                (missing_ctors.as_slice(),
                    "[missing-explicit-ctor] class in exported package declares no explicit constructors"),
                (if arguments.lint.enabled("dep-ann") && !arguments.quiet { parsed.missing_deprecated() } else { &[][..] },
                    "[dep-ann] deprecated item is not annotated with @Deprecated"),
                (parsed.deprecated_uses(), "[deprecation] use of a deprecated method"),
                (parsed.unchecked_conversions(), "[unchecked] unchecked conversion"),
                (parsed.redundant_casts(), "[cast] redundant cast"),
                (parsed.raw_types(), "[rawtypes] found raw type, missing type arguments"),
            ] {
                for &(index, span) in locations {
                    let file = &files[index];
                    let line = 1 + file.text[..span.start].iter().filter(|&&c| c == 10).count();
                    eprintln!("{}:{line}: warning: {message}", file.file_name);
                    warned = true;
                }
            }
            anyhow::ensure!(!warned || !arguments.warnings_as_errors, "warnings found and -Werror specified");
            // Resolve implicit dependencies normally even when the user
            // only wants output files for the original compilation units.
            if arguments.implicit_classes == Some(false) {
                classes.retain(|class| class.source_index < inputs.len());
            }
            return Ok(Batch {
                classes,
                paths: implicit.into_iter().map(|(file, _)| file.path).collect(),
                modules,
                explicit: inputs.len(),
            });
        }
        for index in requests {
            let candidate = &candidates[index];
            let text = candidate.read(runtime, release, arguments.encoding)?;
            if !candidate.module.is_empty() {
                modules.push(candidate.module.clone());
            }
            implicit.push((candidate.clone(), text));
        }
    }
}

#[cfg(test)]
#[test]
fn single_module_source_path_resolves_nested_service_and_provider() {
    let release = JavaVersion::Java25;
    let descriptor: Vec<_> = "module example.app {
        exports api;
        provides api.Outer.Service with api.Factory.Provider;
    }".encode_utf16().collect();
    let service: Vec<_> = "package api; public class Outer { public class Service {} }"
        .encode_utf16().collect();
    let provider: Vec<_> = "package api; public class Factory {
        public static class Provider extends Outer.Service {
            public Provider() { new Outer().super(); }
        }
    }".encode_utf16().collect();
    let files = [
        SourceFile { file_name: "module-info.java", text: &descriptor },
        SourceFile { file_name: "Outer.java", text: &service },
        SourceFile { file_name: "Factory.java", text: &provider },
    ];
    assert_eq!(source_path_module(&files[1..], release), "");
    let module = source_path_module(&files[..1], release);
    assert_eq!(module, "example.app");
    let mut path = ClassPath::with_platform(release);
    path.index_source(&module, "api.Outer".into(), 0);
    path.index_source(&module, "api.Factory".into(), 1);
    path.index_source(&module, "api.Unused".into(), 2);
    let options = emit::Options { compiler_release: release, parameter_names: false, source_file: true };
    let mut parsed = emit::ParsedSources::new(release, release, options).unwrap();
    for index in 0..2 {
        assert!(parsed.compile(&files[index..=index], &path, &[]).is_err());
        assert_eq!(path.take_source_requests(), [index]);
    }
    let output = parsed.compile(&files[2..], &path, &[]).unwrap();
    assert!(path.take_source_requests().is_empty());
    for name in ["module-info", "api/Outer$Service", "api/Factory$Provider"] {
        assert!(output.iter().any(|file| file.internal_name == name));
    }
    let missing: Vec<_> = "module example.app { exports missing; }".encode_utf16().collect();
    path.index_source(&module, "missing.child.Unrelated".into(), 3);
    let error = emit::compile(
        &[SourceFile { file_name: "module-info.java", text: &missing }],
        release, &path,
    ).unwrap_err();
    assert!(error.to_string().contains("exported package is empty or missing"));
}

#[cfg(test)]
#[test]
fn source_preference_overrides_newer_binary() {
    let flags = ["-Xprefer:source".to_owned(), "-Xprefer:newer".to_owned()];
    let prefer = |args: &[String]| Arguments::parse(JavaVersion::Java25, args, false)
        .unwrap_or_else(|e| panic!("{}", e.message)).prefer_source;
    assert!(!binary_current(prefer(&flags[..1]), Some(1), Some(2)));
    assert!(binary_current(prefer(&flags), Some(1), Some(2)));
    assert!(!binary_current(prefer(&[]), Some(2), Some(1)));
}
