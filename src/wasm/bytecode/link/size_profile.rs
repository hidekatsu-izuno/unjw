//! Attribute the bytes actually emitted after folding and batching. Keep this
//! independent of the production artifact and its optional Java frame map.
use super::Task;
use std::{cell::RefCell, collections::BTreeMap};

type Totals = BTreeMap<&'static str, (usize, usize)>;

thread_local! {
    static BATCHES: RefCell<BTreeMap<u32, &'static str>> = const { RefCell::new(BTreeMap::new()) };
    static BASELINE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FULL_REST_LOOKUP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FULL_BEAN_LOOKUP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static PROXY_TABLES: std::cell::Cell<(usize,usize,usize)> = const { std::cell::Cell::new((0,0,0)) };
    static TOTALS: RefCell<Option<Totals>> = const { RefCell::new(None) };
}

pub(in crate::wasm::bytecode) fn baseline() -> bool {
    BASELINE.get()
}

pub(in crate::wasm::bytecode) fn full_rest_lookup() -> bool {
    FULL_REST_LOOKUP.get()
}

pub(in crate::wasm::bytecode) fn full_bean_lookup() -> bool {
    FULL_BEAN_LOOKUP.get()
}

pub(super) fn proxy_table(len: usize, hit: bool) {
    let (tables, hits, spared) = PROXY_TABLES.get();
    PROXY_TABLES.set(if hit {
        (tables, hits + 1, spared + len)
    } else {
        (tables + 1, hits, spared)
    });
}

pub(super) fn call_graph(count: usize) -> Option<Vec<Vec<u32>>> {
    (TOTALS.with_borrow(Option::is_some) && !baseline()).then(|| vec![Vec::new(); count])
}

// A bounded query can widen between tasks, so a call graph alone cannot
// identify which class hierarchy required the extra members.
pub(in crate::wasm::bytecode) fn widened_lookup(base: &str, open: bool, inherited: bool) {
    if TOTALS.with_borrow(Option::is_some) && !baseline() {
        println!(
            "Unbounded method lookup from {base}: open={open}, runtime inheritance={inherited}"
        );
    }
}

// Snapshot the first transition, before the resulting adapters themselves
// introduce more reflective lookups. Expansion between passes has no single
// originating method and must not be attributed to the next queue entry.
#[derive(Default)]
pub(super) struct Discovery {
    seen: [bool; 11],
    triggers: Vec<(&'static str, usize)>,
}

impl Discovery {
    pub(super) fn start() -> Option<Self> {
        (TOTALS.with_borrow(Option::is_some) && !baseline()).then(Self::default)
    }

