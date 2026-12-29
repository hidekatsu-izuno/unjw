//! JSR 269 processor discovery, claims, repeated rounds and final diagnostics.
use super::files::*;
use super::*;
const PROC_ENV: &str = "javax/annotation/processing/ProcessingEnvironment";
const TYPE_ELEMENT: &str = "javax/lang/model/element/TypeElement";
const PACKAGE: &str = "javax/lang/model/element/PackageElement";
const MODULE: &str = "javax/lang/model/element/ModuleElement";
const COLL: &str = "java/util/Collection";
const ORDERED: &str = "java/util/LinkedHashSet";
const CLASS: &str = "java/lang/Class";
use super::model::DEFERRED;

pub(super) fn emit(b: &mut Binding, processors: &[String]) -> Result<()> {
    for interface in [
        PROC_ENV,
        "javax/annotation/processing/Filer",
        "javax/annotation/processing/Messager",
    ] {
        b.implement(interface);
    }
    for flag in [
        "over",
        "preview",
        "releaseView",
        "failed",
        "warned",
        "quiet",
        "warningsAsErrors",
        "empty",
    ] {
        b.field(0, flag, "Z");
    }
    let fields = [
        ("model", MODEL, MODEL),
        ("typeNames", SET, "java/util/HashSet"),
        ("created", SET, "java/util/HashSet"),
        ("generated", LIST, ARRAY_LIST),
        ("sources", LIST, ARRAY_LIST),
        ("unclosed", SET, ORDERED),
        ("options", MAP, "java/util/LinkedHashMap"),
        ("unused", SET, "java/util/HashSet"),
    ];
    for (f, t, _) in fields {
        b.field(0, f, t);
    }
    b.field(0, "version", VERSION);
    b.method(0, "<init>", &[], "V", |m| {
        m.load(0)?;
        m.init(OBJ, &[])?;
        for (f, t, class) in fields {
            m.initialize(f, t, class)?;
        }
        m.load(0)?;
        m.static_call(VERSION, "latestSupported", &[], VERSION)?;
        m.put("version", VERSION)?;
        m.ret("V")
    })?;
    b.method(0, "level", &[], STR, |m| {
        m.get("version", VERSION)?;
        m.call(VERSION, "name", &[], STR)?;
        m.substring("RELEASE_".len())?;
        m.ret(STR)
    })?;
    b.method(0, "reserve", &[ELEMENT], "V", reserve)?;
    b.method(0, "key", &[TYPE_ELEMENT], STR, key)?;
    b.method(0, "annotations", &[], SET, annotations)?;
    b.method(0, "matches", &[SET, TYPE_ELEMENT], "Z", matches)?;
    b.method(0, "pattern", &[STR, TYPE_ELEMENT], "Z", pattern)?;
    b.method(0, "select", &[SET, SET], SET, select)?;
    b.method(0, "initialize", &[PROCESSOR, SET], SET, initialize)?;
    b.method(0, "option", &[PROCESSOR, STR, SET], "V", option)?;
    b.method(0, "generatedRound", &[], "V", generated)?;
    b.method(0, "failedRound", &[], "Z", failed)?;
    b.method(0, "unresolved", &[DEFERRED], "V", unresolved)?;
    b.method(0, "finish", &[], "V", finish)?;
    for (i, processor) in processors.iter().enumerate() {
        let p = format!("processor{i}");
        let patterns = format!("patterns{i}");
        let active = format!("active{i}");
        let supported = format!("supported{i}");
        b.field(0, &supported, SET);
        b.field(0, &p, PROCESSOR);
        b.field(0, &patterns, SET);
        b.field(0, &active, "Z");
        b.method(0, &format!("step{i}"), &[SET], "V", |m| {
            // Claiming the last annotation can leave later processors
            // undiscovered. Initialization is delayed until a matching round.
            m.get(&active, "Z")?;
            let running = m.branch(TRUE)?;
            m.load(1)?;
            m.interface(SET, "isEmpty", &[], "Z")?;
            let remaining = m.branch(FALSE)?;
            m.get("empty", "Z")?;
            let empty = m.branch(TRUE)?;
            m.ret("V")?;
            m.join(&[running, remaining, empty])?;
            m.get(&p, PROCESSOR)?;
            let initialized = m.branch(NONNULL)?;
            m.initialize(&p, PROCESSOR, &processor.replace('.', "/"))?;
            m.initialize(&supported, SET, "java/util/HashSet")?;
            m.load(0)?;
            m.load(0)?;
            m.get(&p, PROCESSOR)?;
            m.get(&supported, SET)?;
            m.call(ENV, "initialize", &[PROCESSOR, SET], SET)?;
            m.put(&patterns, SET)?;
            m.join(&[initialized])?;
            m.load(0)?;
            m.load(1)?;
            m.get(&patterns, SET)?;
            m.call(ENV, "select", &[SET, SET], SET)?;
            m.store(2, SET)?;
            m.get(&active, "Z")?;
            let active_round = m.branch(TRUE)?;
            m.load(2)?;
            m.interface(SET, "isEmpty", &[], "Z")?;
            let selected = m.branch(FALSE)?;
            m.get("empty", "Z")?;
            let skip = m.branch(FALSE)?;
            m.load(0)?;
            m.get(&patterns, SET)?;
            m.null()?;
            m.call(ENV, "matches", &[SET, TYPE_ELEMENT], "Z")?;
            let wildcard = m.branch(TRUE)?;
            m.join(&[skip])?;
            m.ret("V")?;
            m.join(&[active_round, selected, wildcard])?;
            // Discovery alone does not consume options. Only processors
            // contributing to a round can recognize them.
            m.get("unused", SET)?;
            m.get(&supported, SET)?;
            m.interface(SET, "removeAll", &[COLL], "Z")?;
            m.pop()?;
            m.flag(&active)?;
            m.get(&p, PROCESSOR)?;
            m.load(2)?;
            m.static_call(COLLECTIONS, "unmodifiableSet", &[SET], SET)?;
            m.model_field("round", ROUND_ENV)?;
            m.interface(PROCESSOR, "process", &[SET, ROUND], "Z")?;
            let unclaimed = m.branch(FALSE)?;
            m.load(1)?;
            m.load(2)?;
            m.interface(SET, "removeAll", &[COLL], "Z")?;
            m.pop()?;
            m.load(0)?;
            m.get(&patterns, SET)?;
            m.null()?;
            m.call(ENV, "matches", &[SET, TYPE_ELEMENT], "Z")?;
            let partial = m.branch(FALSE)?;
            m.load(0)?;
            m.integer(0)?;
            m.put("empty", "Z")?;
            m.join(&[unclaimed, partial])?;
            m.ret("V")
        })?;
    }
    b.method(0, "run", &[], "V", |m| {
        m.get("version", VERSION)?;
        m.call(VERSION, "ordinal", &[], "I")?;
        m.integer(9)?;
        let legacy = m.branch(0xa1)?;
        m.get("model", MODEL)?;
        m.integer(1)?;
        m.put_on(MODEL, "moduleAware", "Z")?;
        m.join(&[legacy])?;
        m.model_field("inputs", INPUTS)?;
        m.call(INPUTS, "readIndex", &[], "V")?;
        m.get("model", MODEL)?;
        m.call(MODEL, "readRound", &[], "V")?;
        m.get("unused", SET)?;
        m.get("options", MAP)?;
        m.interface(MAP, "keySet", &[], SET)?;
        m.interface(SET, "addAll", &[COLL], "Z")?;
        m.pop()?;
        m.model_field("round", ROUND_ENV)?;
        m.read_from(ROUND_ENV, "roots", SET)?;
        m.for_each(1, |m| {
            m.load(0)?;
            m.next(1)?;
            m.cast(ELEMENT)?;
            m.call(ENV, "reserve", &[ELEMENT], "V")
        })?;
        m.null()?;
        m.store(2, SET)?;
        let start = m.loop_start()?;
        m.get("generated", LIST)?;
        m.interface(LIST, "clear", &[], "V")?;
        m.load(0)?;
        m.call(ENV, "annotations", &[], SET)?;
        m.store(2, SET)?;
        m.load(0)?;
        m.load(2)?;
        m.interface(SET, "isEmpty", &[], "Z")?;
        m.put("empty", "Z")?;
        for i in 0..processors.len() {
            m.load(0)?;
            m.load(2)?;
            m.call(ENV, &format!("step{i}"), &[SET], "V")?;
        }
        m.get("generated", LIST)?;
        m.interface(LIST, "isEmpty", &[], "Z")?;
        let complete = m.branch(TRUE)?;
        m.load(0)?;
        m.call(ENV, "failedRound", &[], "Z")?;
        let error = m.branch(TRUE)?;
        m.load(0)?;
        m.call(ENV, "generatedRound", &[], "V")?;
        m.repeat(start)?;
        m.join(&[complete, error])?;
        m.flag("over")?;
        m.get("model", MODEL)?;
        m.integer(1)?;
        m.load(0)?;
        m.call(ENV, "failedRound", &[], "Z")?;
        m.call(MODEL, "beginRound", &["Z", "Z"], "V")?;
        for i in 0..processors.len() {
            m.get(&format!("active{i}"), "Z")?;
            let skip = m.branch(FALSE)?;
            m.get(&format!("processor{i}"), PROCESSOR)?;
            m.static_call(COLLECTIONS, "emptySet", &[], SET)?;
            m.model_field("round", ROUND_ENV)?;
            m.interface(PROCESSOR, "process", &[SET, ROUND], "Z")?;
            m.pop()?;
            m.join(&[skip])?;
        }
        m.load(0)?;
        m.call(ENV, "finish", &[], "V")?;
        m.ret("V")
    })
}

