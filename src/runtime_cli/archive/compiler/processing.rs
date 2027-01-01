//! Enter declarations before attribution of method bodies. Generated symbols
//! can still be absent, so keep their source spelling until the next round.
use super::*;
use std::fmt::Write;
use unjw::java::compiler::{
    classpath::processing::{annotated_type, constant, escape, member_type},
    enter::{self, Source, TypeId},
    resolve::{ResolvedType, Resolver},
    syntax::{
        self,
        members::{MemberKind, MethodResult},
        *,
    },
    tokenize,
};

#[cfg(feature = "compiler")]
pub(super) fn round(runtime: &Runtime, args: &[String]) -> anyhow::Result<()> {
    let mut inputs = Vec::new();
    let mut classes = std::collections::BTreeMap::<String, Vec<_>>::new();
    let multi = args.iter().any(|s| s == "-XDunjw-multi");
    let preview = args.iter().any(|s| s == "--enable-preview");
    for arg in args {
        if let Some(path) = arg
            .strip_prefix("/classes/")
            .filter(|s| s.ends_with(".class"))
        {
            let bytes = read_bytes(runtime, &arg.encode_utf16().collect::<Vec<_>>(), 25)
                .map_err(|e| anyhow::anyhow!("reading {arg}: {e:?}"))?;
            let (module, relative) = if multi {
                path.split_once('/')
                    .ok_or_else(|| anyhow::anyhow!("missing output module"))?
            } else {
                ("", path)
            };
            classes
                .entry(module.to_owned())
                .or_default()
                .push((relative.to_owned(), bytes));
        } else {
            inputs.push(arg.clone());
        }
    }
    let mut data = String::new();
    for (module, classes) in classes {
        if multi {
            writeln!(data, "M\t{module}").unwrap();
        }
        let mut cp = ClassPath::default();
        cp.retain_processor_metadata();
        cp.add_class_directory(&classes, JavaVersion::Java25, preview)?;
        cp.processor_declarations(&mut data, None);
    }
    if inputs.iter().any(|p| p.ends_with(".java")) {
        data.push_str(&model(runtime, &inputs, None)?);
    }
    write_compiler_output(runtime, "/generated/.unjw-round", 25, data.into_bytes())
        .map_err(|e| anyhow::anyhow!("writing processor round: {e:?}"))
}

#[cfg(feature = "compiler")]
pub(super) fn model(
    runtime: &Runtime,
    args: &[String],
    mut inputs: Option<(&mut ProcessorModel, &std::ffi::OsStr)>,
) -> anyhow::Result<String> {
    let initial = inputs.is_some();
    let multi = !initial && args.iter().any(|s| s == "-XDunjw-multi");
    let args = args
        .iter()
        .filter(|s| !multi || *s != "-XDunjw-multi")
        .cloned()
        .collect::<Vec<_>>();
    let opts = Arguments::parse(JavaVersion::Java25, &args, true)
        .map_err(|e| anyhow::anyhow!(e.message))?;
    let cp = load_class_path(
        runtime, 25, &opts, &[], &[], &[],
        inputs.as_mut().map(|(model, _)| &mut **model),
    )?;
    let (paths, mut source_modules, roots) = modules::command_sources(
        runtime,
        25,
        &opts.module_sources,
        &opts.selected_modules,
        &opts.sources,
        opts.destination,
    )?;
    let mut implicit_sources = Vec::new();
    if let Some((model, processor_path)) = inputs {
        // Filer uses the compilation target's multi-release view. Keep this
        // lookup separate from application type resolution and tool loading.
        for path in std::env::split_paths(processor_path) {
            let name = path.to_str().ok_or_else(|| anyhow::anyhow!("invalid processor path"))?;
            if path.is_dir() {
                model.input("processor/", name, &[]);
            } else {
                let file = std::io::BufReader::new(std::fs::File::open(&path)?);
                let jar = BinaryArchive::open_class_path(file, opts.target)?;
                model.input("processor/", name, &jar.units()[0].entries);
            }
        }
        for root in opts.source_roots() {
            match compiler_file_type(runtime, root, 25) {
                Ok(DescriptorType::Directory) => model.input("source/", root, &[]),
                Ok(DescriptorType::RegularFile) => {
                    let bytes = read_bytes(runtime, &root.encode_utf16().collect::<Vec<_>>(), 25)
                        .map_err(|e| anyhow::anyhow!("reading {root}: {e:?}"))?;
                    let jar = BinaryArchive::open_class_path(Cursor::new(bytes), opts.target)?;
                    model.input("source/", root, &jar.units()[0].entries);
                }
                _ => {}
            }
        }
        implicit_sources = implicit::source_candidates(runtime, &opts, 25)?;
        for (module, dirs) in roots {
            for dir in dirs {
                if matches!(
                    compiler_file_type(runtime, &dir, 25),
                    Ok(DescriptorType::Directory)
                ) {
                    model.input(&format!("source/{module}"), &dir, &[]);
                }
            }
        }
    }
    if multi {
        for path in &paths {
            let (module, _) = path
                .strip_prefix("/generated/")
                .and_then(|s| s.split_once('/'))
                .ok_or_else(|| anyhow::anyhow!("missing source module"))?;
            source_modules.push(module.to_owned());
        }
    }
    let mut trees = Vec::new();
    for path in &paths {
        let bytes = read_bytes(runtime, &path.encode_utf16().collect::<Vec<_>>(), 25)
            .map_err(|e| anyhow::anyhow!("reading {path}: {e:?}"))?;
        let text = decode_source(&bytes, opts.encoding, path)?;
        let tree = parse_compilation_unit(&tokenize(&text, opts.source))
            .map_err(|e| anyhow::anyhow!("parsing {path}: {e:?}"))?;
        trees.push((path, tree, text));
    }
    let explicit = trees.len();
    for (_, candidate) in &implicit_sources {
        // Unused malformed sources must not fail a build. If requested,
        // implicit::compile will report the failure with the source path.
        let Ok(text) = candidate.read(runtime, 25, opts.encoding) else {
            continue;
        };
        if let Ok(tree) = parse_compilation_unit(&tokenize(&text, opts.source)) {
            trees.push((&candidate.path, tree, text));
        }
    }
    declarations(&trees, explicit, &source_modules, &opts, &cp, initial)
}