    pub(super) fn observe<R: std::io::Read + std::io::Seek>(
        &mut self,
        linker: &super::Linker<R>,
        origin: Option<usize>,
    ) {
        let registry = &linker.reflection;
        let allocated = |name: &str| {
            linker
                .classes
                .loaded(name)
                .is_some_and(|id| linker.allocated.contains(&id))
        };
        let events = [
            (
                "unbounded method lookup",
                !self.seen[0] && registry.open_method_query(),
            ),
            ("unrestricted invoke", registry.unrestricted_invoke),
            ("unrestricted construct", registry.unrestricted_construct),
            ("bean invocation", registry.bean_arities != 0),
            ("custom bean accessors", registry.custom_bean_accessors),
            ("model operations", registry.model_operations),
            ("public static methods", registry.public_static_methods),
            ("literal members", registry.literal_members.is_some()),
            ("record methods", registry.record_methods),
            (
                "EventHandler receiver",
                !self.seen[9] && allocated("java/beans/EventHandler"),
            ),
            (
                "MonitorPollTask receiver",
                !self.seen[10] && allocated("unjw/internal/MonitorPollTask"),
            ),
        ];
        for (seen, (name, active)) in self.seen.iter_mut().zip(events) {
            if active && !*seen {
                *seen = true;
                if let Some(i) = origin {
                    self.triggers.push((name, i));
                    match &linker.queue[i] {
                        Task::Method(m) => {
                            println!("{name} from {}.{}{}", m.class, m.name, m.descriptor)
                        }
                        task => println!("{name} from {}", category(task)),
                    }
                }
                println!(
                    "First {name}: task {origin:?}, {} members, {} queued",
                    registry.members.len(),
                    linker.queue.len()
                );
            }
        }
    }
}

// Trace logical calls before batching joins unrelated reflection adapters.
// A path can contain conditional dispatch. It does not prove runtime execution.
pub(super) fn lookup_paths(
    roots: &[(&str, u32)],
    tasks: &[Task],
    members: &[super::reflection::Member],
    calls: &[Vec<u32>],
    discovery: Option<Discovery>,
) {
    let mut goals = discovery.unwrap_or_default().triggers;
    if let Some(i) = tasks
        .iter()
        .position(|t| matches!(t, Task::HandleFindSpecial))
    {
        goals.push(("findSpecial", i));
    } else {
        println!("No findSpecial lookup");
    }
    for (label, owner, method) in [
        ("EL syntax", "unjw/internal/ElParser", "parseTemplate"),
        ("EL evaluation", "unjw/internal/ElEval", "evalMessage"),
    ] {
        if let Some(i) = tasks.iter().position(|task| {
            matches!(task, Task::Method(m) | Task::InternalMethod(m, _)
                if m.class == owner && m.name == method)
        }) {
            goals.push((label, i));
        }
    }
    // JDBC test doubles should not need unrelated reflective callbacks.
    // Report the first such target as well as the registry-wide transition.
    if tasks
        .iter()
        .any(|t| matches!(t, Task::Method(m) if m.class == "RowSetWriterProbe"))
    {
        for (label, prefix) in [
            ("JDBC receiver", "java/sql/"),
            ("classfile receiver", "java/lang/classfile/"),
            ("CDI receiver", "jakarta/enterprise/"),
        ] {
            if let Some(i) = tasks
                .iter()
                .position(|t| matches!(t, Task::Virtual(v) if v.method.class.starts_with(prefix)))
            {
                goals.push((label, i));
            }
        }
    }
    let mut sources = [Vec::new(), Vec::new(), Vec::new()];
    sources[0].extend(roots.iter().map(|&(_, i)| i as usize));
    for (i, task) in tasks.iter().enumerate() {
        if let Task::Method(m) = task {
            if m.class.starts_with("unjw/pages/") {
                sources[1].push(i);
            } else if m.class == "ServletPageObjects" {
                sources[2].push(i);
            }
        }
    }
    for (name, starts) in ["exports", "JSP", "ServletPageObjects"]
        .into_iter()
        .zip(sources)
    {
        if starts.is_empty() || goals.is_empty() {
            continue;
        }
        let mut pending = std::collections::VecDeque::new();
        let mut parent = vec![usize::MAX; tasks.len()];
        for i in starts {
            parent[i] = i;
            pending.push_back(i);
        }
        while let Some(i) = pending.pop_front() {
            for &target in &calls[i] {
                let j = target as usize;
                if parent[j] == usize::MAX {
                    parent[j] = i;
                    pending.push_back(j);
                }
            }
        }
        for &(event, goal) in &goals {
            if parent[goal] == usize::MAX {
                println!("{name}: no direct call path to {event}");
                continue;
            }
            let mut path = Vec::new();
            let mut i = goal;
            loop {
                path.push(match &tasks[i] {
                    Task::Method(m) => format!("{}.{}", m.class, m.name),
                    Task::Virtual(v) => format!(
                        "{}({}.{})",
                        category(&tasks[i]),
                        v.method.class,
                        v.method.name
                    ),
                    Task::ReflectAdapter(id, _) | Task::ReflectCallerAdapter(id, _) => {
                        let member = &members[*id as usize].reference;
                        format!("{}({}.{})", category(&tasks[i]), member.class, member.name)
                    }
                    Task::ProxyInvoke(_, _, m) => format!("proxy({}.{})", m.class, m.name),
                    Task::HandleFindSpecial => "findSpecial".into(),
                    t => category(t).into(),
                });
                if parent[i] == i {
                    break;
                }
                i = parent[i];
            }
            path.reverse();
            println!("{name}: {event}: {}", path.join(" -> "));
        }
    }
}

fn category(task: &Task) -> &'static str {
    use Task::*;
    match task {
        Method(method) if method.class.starts_with("unjw/pages/") => "JSP methods",
        Method(method) if method.class.starts_with("org/eclipse/tags/") => "JSTL dependencies",
        Method(method) if method.class.starts_with("org/apache/taglibs/") => "JSTL methods",
        Method(method) if method.class.starts_with("java/beans/") => "JavaBeans methods",
        Method(m) | InternalMethod(m, _) if m.class == "unjw/internal/ElParser" => "EL parser",
        Method(m) | InternalMethod(m, _) if m.class == "unjw/internal/ElEval" => "EL evaluator",
        Method(m) | InternalMethod(m, _) if m.class == "unjw/internal/ElIndex" => "EL indexing",
        Method(m) | InternalMethod(m, _) if m.class == "unjw/internal/DefaultMessageInterpolator" => {
            "default interpolator"
        }
        Method(method) if method.class.starts_with("jakarta/el/") => "EL methods",
        Method(method) if method.class.starts_with("java/lang/reflect/") => "reflection methods",
        Method(method) if method.class.starts_with("java/lang/invoke/") => "invoke methods",
        Method(..) => "other methods",
        Literal(..) => "literal",
        LiteralHash(..) | LiteralHashSet(..) => "literal hash",
        Initialize(..) => "class initialization",
        Mirror(..) | AgentMirror(..) => "class mirror",
        Virtual(call) if call.origin == super::VirtualOrigin::Accessor => {
            "reflective virtual dispatch"
        }
        Virtual(..) => "virtual dispatch",
        GenericQuery(..) | GenericQueryPage(..) | GenericTypeFactory(..) | GenericDefault(..) => {
            "generic metadata"
        }
        AnnotatedTypePage(..) => "CDI annotated types",
        ParameterPage(..) => "parameter metadata",
        ParameterAnnotationPage(..) => "parameter annotations",
        ReflectHelper(..) => "reflection conversions",
        ModuleLinkage(..) => "module linkage",
        InternalMethod(..) | ArrayMethod(..) => "specialized methods",
        MethodType(..) => "method type",
        DirectHandlePage(..) | DirectHandleDispatch => "handle dispatch",
        HandleFindSpecial | QuerySpecialMethod | SpecialDeclaration | SpecialAdapter => {
            "special lookup"
        }
        HandleFieldSearch(..) | FieldHandleFind(..) => "handle field search",
        Array(..) => "array operations",
        UnsafeAllocatePage(..) => "unsafe allocation",
        ProxyInvoke(..) | ProxyMethodObject(..) | ProxyDefaultEntry(..) => "proxy methods",
        AnnotationInvoke(..) => "annotation methods",
        SerializationFactory(..) | SerializationHook(..) | SerializationHookTarget(..) => {
            "serialization hooks"
        }
        ObjectGraphFactory(..) | ObjectOutputFactory(..) | ObjectOutputDescriptor(..) => {
            "serialization factories"
        }
        Package(..) | RegisterPackageName(..) | ProtectionDomain(..) => "packages",
        LazyVariableAccess(..) | VarHandleAccess(..) => "var handles",
        NestHostFailure(..) | MissingClassCause { .. } | ThrowingDefault { .. } => "linkage errors",
        MethodHandlesLookup(..) | MethodHandleLiteral(..) => "handle lookup",
        ForNameLiteral(..) | ForNameAbsent(..) | ForName(..) => "forName",
        LoaderStep(..) | Loader(..) => "class loading",
        EnumView(..) => "enum views",
        ScopedResource(..) | Resources(..) | IndexedResources(..) => "resource access",
        MonitorBody(..) => "monitors",
        ArchiveClassId(..) => "archive class ID",
        MemberConstraint(..) => "member constraints",
        ResolveClassPage(..) => "class lookup",
        DefinedDeclarationAnnotation(..) | DeclarationAnnotations(..) | QueryAnnotation(..) => {
            "annotations"
        }
        SyntheticInvocationEntry(..) => "synthetic invocation",
        DispatchEntry(..) => "dispatch entry",
        InvocationEntry { .. } => "invocation entry",
        ConstrainedCall { .. } => "constrained call",
        ReflectAdapter(..) => "reflection adapter",
        ReflectCallerAdapter(..) => "reflection caller",
        ReflectInvoke(..) => "reflection invocation",
        ReflectRoute(..) | ReflectRoutePage(..) => "reflection route",
        BuiltinReflectiveEntry(..) => "builtin reflection",
        DefinedClassReflection(..)
        | DefinedExecutableReflection(..)
        | DefinedFieldReflection(..)
        | LocalReflectionMetadata(..) => "reflection metadata",
        DefinedFieldStorage(..) | AccessDefinedField(..) | AccessLinkedBuiltinField(..) => "fields",
        Dynamic(..) | BootstrapSite(..) | LambdaInvoke(..) => "invokedynamic",
        HandleInvoke(..) | DirectHandleAdapter(..) => "method handles",
        ObjectGraphField(..) | ObjectOutputFields(..) | ObjectOutputDefaultFields(..) => {
            "serialization"
        }
        AllocateDefinedObject(..) | AllocateLinkedArray(..) => "allocation",
        ResolvedConstructor(..) | ConstructDefinedObject(..) => "constructor",
        _ => "other helpers",
    }
}