fn reserve(m: &mut Method) -> Result<()> {
    for (ty, suffix) in [(PACKAGE, ".package-info"), (TYPE_ELEMENT, "")] {
        m.load(1)?;
        m.instance(ty)?;
        let skip = m.branch(FALSE)?;
        // JavacFiler checks initial inputs through the unqualified Elements
        // lookup. A unique declaration blocks creation in every module,
        // while an ambiguous name has no single initial file.
        m.model_field("multiModule", "Z")?;
        let single = m.branch(FALSE)?;
        m.get("model", MODEL)?;
        m.load(1)?;
        m.cast(ty)?;
        m.interface(ty, "getQualifiedName", &[], NAME)?;
        let lookup = if ty == PACKAGE {
            "getPackageElement"
        } else {
            "getTypeElement"
        };
        m.call(MODEL, lookup, &[SEQ], ty)?;
        m.load(1)?;
        let ambiguous = m.branch(DIFFERENT)?;
        m.join(&[single])?;
        m.get("typeNames", SET)?;
        m.load(1)?;
        m.cast(ty)?;
        m.interface(ty, "getQualifiedName", &[], NAME)?;
        m.text()?;
        if !suffix.is_empty() {
            m.append(suffix)?;
        }
        m.change(SET, "add")?;
        m.join(&[ambiguous])?;
        if ty == TYPE_ELEMENT {
            m.load(1)?;
            m.cast(NODE)?;
            m.read_from(NODE, "members", LIST)?;
            m.for_each(2, |m| {
                m.load(0)?;
                m.next(2)?;
                m.cast(ELEMENT)?;
                m.call(ENV, "reserve", &[ELEMENT], "V")
            })?;
            m.end_scope(2);
        }
        m.ret("V")?;
        m.join(&[skip])?;
    }
    m.ret("V")
}