pub(super) fn task_model(
    files: &[SourceFile<'_>],
    options: &Arguments<'_>,
    class_path: &ClassPath,
) -> anyhow::Result<String> {
    let trees = files.iter().map(|file| {
        let tree = parse_compilation_unit(&tokenize(file.text, options.source))
            .map_err(|e| anyhow::anyhow!("parsing {}: {e:?}", file.file_name))?;
        Ok((file.file_name.to_owned(), tree, file.text.to_vec()))
    }).collect::<anyhow::Result<Vec<_>>>()?;
    declarations(&trees, files.len(), &[], options, class_path, true)
}

fn declarations(
    trees: &[(impl AsRef<str>, CompilationUnit, Vec<u16>)],
    explicit: usize,
    source_modules: &[String],
    opts: &Arguments<'_>,
    cp: &ClassPath,
    initial: bool,
) -> anyhow::Result<String> {
    let sources = trees
        .iter()
        .enumerate()
        .map(|(i, (name, tree, _))| Source {
            file_name: file_name(name.as_ref()),
            module: source_modules.get(i).map(String::as_str),
            tree,
        })
        .collect::<Vec<_>>();
    let declarations = enter::enter(&sources, opts.source);
    let resolver = Resolver::new(&sources, &declarations, cp);
    let mut out = String::new();
    if initial {
        let mut roots = Vec::new();
        for source in &sources {
            if let UnitDeclaration::Modular(module) = &source.tree.declaration {
                roots.push("java.base".to_owned());
                for directive in &module.directives {
                    if let Directive::Requires { module, .. } = &directive.directive {
                        roots.push(qualified(module));
                    }
                }
            }
        }
        let resolved = cp.processor_modules(opts.source, roots);
        cp.processor_declarations(&mut out, Some(&resolved));
        if !opts.module_sources.is_empty() {
            out.push_str("MULTI\n");
        }
    }
    for (source, (path, tree, text)) in trees.iter().enumerate() {
        let path = path.as_ref();
        if let Some(module) = declarations.sources()[source].module.as_deref() {
            writeln!(out, "M\t{module}").unwrap();
        }
        // Carry the decoded source through the private round stream. Never
        // grant the processor access to the original source directory.
        writeln!(
            out,
            "S\t{}\t{}\t{}",
            escape(path),
            escape(&String::from_utf16_lossy(text)),
            if source < explicit { "" } else { "IMPLICIT" }
        )
        .unwrap();
        let package_name = declarations.sources()[source]
            .package
            .as_deref()
            .unwrap_or_default();
        let unit = Unit {
            resolver: &resolver,
            declarations: &declarations,
            tree,
            source,
            text,
            package: package_name,
            release: opts.source,
            file: path,
            unresolved: Default::default(),
            breaks: text
                .iter()
                .enumerate()
                .filter_map(|(i, &ch)| {
                    (ch == 10 || (ch == 13 && text.get(i + 1) != Some(&10))).then_some(i)
                })
                .collect(),
        };
        if let UnitDeclaration::Modular(module) = &tree.declaration {
            let name = qualified(&module.name);
            let annotations = unit.annotations(None, module.annotations.iter());
            let mut directives = Vec::new();
            let explicit_base = module.directives.iter().any(|d| {
                matches!(&d.directive, Directive::Requires { module, .. } if qualified(module) == "java.base")
            });
            if name != "java.base" && !explicit_base {
                directives.push("REQUIRES:java.base:false:false:MANDATED".into());
            }
            for d in &module.directives {
                let names = |values: &[QualifiedName]| {
                    values.iter().map(qualified).collect::<Vec<_>>().join(",")
                };
                directives.push(match &d.directive {
                    Directive::Requires {
                        module,
                        static_phase,
                        transitive,
                    } => format!("REQUIRES:{}:{static_phase}:{transitive}", qualified(module)),
                    Directive::Exports { package, targets } => {
                        format!("EXPORTS:{}:{}", qualified(package), names(targets))
                    }
                    Directive::Opens { package, targets } => {
                        format!("OPENS:{}:{}", qualified(package), names(targets))
                    }
                    Directive::Uses(service) => format!("USES:{}", qualified(service)),
                    Directive::Provides {
                        service,
                        implementations,
                    } => format!("PROVIDES:{}:{}", qualified(service), names(implementations)),
                });
            }
            row(
                &mut out,
                0,
                "MODULE",
                &name,
                if module.open { "open" } else { "" },
                "",
                &annotations,
                &directives.join(";"),
            );
            continue;
        }
        let UnitDeclaration::Ordinary { package, types } = &tree.declaration else {
            continue;
        };
        if let Some(p) = package
            && (!p.annotations.is_empty() || file_name(path) == "package-info.java")
        {
            let annotations = unit.annotations(None, p.annotations.iter());
            row(
                &mut out,
                0,
                "PACKAGE",
                package_name,
                "",
                "",
                &annotations,
                "",
            );
        }
        for ty in types {
            let name = qualify(package_name, &ty.name.text);
            unit.declaration(&mut out, 0, &name, ty);
        }
        // A last-round file can be compiled, but cannot repair a signature
        // that was still unresolved when the last ordinary round ended.
        for (pos, (name, owner)) in unit.unresolved.into_inner() {
            writeln!(out, "U\t{name}\t{owner}\t{pos}").unwrap();
        }
    }
    Ok(out)
}

fn qualified(parts: &QualifiedName) -> String {
    parts
        .iter()
        .map(|n| n.text.as_str())
        .collect::<Vec<_>>()
        .join(".")
}

fn qualify(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.into()
    } else {
        format!("{prefix}.{name}")
    }
}

