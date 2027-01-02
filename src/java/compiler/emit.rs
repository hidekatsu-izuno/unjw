//! JVM classfile generation for the Rust Java compiler.

mod annotations;
mod incremental;
pub use incremental::Incremental;
mod anonymous;
mod assertions;
mod body;
mod binding;
pub mod processing;
mod bridges;
mod headers;
mod classfile;
mod lint;
mod enum_class;
pub(crate) mod jsp;
pub(crate) mod rest;
mod servlet;
pub(crate) mod session;
mod module_class;
mod nesting;
mod platform_class;
mod private_access;
mod record_class;
mod ranges;
pub mod trace;
#[cfg(test)]
mod tests;

use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap, HashSet},
};

use anyhow::{Context, Result, bail, ensure};

use crate::java::classfile::{
    ABSTRACT, ANNOTATION, AnnotationValue, ENUM, FINAL, INTERFACE, MANDATED, PRIVATE, PROTECTED,
    NATIVE, PUBLIC, STATIC, SYNCHRONIZED, SYNTHETIC, TRANSIENT, VARARGS, VOLATILE,
};

use super::{
    JavaVersion, Keyword,
    classpath::ClassPath,
    enter::{self, Source, TypeId, TypeOrigin},
    resolve::{
        Class, ENUM_PARAMETERS, FieldId, InvocationTypeArgument, ResolvedType, Resolver,
        method_signature,
    },
    signature::Type as GenericType,
    syntax::{
        self, Modifier, Type, TypeDeclarationKind, TypeParameter, UnitDeclaration,
        expression::VariableModifier,
        members::{MemberKind, MethodResult, Parameter},
        statement::StatementTree,
    },
    tokenize,
};
use annotations::{SourceAnnotations, Target as AnnotationTarget, TypeAnnotations};
use body::{BodyEmitter, Captures};
use classfile::{ClassHeader, InnerClass, Member, Pool, RecordField};
pub(crate) use module_class::write_platform_module;
pub(crate) use platform_class::write_platform_class;
use record_class::RecordConstructor;

pub struct SourceFile<'a> {
    pub file_name: &'a str,
    pub text: &'a [u16],
}

#[derive(Debug)]
pub struct ClassOutput {
    header: bool,
    /// JVM internal name, with slashes between package components.
    pub internal_name: String,
    /// Index of the source file that declares this class.
    pub source_index: usize,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Copy)]
pub struct Options {
    /// Release of the compiler, which can differ from the target release.
    pub compiler_release: JavaVersion,
    /// Retain formal parameter names in the classfile, as with `-parameters`.
    pub parameter_names: bool,
    /// Include the SourceFile attribute unless debug information is disabled.
    pub source_file: bool,
}

/// Preserve a name's position through the body emitter's error contexts.
#[derive(Debug)]
struct NamePosition(usize);

impl std::fmt::Display for NamePosition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "at offset {}", self.0)
    }
}

/// Location information for an error reported against an input source.
#[derive(Debug)]
pub struct CompileError {
    pub source_index: usize,
    pub span: Option<super::Span>,
    message: String,
}

impl std::fmt::Display for CompileError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for CompileError {}

fn source_error(source_index: usize, span: Option<super::Span>, message: String) -> anyhow::Error {
    CompileError {
        source_index,
        span,
        message,
    }
    .into()
}