fn key(m: &mut Method) -> Result<()> {
    m.get("model", MODEL)?;
    m.load(1)?;
    m.call(MODEL, "getModuleOf", &[ELEMENT], MODULE)?;
    m.store(2, MODULE)?;
    m.load(2)?;
    let legacy = m.branch(NULL)?;
    m.load(2)?;
    m.interface(MODULE, "getQualifiedName", &[], NAME)?;
    m.text()?;
    m.append("/")?;
    m.load(1)?;
    m.interface(TYPE_ELEMENT, "getQualifiedName", &[], NAME)?;
    m.text()?;
    m.concat()?;
    m.ret(STR)?;
    m.join(&[legacy])?;
    m.load(1)?;
    m.interface(TYPE_ELEMENT, "getQualifiedName", &[], NAME)?;
    m.text()?;
    m.ret(STR)
}

fn annotations(m: &mut Method) -> Result<()> {
    let hash = "java/util/HashMap";
    m.new_object(hash)?;
    m.model_field("round", ROUND_ENV)?;
    m.read_from(ROUND_ENV, "annotated", MAP)?;
    m.interface(MAP, "size", &[], "I")?;
    m.init(hash, &["I"])?;
    m.store(1, MAP)?;
    m.null()?;
    m.store(2, TYPE_ELEMENT)?;
    m.model_field("round", ROUND_ENV)?;
    m.read_from(ROUND_ENV, "annotated", MAP)?;
    m.interface(MAP, "keySet", &[], SET)?;
    m.for_each(3, |m| {
        m.next(3)?;
        m.cast(TYPE_ELEMENT)?;
        m.store(2, TYPE_ELEMENT)?;
        m.load(1)?;
        m.load(0)?;
        m.load(2)?;
        m.call(ENV, "key", &[TYPE_ELEMENT], STR)?;
        m.load(2)?;
        m.interface(MAP, "put", &[OBJ, OBJ], OBJ)?;
        m.pop()
    })?;
    m.new_object(ORDERED)?;
    m.load(1)?;
    m.interface(MAP, "values", &[], COLL)?;
    m.init(ORDERED, &[COLL])?;
    m.ret(SET)
}