pub(super) fn batch(index: u32, task: &Task) {
    if TOTALS.with_borrow(Option::is_some) {
        BATCHES.with_borrow_mut(|b| {
            b.insert(
                index,
                match task {
                    Task::ReflectAdapter(_, super::Call::Construct) => "constructor adapters",
                    Task::ReflectAdapter(_, super::Call::Invoke)
                    | Task::ReflectCallerAdapter(..) => "method adapters",
                    Task::ReflectAdapter(..) => "field adapters",
                    _ => "string literal batches",
                },
            )
        });
    }
}

pub(super) fn record(task: &Task, bytes: usize, frame: bool) {
    TOTALS.with_borrow_mut(|totals| {
        if let Some(totals) = totals {
            let entry = totals
                .entry(if frame { "Java frames" } else { category(task) })
                .or_default();
            entry.0 += 1;
            entry.1 += bytes;
        }
    });
}

#[test]
#[ignore = "set UNJW_MEASURE_DIR to a directory containing app.war"]
fn servlet_code_sizes() -> anyhow::Result<()> {
    let mut before = 0;
    for control in [true, false] {
        BASELINE.set(control);
        println!("baseline={control}");
        let size = measure(None)?;
        if control {
            before = size;
        } else {
            println!("Wasm size change: {} bytes", size as i64 - before as i64);
        }
    }
    Ok(())
}