// Only Java identifiers, type syntax and enum names occur in the first
// seven fields. Escape arbitrary annotation expressions separately.
fn row(
    out: &mut String,
    depth: usize,
    kind: &str,
    name: &str,
    ty: &str,
    modifiers: &str,
    annotations: &str,
    interfaces: &str,
) {
    writeln!(
        out,
        "{depth}\t{kind}\t{name}\t{ty}\t{modifiers}\t{annotations}\t{interfaces}"
    )
    .unwrap();
}

struct Unit<'a, 't> {
    resolver: &'a Resolver<'a, 't>,
    declarations: &'a enter::Declarations<'t>,
    tree: &'t CompilationUnit,
    source: usize,
    text: &'a [u16],
    package: &'a str,
    release: JavaVersion,
    file: &'a str,
    breaks: Vec<usize>,
    unresolved: std::cell::RefCell<std::collections::BTreeMap<String, (String, String)>>,
}

impl Unit<'_, '_> {
    fn value(&self, owner: Option<TypeId>, v: &AnnotationValue) -> String {
        let raw = String::from_utf16_lossy(&self.text[v.span.start..v.span.end]);
        match &v.kind {
            AnnotationValueKind::Expression(tree) => {
                use syntax::expression::{ClassLiteralType, ExprKind};
                if let ExprKind::ClassLiteral(class) = &tree.get(tree.root).kind {
                    return match class {
                        ClassLiteralType::Void(_) => "void.class".into(),
                        ClassLiteralType::Type(ty) => self.ty(owner, ty) + ".class",
                    };
                }
                constant(self.resolver, self.source, owner, tree, self.release).unwrap_or(raw)
            }
            AnnotationValueKind::Array(values) => format!(
                "{{{}}}",
                values
                    .iter()
                    .map(|v| self.value(owner, v))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
            AnnotationValueKind::Annotation(annotation) => {
                // Retain the member name even for shorthand syntax: a string
                // literal or a nested annotation may itself contain '='.
                let mut result = format!("@{}", qualified(&annotation.name));
                if let Some(args) = &annotation.arguments {
                    let pairs = match &args.kind {
                        AnnotationArgumentsKind::Empty => Vec::new(),
                        AnnotationArgumentsKind::Single(value) => {
                            vec![format!("value={}", self.value(owner, value))]
                        }
                        AnnotationArgumentsKind::Pairs(pairs) => pairs
                            .iter()
                            .map(|p| format!("{}={}", p.name.text, self.value(owner, &p.value)))
                            .collect(),
                    };
                    write!(result, "({})", pairs.join(",")).unwrap();
                }
                result
            }
        }
    }

    fn location(&self, pos: usize) -> String {
        let line = self.breaks.partition_point(|&i| i < pos);
        let start = if line == 0 {
            0
        } else {
            self.breaks[line - 1] + 1
        };
        // javac measures columns in UTF-16 units with eight-column tab stops.
        let column = self.text[start..pos].iter().fold(0usize, |col, &ch| {
            if ch == 9 { col + 8 - col % 8 } else { col + 1 }
        });
        format!("{}:{}:{}", escape(self.file), line + 1, column + 1)
    }

    // Complete a seven-field declaration row with the source location
    // in column 13, leaving the optional metadata columns empty.
    fn row_location(&self, out: &mut String, pos: usize) {
        out.pop();
        writeln!(out, "\t\t\t\t\t\t\t{}", self.location(pos)).unwrap();
    }

    fn doc(&self, pos: usize) -> String {
        let mut end = pos;
        while end > 0 && matches!(self.text[end - 1], 9 | 10 | 12 | 13 | 32) {
            end -= 1;
        }
        let text = &self.text[..end];
        // The processing host implements the Java 25 documentation API.
        // Like javac it recognizes line documentation even for older targets.
        let mut lines = Vec::new();
        let mut n = self.breaks.partition_point(|&i| i < end);
        let mut limit = end;
        loop {
            let start = if n == 0 { 0 } else { self.breaks[n - 1] + 1 };
            let line = String::from_utf16_lossy(&text[start..limit]);
            let Some(doc) = line.trim_start().strip_prefix("///") else {
                break;
            };
            lines.push(
                doc.strip_prefix(' ')
                    .unwrap_or(doc)
                    .trim_end_matches('\r')
                    .to_owned(),
            );
            if n == 0 {
                break;
            }
            n -= 1;
            limit = self.breaks[n];
        }
        if !lines.is_empty() {
            lines.reverse();
            return format!("!{}", escape(&lines.join("\n")));
        }
        if !text.ends_with(&[42, 47]) {
            return String::new();
        }
        let Some(start) = text.windows(2).rposition(|w| w == [47, 42]) else {
            return String::new();
        };
        if start + 4 >= end || text[start + 2] != 42 {
            return String::new();
        }
        let body = String::from_utf16_lossy(&text[start + 3..end - 2]);
        let result = body
            .strip_prefix(' ')
            .unwrap_or(&body)
            .lines()
            .map(|line| {
                let trimmed = line.trim_start();
                trimmed.strip_prefix('*').unwrap_or(line)
            })
            .collect::<Vec<_>>()
            .join("\n");
        format!("*{}", escape(result.trim_start_matches('\n')))
    }

    fn resolve(&self, owner: Option<TypeId>, parts: &[&str]) -> String {
        if let Ok(ResolvedType::Class(class)) = self.resolver.resolve(self.source, owner, parts) {
            return self.resolver.binary_name(class).replace('$', ".");
        }
        for import in &self.tree.imports {
            if matches!(import.kind, ImportKind::Type | ImportKind::Static)
                && import.name.last().is_some_and(|n| n.text == parts[0])
            {
                let mut name = import
                    .name
                    .iter()
                    .map(|n| n.text.as_str())
                    .collect::<Vec<_>>();
                name.extend_from_slice(&parts[1..]);
                return name.join(".");
            }
        }
        let name = parts.join(".");
        if parts[0].starts_with(char::is_uppercase) {
            qualify(self.package, &name)
        } else {
            name
        }
    }

    // Keep nested annotation arguments opaque to the generic type parser.
    fn annotated_type(
        &self,
        owner: Option<TypeId>,
        annotations: &[Annotation],
        ty: String,
    ) -> String {
        if annotations.is_empty() {
            return ty;
        }
        annotated_type(&self.annotations(owner, annotations.iter()), ty)
    }

    fn ty(&self, owner: Option<TypeId>, ty: &Type) -> String {
        self.scoped_ty(owner, ty, &[])
    }

    fn scoped_ty(&self, owner: Option<TypeId>, ty: &Type, params: &[TypeParameter]) -> String {
        let mut result = match &ty.kind {
            TypeKind::Primitive { keyword, annotations } => {
                self.annotated_type(owner, annotations, keyword.spelling().into())
            }
            TypeKind::Named(names) => {
                let parts = names
                    .iter()
                    .map(|n| n.name.text.as_str())
                    .collect::<Vec<_>>();
                let name = if parts.len() == 1 && params.iter().any(|p| p.name.text == parts[0])
                {
                    parts[0].to_owned()
                } else {
                    match self.resolver.resolve_type_base(self.source, owner, ty) {
                        Ok(ResolvedType::Class(class)) => {
                            self.resolver.binary_name(class).replace('$', ".")
                        }
                        Ok(_) => parts.join("."),
                        Err(_) => {
                            let resolved = self.resolve(owner, &parts);
                            if let Some(id) = owner {
                                self.unresolved.borrow_mut().insert(
                                    self.location(names[0].name.span.start),
                                    (resolved.clone(), self.declarations.ty(id).simple_name.clone()),
                                );
                            }
                            // Keep the written simple name for ErrorType, but
                            // retry the qualified lookup after generation.
                            if parts.len() == 1 && resolved == qualify(self.package, parts[0]) {
                                format!("~{resolved}")
                            } else {
                                resolved
                            }
                        }
                    }
                };
                // Keep each annotated or parameterized enclosing instance
                // separate, using the same encoding as binary signatures.
                let mut enclosing: Option<String> = None;
                for (i, segment) in names.iter().enumerate() {
                    let last = i + 1 == names.len();
                    if !last && segment.arguments.is_empty() && segment.annotations.is_empty()
                        && enclosing.is_none()
                    {
                        continue;
                    }
                    let suffix = parts[i + 1..].iter().map(|n| n.len() + 1).sum::<usize>();
                    let Some(prefix) = name.get(..name.len().saturating_sub(suffix)) else {
                        continue;
                    };
                    if !last && !prefix.ends_with(parts[i]) {
                        continue;
                    }
                    let mut current = prefix.to_owned();
                    let args = segment
                        .arguments
                        .iter()
                        .map(|a| match a {
                            TypeArgument::Reference(t) => self.scoped_ty(owner, t, params),
                            TypeArgument::Wildcard {
                                bound, annotations, ..
                            } => self.annotated_type(
                                owner,
                                annotations,
                                match bound {
                                    Some(WildcardBound::Extends(t)) => {
                                        format!("? extends {}", self.scoped_ty(owner, t, params))
                                    }
                                    Some(WildcardBound::Super(t)) => {
                                        format!("? super {}", self.scoped_ty(owner, t, params))
                                    }
                                    None => "?".into(),
                                },
                            ),
                        })
                        .collect::<Vec<_>>();
                    if !args.is_empty() {
                        write!(current, "<{}>", args.join(",")).unwrap();
                    }
                    if let Some(outer) = enclosing {
                        current = member_type(&outer, current);
                    }
                    enclosing = Some(self.annotated_type(owner, &segment.annotations, current));
                }
                enclosing.unwrap_or(name)
            }
        };
        for dim in ty.dimensions.iter().rev() {
            result = self.annotated_type(owner, &dim.annotations, format!("[{result}]"));
        }
        result
    }

    // javac places the caret on the outer expression's operator. Lex
    // the gap so whitespace and comments before the operator are skipped.
    fn value_position(&self, v: &AnnotationValue) -> usize {
        use syntax::expression::{ClassLiteralType, ExprKind};
        let AnnotationValueKind::Expression(tree) = &v.kind else {
            return v.span.start;
        };
        let (left, end) = match &tree.get(tree.root).kind {
            ExprKind::Binary { left, right, .. } => (*left, tree.get(*right).span.start),
            ExprKind::Conditional {
                condition,
                then_value,
                ..
            } => (*condition, tree.get(*then_value).span.start),
            ExprKind::Select { receiver, field } => (*receiver, field.span.start),
            ExprKind::ClassLiteral(class) => {
                let start = match class {
                    ClassLiteralType::Type(ty) => ty.span.end,
                    ClassLiteralType::Void(span) => span.end,
                };
                return start
                    + tokenize(&self.text[start..v.span.end], self.release).tokens[0]
                        .span
                        .start;
            }
            _ => return v.span.start,
        };
        let start = tree.get(left).span.end;
        start
            + tokenize(&self.text[start..end], self.release).tokens[0]
                .span
                .start
    }

    // Values can be queried lazily through either the outer or the nested
    // mirror. Index their source locations independently of the folded text.
    fn value_locations(&self, out: &mut String, path: &str, value: &AnnotationValue) {
        write!(
            out,
            "|@value.{path}={}",
            self.location(self.value_position(value))
        )
        .unwrap();
        match &value.kind {
            AnnotationValueKind::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    self.value_locations(out, &format!("{path}.{index}"), item);
                }
            }
            AnnotationValueKind::Annotation(annotation) => {
                let Some(args) = &annotation.arguments else { return };
                match &args.kind {
                    AnnotationArgumentsKind::Empty => (),
                    AnnotationArgumentsKind::Single(v) => {
                        self.value_locations(out, &format!("{path}.value"), v);
                    }
                    AnnotationArgumentsKind::Pairs(pairs) => {
                        for pair in pairs {
                            self.value_locations(
                                out,
                                &format!("{path}.{}", pair.name.text),
                                &pair.value,
                            );
                        }
                    }
                }
            }
            AnnotationValueKind::Expression(_) => (),
        }
    }

    fn annotations<'b>(
        &self,
        owner: Option<TypeId>,
        annotations: impl Iterator<Item = &'b Annotation>,
    ) -> String {
        annotations
            .map(|a| {
                let parts = a.name.iter().map(|n| n.text.as_str()).collect::<Vec<_>>();
                let mut name = self.resolve(owner, &parts);
                write!(name, "|@={}", self.location(a.span.start)).unwrap();
                // The processor sees the spelling of the missing type. Retain
                // the qualified candidate as well for the next round.
                if self.resolver.resolve(self.source, owner, &parts).is_err() {
                    // A qualified selection is diagnosed at the last dot.
                    let symbol = match a.name.as_slice() {
                        [.., left, right] => {
                            let start = left.span.end;
                            self.text[start..right.span.start]
                                .iter()
                                .rposition(|&c| c == b'.' as u16)
                                .map_or(right.span.start, |i| start + i)
                        }
                        _ => a.name[0].span.start,
                    };
                    write!(
                        name,
                        "|@written={}|@symbol={}",
                        escape(&parts.join(".")),
                        self.location(symbol)
                    )
                    .unwrap();
                }
                if let Some(args) = &a.arguments {
                    let mut value = |key: &str, v: &AnnotationValue| {
                        self.value_locations(&mut name, key, v);
                        write!(name, "|{key}={}", escape(&self.value(owner, v))).unwrap();
                    };
                    match &args.kind {
                        AnnotationArgumentsKind::Empty => (),
                        AnnotationArgumentsKind::Single(v) => value("value", v),
                        AnnotationArgumentsKind::Pairs(pairs) => {
                            for p in pairs {
                                value(&p.name.text, &p.value);
                            }
                        }
                    }
                }
                name
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    fn modifiers(&self, owner: Option<TypeId>, mods: &[Modifier]) -> (String, String) {
        let flags = mods
            .iter()
            .filter_map(|m| match m {
                Modifier::Keyword(k, _) => Some(k.spelling().to_ascii_uppercase()),
                Modifier::Sealed(_) => Some("SEALED".into()),
                Modifier::NonSealed(_) => Some("NON_SEALED".into()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(",");
        let annotations = self.annotations(
            owner,
            mods.iter().filter_map(|m| match m {
                Modifier::Annotation(a) => Some(a),
                _ => None,
            }),
        );
        (flags, annotations)
    }

    fn method_data(
        &self,
        out: &mut String,
        owner: Option<TypeId>,
        variables: &[TypeParameter],
        throws: &[Type],
        params: &members::Parameters,
        default: &str,
        pos: usize,
        name: &syntax::Name,
    ) {
        let exceptions = throws
            .iter()
            .map(|t| self.scoped_ty(owner, t, variables))
            .collect::<Vec<_>>()
            .join(";");
        let varargs = if params.formals.last().is_some_and(|p| p.varargs.is_some()) {
            "1"
        } else {
            ""
        };
        let receiver = params
            .receiver
            .as_ref()
            .map(|r| {
                self.annotated_type(
                    owner,
                    &r.annotations,
                    self.scoped_ty(owner, &r.ty, variables),
                )
            })
            .unwrap_or_default();
        out.pop();
        writeln!(
            out,
            "{exceptions}\t{default}\t{varargs}\t{}\t{receiver}\t\t\t{}",
            self.doc(pos),
            self.location(name.span.start)
        )
        .unwrap();
    }

    fn declaration(&self, out: &mut String, depth: usize, name: &str, ty: &TypeDeclaration) {
        use TypeDeclarationKind::*;
        let owner = self.declarations.canonical_type(
            self.declarations.sources()[self.source].module.as_deref(),
            name,
        );
        let (flags, annotations) = self.modifiers(owner, &ty.modifiers);
        let (kind, parent, interfaces): (_, String, &[Type]) = match &ty.kind {
            Class {
                superclass,
                interfaces,
            } => (
                "CLASS",
                superclass
                    .as_ref()
                    .map_or_else(|| "java.lang.Object".into(), |t| self.ty(owner, t)),
                interfaces,
            ),
            Interface { interfaces } => ("INTERFACE", String::new(), interfaces),
            Enum { interfaces } => ("ENUM", format!("java.lang.Enum<{name}>"), interfaces),
            Record { interfaces, .. } => ("RECORD", "java.lang.Record".into(), interfaces),
            AnnotationInterface => ("ANNOTATION_TYPE", String::new(), &[]),
        };
        let mut interfaces = interfaces
            .iter()
            .map(|t| self.ty(owner, t))
            .collect::<Vec<_>>();
        if kind == "ANNOTATION_TYPE" {
            interfaces.push("java.lang.annotation.Annotation".into());
        }
        row(
            out,
            depth,
            kind,
            name,
            &parent,
            &flags,
            &annotations,
            &interfaces.join(";"),
        );
        out.pop();
        let permits = ty
            .permits
            .iter()
            .map(|p| {
                self.resolve(
                    owner,
                    &p.iter().map(|n| n.text.as_str()).collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>()
            .join(";");
        writeln!(
            out,
            "\t\t\t{}\t\t\t{permits}\t{}",
            self.doc(ty.span.start),
            self.location(ty.keyword_span.start)
        )
        .unwrap();
        let depth = depth + 1;
        for p in &ty.parameters {
            row(
                out,
                depth,
                "TYPE_PARAMETER",
                &p.name.text,
                &p.name.text,
                "",
                &self.annotations(owner, p.annotations.iter()),
                &p.bounds
                    .iter()
                    .map(|t| self.ty(owner, t))
                    .collect::<Vec<_>>()
                    .join(";"),
            );
            self.row_location(out, p.span.start);
        }
        if let Record { components, .. } = &ty.kind {
            for c in components {
                row(
                    out,
                    depth,
                    "RECORD_COMPONENT",
                    &c.name.text,
                    &(self.ty(owner, &c.ty) + if c.varargs.is_some() { "[]" } else { "" }),
                    "PUBLIC",
                    &self.annotations(owner, c.annotations.iter()),
                    "",
                );
                self.row_location(out, c.name.span.start);
            }
        }
        let Some(body) = ty.body.members.as_ref() else {
            return;
        };
        // javac enters member types before the enclosing type's other members.
        for member in &body.declarations {
            if let MemberKind::NestedType(t) = &member.kind {
                self.declaration(out, depth, &qualify(name, &t.name.text), t);
            }
        }
        if kind == "CLASS"
            && !body
                .declarations
                .iter()
                .any(|m| matches!(m.kind, MemberKind::Constructor(_)))
        {
            let access = flags
                .split(',')
                .find(|f| matches!(*f, "PUBLIC" | "PROTECTED" | "PRIVATE"))
                .unwrap_or("");
            row(
                out,
                depth,
                "CONSTRUCTOR",
                "<init>",
                "void",
                &format!("MANDATED,{access}"),
                "",
                "",
            );
        }
        for c in &body.constants {
            row(
                out,
                depth,
                "ENUM_CONSTANT",
                &c.name.text,
                name,
                "PUBLIC,STATIC,FINAL",
                &self.annotations(owner, c.annotations.iter()),
                "",
            );
            self.row_location(out, c.name.span.start);
            if let Some(class) = c.body.as_deref()
                && let Some(entered) = self.declarations.types().iter().find(|t| {
                    t.enclosing_type == owner
                        && t.source == self.source
                        && t.span == class.keyword_span
                })
            {
                self.declaration(out, depth + 1, &entered.binary_name, class);
            }
        }
        for m in &body.declarations {
            let (flags, annotations) = self.modifiers(owner, &m.modifiers);
            let interface = kind == "INTERFACE" || kind == "ANNOTATION_TYPE";
            let (params, variables) = match &m.kind {
                MemberKind::Field(f) => {
                    for v in &f.declarators {
                        let t = self.ty(owner, &f.ty) + &"[]".repeat(v.dimensions.len());
                        let flags = if interface {
                            format!("PUBLIC,STATIC,FINAL,{flags}")
                        } else {
                            flags.clone()
                        };
                        row(
                            out,
                            depth,
                            "FIELD",
                            &v.name.text,
                            &t,
                            &flags,
                            &annotations,
                            "",
                        );
                        out.pop();
                        let value = v
                            .initializer
                            .as_ref()
                            .filter(|_| flags.contains("FINAL"))
                            .and_then(|t| {
                                constant(self.resolver, self.source, owner, t, self.release)
                            })
                            .unwrap_or_default();
                        writeln!(
                            out,
                            "\t{}\t\t{}\t\t\t\t{}",
                            escape(&value),
                            self.doc(m.span.start),
                            self.location(v.name.span.start)
                        )
                        .unwrap();
                    }
                    continue;
                }
                MemberKind::Method(method) => {
                    let t = match &method.result {
                        MethodResult::Type(t) => {
                            self.scoped_ty(owner, t, &method.type_parameters)
                                + &"[]".repeat(method.dimensions.len())
                        }
                        MethodResult::Void { .. } => "void".into(),
                    };
                    let mut flags = flags;
                    if interface && !flags.contains("PRIVATE") {
                        if method.body.is_none() {
                            flags = format!("ABSTRACT,{flags}");
                        }
                        flags = format!("PUBLIC,{flags}");
                    }
                    row(
                        out,
                        depth,
                        "METHOD",
                        &method.name.text,
                        &t,
                        &flags,
                        &annotations,
                        "",
                    );
                    let default = method
                        .default
                        .as_ref()
                        .map(|v| escape(&self.value(owner, v)))
                        .unwrap_or_default();
                    self.method_data(
                        out,
                        owner,
                        &method.type_parameters,
                        &method.throws,
                        &method.parameters,
                        &default,
                        m.span.start,
                        &method.name,
                    );
                    (&method.parameters, &method.type_parameters)
                }
                MemberKind::Constructor(c) => {
                    row(
                        out,
                        depth,
                        "CONSTRUCTOR",
                        "<init>",
                        "void",
                        &flags,
                        &annotations,
                        "",
                    );
                    let Some(p) = &c.parameters else {
                        if let Record { components, .. } = &ty.kind {
                            out.pop();
                            writeln!(
                                out,
                                "\t\t\t{}\t\t\t\t{}\tCOMPACT",
                                self.doc(m.span.start),
                                self.location(c.name.span.start)
                            )
                            .unwrap();
                            for comp in components {
                                row(
                                    out,
                                    depth + 1,
                                    "PARAMETER",
                                    &comp.name.text,
                                    &self.ty(owner, &comp.ty),
                                    "",
                                    "",
                                    "",
                                );
                                self.row_location(out, comp.ty.span.start);
                            }
                        }
                        continue;
                    };
                    self.method_data(
                        out,
                        owner,
                        &c.type_parameters,
                        &c.throws,
                        p,
                        "",
                        m.span.start,
                        &c.name,
                    );
                    (p, &c.type_parameters)
                }
                _ => continue,
            };
            for p in variables {
                row(
                    out,
                    depth + 1,
                    "TYPE_PARAMETER",
                    &p.name.text,
                    &p.name.text,
                    "",
                    &self.annotations(owner, p.annotations.iter()),
                    &p.bounds
                        .iter()
                        .map(|t| self.scoped_ty(owner, t, variables))
                        .collect::<Vec<_>>()
                        .join(";"),
                );
                self.row_location(out, p.span.start);
            }
            for p in &params.formals {
                let a = self.annotations(
                    owner,
                    p.modifiers.iter().filter_map(|m| match m {
                        syntax::expression::VariableModifier::Annotation(a) => Some(a),
                        _ => None,
                    }),
                );
                let t = self.scoped_ty(owner, &p.ty, variables)
                    + &"[]".repeat(p.dimensions.len() + usize::from(p.varargs.is_some()));
                row(out, depth + 1, "PARAMETER", &p.name.text, &t, "", &a, "");
                self.row_location(out, p.name.span.start);
            }
        }
    }
}