fn matches(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.for_each(3, |m| {
        m.load(0)?;
        m.next(3)?;
        m.text()?;
        m.load(2)?;
        m.call(ENV, "pattern", &[STR, TYPE_ELEMENT], "Z")?;
        let next = m.branch(FALSE)?;
        m.integer(1)?;
        m.ret("Z")?;
        m.join(&[next])
    })?;
    m.integer(0)?;
    m.ret("Z")
}

fn pattern(m: &mut Method) -> Result<()> {
    m.load(2)?;
    let annotation = m.branch(NONNULL)?;
    m.load(1)?;
    m.equals("*")?;
    m.ret("Z")?;
    m.join(&[annotation])?;
    m.load(1)?;
    m.integer(47)?;
    m.call(STR, "indexOf", &["I"], "I")?;
    m.store(3, "I")?;
    m.null()?;
    m.store(4, MODULE)?;
    m.load(3)?;
    let ordinary = m.branch(0x9b)?;
    // An empty prefix is invalid even for annotations in the unnamed module.
    m.load(1)?;
    m.integer(0)?;
    m.load(3)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.static_call(VERSION, "isName", &[SEQ], "Z")?;
    let malformed = m.branch(FALSE)?;
    m.get("model", MODEL)?;
    m.load(2)?;
    m.call(MODEL, "getModuleOf", &[ELEMENT], MODULE)?;
    m.store(4, MODULE)?;
    m.load(4)?;
    let absent = m.branch(NULL)?;
    m.load(4)?;
    m.interface(MODULE, "getQualifiedName", &[], NAME)?;
    m.text()?;
    m.load(1)?;
    m.integer(0)?;
    m.load(3)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.call(STR, "equals", &[OBJ], "Z")?;
    let valid = m.branch(TRUE)?;
    m.join(&[malformed, absent])?;
    m.integer(0)?;
    m.ret("Z")?;
    m.join(&[valid])?;
    m.load(1)?;
    m.load(3)?;
    m.integer(1)?;
    m.op(0x60, 2, 1)?;
    m.call(STR, "substring", &["I"], STR)?;
    m.store(1, STR)?;
    m.join(&[ordinary])?;
    m.load(2)?;
    m.interface(TYPE_ELEMENT, "getQualifiedName", &[], NAME)?;
    m.text()?;
    m.store(5, STR)?;
    m.load(1)?;
    m.equals("*")?;
    let all = m.branch(TRUE)?;
    m.load(1)?;
    m.load(5)?;
    m.call(STR, "equals", &[OBJ], "Z")?;
    let exact = m.branch(TRUE)?;
    m.load(1)?;
    m.literal(".*")?;
    m.call(STR, "endsWith", &[STR], "Z")?;
    let wildcard = m.branch(TRUE)?;
    m.integer(0)?;
    m.ret("Z")?;
    m.join(&[wildcard])?;
    m.load(5)?;
    m.load(1)?;
    m.integer(0)?;
    m.load(1)?;
    m.call(STR, "length", &[], "I")?;
    m.integer(1)?;
    m.op(0x64, 2, 1)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.call(STR, "startsWith", &[STR], "Z")?;
    m.ret("Z")?;
    m.join(&[all, exact])?;
    m.integer(1)?;
    m.ret("Z")
}