#[test]
#[ignore = "run tests/measure-el-bean-info.sh --profile via tools/low-load"]
fn bean_info_code_sizes() -> anyhow::Result<()> {
    BASELINE.set(false);
    for jar in ["automatic.jar", "explicit.jar"] {
        println!("Profile {jar}, full method enumeration");
        FULL_BEAN_LOOKUP.set(true);
        let full = measure(Some(jar));
        FULL_BEAN_LOOKUP.set(false);
        let full = full?;
        println!("Profile {jar}, property method enumeration");
        let scoped = measure(Some(jar))?;
        println!(
            "{jar} lookup size change: {} bytes",
            scoped as i64 - full as i64
        );
    }
    Ok(())
}

#[test]
#[ignore = "run tests/compare-rest-server.sh --profile via tools/low-load"]
fn standalone_rest_code_sizes() -> anyhow::Result<()> {
    use crate::java::JavaVersion;
    FULL_REST_LOOKUP.set(true);
    let full = measure_artifact(Some("app.jar"), JavaVersion::Java25, Some("reflection.wasm"));
    FULL_REST_LOOKUP.set(false);
    let full = full?;
    let direct = measure_artifact(Some("app.jar"), JavaVersion::Java25, Some("direct.wasm"))?;
    println!("Standalone REST size change: {} bytes", direct as i64 - full as i64);
    assert!(direct < full, "prelinked REST dispatch must save space");
    Ok(())
}

#[test]
#[ignore = "run tests/check-rowset-writer.sh --profile via tools/low-load"]
fn rowset_proxy_code_sizes() -> anyhow::Result<()> {
    use crate::java::JavaVersion;
    for name in ["proxy.jar", "literal-proxy.jar"] {
        println!("Profile {name}");
        measure_target(Some(name), JavaVersion::Java25)?;
    }
    Ok(())
}

#[test]
#[ignore = "run tests/measure-validation-el.sh --profile via tools/low-load"]
fn validation_el_code_sizes() -> anyhow::Result<()> {
    for jar in ["standard.jar", "custom.jar", "lookup.jar", "delegated.jar"] {
        println!("Profile {jar}");
        measure_target(Some(jar), crate::java::JavaVersion::Java25)?;
    }
    Ok(())
}

fn measure(jar: Option<&str>) -> anyhow::Result<usize> {
    use crate::java::JavaVersion;
    let target = if jar.is_some() {
        JavaVersion::Java17
    } else {
        JavaVersion::Java25
    };
    measure_target(jar, target)
}