/// Compile a batch of sources into JVM classfiles. The class path supplies
/// declaration metadata. Code generation reports unsupported constructs as
/// errors and returns the batch only when every source was emitted.
pub fn compile(
    files: &[SourceFile<'_>],
    release: JavaVersion,
    classpath: &ClassPath,
) -> Result<Vec<ClassOutput>> {
    compile_with_options(
        files,
        release,
        classpath,
        Options {
            compiler_release: release,
            parameter_names: false,
            source_file: true,
        },
    )
}

/// Compile a batch with the selected compiler options and target release.
pub fn compile_with_options(
    files: &[SourceFile<'_>],
    release: JavaVersion,
    classpath: &ClassPath,
    options: Options,
) -> Result<Vec<ClassOutput>> {
    compile_with_modules(files, release, classpath, options, &[])
}

/// A module source path supplies one module name per input unit. Without
/// that location, a single descriptor may still name the entire batch.
pub fn compile_with_modules(
    files: &[SourceFile<'_>],
    release: JavaVersion,
    classpath: &ClassPath,
    options: Options,
    modules: &[String],
) -> Result<Vec<ClassOutput>> {
    compile_with_levels(files, release, release, classpath, options, modules)
}

/// The source level controls syntax and declaration rules. The target level
/// controls classfile features, while the caller selects the platform API.
pub fn compile_with_levels(
    files: &[SourceFile<'_>],
    source: JavaVersion,
    release: JavaVersion,
    classpath: &ClassPath,
    options: Options,
    modules: &[String],
) -> Result<Vec<ClassOutput>> {
    ParsedSources::new(source, release, options)?.compile(files, classpath, modules)
}

/// Syntax trees for one compilation task. Implicit source discovery only
/// appends files, but each round must resolve names against the full batch.
pub struct ParsedSources {
    source: JavaVersion,
    release: JavaVersion,
    options: Options,
    units: Vec<(String, syntax::CompilationUnit)>,
    positions: Option<Vec<ranges::Positions>>,
    debug_lines: bool,
    debug_vars: bool,
    trace: Option<RefCell<trace::Report>>,
    preview: bool,
    debug_info: Vec<ranges::DebugInfo>,
    missing_deprecated: Vec<(usize, super::Span)>,
    dangling_docs: Option<Vec<(usize, super::Span)>>,
    auxiliary_uses: Option<Vec<(usize, super::Span)>>,
    serial: Option<Vec<(usize, super::Span)>>,
    raw_types: Option<Vec<(usize, super::Span)>>,
    deprecated_uses: Option<Vec<(usize, super::Span)>>,
    unchecked_conversions: Option<Vec<(usize, super::Span)>>,
    redundant_casts: Option<Vec<(usize, super::Span)>>,
}

impl ParsedSources {
    pub fn new(source: JavaVersion, release: JavaVersion, options: Options) -> Result<Self> {
        ensure!(source <= release, "source exceeds target release");
        ensure!(
            release <= options.compiler_release,
            "target exceeds compiler release"
        );
        Ok(Self {
            source,
            release,
            options,
            units: Vec::new(),
            positions: None,
            debug_lines: false,
            debug_vars: false,
            trace: None,
            preview: false,
            debug_info: Vec::new(),
            missing_deprecated: Vec::new(),
            dangling_docs: None,
            auxiliary_uses: None,
            serial: None,
            raw_types: None,
            deprecated_uses: None,
            unchecked_conversions: None,
            redundant_casts: None,
        })
    }

    fn push(&mut self, file: &SourceFile<'_>) -> Result<()> {
        let index = self.units.len();
        let tokens = tokenize(file.text, self.source);
        if let Some(diagnostic) = tokens.diagnostics.first() {
            return Err(source_error(
                index,
                Some(diagnostic.span),
                format!(
                    "{}: {:?} at {:?}",
                    file.file_name, diagnostic.kind, diagnostic.span
                ),
            ));
        }
        let tree = syntax::parse_compilation_unit(&tokens).map_err(|error| {
            source_error(
                index,
                Some(error.span),
                format!("{}: {error:?}", file.file_name),
            )
        })?;
        self.missing_deprecated.extend(
            lint::missing_deprecated(file.text, &tokens, &tree)
                .into_iter()
                .map(|span| (index, span)),
        );
        if let Some(warnings) = &mut self.dangling_docs {
            warnings.extend(
                lint::dangling::collect(file.text, &tokens, &tree)
                    .into_iter()
                    .map(|span| (index, span)),
            );
        }
        self.units.push((file.file_name.to_owned(), tree));
        if let Some(positions) = &mut self.positions {
            positions.push(ranges::Positions::new(file.text));
        }
        if self.debug_lines || self.debug_vars {
            self.debug_info.push(ranges::DebugInfo::new(file.text, self.debug_lines, self.debug_vars));
        }
        Ok(())
    }

    /// Retain source positions for -Xjcov before adding the first file.
    pub fn enable_character_ranges(&mut self) {
        self.positions = Some(Vec::new());
    }

    /// Allow preview syntax for the current compiler release.
    pub fn enable_preview(&mut self) {
        self.preview = self.source.release() == 25 && self.release == self.source;
    }

    /// Choose Code debug attributes before adding the first source file.
    pub fn enable_debug_info(&mut self, lines: bool, variables: bool) {
        self.debug_lines = lines;
        self.debug_vars = variables;
    }

    pub fn enable_tracing(&mut self, options: trace::Options) {
        self.trace = Some(RefCell::new(trace::Report::new(options)));
    }

    pub fn take_trace(&mut self) -> Option<trace::Report> {
        self.trace.take().map(RefCell::into_inner)
    }

    pub fn missing_explicit_constructors(&self, modules: &[String]) -> Vec<(usize, super::Span)> {
        lint::missing_explicit_constructors(&self.units, modules)
    }

    pub fn missing_deprecated(&self) -> &[(usize, super::Span)] {
        &self.missing_deprecated
    }

    pub fn enable_dangling_doc_warnings(&mut self) {
        self.dangling_docs = Some(Vec::new());
    }

    pub fn dangling_doc_warnings(&self) -> &[(usize, super::Span)] {
        self.dangling_docs.as_deref().unwrap_or_default()
    }

    pub fn resource_warnings(&self) -> Vec<(usize, super::Span)> {
        lint::resources::collect(&self.units, false)
    }

    pub fn enable_auxiliary_class_warnings(&mut self) {
        self.auxiliary_uses = Some(Vec::new());
    }

    pub fn auxiliary_class_uses(&self) -> &[(usize, super::Span)] {
        self.auxiliary_uses.as_deref().unwrap_or_default()
    }

    pub fn explicit_close_warnings(&self) -> Vec<(usize, super::Span)> {
        lint::resources::collect(&self.units, true)
    }

    pub fn enable_serial_warnings(&mut self) {
        self.serial = Some(Vec::new());
    }

    pub fn serial_warnings(&self) -> &[(usize, super::Span)] {
        self.serial.as_deref().unwrap_or_default()
    }

    pub fn enable_deprecation_warnings(&mut self) {
        self.deprecated_uses = Some(Vec::new());
    }

    pub fn deprecated_uses(&self) -> &[(usize, super::Span)] {
        self.deprecated_uses.as_deref().unwrap_or_default()
    }

    pub fn enable_unchecked_warnings(&mut self) {
        self.unchecked_conversions = Some(Vec::new());
    }

    pub fn unchecked_conversions(&self) -> &[(usize, super::Span)] {
        self.unchecked_conversions.as_deref().unwrap_or_default()
    }

    pub fn enable_cast_warnings(&mut self) {
        self.redundant_casts = Some(Vec::new());
    }

    pub fn redundant_casts(&self) -> &[(usize, super::Span)] {
        self.redundant_casts.as_deref().unwrap_or_default()
    }

    pub fn enable_raw_type_warnings(&mut self) {
        self.raw_types = Some(Vec::new());
    }

    pub fn raw_types(&self) -> &[(usize, super::Span)] {
        self.raw_types.as_deref().unwrap_or_default()
    }

    /// Append the newly discovered files and emit the whole batch.
    /// Module names, when provided, cover the entire batch in source order.
    pub fn compile(
        &mut self,
        additional: &[SourceFile<'_>],
        classpath: &ClassPath,
        modules: &[String],
    ) -> Result<Vec<ClassOutput>> {
        self.compile_incremental(additional, classpath, modules, None)
    }

    pub fn compile_incremental(
        &mut self,
        additional: &[SourceFile<'_>],
        classpath: &ClassPath,
        modules: &[String],
        incremental: Option<&mut Incremental>,
    ) -> Result<Vec<ClassOutput>> {
        ensure!(
            modules.is_empty() || modules.len() == self.units.len() + additional.len(),
            "invalid source module table"
        );
        self.units.reserve(additional.len());
        for file in additional {
            self.push(file)?;
        }
        let sources: Vec<_> = self
            .units
            .iter()
            .enumerate()
            .map(|(index, (file_name, tree))| Source {
                file_name,
                module: modules.get(index).map(String::as_str),
                tree,
            })
            .collect();
        let reuse = if let Some(state) = incremental {
            state.select(&sources, additional)?
        } else {
            &[]
        };
        emit_sources(
            reuse,
            self.positions.as_deref(),
            self.preview,
            &self.debug_info,
            self.trace.as_ref(),
            self.auxiliary_uses.as_mut(),
            self.serial.as_mut(),
            &sources, self.source, self.release, classpath, self.options, self.raw_types.as_mut(), self.deprecated_uses.as_mut(), self.unchecked_conversions.as_mut(), self.redundant_casts.as_mut(),
        )
    }
}

fn emit_sources(
    reuse: &[bool],
    positions: Option<&[ranges::Positions]>,
    preview: bool,
    debug_info: &[ranges::DebugInfo],
    trace: Option<&RefCell<trace::Report>>,
    auxiliary_uses: Option<&mut Vec<(usize, super::Span)>>,
    serial: Option<&mut Vec<(usize, super::Span)>>,
    sources: &[Source<'_>],
    source: JavaVersion,
    release: JavaVersion,
    classpath: &ClassPath,
    options: Options,
    raw_types: Option<&mut Vec<(usize, super::Span)>>,
    deprecated_uses: Option<&mut Vec<(usize, super::Span)>>,
    unchecked_conversions: Option<&mut Vec<(usize, super::Span)>>,
    redundant_casts: Option<&mut Vec<(usize, super::Span)>>,
) -> Result<Vec<ClassOutput>> {
    let declarations = enter::enter(sources, source);
    if let Some(diagnostic) = declarations
        .diagnostics()
        .iter()
        .find(|diagnostic| diagnostic.kind.is_error())
    {
        return Err(source_error(
            diagnostic.source,
            Some(diagnostic.span),
            format!(
                "{}: {:?} at {:?}",
                sources[diagnostic.source].file_name, diagnostic.kind, diagnostic.span
            ),
        ));
    }
    let resolver = Resolver::with_completions(
        sources, &declarations, classpath,
        trace.is_some_and(|trace| trace.borrow().options.completions),
    );
    if let Some(diagnostic) = resolver.diagnostics().first() {
        return Err(source_error(
            diagnostic.source,
            Some(diagnostic.span),
            format!(
                "{}: {:?} at {:?}",
                sources[diagnostic.source].file_name, diagnostic.kind, diagnostic.span
            ),
        ));
    }
    if let Some(diagnostic) = resolver.hierarchy_diagnostics().first() {
        let source = declarations.ty(diagnostic.class).source;
        return Err(source_error(
            source,
            Some(diagnostic.span),
            format!(
                "{}: {:?} at {:?}",
                sources[source].file_name, diagnostic.kind, diagnostic.span
            ),
        ));
    }
    let source_annotations = SourceAnnotations::collect(&declarations, &resolver, release)?;
    let mut output = Vec::new();
    let mut annotated_packages = HashSet::new();
    for (source_id, source) in sources.iter().enumerate() {
        if reuse.get(source_id) == Some(&true) {
            continue;
        }
        match &source.tree.declaration {
            UnitDeclaration::Modular(module) => {
                let annotations = annotations::bind_package_or_module(
                    &resolver,
                    &source_annotations,
                    source_id,
                    release,
                    &module.annotations,
                    AnnotationTarget::Module,
                )?;
                output.push(module_class::emit(
                    module,
                    source_id,
                    release,
                    &declarations,
                    &resolver,
                    &annotations,
                    options.source_file,
                )?);
            }
            UnitDeclaration::Ordinary {
                package: Some(package),
                ..
            } if !package.annotations.is_empty() => {
                let name = declarations.sources()[source_id]
                    .package
                    .as_deref()
                    .context("missing package name")?;
                if !annotated_packages.insert((source.module, name)) {
                    return Err(source_error(
                        source_id,
                        Some(package.annotations[0].span),
                        format!("package {name} has already been annotated"),
                    ));
                }
                let annotations = annotations::bind_package_or_module(
                    &resolver,
                    &source_annotations,
                    source_id,
                    release,
                    &package.annotations,
                    AnnotationTarget::Package,
                )?;
                let internal_name = format!("{}/package-info", name.replace('.', "/"));
                let bytes = classfile::write_package(
                    &internal_name,
                    release,
                    &annotations,
                    options.source_file,
                )?;
                output.push(ClassOutput {
                    header: false,
                    internal_name,
                    source_index: source_id,
                    bytes,
                });
            }
            _ => {}
        }
    }
    let nests = if release.release() >= 11 {
        nesting::Nests::new(&declarations)
    } else {
        nesting::Nests::default()
    };
    let class_names: HashSet<_> = declarations
        .type_ids()
        .map(|id| declarations.ty(id).binary_name.as_str())
        .collect();
    let deprecation = RefCell::new(Vec::new());
    let unchecked = RefCell::new(Vec::new());
    let casts = RefCell::new(Vec::new());
    let order: Vec<_> = declarations.nest_order().collect();
    for owners in order.chunk_by(|_, next| declarations.ty(*next).enclosing_type.is_some()) {
        let owner = declarations.ty(owners[0]);
        if reuse.get(owner.source) == Some(&true) {
            continue;
        }
        let root = &owner.binary_name;
        let assertion_root = root.replace('.', "/");
        let assertion_holder = assertions::holder_name(root, &class_names);
        let mut captures = Captures::default();
        let has_anonymous = owners
            .iter()
            .any(|&owner| declarations.ty(owner).is_anonymous());
        let mut anonymous = anonymous::AnonymousClasses::default();
        anonymous.discovering = has_anonymous;
        loop {
            let private_access = private_access::PrivateAccess::default();
            let mut compiled = Vec::with_capacity(owners.len());
            for &owner in owners {
                let ty = declarations.ty(owner);
                let name = ty.binary_name.replace('.', "/");
                let class = ClassEmitter {
                    positions: positions.map(|maps| &maps[ty.source]),
                    preview: std::cell::Cell::new(preview.then_some(false)),
                    debug: debug_info.get(ty.source),
                    trace,
                    resolver: &resolver,
                    deprecation: deprecated_uses.as_ref().map(|_| &deprecation),
                    unchecked: unchecked_conversions.as_ref().map(|_| &unchecked),
                    casts: redundant_casts.as_ref().map(|_| &casts),
                    source_annotations: &source_annotations,
                    owner,
                    source: ty.source,
                    assertions: assertions::Flag::new(
                        &assertion_root,
                        if resolver.is_interface_class(Class::Source(owner)) {
                            &assertion_holder
                        } else {
                            &name
                        },
                    ),
                    name,
                    release,
                    options,
                    is_enum: matches!(ty.origin, TypeOrigin::Explicit(tree)
                        if matches!(tree.kind, TypeDeclarationKind::Enum { .. })),
                    blank_finals: HashMap::new(),
                    private_access: &private_access,
                    closure_methods: RefCell::default(),
                    captures: &captures,
                    anonymous: &anonymous,
                };
                let (_, nest_members) = nests.attributes(owner);
                compiled.push((
                    owner,
                    class.emit(ty.origin, nest_members).map_err(|error| {
                        source_error(
                            ty.source,
                            error.downcast_ref::<NamePosition>().map(|position| super::Span {
                                start: position.0,
                                end: position.0,
                            }),
                            format!(
                                "{} ({}): {error:#}",
                                sources[ty.source].file_name, ty.binary_name
                            ),
                        )
                    })?,
                ));
            }
            // A local class can need a value solely to pass it to another
            // constructor. Finish the nest only once all such uses are known.
            let captures_changed = captures.advance();
            if anonymous.advance() || captures_changed {
                continue;
            }
            if anonymous.discovering {
                anonymous.discovering = false;
                continue;
            }
            write_nest(
                &mut compiled,
                &nests,
                &private_access,
                release,
                options,
                sources,
                &mut output,
            )?;
            break;
        }
    }
    if declarations
        .types()
        .iter()
        .any(enter::DeclaredType::is_anonymous)
        && let Some(diagnostic) = resolver.hierarchy_issues().first()
    {
        let source = declarations.ty(diagnostic.class).source;
        return Err(source_error(
            source,
            Some(diagnostic.span),
            format!(
                "{}: {:?} at {:?}",
                sources[source].file_name, diagnostic.kind, diagnostic.span
            ),
        ));
    }
    if let Some(warnings) = auxiliary_uses {
        *warnings = lint::auxiliary::collect(sources, &declarations, &resolver);
    }
    if let Some(warnings) = serial {
        *warnings = lint::serial::collect(&declarations, &resolver);
    }
    if let Some(warnings) = raw_types {
        warnings.clear();
        lint::collect(&declarations, &resolver, "rawtypes", warnings);
    }
    if let Some(warnings) = deprecated_uses {
        *warnings = deprecation.into_inner();
        lint::collect(&declarations, &resolver, "deprecation", warnings);
    }
    if let Some(warnings) = unchecked_conversions {
        *warnings = unchecked.into_inner();
        lint::collect(&declarations, &resolver, "unchecked", warnings);
    }
    if let Some(warnings) = redundant_casts {
        *warnings = casts.into_inner();
        lint::collect(&declarations, &resolver, "cast", warnings);
    }
    if let (Some(trace), Some(deps)) = (trace, &resolver.completions) {
        let mut report = trace.borrow_mut();
        for (&class, targets) in deps.borrow().iter() {
            let name = resolver.binary_name(class).to_owned();
            if matches!(class, Class::Source(_)) {
                report.sources.insert(name.clone());
            }
            report.dependencies.insert(name, targets.iter()
                .map(|&c| resolver.binary_name(c).to_owned()).collect());
        }
    }
    Ok(output)
}

fn write_nest(
    compiled: &mut Vec<(TypeId, CompiledClass)>,
    nests: &nesting::Nests,
    private_access: &private_access::PrivateAccess,
    release: JavaVersion,
    options: Options,
    sources: &[Source<'_>],
    output: &mut Vec<ClassOutput>,
) -> Result<()> {
    // Accessors may be requested by classes emitted later in the
    // same nest. Emit the group before moving to another top-level type.
    let holder = compiled
        .iter()
        .find_map(|(_, class)| class.assertion_holder.clone())
        .map(|name| (name, compiled[0].1.name.clone(), compiled[0].1.source));
    for (owner, mut class) in compiled.drain(..) {
        let (nest_host, nest_members) = nests.attributes(owner);
        let (source, name) = (class.source, class.name.replace('/', "."));
        let write = || {
            private_access.emit(owner, &mut class.pool, &mut class.methods)?;
            let mut extended_members = None;
            if let Some((holder, host, _)) = &holder {
                let is_host = host == &class.name;
                if is_host || class.assertion_holder.is_some() {
                    class.inner_classes.push(assertions::holder_entry(holder));
                }
                if is_host && release >= JavaVersion::Java11 {
                    let mut members = nest_members.to_vec();
                    members.push(holder.clone());
                    extended_members = Some(members);
                }
            }
            class.write(
                release,
                options.source_file.then(|| {
                    sources[source].file_name.rsplit(['/', '\\']).next().unwrap()
                }),
                nest_host,
                extended_members.as_deref().unwrap_or(nest_members),
            )
        };
        output.push(write().map_err(|error| {
            source_error(
                source,
                None,
                format!("{} ({name}): {error:#}", sources[source].file_name),
            )
        })?);
    }
    if let Some((holder, host, source)) = holder {
        output.push(assertions::write_holder(holder, &host, source, release)?);
    }
    Ok(())
}

struct ClassEmitter<'a, 'tree> {
    preview: std::cell::Cell<Option<bool>>,
    positions: Option<&'a ranges::Positions>,
    debug: Option<&'a ranges::DebugInfo>,
    trace: Option<&'a RefCell<trace::Report>>,
    deprecation: Option<&'a RefCell<Vec<(usize, super::Span)>>>,
    unchecked: Option<&'a RefCell<Vec<(usize, super::Span)>>>,
    casts: Option<&'a RefCell<Vec<(usize, super::Span)>>>,
    resolver: &'a Resolver<'a, 'tree>,
    source_annotations: &'a SourceAnnotations<'tree>,
    owner: TypeId,
    source: usize,
    name: String,
    release: JavaVersion,
    options: Options,
    is_enum: bool,
    // The value records whether the field is static.
    blank_finals: HashMap<String, bool>,
    private_access: &'a private_access::PrivateAccess,
    closure_methods: RefCell<Vec<Member>>,
    assertions: assertions::Flag,
    captures: &'a Captures,
    anonymous: &'a anonymous::AnonymousClasses,
}

struct CompiledClass {
    header: bool,
    preview: bool,
    name: String,
    source: usize,
    superclass: String,
    interfaces: Vec<String>,
    signature: Option<String>,
    record: Option<Vec<RecordField>>,
    permits: Option<Vec<String>>,
    annotations: annotations::Declarations,
    annotation_defaults: BTreeMap<String, AnnotationValue>,
    type_annotations: TypeAnnotations,
    inner_classes: Vec<InnerClass>,
    enclosing: Option<crate::java::classfile::EnclosingMethod>,
    access: u16,
    fields: Vec<Member>,
    field_constants: HashMap<String, u16>,
    methods: Vec<Member>,
    pool: Pool,
    assertion_holder: Option<String>,
}

impl CompiledClass {
    fn write(
        self,
        release: JavaVersion,
        source_file: Option<&str>,
        nest_host: Option<&str>,
        nest_members: &[String],
    ) -> Result<ClassOutput> {
        let mut bytes = classfile::write(
            self.pool,
            ClassHeader {
                source_file,
                name: &self.name,
                superclass: Some(&self.superclass),
                interfaces: &self.interfaces,
                signature: self.signature.as_deref(),
                record: self.record.as_deref(),
                permits: self.permits.as_deref(),
                inner_classes: &self.inner_classes,
                enclosing: self.enclosing.as_ref(),
                nest_host,
                nest_members,
                major: 44 + release.release(),
                access: self.access,
                runtime_binding: false,
                field_constants: Some(&self.field_constants),
                visible_annotations: &self.annotations.visible,
                invisible_annotations: &self.annotations.invisible,
                annotation_defaults: Some(&self.annotation_defaults),
                type_annotations: Some(&self.type_annotations),
            },
            &self.fields,
            &self.methods,
        )?;
        if self.preview {
            bytes[4..6].copy_from_slice(&u16::MAX.to_be_bytes());
        }
        Ok(ClassOutput {
            header: self.header,
            internal_name: self.name,
            source_index: self.source,
            bytes,
        })
    }
}

#[derive(Clone, Copy, Default)]
struct TypeScope<'a> {
    parameters: &'a [TypeParameter],
    static_context: bool,
}

fn compact_main(method: &Member) -> bool {
    if method.name != "main" || method.access & PRIVATE != 0 {
        return false;
    }
    match method.descriptor.as_str() {
        "()V" => true,
        "([Ljava/lang/String;)V" => method.signature.as_deref().is_none_or(|signature| {
            let args = GenericType::Array(Box::new(GenericType::class("java/lang/String")));
            super::signature::method(signature).is_some_and(|signature| signature.formals == [args])
        }),
        _ => false,
    }
}

impl ClassEmitter<'_, '_> {
    fn emit(mut self, origin: TypeOrigin<'_>, nest_members: &[String]) -> Result<CompiledClass> {
        let implicit_kind = TypeDeclarationKind::Class {
            superclass: None,
            interfaces: Vec::new(),
        };
        let (kind, modifiers, type_parameters, members, constants) = match origin {
            TypeOrigin::Explicit(tree) => {
                let body = tree.body.members.as_ref().context("missing class body")?;
                (
                    &tree.kind,
                    tree.modifiers.as_slice(),
                    tree.parameters.as_slice(),
                    body.declarations.as_slice(),
                    body.constants.as_slice(),
                )
            }
            TypeOrigin::Implicit { members, .. } => {
                (&implicit_kind, &[][..], &[][..], members, &[][..])
            }
        };
        let implicit = matches!(origin, TypeOrigin::Implicit { .. });
        let current = Class::Source(self.owner);
        let declaration = self.resolver.source_declaration(self.owner);
        let anonymous_parent = self.resolver.anonymous_parent(self.owner);
        ensure!(
            !declaration.is_anonymous() || anonymous_parent.is_some(),
            "missing superclass binding for anonymous class"
        );
        let abstract_member = if self.is_enum || anonymous_parent.is_some() {
            self.resolver.abstract_member(self.owner)?
        } else {
            None
        };
        if let Some(method) = &abstract_member {
            ensure!(
                self.is_enum && constants.iter().all(|constant| constant.body.is_some()),
                "class {} must implement abstract method {method}",
                self.name
            );
        }
        let enclosing = self.resolver.enclosing(current);
        let member_modifiers = if let Some(enclosing) = enclosing
            && self.resolver.source_declaration(self.owner).local.is_none()
        {
            STATIC
                | if self.resolver.is_interface_class(enclosing) {
                    0
                } else {
                    PRIVATE | PROTECTED
                }
        } else {
            0
        };
        let declaration_flags = || declaration_modifiers(modifiers);
        let class_modifiers = || {
            declaration_flags().filter(|modifier| {
                !matches!(modifier, Modifier::Sealed(_) | Modifier::NonSealed(_))
            })
        };
        let (mut superclass, interfaces, access): (String, &[Type], u16) = match kind {
            TypeDeclarationKind::Class {
                superclass,
                interfaces,
            } => {
                let superclass = match superclass {
                    Some(ty) => self.internal_name(self.supertype(ty)?),
                    None => "java/lang/Object".to_owned(),
                };
                (
                    superclass,
                    interfaces,
                    flags(
                        class_modifiers(),
                        PUBLIC | FINAL | ABSTRACT | member_modifiers,
                    )? | if implicit { FINAL } else { 0 },
                )
            }
            TypeDeclarationKind::Interface { interfaces } => (
                "java/lang/Object".into(),
                interfaces,
                flags(class_modifiers(), PUBLIC | ABSTRACT | member_modifiers)?
                    | INTERFACE
                    | ABSTRACT,
            ),
            TypeDeclarationKind::Enum { interfaces } => (
                "java/lang/Enum".into(),
                interfaces,
                flags(declaration_flags(), PUBLIC | member_modifiers)?
                    | ENUM
                    | if abstract_member.is_some() {
                        ABSTRACT
                    } else if !declaration.enum_has_constant_classes() {
                        FINAL
                    } else {
                        0
                    },
            ),
            TypeDeclarationKind::Record { interfaces, .. } => (
                "java/lang/Record".into(),
                interfaces,
                flags(declaration_flags(), PUBLIC | FINAL | member_modifiers)? | FINAL,
            ),
            TypeDeclarationKind::AnnotationInterface => (
                "java/lang/Object".into(),
                &[],
                flags(declaration_flags(), PUBLIC | ABSTRACT | member_modifiers)?
                    | ANNOTATION
                    | INTERFACE
                    | ABSTRACT,
            ),
        };
        ensure!(
            access & (ABSTRACT | FINAL) != ABSTRACT | FINAL,
            "a class cannot be abstract and final"
        );
        let is_interface = access & INTERFACE != 0;
        let is_annotation = access & ANNOTATION != 0;
        let is_abstract = access & ABSTRACT != 0;
        let visibility = self.resolver.access(current) & (PUBLIC | PROTECTED | PRIVATE);
        let access = (access & !(PUBLIC | PROTECTED | PRIVATE | STATIC))
            | if declaration.is_enum_constant_class() {
                FINAL | ENUM
            } else {
                0
            }
            | if visibility & (PUBLIC | PROTECTED) != 0 {
                PUBLIC
            } else {
                0
            }
            | if is_interface { 0 } else { 0x0020 }; // ACC_SUPER
        let permits = self
            .resolver
            .source_permitted_subclasses(self.owner)
            .map_err(|error| anyhow::anyhow!("invalid permits clause: {error:?}"))?
            .map(|classes| {
                classes
                    .into_iter()
                    .map(|class| self.internal_name(class))
                    .collect::<Vec<_>>()
            });
        let interface_types = interfaces;
        let mut interfaces = interface_types
            .iter()
            .map(|ty| self.supertype(ty).map(|class| self.internal_name(class)))
            .collect::<Result<Vec<_>>>()?;
        if is_annotation {
            interfaces.push("java/lang/annotation/Annotation".into());
        }
        if let Some((parent, _)) = &anonymous_parent {
            let name = self.internal_name(*parent);
            if self.resolver.is_interface_class(*parent) {
                interfaces.push(name);
            } else {
                superclass = name;
            }
        }
        ensure!(
            self.name != "java/lang/Object",
            "replacing java.lang.Object is unsupported"
        );

        if self.release.release() < 16 && self.resolver.constructor_outer(current).is_some() {
            let static_member = members.iter().any(|member| match &member.kind {
                MemberKind::NestedType(ty) => self
                    .resolver
                    .member(current, &ty.name.text)
                    .is_some_and(|class| self.resolver.access(class) & STATIC != 0),
                MemberKind::Initializer { is_static, .. } => *is_static,
                _ => member
                    .modifiers
                    .iter()
                    .any(|modifier| matches!(modifier, Modifier::Keyword(Keyword::Static, _))),
            });
            ensure!(
                !static_member,
                "static declarations in inner classes require Java 16 or later"
            );
        }
        let mut pool = Pool::default();
        let mut fields = Vec::new();
        let mut field_constants = HashMap::new();
        if let Some((name, descriptor)) = self.outer_field() {
            fields.push(Member {
                annotations: Default::default(),
                exceptions: Vec::new(),
                signature: None,
                access: FINAL | SYNTHETIC,
                name,
                descriptor,
                body: None,
                parameters: Vec::new(),
            });
        }
        fields.extend(self.capture_fields());
        let mut instance_initializers = Vec::new();
        let mut static_initializers = Vec::new();
        let mut field_names = HashSet::new();
        let record = if let TypeDeclarationKind::Record { components, .. } = kind {
            let layout = self.record_layout(components, members)?;
            for component in components {
                let name = &component.name.text;
                ensure!(
                    field_names.insert(name.as_str()),
                    "duplicate record component {name}"
                );
            }
            for component in &layout.components {
                self.blank_finals.insert(component.name.clone(), false);
                fields.push(record_class::component_member(component));
            }
            Some(layout)
        } else {
            None
        };
        for constant in constants {
            ensure!(
                field_names.insert(constant.name.text.as_str()),
                "duplicate enum constant {}",
                constant.name.text
            );
            fields.push(Member {
                annotations: self.enum_constant_annotations(&constant.annotations)?,
                exceptions: Vec::new(),
                signature: None,
                access: PUBLIC | STATIC | FINAL | ENUM,
                name: constant.name.text.clone(),
                descriptor: format!("L{};", self.name),
                body: None,
                parameters: Vec::new(),
            });
        }
        for member in members {
            if let MemberKind::Field(field) = &member.kind {
                let access = if is_interface {
                    flags(
                        declaration_modifiers(&member.modifiers),
                        PUBLIC | STATIC | FINAL,
                    )? | PUBLIC
                        | STATIC
                        | FINAL
                } else {
                    flags(
                        declaration_modifiers(&member.modifiers),
                        PUBLIC | PRIVATE | PROTECTED | STATIC | FINAL | VOLATILE | TRANSIENT,
                    )?
                };
                ensure!(
                    record.is_none() || access & STATIC != 0,
                    "records cannot declare extra instance fields"
                );
                for field_decl in &field.declarators {
                    let name = &field_decl.name.text;
                    ensure!(field_names.insert(name), "duplicate field {name}");
                    let scope = TypeScope {
                        parameters: &[],
                        static_context: access & STATIC != 0,
                    };
                    let descriptor =
                        self.erased_in_scope(&field.ty, field_decl.dimensions.len(), scope)?;
                    let generic_type =
                        self.signature_type(&field.ty, field_decl.dimensions.len(), scope)?;
                    if access & FINAL != 0 {
                        ensure!(access & VOLATILE == 0, "a final field cannot be volatile");
                        if field_decl.initializer.is_none() {
                            ensure!(!is_interface, "interface fields require an initializer");
                            self.blank_finals.insert(name.clone(), access & STATIC != 0);
                        }
                    }
                    let constant = self.resolver.field_constant(
                        FieldId::source(self.owner, field_decl.name.span.start),
                        access,
                        &descriptor,
                    );
                    if let Some(constant) = &constant {
                        field_constants.insert(name.clone(), pool.constant_value(constant)?);
                    }
                    if let Some(initializer) = &field_decl.initializer
                        && (constant.is_none() || access & STATIC == 0)
                    {
                        let initializers = if access & STATIC == 0 {
                            &mut instance_initializers
                        } else {
                            &mut static_initializers
                        };
                        initializers.push(body::Initializer::Field {
                            name: name.as_str(),
                            descriptor: descriptor.clone(),
                            generic_type: generic_type.clone(),
                            position: field_decl.name.span.start,
                            expression: initializer,
                        });
                    }
                    fields.push(Member {
                        annotations: self.field_annotations(
                            &member.modifiers,
                            &field.ty,
                            &field_decl.dimensions,
                            access,
                        )?,
                        exceptions: Vec::new(),
                        signature: generic_type.map(|ty| ty.signature()),
                        access,
                        name: name.clone(),
                        descriptor,
                        body: None,
                        parameters: Vec::new(),
                    });
                }
            } else if let MemberKind::Initializer { is_static, body } = &member.kind {
                ensure!(
                    *is_static || record.is_none(),
                    "records cannot declare instance initializers"
                );
                let initializers = if *is_static {
                    &mut static_initializers
                } else {
                    &mut instance_initializers
                };
                initializers.push(body::Initializer::Block {
                    position: member.span.start,
                    body,
                });
            }
        }

        if !is_interface {
            self.assertions.avoid_field_names(&field_names);
        }
        let mut methods = Vec::new();
        let mut annotation_defaults = BTreeMap::new();
        let mut signatures = HashSet::new();
        let mut constructor_delegates = HashMap::new();
        let mut has_canonical = false;
        for member in members {
            let item = match &member.kind {
                MemberKind::Empty
                | MemberKind::Field(_)
                | MemberKind::NestedType(_)
                | MemberKind::Initializer { .. } => continue,
                MemberKind::Method(method) => {
                    let mut access = if is_interface {
                        self.interface_method_access(&member.modifiers, method.body.is_some())?
                    } else {
                        flags(
                            declaration_modifiers(&member.modifiers),
                            PUBLIC | PRIVATE | PROTECTED | STATIC | FINAL | SYNCHRONIZED | ABSTRACT | NATIVE,
                        )?
                    };
                    ensure!(
                        method.body.is_some() == (access & (ABSTRACT | NATIVE) == 0),
                        "only abstract and native methods omit their body"
                    );
                    ensure!(
                        access & ABSTRACT == 0
                            || (is_abstract
                                && access & (PRIVATE | STATIC | FINAL | SYNCHRONIZED | NATIVE) == 0),
                        "invalid abstract method declaration"
                    );
                    if method
                        .parameters
                        .formals
                        .last()
                        .is_some_and(|parameter| parameter.varargs.is_some())
                    {
                        access |= VARARGS;
                    }
                    let scope = TypeScope {
                        parameters: &method.type_parameters,
                        static_context: access & STATIC != 0,
                    };
                    let result = match &method.result {
                        MethodResult::Type(ty) => {
                            self.erased_in_scope(ty, method.dimensions.len(), scope)?
                        }
                        MethodResult::Void { .. } => {
                            ensure!(
                                method.dimensions.is_empty(),
                                "void result cannot have array dimensions"
                            );
                            "V".to_owned()
                        }
                    };
                    let generic_result = match &method.result {
                        MethodResult::Type(ty) => {
                            self.signature_type(ty, method.dimensions.len(), scope)?
                        }
                        MethodResult::Void { .. } => None,
                    };
                    let mut item = self.method(
                        &mut pool,
                        &method.name.text,
                        (&method.parameters.formals, scope),
                        (&result, generic_result),
                        (method.body.as_ref(), &method.throws),
                        access,
                    )?;
                    if let Some(default) = &method.default {
                        annotation_defaults.insert(
                            method.name.text.clone(),
                            self.annotation_default(&method.name.text, default)?,
                        );
                    }
                    item.annotations =
                        self.callable_annotations(member, &method.parameters.formals, access)?;
                    item
                }
                MemberKind::Constructor(constructor) => {
                    let mut access = if self.is_enum {
                        flags(declaration_modifiers(&member.modifiers), PRIVATE)? | PRIVATE
                    } else {
                        flags(
                            declaration_modifiers(&member.modifiers),
                            PUBLIC | PRIVATE | PROTECTED,
                        )?
                    };
                    let parameters = constructor
                        .parameters
                        .as_ref()
                        .map(|parameters| parameters.formals.as_slice())
                        .or_else(|| record.as_ref().map(|record| record.parameters.as_slice()))
                        .context("constructor requires parameters")?;
                    let scope = TypeScope {
                        parameters: &constructor.type_parameters,
                        static_context: false,
                    };
                    if parameters
                        .last()
                        .is_some_and(|parameter| parameter.varargs.is_some())
                    {
                        access |= VARARGS;
                    }
                    let record_constructor = if let Some(record) = &record {
                        let kind = if constructor.parameters.is_none() {
                            RecordConstructor::Compact
                        } else if self.method_descriptor(parameters, "V", scope)?
                            == record.canonical
                        {
                            for (actual, expected) in parameters.iter().zip(&record.parameters) {
                                ensure!(
                                    actual.name.text == expected.name.text
                                        && actual.varargs.is_some() == expected.varargs.is_some(),
                                    "canonical constructor parameters must match the record header"
                                );
                            }
                            RecordConstructor::Explicit
                        } else {
                            RecordConstructor::Delegating
                        };
                        if kind != RecordConstructor::Delegating {
                            ensure!(
                                constructor.throws.is_empty(),
                                "a canonical record constructor cannot declare throws"
                            );
                            ensure!(
                                scope.parameters.is_empty(),
                                "canonical record constructors cannot declare type parameters"
                            );
                            let visible = match visibility {
                                PUBLIC => access & PUBLIC != 0,
                                PROTECTED => access & (PUBLIC | PROTECTED) != 0,
                                PRIVATE => true,
                                _ => access & PRIVATE == 0,
                            };
                            ensure!(
                                visible,
                                "canonical constructor is less accessible than the record"
                            );
                            has_canonical = true;
                        }
                        Some(kind)
                    } else {
                        None
                    };
                    let (mut item, delegate) = self.constructor(
                        &mut pool,
                        &superclass,
                        (parameters, scope),
                        (Some(&constructor.body), &constructor.throws),
                        &instance_initializers,
                        access,
                        record_constructor,
                    )?;
                    if let (Some(RecordConstructor::Compact), Some(record)) =
                        (record_constructor, &record)
                    {
                        item.annotations = self.callable_annotations(member, &[], access)?;
                        record.apply_constructor_annotations(&mut item.annotations)?;
                    } else {
                        item.annotations = self.callable_annotations(member, parameters, access)?;
                    }
                    constructor_delegates.insert(item.descriptor.clone(), delegate);
                    item
                }
            };
            let (parameters, _) = item
                .descriptor
                .split_once(')')
                .context("missing descriptor result")?;
            ensure!(
                signatures.insert((item.name.clone(), parameters.to_owned())),
                "duplicate declaration {}{})",
                item.name,
                parameters
            );
            methods.push(item);
        }
        ensure!(
            !implicit || methods.iter().any(compact_main),
            "implicitly declared class does not have a candidate main method"
        );
        if let Some(record) = &record {
            if !has_canonical {
                let mut constructor_access = visibility;
                if record
                    .parameters
                    .last()
                    .is_some_and(|parameter| parameter.varargs.is_some())
                {
                    constructor_access |= VARARGS;
                }
                let (mut item, delegate) = self.constructor(
                    &mut pool,
                    &superclass,
                    (&record.parameters, TypeScope::default()),
                    (None, &[]),
                    &[],
                    constructor_access,
                    Some(RecordConstructor::Implicit),
                )?;
                record.apply_constructor_annotations(&mut item.annotations)?;
                constructor_delegates.insert(item.descriptor.clone(), delegate);
                methods.push(item);
            }
            self.record_members(record, &mut pool, &mut methods)?;
        } else if !is_interface && !methods.iter().any(|method| method.name == "<init>") {
            if anonymous_parent.is_some() {
                methods.push(self.anonymous_constructor(&mut pool, &instance_initializers)?);
            } else {
                methods.push(
                    self.constructor(
                        &mut pool,
                        &superclass,
                        (&[], TypeScope::default()),
                        (None, &[]),
                        &instance_initializers,
                        if self.is_enum { PRIVATE } else { visibility },
                        None,
                    )?
                    .0,
                );
            }
        }
        verify_constructor_delegation(constructor_delegates)?;
        let mut generic_super = match kind {
            TypeDeclarationKind::Class {
                superclass: Some(ty),
                ..
            } => self.signature_type(ty, 0, TypeScope::default())?,
            TypeDeclarationKind::Enum { .. } => Some(GenericType::Class {
                owner: None,
                name: "java/lang/Enum".into(),
                arguments: vec![super::signature::Argument::Exact(GenericType::class(
                    &self.name,
                ))],
            }),
            _ => None,
        };
        let mut generic_interfaces: Vec<_> = interface_types
            .iter()
            .map(|ty| self.signature_type(ty, 0, TypeScope::default()))
            .collect::<Result<_>>()?;
        if let Some((parent, generic_type)) = anonymous_parent {
            if self.resolver.is_interface_class(parent) {
                generic_interfaces.push(generic_type);
            } else {
                generic_super = generic_type;
            }
        }
        let signature = if !type_parameters.is_empty()
            || generic_super.is_some()
            || generic_interfaces.iter().any(Option::is_some)
        {
            let mut signature = String::new();
            self.write_type_parameters(type_parameters, TypeScope::default(), &mut signature)?;
            generic_super
                .unwrap_or_else(|| GenericType::class(&superclass))
                .write(&mut signature);
            for (ty, name) in generic_interfaces.into_iter().zip(&interfaces) {
                ty.unwrap_or_else(|| GenericType::class(name))
                    .write(&mut signature);
            }
            Some(signature)
        } else {
            None
        };
        let enum_values = if self.is_enum {
            for (name, parameters) in [("values", "("), ("valueOf", "(Ljava/lang/String;")] {
                ensure!(
                    !signatures.contains(&(name.to_owned(), parameters.to_owned())),
                    "enum declares implicit method {name}"
                );
            }
            Some(self.enum_members(&mut pool, &field_names, &mut fields, &mut methods)?)
        } else {
            None
        };
        if self.is_enum
            || !static_initializers.is_empty()
            || self.assertions.used()
            || self.blank_finals.values().any(|&is_static| is_static)
        {
            let scope = TypeScope {
                parameters: &[],
                static_context: true,
            };
            let mut emitter = BodyEmitter::new(&self, &mut pool, scope, &[], &[], "V")?;
            emitter.track_blank_finals(true, false);
            if let Some(values) = enum_values {
                emitter.initialize_enum(constants, &values)?;
            }
            emitter.initialize(&static_initializers)?;
            let body = emitter.finish_class_initializer()?;
            methods.push(Member {
                annotations: Default::default(),
                exceptions: Vec::new(),
                signature: None,
                access: STATIC,
                name: "<clinit>".into(),
                descriptor: "()V".into(),
                body: Some(body),
                parameters: Vec::new(),
            });
        }
        let mut assertion_holder = None;
        if self.assertions.used() {
            if is_interface {
                assertion_holder = Some(self.assertions.owner.clone());
            } else {
                fields.push(self.assertions.field());
            }
        }
        self.add_bridges(&mut pool, &mut methods, is_interface)?;
        if !self.options.parameter_names {
            for method in &mut methods {
                let canonical = method.name == "<init>"
                    && record
                        .as_ref()
                        .is_some_and(|record| method.descriptor == record.canonical);
                if canonical {
                    continue;
                }
                if self.options.compiler_release >= JavaVersion::Java21
                    && method
                        .parameters
                        .iter()
                        .any(|(_, flags)| flags & (SYNTHETIC | MANDATED) != 0)
                {
                    for (name, _) in &mut method.parameters {
                        *name = None;
                    }
                } else {
                    method.parameters.clear();
                }
            }
        }
        methods.append(self.closure_methods.get_mut());
        let inner_classes = self.inner_classes(
            members,
            std::iter::once(superclass.as_str())
                .chain(interfaces.iter().map(String::as_str))
                .chain(permits.iter().flatten().map(String::as_str))
                .chain(nest_members.iter().map(String::as_str))
                .chain(pool.class_names()),
        );
        let target = if is_annotation {
            AnnotationTarget::AnnotationType
        } else {
            AnnotationTarget::Type
        };
        let annotations = self.declaration_annotations(modifiers, target)?;
        let annotated_superclass = match kind {
            TypeDeclarationKind::Class { superclass, .. } => superclass.as_ref(),
            _ => None,
        };
        let type_annotations =
            self.class_type_annotations(annotated_superclass, interface_types, type_parameters)?;
        let enclosing = self.enclosing_method()?;
        Ok(CompiledClass {
            header: headers::requested(&self, members),
            preview: self.preview.get() == Some(true),
            name: self.name,
            source: self.source,
            superclass,
            interfaces,
            signature,
            record: record.map(|record| record.components),
            permits,
            annotations,
            annotation_defaults,
            type_annotations,
            inner_classes,
            enclosing,
            access,
            fields,
            field_constants,
            methods,
            pool,
            assertion_holder,
        })
    }

    fn interface_method_access(&self, modifiers: &[Modifier], has_body: bool) -> Result<u16> {
        let is_default =
            |modifier: &Modifier| matches!(modifier, Modifier::Keyword(Keyword::Default, _));
        let defaults = modifiers
            .iter()
            .filter(|modifier| is_default(modifier))
            .count();
        ensure!(defaults <= 1, "duplicate default modifier");
        let mut access = flags(
            declaration_modifiers(modifiers).filter(|modifier| !is_default(modifier)),
            PUBLIC | PRIVATE | STATIC | ABSTRACT,
        )?;
        ensure!(
            access & PRIVATE == 0 || self.release.release() >= 9,
            "private interface methods require Java 9 or later"
        );
        if access & PRIVATE == 0 {
            access |= PUBLIC;
        }
        if has_body {
            ensure!(
                access & ABSTRACT == 0 && (defaults == 1) != (access & (PRIVATE | STATIC) != 0),
                "interface method body requires a valid default, static, or private declaration"
            );
        } else {
            ensure!(
                defaults == 0 && access & (PRIVATE | STATIC) == 0,
                "abstract interface method cannot be default, static, or private"
            );
            access |= ABSTRACT;
        }
        Ok(access)
    }

    fn method(
        &self,
        pool: &mut Pool,
        name: &str,
        (parameters, scope): (&[Parameter], TypeScope<'_>),
        (result, generic_result): (&str, Option<GenericType>),
        (tree, throws): (Option<&StatementTree>, &[Type]),
        access: u16,
    ) -> Result<Member> {
        let descriptor = self.method_descriptor(parameters, result, scope)?;
        let exceptions = self
            .resolver
            .source_exceptions(self.owner, throws, scope.parameters)?;
        let mut signature =
            self.generic_method_signature(parameters, generic_result.as_ref(), &descriptor, scope)?;
        Self::write_generic_throws(&exceptions, &descriptor, &mut signature);
        let (formals, _) = method_signature(&descriptor).context("invalid method descriptor")?;
        let body = if let Some(tree) = tree {
            let mut emitter = BodyEmitter::new(self, pool, scope, parameters, &formals, result)?;
            emitter.set_generic_result(generic_result);
            emitter.set_declared_exceptions(&exceptions);
            emitter.statement(tree, tree.root)?;
            Some(emitter.finish()?)
        } else {
            None
        };
        Ok(Member {
            annotations: Default::default(),
            exceptions: Self::erased_exceptions(&exceptions),
            signature,
            access,
            name: name.into(),
            descriptor,
            body,
            parameters: parameter_metadata(parameters).collect(),
        })
    }

    fn constructor(
        &self,
        pool: &mut Pool,
        superclass: &str,
        (parameters, scope): (&[Parameter], TypeScope<'_>),
        (tree, throws): (Option<&StatementTree>, &[Type]),
        initializers: &[body::Initializer<'_>],
        access: u16,
        record: Option<RecordConstructor>,
    ) -> Result<(Member, Option<String>)> {
        let source_descriptor = self.method_descriptor(parameters, "V", scope)?;
        let exceptions = self
            .resolver
            .source_exceptions(self.owner, throws, scope.parameters)?;
        let mut signature =
            self.generic_method_signature(parameters, None, &source_descriptor, scope)?;
        Self::write_generic_throws(&exceptions, &source_descriptor, &mut signature);
        let (formals, _) =
            method_signature(&source_descriptor).context("invalid constructor descriptor")?;
        let mut emitter = BodyEmitter::new(self, pool, scope, parameters, &formals, "V")?;
        emitter.set_declared_exceptions(&exceptions);
        let outer = self.outer_field();
        let descriptor = if self.is_enum {
            emitter.add_hidden_parameters(&[
                ("#enumName", "Ljava/lang/String;"),
                ("#enumOrdinal", "I"),
            ])?;
            format!("({ENUM_PARAMETERS}{}", &source_descriptor[1..])
        } else if let Some((_, descriptor)) = &outer {
            emitter.add_hidden_parameters(&[("#enclosing", descriptor)])?;
            format!("({descriptor}{}", &source_descriptor[1..])
        } else {
            source_descriptor.clone()
        };
        emitter.add_capture_parameters()?;
        let with_captures = self
            .captures
            .descriptor(Class::Source(self.owner), &descriptor);
        if with_captures != descriptor {
            signature.get_or_insert(source_descriptor);
        }
        let delegate = emitter.constructor(superclass, tree, initializers, record, parameters)?;
        let mut metadata = Vec::new();
        if self.is_enum {
            metadata.extend([
                (Some("$enum$name".into()), SYNTHETIC),
                (Some("$enum$ordinal".into()), SYNTHETIC),
            ]);
        } else if outer.is_some() {
            let current = Class::Source(self.owner);
            let implicit = if self.resolver.access(current) & PRIVATE != 0 {
                SYNTHETIC
            } else {
                MANDATED
            };
            let mut enclosing = self.resolver.constructor_outer(current);
            let mut depth = 0;
            while let Some(outer) =
                enclosing.and_then(|class| self.resolver.constructor_outer(class))
            {
                enclosing = Some(outer);
                depth += 1;
            }
            metadata.push((Some(format!("this${depth}")), FINAL | implicit));
        }
        let implicit = if record == Some(RecordConstructor::Compact)
            && self.options.compiler_release >= JavaVersion::Java21
        {
            MANDATED
        } else {
            0
        };
        metadata
            .extend(parameter_metadata(parameters).map(|(name, flags)| (name, flags | implicit)));
        metadata.extend(self.capture_parameters());
        let body = Some(emitter.finish()?);
        Ok((
            Member {
                annotations: Default::default(),
                exceptions: Self::erased_exceptions(&exceptions),
                signature,
                access,
                name: "<init>".into(),
                descriptor: with_captures,
                body,
                parameters: metadata,
            },
            delegate,
        ))
    }

    fn write_generic_throws(
        exceptions: &[InvocationTypeArgument],
        descriptor: &str,
        signature: &mut Option<String>,
    ) {
        if exceptions
            .iter()
            .any(|exception| exception.ty.requires_signature())
        {
            let signature = signature.get_or_insert_with(|| descriptor.into());
            for exception in exceptions {
                signature.push('^');
                exception.ty.write(signature);
            }
        }
    }

    fn erased_exceptions(exceptions: &[InvocationTypeArgument]) -> Vec<String> {
        exceptions
            .iter()
            .map(|exception| {
                let descriptor = &exception.erasure;
                descriptor[1..descriptor.len() - 1].to_owned()
            })
            .collect()
    }

    fn outer_field(&self) -> Option<(String, String)> {
        let outer = self.resolver.constructor_outer(Class::Source(self.owner))?;
        let name = self.resolver.outer_instance_field(self.owner)?;
        Some((name, format!("L{};", self.internal_name(outer))))
    }

    fn method_descriptor(
        &self,
        parameters: &[Parameter],
        result: &str,
        scope: TypeScope<'_>,
    ) -> Result<String> {
        let mut descriptor = self
            .resolver
            .formal_descriptor(self.owner, parameters, scope.parameters)
            .map_err(|error| anyhow::anyhow!("invalid formal parameter type: {error:?}"))?;
        descriptor.push_str(result);
        Ok(descriptor)
    }

    fn generic_method_signature(
        &self,
        parameters: &[Parameter],
        generic_result: Option<&GenericType>,
        descriptor: &str,
        scope: TypeScope<'_>,
    ) -> Result<Option<String>> {
        let generic_formals = parameters
            .iter()
            .map(|parameter| {
                let dimensions =
                    parameter.dimensions.len() + usize::from(parameter.varargs.is_some());
                self.signature_type(&parameter.ty, dimensions, scope)
            })
            .collect::<Result<Vec<_>>>()?;
        if scope.parameters.is_empty()
            && generic_result.is_none()
            && generic_formals.iter().all(Option::is_none)
        {
            return Ok(None);
        }
        let (formals, result) =
            method_signature(descriptor).context("invalid method descriptor")?;
        let mut signature = String::new();
        self.write_type_parameters(scope.parameters, scope, &mut signature)?;
        signature.push('(');
        for (generic_type, descriptor) in generic_formals.into_iter().zip(formals) {
            if let Some(ty) = generic_type {
                ty.write(&mut signature);
            } else {
                signature.push_str(descriptor);
            }
        }
        signature.push(')');
        if let Some(ty) = generic_result {
            ty.write(&mut signature);
        } else {
            signature.push_str(result);
        }
        Ok(Some(signature))
    }

    fn write_type_parameters(
        &self,
        parameters: &[TypeParameter],
        scope: TypeScope<'_>,
        out: &mut String,
    ) -> Result<()> {
        if parameters.is_empty() {
            return Ok(());
        }
        out.push('<');
        let mut names = HashSet::new();
        for parameter in parameters {
            ensure!(
                names.insert(&parameter.name.text),
                "duplicate type parameter {}",
                parameter.name.text
            );
            out.push_str(&parameter.name.text);
            out.push(':');
            if parameter.bounds.is_empty() {
                out.push_str("Ljava/lang/Object;");
                continue;
            }
            let mut erased_bounds = HashSet::new();
            for (index, bound) in parameter.bounds.iter().enumerate() {
                let ty = self.resolver.scoped_source_type(
                    self.source,
                    self.owner,
                    bound,
                    0,
                    scope.parameters,
                    scope.static_context,
                )?;
                let descriptor = self.erased_in_scope(bound, 0, scope)?;
                let interface = match &ty {
                    GenericType::Class { name, .. } => {
                        let class = self
                            .resolver
                            .class_from_descriptor(self.source, name)
                            .context("unresolved type parameter bound")?;
                        self.resolver.is_interface_class(class)
                    }
                    GenericType::Variable(_) if index == 0 && parameter.bounds.len() == 1 => false,
                    _ => bail!("invalid type parameter bound at {:?}", bound.span),
                };
                ensure!(
                    index == 0 || interface,
                    "additional type parameter bounds must be interfaces"
                );
                ensure!(
                    erased_bounds.insert(descriptor),
                    "duplicate erased type parameter bound"
                );
                if interface {
                    out.push(':');
                }
                ty.write(out);
            }
        }
        out.push('>');
        Ok(())
    }

    fn scoped_descriptor(
        &self,
        ty: &Type,
        dimensions: usize,
        scope: TypeScope<'_>,
    ) -> Result<String> {
        self.scoped_generic_type(ty, dimensions, scope)?;
        self.erased_in_scope(ty, dimensions, scope)
    }

    fn erased_in_scope(
        &self,
        ty: &Type,
        dimensions: usize,
        scope: TypeScope<'_>,
    ) -> Result<String> {
        self.resolver
            .erase_type(
                self.source,
                Some(self.owner),
                ty,
                dimensions,
                scope.parameters,
            )
            .map_err(|error| anyhow::anyhow!("invalid type at {:?}: {error:?}", ty.span))
    }

    fn supertype(&self, ty: &Type) -> Result<Class> {
        ensure!(
            !matches!(self.signature_type(ty, 0, TypeScope::default())?, Some(GenericType::Class { arguments, .. })
                if arguments.iter().any(|arg| !matches!(arg, super::signature::Argument::Exact(_)))),
            "direct supertypes cannot have wildcard type arguments"
        );
        self.resolve_class_type(ty)
    }

    fn scoped_class_type(&self, ty: &Type, scope: TypeScope<'_>) -> Result<Class> {
        ensure!(
            !matches!(
                self.scoped_generic_type(ty, 0, scope)?,
                Some(GenericType::Variable(_))
            ),
            "expected a class type, found a type variable"
        );
        self.resolve_class_type(ty)
    }

    fn resolve_class_type(&self, ty: &Type) -> Result<Class> {
        ensure!(ty.dimensions.is_empty(), "expected a class type");
        match self
            .resolver
            .resolve_type_base(self.source, Some(self.owner), ty)
        {
            Ok(ResolvedType::Class(class)) => Ok(class),
            other => bail!("unresolved class type at {:?}: {other:?}", ty.span),
        }
    }

    fn class_named(&self, name: &[&str], position: usize) -> Option<Class> {
        match self
            .resolver
            .resolve_at(self.source, Some(self.owner), name, position)
        {
            Ok(ResolvedType::Class(class)) => Some(class),
            _ => None,
        }
    }

    fn internal_name(&self, class: Class) -> String {
        self.resolver.binary_name(class).replace('.', "/")
    }

    fn scoped_generic_type(
        &self,
        ty: &Type,
        dimensions: usize,
        scope: TypeScope<'_>,
    ) -> Result<Option<GenericType>> {
        check_type(ty)?;
        self.signature_type(ty, dimensions, scope)
    }

    fn signature_type(
        &self,
        ty: &Type,
        dimensions: usize,
        scope: TypeScope<'_>,
    ) -> Result<Option<GenericType>> {
        let ty = self.resolver.scoped_source_type(
            self.source,
            self.owner,
            ty,
            dimensions,
            scope.parameters,
            scope.static_context,
        )?;
        Ok(ty.requires_signature().then_some(ty))
    }
}

fn parameter_metadata(
    parameters: &[Parameter],
) -> impl Iterator<Item = (Option<String>, u16)> + '_ {
    parameters.iter().map(|parameter| {
        let is_final = parameter
            .modifiers
            .iter()
            .any(|modifier| matches!(modifier, VariableModifier::Final(_)));
        (
            Some(parameter.name.text.clone()),
            if is_final { FINAL } else { 0 },
        )
    })
}

fn check_type(ty: &Type) -> Result<()> {
    ensure!(
        !annotations::has_annotations(ty),
        "type annotations are unsupported at {:?}",
        ty.span
    );
    Ok(())
}

fn declaration_modifiers(modifiers: &[Modifier]) -> impl Iterator<Item = &Modifier> {
    modifiers
        .iter()
        .filter(|modifier| !matches!(modifier, Modifier::Annotation(_)))
}

fn flags<'a>(modifiers: impl IntoIterator<Item = &'a Modifier>, allowed: u16) -> Result<u16> {
    let mut flags: u16 = 0;
    for modifier in modifiers {
        let bit = match modifier {
            Modifier::Keyword(Keyword::Public, _) => PUBLIC,
            Modifier::Keyword(Keyword::Protected, _) => PROTECTED,
            Modifier::Keyword(Keyword::Private, _) => PRIVATE,
            Modifier::Keyword(Keyword::Final, _) => FINAL,
            Modifier::Keyword(Keyword::Abstract, _) => ABSTRACT,
            Modifier::Keyword(Keyword::Static, _) => STATIC,
            Modifier::Keyword(Keyword::Synchronized, _) => SYNCHRONIZED,
            Modifier::Keyword(Keyword::Native, _) => NATIVE,
            Modifier::Keyword(Keyword::Transient, _) => TRANSIENT,
            Modifier::Keyword(Keyword::Volatile, _) => VOLATILE,
            _ => bail!("unsupported declaration modifier {modifier:?}"),
        };
        ensure!(
            bit & allowed != 0 && bit & flags == 0,
            "invalid declaration modifier {modifier:?}"
        );
        flags |= bit;
    }
    ensure!(
        (flags & (PUBLIC | PROTECTED | PRIVATE)).count_ones() <= 1,
        "conflicting access modifiers"
    );
    Ok(flags)
}

fn verify_constructor_delegation(delegates: HashMap<String, Option<String>>) -> Result<()> {
    // Each constructor has at most one successor. A revisit from a different
    // root joins an already checked chain. A revisit from this root is a cycle.
    // No auxiliary allocation for classes with only super(...) constructors.
    let mut roots = HashMap::new();
    for (root, target) in &delegates {
        let mut current = root;
        let mut edge = target;
        while let Some(next) = edge {
            match roots.entry(current) {
                std::collections::hash_map::Entry::Occupied(owner) => {
                    ensure!(
                        *owner.get() != root,
                        "recursive constructor delegation {current}"
                    );
                    break;
                }
                std::collections::hash_map::Entry::Vacant(slot) => {
                    slot.insert(root);
                }
            }
            (current, edge) = delegates
                .get_key_value(next)
                .context("missing constructor in delegation chain")?;
        }
    }
    Ok(())
}