fn select(m: &mut Method) -> Result<()> {
    m.create(ORDERED)?;
    m.store(3, SET)?;
    m.null()?;
    m.store(4, TYPE_ELEMENT)?;
    m.load(1)?;
    m.for_each(5, |m| {
        m.next(5)?;
        m.cast(TYPE_ELEMENT)?;
        m.store(4, TYPE_ELEMENT)?;
        m.load(0)?;
        m.load(2)?;
        m.load(4)?;
        m.call(ENV, "matches", &[SET, TYPE_ELEMENT], "Z")?;
        let skip = m.branch(FALSE)?;
        m.load(3)?;
        m.load(4)?;
        m.change(SET, "add")?;
        m.join(&[skip])
    })?;
    m.load(3)?;
    m.ret(SET)
}

fn processor_name(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.call(OBJ, "getClass", &[], CLASS)?;
    m.call(CLASS, "getName", &[], STR)?;
    m.concat()
}
fn message(m: &mut Method) -> Result<()> {
    m.call(ENV, "printMessage", &[DIAGNOSTIC, SEQ], "V")
}
fn initialize(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.load(0)?;
    m.interface(PROCESSOR, "init", &[PROC_ENV], "V")?;
    m.load(1)?;
    m.interface(PROCESSOR, "getSupportedSourceVersion", &[], VERSION)?;
    m.store(3, VERSION)?;
    m.load(3)?;
    m.call(VERSION, "ordinal", &[], "I")?;
    m.get("version", VERSION)?;
    m.call(VERSION, "ordinal", &[], "I")?;
    let supported = m.branch(0xa2)?;
    m.load(0)?;
    m.constant(DIAGNOSTIC, "WARNING")?;
    m.literal("Supported source version '")?;
    m.load(3)?;
    m.text()?;
    m.concat()?;
    m.append("' from annotation processor '")?;
    processor_name(m)?;
    m.append("' less than -source '")?;
    m.load(0)?;
    m.call(ENV, "level", &[], STR)?;
    m.concat()?;
    m.append("'")?;
    message(m)?;
    m.join(&[supported])?;
    m.new_object(ORDERED)?;
    m.load(1)?;
    m.interface(PROCESSOR, "getSupportedAnnotationTypes", &[], SET)?;
    m.init(ORDERED, &[COLL])?;
    m.store(4, SET)?;
    m.load(1)?;
    m.interface(PROCESSOR, "getSupportedOptions", &[], SET)?;
    m.for_each(5, |m| {
        m.load(0)?;
        m.load(1)?;
        m.next(5)?;
        m.text()?;
        m.load(2)?;
        m.call(ENV, "option", &[PROCESSOR, STR, SET], "V")
    })?;
    m.load(4)?;
    m.ret(SET)
}
const OBJECTS: &str = "[Ljava/lang/Object;";
fn option(m: &mut Method) -> Result<()> {
    m.load(2)?;
    m.literal("[.]")?;
    m.integer(-1)?;
    m.call(STR, "split", &[STR, "I"], STRINGS)?;
    m.static_call("java/util/Arrays", "asList", &[OBJECTS], LIST)?;
    m.for_each(4, |m| {
        m.next(4)?;
        m.cast(STR)?;
        m.static_call(VERSION, "isIdentifier", &[SEQ], "Z")?;
        let valid = m.branch(TRUE)?;
        m.load(0)?;
        m.constant(DIAGNOSTIC, "ERROR")?;
        m.literal("Bad option name '")?;
        m.load(2)?;
        m.concat()?;
        m.append("' provided by processor '")?;
        processor_name(m)?;
        m.append("'")?;
        message(m)?;
        m.ret("V")?;
        m.join(&[valid])
    })?;
    m.load_all(&[3, 2])?;
    m.change(SET, "add")?;
    m.ret("V")
}
fn failed(m: &mut Method) -> Result<()> {
    m.get("failed", "Z")?;
    m.get("warned", "Z")?;
    m.get("warningsAsErrors", "Z")?;
    m.op(0x7e, 2, 1)?;
    m.op(0x80, 2, 1)?;
    m.ret("Z")
}
fn generated(m: &mut Method) -> Result<()> {
    const COMPILER: &str = "javax/tools/JavaCompiler";
    m.create(ARRAY_LIST)?;
    m.store(1, LIST)?;
    for arg in ["-XDunjw-round", "--release"] {
        m.load(1)?;
        m.literal(arg)?;
        m.change(LIST, "add")?;
    }
    m.load(1)?;
    m.load(0)?;
    m.call(ENV, "level", &[], STR)?;
    m.change(LIST, "add")?;
    m.get("preview", "Z")?;
    let stable = m.branch(FALSE)?;
    m.load(1)?;
    m.literal("--enable-preview")?;
    m.change(LIST, "add")?;
    m.join(&[stable])?;
    m.model_field("multiModule", "Z")?;
    let single = m.branch(FALSE)?;
    m.load(1)?;
    m.literal("-XDunjw-multi")?;
    m.change(LIST, "add")?;
    m.join(&[single])?;
    m.load(1)?;
    m.get("generated", LIST)?;
    m.interface(LIST, "addAll", &[COLL], "Z")?;
    m.pop()?;
    m.static_call(
        "javax/tools/ToolProvider",
        "getSystemJavaCompiler",
        &[],
        COMPILER,
    )?;
    m.null()?;
    m.null()?;
    m.null()?;
    m.load(1)?;
    m.integer(0)?;
    m.new_array(STR)?;
    m.interface(LIST, "toArray", &[OBJECTS], OBJECTS)?;
    m.cast(STRINGS)?;
    m.interface(
        COMPILER,
        "run",
        &[
            "java/io/InputStream",
            "java/io/OutputStream",
            "java/io/OutputStream",
            STRINGS,
        ],
        "I",
    )?;
    let ok = m.branch(FALSE)?;
    m.error("java/io/IOException", "cannot enter generated sources")?;
    m.join(&[ok])?;
    m.get("model", MODEL)?;
    m.call(MODEL, "readRound", &[], "V")?;
    m.ret("V")
}
fn unresolved(m: &mut Method) -> Result<()> {
    const PRINT: &str = "java/io/PrintStream";
    m.flag("failed")?;
    m.load(1)?;
    m.read_from(DEFERRED, "use", USE)?;
    m.store(2, USE)?;
    m.load(2)?;
    m.read_from(USE, "type", DECL)?;
    m.read_from(NODE, "name", STR)?;
    m.store(3, STR)?;
    m.load(1)?;
    m.read_from(DEFERRED, "node", NODE)?;
    m.read_from(NODE, "owner", NODE)?;
    m.store(4, NODE)?;
    m.literal("")?;
    m.store(5, STR)?;
    m.load(3)?;
    m.literal(".")?;
    m.call(STR, "contains", &[SEQ], "Z")?;
    let simple = m.branch(FALSE)?;
    m.literal("package ")?;
    m.load(3)?;
    m.static_call(MODEL, "prefix", &[STR], STR)?;
    m.concat()?;
    m.store(5, STR)?;
    let qualified = m.branch(0xa7)?;
    m.join(&[simple])?;
    m.load(4)?;
    m.instance(DECL)?;
    let top = m.branch(FALSE)?;
    m.literal("class ")?;
    m.load(4)?;
    m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
    m.text()?;
    m.concat()?;
    m.store(5, STR)?;
    m.join(&[top, qualified])?;
    m.literal("  symbol: class ")?;
    m.load(3)?;
    m.concat()?;
    m.store(6, STR)?;
    m.load(5)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let bare = m.branch(TRUE)?;
    m.literal("  symbol:   class ")?;
    m.load(2)?;
    m.read_from(USE, "type", DECL)?;
    m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
    m.text()?;
    m.concat()?;
    m.append("\n  location: ")?;
    m.load(5)?;
    m.concat()?;
    m.store(6, STR)?;
    m.join(&[bare])?;
    m.get_static("java/lang/System", "err", PRINT)?;
    m.load(2)?;
    m.read_from(USE, "symbolLocation", STR)?;
    m.append(": ERROR: cannot find symbol\n")?;
    m.load(6)?;
    m.concat()?;
    m.call(PRINT, "println", &[STR], "V")?;
    m.ret("V")
}
fn finish(m: &mut Method) -> Result<()> {
    m.model_field("deferred", LIST)?;
    m.for_each(1, |m| {
        m.load(0)?;
        m.next(1)?;
        m.cast(DEFERRED)?;
        m.call(ENV, "unresolved", &[DEFERRED], "V")
    })?;
    for field in ["unclosed", "unused"] {
        m.get(field, SET)?;
        m.interface(SET, "isEmpty", &[], "Z")?;
        let empty = m.branch(TRUE)?;
        m.load(0)?;
        m.constant(DIAGNOSTIC, "WARNING")?;
        if field == "unclosed" {
            m.literal("Unclosed files for the types '")?;
            m.literal(",")?;
            m.get(field, SET)?;
            m.static_call(STR, "join", &[SEQ, "java/lang/Iterable"], STR)?;
            m.concat()?;
            m.append("'; these types will not undergo annotation processing")?;
        } else {
            m.literal("The following options were not recognized by any processor: '")?;
            m.get(field, SET)?;
            m.text()?;
            m.concat()?;
            m.append("'")?;
        }
        message(m)?;
        m.join(&[empty])?;
    }
    m.get("failed", "Z")?;
    let error = m.branch(TRUE)?;
    m.load(0)?;
    m.call(ENV, "failedRound", &[], "Z")?;
    let valid = m.branch(FALSE)?;
    m.load(0)?;
    m.constant(DIAGNOSTIC, "ERROR")?;
    m.literal("warnings found and -Werror specified")?;
    message(m)?;
    m.join(&[error])?;
    m.error(
        "java/lang/IllegalStateException",
        "annotation processing failed",
    )?;
    m.join(&[valid])?;
    m.path("/generated/.unjw-sources")?;
    m.literal("\n")?;
    m.get("sources", LIST)?;
    m.static_call(STR, "join", &[SEQ, "java/lang/Iterable"], STR)?;
    m.integer(0)?;
    m.new_array("java/nio/file/OpenOption")?;
    m.static_call(
        FILES,
        "writeString",
        &[PATH, SEQ, "[Ljava/nio/file/OpenOption;"],
        PATH,
    )?;
    m.pop()?;
    m.ret("V")
}