fn measure_target(jar: Option<&str>, target: crate::java::JavaVersion) -> anyhow::Result<usize> {
    measure_artifact(jar, target, None)
}

fn measure_artifact(jar: Option<&str>, target: crate::java::JavaVersion, output: Option<&str>) -> anyhow::Result<usize> {
    use crate::java::binary_archive::BinaryArchive;
    use std::{fs::File, path::PathBuf};
    use wasmparser::{Parser, Payload};
    let dir = PathBuf::from(std::env::var_os("UNJW_MEASURE_DIR").unwrap());
    let archive = BinaryArchive::open(
        File::open(dir.join(jar.unwrap_or("app.war")))?,
        target,
        jar.is_none(),
    )?;
    PROXY_TABLES.set((0, 0, 0));
    TOTALS.set(Some(Totals::new()));
    let bytes = if jar.is_some() {
        super::compile_binary_command(archive, target, false)?
    } else {
        super::compile_binary_web_archive(archive, target, false, None, true)?
    };
    if let Some(name) = output {
        std::fs::write(dir.join(name), &bytes)?;
    }
    let mut totals = TOTALS.take().unwrap();
    let (tables, hits, spared) = PROXY_TABLES.get();
    println!("Proxy declarations: {tables} tables, {hits} hits, {spared} declarations reused");
    let mut all = (0usize, 0usize);
    // All address-taken functions are possible callbacks. Do not infer that
    // a function is dead simply because there is no direct call to it.
    let mut roots = Vec::new();
    let mut edges = Vec::new();
    let mut sizes = Vec::new();
    let mut sections = BTreeMap::<u8, usize>::new();
    for item in Parser::new(0).parse_all(&bytes) {
        let item = item?;
        if let Some((section, range)) = item.as_section() {
            *sections.entry(section).or_default() += usize::try_from(range.end - range.start)?;
        }
        match item {
            Payload::ExportSection(exports) => {
                for export in exports {
                    let export = export?;
                    if export.kind == wasmparser::ExternalKind::Func {
                        roots.push(export.index);
                    }
                }
            }
            Payload::StartSection { func, .. } => roots.push(func),
            Payload::ImportSection(imports) => {
                for import in imports.into_imports() {
                    if matches!(import?.ty, wasmparser::TypeRef::Func(_)) {
                        edges.push(Vec::new());
                        sizes.push(0);
                    }
                }
            }
            Payload::ElementSection(elements) => {
                for element in elements {
                    let wasmparser::ElementItems::Functions(functions) = element?.items else {
                        anyhow::bail!("unexpected expression element");
                    };
                    for function in functions {
                        roots.push(function?);
                    }
                }
            }
            Payload::CodeSectionEntry(body) => {
                use wasmparser::Operator;
                let mut calls = Vec::new();
                for op in body.get_operators_reader()? {
                    match op? {
                        Operator::Call { function_index }
                        | Operator::ReturnCall { function_index } => calls.push(function_index),
                        Operator::RefFunc { function_index } => roots.push(function_index),
                        _ => {}
                    }
                }
                edges.push(calls);
                sizes.push(body.as_bytes().len());
                all.0 += 1;
                all.1 += body.as_bytes().len();
            }
            _ => {}
        }
    }
    let mut seen = vec![false; edges.len()];
    while let Some(i) = roots.pop() {
        if !std::mem::replace(&mut seen[i as usize], true) {
            roots.extend_from_slice(&edges[i as usize]);
        }
    }
    let unseen: Vec<_> = sizes
        .iter()
        .copied()
        .zip(seen)
        .filter_map(|(n, seen)| (n > 0 && !seen).then_some(n))
        .collect();
    println!(
        "Outside export/start/callback closure: {} bodies, {} bytes",
        unseen.len(),
        unseen.iter().sum::<usize>()
    );
    for (index, name) in BATCHES.take() {
        let entry = totals.entry(name).or_default();
        entry.0 += 1;
        entry.1 += sizes[index as usize];
    }
    let mut tail = all;
    for (count, size) in totals.values() {
        tail.0 -= count;
        tail.1 -= size;
    }
    totals.insert("identity bodies", tail);
    println!(
        "Wasm {} bytes, {} bodies, {} body bytes",
        bytes.len(),
        all.0,
        all.1
    );
    println!("Wasm section payload bytes by section ID: {sections:?}");
    for (name, (count, size)) in totals {
        println!("{name:32} {count:8} {size:12}");
    }
    Ok(bytes.len())
}
