//! Module-aware file creation, path checks and Filer input locations.
use super::files::*;
use super::*;
const LOCATION: &str = "javax/tools/JavaFileManager$Location";
const STANDARD: &str = "javax/tools/StandardLocation";
const FILE_OBJ: &str = "javax/tools/FileObject";
const ORIGINS: &str = "[Ljavax/lang/model/element/Element;";
const MODULE: &str = "javax/lang/model/element/ModuleElement";
const PACKAGE: &str = "javax/lang/model/element/PackageElement";
const OTHER: &str = "OTHER";
const REOPEN: &str = "Attempt to reopen a file for path ";

pub(super) const READER: &str = "UnjwFilerInput";

// getResource exposes only FileObject, even for a class or a source file.
// Keep the JavaFileObject interface available to Elements.getFileObjectOf.
pub(super) fn reader() -> Result<Vec<u8>> {
    let parent = "javax/tools/ForwardingFileObject";
    let mut b = Binding::new(READER, parent);
    b.method(0, "<init>", &[FILE_OBJ], "V", |m| {
        m.load_all(&[0, 1])?;
        m.init(parent, &[FILE_OBJ])?;
        m.ret("V")
    })?;
    for (name, result) in [
        ("openOutputStream", "java/io/OutputStream"),
        ("openWriter", "java/io/Writer"),
    ] {
        b.method(PUBLIC, name, &[], result, |m| {
            m.error(
                "java/lang/IllegalStateException",
                "FileObject was not opened for writing.",
            )
        })?;
    }
    b.method(PUBLIC, "delete", &[], "Z", |m| m.bool_result(false))?;
    b.finish(25)
}

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.field(0, "defaultModule", STR);
    b.field(0, "headerOutput", "Z");
    b.method(0, "outputPrefix", &[STR, STR, "Z"], STR, prefix)?;
    b.method(STATIC, "checkTypeName", &[STR, "Z"], "V", check_name)?;
    b.method(STATIC, "checkSegment", &[STR, STR], "V", |m| {
        m.load(0)?;
        m.call(STR, "isEmpty", &[], "Z")?;
        let empty = m.branch(TRUE)?;
        m.load(0)?;
        m.equals(".")?;
        let dot = m.branch(TRUE)?;
        m.load(0)?;
        m.equals("..")?;
        let ok = m.branch(FALSE)?;
        m.join(&[empty, dot])?;
        invalid_relative(m, 1)?;
        m.join(&[ok])?;
        m.ret("V")
    })?;
    for (method, kind, dir, extension) in [
        ("createSourceFile", "SOURCE", "/generated/", ".java"),
        ("createClassFile", "CLASS", "/classes/", ".class"),
    ] {
        b.method(
            PUBLIC | crate::java::classfile::VARARGS,
            method,
            &[SEQ, ORIGINS],
            JAVA,
            |m| {
                split(m, 1, 3, 4)?;
                m.load(0)?;
                m.load(3)?;
                m.load(4)?;
                m.static_call(MODEL, "prefix", &[STR], STR)?;
                m.integer(0)?;
                m.call(ENV, "outputPrefix", &[STR, STR, "Z"], STR)?;
                m.store(5, STR)?;
                m.load(4)?;
                m.integer(i32::from(kind == "SOURCE"))?;
                m.static_call(ENV, "checkTypeName", &[STR, "Z"], "V")?;
                m.model_field("sourceModules", SET)?;
                m.interface(SET, "isEmpty", &[], "Z")?;
                let unnamed = m.branch(TRUE)?;
                index(m, 4, '.')?;
                let named = m.branch(0x9c)?;
                failure(
                    m,
                    "Attempt to create a type in unnamed package of a named module: ",
                    4,
                )?;
                m.join(&[unnamed, named])?;
                m.literal(dir)?;
                m.load(5)?;
                m.concat()?;
                folder(m, 4)?;
                m.concat()?;
                m.append(extension)?;
                m.store(6, STR)?;
                m.load(5)?;
                m.load(4)?;
                m.concat()?;
                m.store(7, STR)?;
                let mut conflicts = vec![];
                for i in [4, 7] {
                    m.get("typeNames", SET)?;
                    m.load(i)?;
                    m.interface(SET, "contains", &[OBJ], "Z")?;
                    conflicts.push(m.branch(TRUE)?);
                }
                let distinct = m.branch(0xa7)?;
                m.join(&conflicts)?;
                failure(m, "Attempt to recreate a file for type ", 4)?;
                m.join(&[distinct])?;
                m.get("created", SET)?;
                m.load(6)?;
                m.interface(SET, "add", &[OBJ], "Z")?;
                let fresh = m.branch(TRUE)?;
                failure(m, REOPEN, 6)?;
                m.join(&[fresh])?;
                for (field, i) in [("typeNames", 7), ("unclosed", 4)] {
                    m.get(field, SET)?;
                    m.load(i)?;
                    m.change(SET, "add")?;
                }
                m.get("over", "Z")?;
                let ordinary = m.branch(FALSE)?;
                m.load(0)?;
                m.load(4)?;
                m.load(7)?;
                m.call(ENV, "lateOutput", &[STR, STR], "V")?;
                m.join(&[ordinary])?;
                m.new_object(OUTPUT)?;
                m.load(6)?;
                m.constant(FILE_KIND, kind)?;
                m.integer(1)?;
                m.load(0)?;
                m.load(4)?;
                m.init(OUTPUT, &[STR, FILE_KIND, "Z", ENV, STR])?;
                m.ret(JAVA)
            },
        )?;
    }
    b.method(0, "lateOutput", &[STR, STR], "V", |m| {
        m.model_field("unresolvedSignatures", MAP)?;
        m.load(2)?;
        m.interface(MAP, "get", &[OBJ], OBJ)?;
        m.cast(LIST)?;
        m.store(3, LIST)?;
        m.null()?;
        m.store(4, "java/util/Iterator")?;
        m.load(3)?;
        let resolved = m.branch(NULL)?;
        m.flag("failed")?;
        m.load(3)?;
        m.for_each(4, |m| {
            m.get_static("java/lang/System", "err", "java/io/PrintStream")?;
            m.next(4)?;
            m.cast(STR)?;
            m.call("java/io/PrintStream", "println", &[STR], "V")
        })?;
        m.join(&[resolved])?;
        m.load(0)?;
        m.constant(DIAGNOSTIC, "WARNING")?;
        m.literal("File for type '")?;
        m.load(1)?;
        m.concat()?;
        m.append("' created in the last round will not be subject to annotation processing.")?;
        m.call(ENV, "printMessage", &[DIAGNOSTIC, SEQ], "V")?;
        m.ret("V")
    })?;
    b.method(STATIC, "moduleInput", &[LOCATION], "Z", |m| {
        m.load(0)?;
        m.interface(LOCATION, "isModuleOrientedLocation", &[], "Z")?;
        m.ret("Z")
    })?;
    b.method(STATIC, "checkRelative", &[STR], "V", check_relative)?;
    b.method(
        0,
        "resourcePrefix",
        &[LOCATION, STR, STR, "Z"],
        STR,
        resource_prefix,
    )?;
    b.method(0, "resource", &[LOCATION, SEQ, SEQ, "Z"], STR, resource)?;
    b.method(
        PUBLIC | crate::java::classfile::VARARGS,
        "createResource",
        &[LOCATION, SEQ, SEQ, ORIGINS],
        FILE_OBJ,
        |m| {
            path(m, 5, true)?;
            m.get("created", SET)?;
            m.load(5)?;
            m.interface(SET, "add", &[OBJ], "Z")?;
            let fresh = m.branch(TRUE)?;
            failure(m, REOPEN, 5)?;
            m.join(&[fresh])?;
            file(m, 5, true)
        },
    )?;
    let args = &[LOCATION, SEQ, SEQ];
    b.method(0, "inputResource", args, FILE_OBJ, get_resource)?;
    b.method(PUBLIC, "getResource", args, FILE_OBJ, |m| {
        m.new_object(READER)?;
        m.load_all(&[0, 1, 2, 3])?;
        m.call(ENV, "inputResource", args, FILE_OBJ)?;
        m.init(READER, &[FILE_OBJ])?;
        m.ret(FILE_OBJ)
    })?;
    b.method(STATIC, "resourceKind", &[STR], FILE_KIND, |m| {
        for (suffix, kind) in [(".java", "SOURCE"), (".class", "CLASS"), (".html", "HTML")] {
            m.load(0)?;
            m.literal(suffix)?;
            m.call(STR, "endsWith", &[STR], "Z")?;
            let next = m.branch(FALSE)?;
            m.constant(FILE_KIND, kind)?;
            m.ret(FILE_KIND)?;
            m.join(&[next])?;
        }
        m.constant(FILE_KIND, OTHER)?;
        m.ret(FILE_KIND)
    })
}

fn file(m: &mut Method, index: u16, writable: bool) -> Result<()> {
    m.new_object(OUTPUT)?;
    m.load_all(&[index, index])?;
    m.static_call(ENV, "resourceKind", &[STR], FILE_KIND)?;
    m.integer(i32::from(writable))?;
    m.init(OUTPUT, &[STR, FILE_KIND, "Z"])?;
    m.ret(OUTPUT)
}
fn index(m: &mut Method, i: u16, c: char) -> Result<()> {
    m.load(i)?;
    m.integer(c as i32)?;
    m.call(STR, "indexOf", &["I"], "I")
}
fn failure(m: &mut Method, msg: &str, i: u16) -> Result<()> {
    m.new_object(FILER_ERROR)?;
    m.literal(msg)?;
    m.load(i)?;
    m.concat()?;
    m.throw_message(FILER_ERROR)
}
fn folder(m: &mut Method, i: u16) -> Result<()> {
    m.load(i)?;
    m.literal(".")?;
    m.literal("/")?;
    m.call(STR, "replace", &[SEQ, SEQ], STR)
}
fn split(m: &mut Method, arg: u16, module: u16, name: u16) -> Result<()> {
    m.null()?;
    m.store(module, STR)?;
    m.load(arg)?;
    m.text()?;
    m.store(name, STR)?;
    index(m, name, '/')?;
    let implicit = m.branch(0x9b)?;
    m.load(name)?;
    m.integer(0)?;
    index(m, name, '/')?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.store(module, STR)?;
    m.load(name)?;
    index(m, name, '/')?;
    m.integer(1)?;
    m.op(0x60, 2, 1)?;
    m.call(STR, "substring", &["I"], STR)?;
    m.store(name, STR)?;
    m.join(&[implicit])
}
fn check_name(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.static_call(VERSION, "isName", &[SEQ], "Z")?;
    let valid = m.branch(TRUE)?;
    m.load(1)?;
    let class = m.branch(FALSE)?;
    m.load(0)?;
    m.equals("package-info")?;
    let info = m.branch(TRUE)?;
    m.join(&[class])?;
    m.load(0)?;
    m.literal(".package-info")?;
    m.call(STR, "endsWith", &[STR], "Z")?;
    let bad = m.branch(FALSE)?;
    m.load(0)?;
    m.integer(0)?;
    m.load(0)?;
    m.call(STR, "length", &[], "I")?;
    m.integer(13)?;
    m.op(0x64, 2, 1)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.static_call(VERSION, "isName", &[SEQ], "Z")?;
    let qualified = m.branch(TRUE)?;
    m.join(&[bad])?;
    failure(m, "Illegal name ", 0)?;
    m.join(&[valid, info, qualified])?;
    m.ret("V")
}
fn prefix(m: &mut Method) -> Result<()> {
    m.null()?;
    m.store(4, MODULE)?;
    m.load(1)?;
    let implicit = m.branch(NULL)?;
    m.model_field("moduleAware", "Z")?;
    let no_modules = m.branch(FALSE)?;
    m.model_field("modules", MAP)?;
    m.load(1)?;
    m.interface(MAP, "get", &[OBJ], OBJ)?;
    m.cast(MODULE)?;
    m.store(4, MODULE)?;
    m.load(4)?;
    let found = m.branch(NONNULL)?;
    m.join(&[no_modules])?;
    m.new_object(FILER_ERROR)?;
    m.literal("Module: ")?;
    m.load(1)?;
    m.concat()?;
    m.append(" does not exist.")?;
    m.throw_message(FILER_ERROR)?;
    m.join(&[found])?;
    m.model_field("sourceModules", SET)?;
    m.load(4)?;
    m.interface(SET, "contains", &[OBJ], "Z")?;
    let allowed = m.branch(TRUE)?;
    m.error(FILER_ERROR, "Cannot write to the given module.")?;
    m.join(&[allowed])?;
    m.model_field("multiModule", "Z")?;
    let single = m.branch(FALSE)?;
    m.load(1)?;
    m.append("/")?;
    m.ret(STR)?;
    m.join(&[implicit])?;
    m.model_field("multiModule", "Z")?;
    let multi = m.branch(TRUE)?;
    m.join(&[single])?;
    m.literal("")?;
    m.ret(STR)?;
    m.join(&[multi])?;
    m.model_field("sourceModules", SET)?;
    m.interface(SET, "size", &[], "I")?;
    m.integer(1)?;
    let infer = m.branch(0xa0)?;
    m.model_field("sourceModules", SET)?;
    m.interface(SET, "iterator", &[], "java/util/Iterator")?;
    m.interface("java/util/Iterator", "next", &[], OBJ)?;
    m.cast(MODULE)?;
    m.store(4, MODULE)?;
    let known = m.branch(0xa7)?;
    m.join(&[infer])?;
    m.get("model", MODEL)?;
    m.get("model", MODEL)?;
    m.load(2)?;
    m.call(MODEL, "getPackageElement", &[SEQ], PACKAGE)?;
    m.call(MODEL, "getModuleOf", &[ELEMENT], MODULE)?;
    m.store(4, MODULE)?;
    m.model_field("sourceModules", SET)?;
    m.load(4)?;
    m.interface(SET, "contains", &[OBJ], "Z")?;
    let valid = m.branch(TRUE)?;
    // A configured fallback is subject to the same existence and writable
    // root checks as an explicitly qualified target. Never use it as a path.
    m.get("defaultModule", STR)?;
    let fallback = m.branch(NONNULL)?;
    m.load(3)?;
    let type_output = m.branch(FALSE)?;
    missing_module(m)?;
    m.join(&[type_output])?;
    m.error(FILER_ERROR, "Cannot determine target module.")?;
    m.join(&[fallback])?;
    m.load(0)?;
    m.get("defaultModule", STR)?;
    m.load(2)?;
    m.load(3)?;
    m.call(ENV, "outputPrefix", &[STR, STR, "Z"], STR)?;
    m.ret(STR)?;
    m.join(&[known, valid])?;
    m.load(4)?;
    m.interface(MODULE, "getQualifiedName", &[], NAME)?;
    m.text()?;
    m.append("/")?;
    m.ret(STR)
}

fn invalid_relative(m: &mut Method, slot: u16) -> Result<()> {
    m.new_object(INVALID)?;
    m.literal("Invalid relative name: ")?;
    m.load(slot)?;
    m.concat()?;
    m.throw_message(INVALID)
}

fn check_relative(m: &mut Method) -> Result<()> {
    const URI: &str = "java/net/URI";
    // URI.normalize leaves a standalone ".." unchanged. Javac accepts
    // that handle, although it denotes a directory and cannot be written.
    m.load(0)?;
    m.equals("..")?;
    let ordinary = m.branch(FALSE)?;
    m.ret("V")?;
    m.join(&[ordinary])?;
    let start = m.position();
    m.new_object(URI)?;
    m.load(0)?;
    m.init(URI, &[STR])?;
    let end = m.position();
    m.store(1, URI)?;
    m.load(1)?;
    m.call(URI, "isAbsolute", &[], "Z")?;
    let absolute = m.branch(TRUE)?;
    m.load(1)?;
    m.call(URI, "normalize", &[], URI)?;
    m.call(URI, "getPath", &[], STR)?;
    m.load(1)?;
    m.call(URI, "getPath", &[], STR)?;
    m.call(STR, "equals", &[OBJ], "Z")?;
    let normalized = m.branch(TRUE)?;
    m.join(&[absolute])?;
    invalid_relative(m, 0)?;
    m.join(&[normalized])?;
    m.load(1)?;
    m.call(URI, "getPath", &[], STR)?;
    m.store(2, STR)?;
    m.load(2)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let empty = m.branch(TRUE)?;
    m.load(2)?;
    m.literal("/")?;
    m.call(STR, "startsWith", &[STR], "Z")?;
    let rooted = m.branch(TRUE)?;
    m.load(2)?;
    m.literal("../")?;
    m.call(STR, "startsWith", &[STR], "Z")?;
    let relative = m.branch(FALSE)?;
    m.join(&[empty, rooted])?;
    invalid_relative(m, 0)?;
    m.join(&[relative])?;
    // The file manager writes the original spelling, including query and
    // fragment characters. Also check the literal path before joining it.
    index(m, 0, '\\')?;
    let safe = m.branch(0x9b)?;
    invalid_relative(m, 0)?;
    m.join(&[safe])?;
    m.load(0)?;
    m.literal("/")?;
    m.integer(-1)?;
    m.call(STR, "split", &[STR, "I"], STRINGS)?;
    m.static_call("java/util/Arrays", "asList", &["[Ljava/lang/Object;"], LIST)?;
    m.for_each(3, |m| {
        m.next(3)?;
        m.cast(STR)?;
        m.load(0)?;
        m.static_call(ENV, "checkSegment", &[STR, STR], "V")
    })?;
    m.ret("V")?;
    m.end_scope(1);
    m.catch(start, end, "java/net/URISyntaxException")?;
    m.pop()?;
    invalid_relative(m, 0)
}

fn path(m: &mut Method, i: u16, write: bool) -> Result<()> {
    for n in 0..=3 {
        m.load(n)?;
    }
    m.integer(i32::from(write))?;
    m.call(ENV, "resource", &[LOCATION, SEQ, SEQ, "Z"], STR)?;
    m.store(i, STR)
}
// Resolve the module before checking the location, package and relative name.
// This order determines which exception the processor observes.
fn resource_prefix(m: &mut Method) -> Result<()> {
    m.load(2)?;
    let implicit = m.branch(NULL)?;
    m.load(1)?;
    m.static_call(ENV, "moduleInput", &[LOCATION], "Z")?;
    let input = m.branch(TRUE)?;
    m.load(1)?;
    m.interface(LOCATION, "isOutputLocation", &[], "Z")?;
    let wrong = m.branch(FALSE)?;
    m.model_field("multiModule", "Z")?;
    let multi = m.branch(TRUE)?;
    m.join(&[wrong])?;
    m.error(FILER_ERROR,"Module specified but the location is neither a module-oriented location, nor a multi-module output location.")?;
    m.join(&[implicit, input, multi])?;
    m.literal("/classpath/")?;
    m.store(5, STR)?;
    let mut ready = vec![];
    for (name, dir) in [
        ("CLASS_OUTPUT", "/classes/"),
        ("SOURCE_OUTPUT", "/generated/"),
        ("NATIVE_HEADER_OUTPUT", "/headers/"),
    ] {
        m.load(1)?;
        m.constant(STANDARD, name)?;
        let next = m.branch(DIFFERENT)?;
        m.literal(dir)?;
        m.load(0)?;
        m.load(2)?;
        m.load(3)?;
        m.integer(1)?;
        m.call(ENV, "outputPrefix", &[STR, STR, "Z"], STR)?;
        m.concat()?;
        m.store(5, STR)?;
        ready.push(m.branch(0xa7)?);
        m.join(&[next])?;
    }
    m.load(1)?;
    m.static_call(ENV, "moduleInput", &[LOCATION], "Z")?;
    ready.push(m.branch(FALSE)?);
    module_or_default(m, 2)?;
    m.load(2)?;
    let specified = m.branch(NONNULL)?;
    missing_module(m)?;
    m.join(&[specified])?;
    m.model_field("modules", MAP)?;
    m.load(2)?;
    m.interface(MAP, "containsKey", &[OBJ], "Z")?;
    let exists = m.branch(TRUE)?;
    m.new_object(FILER_ERROR)?;
    m.literal("Module: ")?;
    m.load(2)?;
    m.concat()?;
    m.append(" does not exist.")?;
    m.throw_message(FILER_ERROR)?;
    m.join(&[exists])?;
    m.load(4)?;
    ready.push(m.branch(FALSE)?);
    m.model_field("sourceModules", SET)?;
    m.model_field("modules", MAP)?;
    m.load(2)?;
    m.interface(MAP, "get", &[OBJ], OBJ)?;
    m.interface(SET, "contains", &[OBJ], "Z")?;
    ready.push(m.branch(TRUE)?);
    m.error(FILER_ERROR, "Cannot write to the given module.")?;
    m.join(&ready)?;
    m.load(4)?;
    let read = m.branch(FALSE)?;
    m.load(1)?;
    m.interface(LOCATION, "isOutputLocation", &[], "Z")?;
    let valid = m.branch(TRUE)?;
    m.new_object(INVALID)?;
    m.literal("Resource creation not supported in location ")?;
    m.load(1)?;
    m.text()?;
    m.concat()?;
    m.throw_message(INVALID)?;
    m.join(&[valid])?;
    m.join(&[read])?;
    m.load(5)?;
    m.ret(STR)
}

fn resource(m: &mut Method) -> Result<()> {
    split(m, 2, 5, 6)?;
    m.load_all(&[0, 1, 5, 6, 4])?;
    m.call(ENV, "resourcePrefix", &[LOCATION, STR, STR, "Z"], STR)?;
    m.store(7, STR)?;
    m.load(6)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let empty = m.branch(TRUE)?;
    m.load(6)?;
    m.static_call(VERSION, "isName", &[SEQ], "Z")?;
    let valid = m.branch(TRUE)?;
    failure(m, "Illegal name ", 6)?;
    m.join(&[empty, valid])?;
    m.load(3)?;
    m.text()?;
    m.store(8, STR)?;
    m.load(8)?;
    m.static_call(ENV, "checkRelative", &[STR], "V")?;
    // Without -h javac has no native header directory. Check this after
    // package and URI validation, before reserving any output name.
    m.load(1)?;
    m.constant(STANDARD, "NATIVE_HEADER_OUTPUT")?;
    let other = m.branch(DIFFERENT)?;
    m.get("headerOutput", "Z")?;
    let configured = m.branch(TRUE)?;
    m.error(
        "java/lang/NullPointerException",
        "Cannot invoke \"java.lang.Iterable.iterator()\" because \"path\" is null",
    )?;
    m.join(&[other, configured])?;
    m.load(6)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let named = m.branch(FALSE)?;
    let mut reserved = vec![];
    for (name, op) in [
        (".unjw-input", "startsWith"),
        (".unjw-round", "equals"),
        (".unjw-sources", "equals"),
    ] {
        m.load(8)?;
        if op == "equals" {
            m.equals(name)?;
        } else {
            m.literal(name)?;
            m.call(STR, op, &[STR], "Z")?;
        }
        reserved.push(m.branch(TRUE)?);
    }
    let root = m.branch(0xa7)?;
    m.join(&reserved)?;
    m.fail(FILER_ERROR, 8)?;
    m.join(&[named])?;
    m.load(7)?;
    folder(m, 6)?;
    m.concat()?;
    m.append("/")?;
    m.store(7, STR)?;
    m.join(&[root])?;
    m.load(7)?;
    m.load(8)?;
    m.concat()?;
    m.ret(STR)
}
fn missing_module(m: &mut Method) -> Result<()> {
    m.error(
        FILER_ERROR,
        "No module specified and the location is either a module-oriented location, \
         or a multi-module output location.",
    )
}

fn module_or_default(m: &mut Method, slot: u16) -> Result<()> {
    m.load(slot)?;
    let explicit = m.branch(NONNULL)?;
    m.get("defaultModule", STR)?;
    m.store(slot, STR)?;
    m.join(&[explicit])
}

// Report the package and relative name supplied to Filer. The internal
// /classpath path is only used to locate the resource in staged inputs.
fn find_resource(m: &mut Method, package: u16, result: u16) -> Result<()> {
    m.load(4)?;
    m.constant(FILE_KIND, OTHER)?;
    m.call(INPUTS, "find", &[STR, STR, FILE_KIND], JAVA)?;
    m.store(result, JAVA)?;
    m.load(result)?;
    let found = m.branch(NONNULL)?;
    missing_resource(m, package)?;
    m.join(&[found])?;
    m.load(result)?;
    m.ret(JAVA)?;
    m.end_scope(result as usize);
    Ok(())
}

fn missing_resource(m: &mut Method, package: u16) -> Result<()> {
    m.load(package)?;
    m.interface(SEQ, "length", &[], "I")?;
    let unnamed = m.branch(FALSE)?;
    m.new_object(NOT_FOUND)?;
    m.load(package)?;
    m.text()?;
    m.append("/")?;
    m.load(3)?;
    m.text()?;
    m.concat()?;
    m.throw_message(NOT_FOUND)?;
    m.join(&[unnamed])?;
    m.new_object(NOT_FOUND)?;
    m.load(3)?;
    m.text()?;
    m.throw_message(NOT_FOUND)
}

fn get_resource(m: &mut Method) -> Result<()> {
    path(m, 4, false)?;
    for (location, prefix) in [
        ("SOURCE_PATH", "source/"),
        ("CLASS_PATH", ""),
        ("ANNOTATION_PROCESSOR_PATH", "processor/"),
    ] {
        m.load(1)?;
        m.constant(STANDARD, location)?;
        let other = m.branch(DIFFERENT)?;
        m.model_field("inputs", INPUTS)?;
        m.literal(prefix)?;
        find_resource(m, 2, 5)?;
        m.join(&[other])?;
    }
    m.load(1)?;
    m.static_call(ENV, "moduleInput", &[LOCATION], "Z")?;
    let input = m.branch(TRUE)?;
    m.load(1)?;
    m.constant(STANDARD, "PLATFORM_CLASS_PATH")?;
    let boot = m.branch(EQUAL)?;
    m.load(1)?;
    m.interface(LOCATION, "isOutputLocation", &[], "Z")?;
    let output = m.branch(TRUE)?;
    missing_resource(m, 2)?;
    m.join(&[output])?;
    m.get("created", SET)?;
    m.load(4)?;
    m.interface(SET, "contains", &[OBJ], "Z")?;
    let readable = m.branch(FALSE)?;
    failure(m, REOPEN, 4)?;
    m.join(&[readable])?;
    // Output locations return a handle even if the file does not yet exist.
    // Opening the stream performs the actual existence check.
    file(m, 4, false)?;
    m.join(&[input, boot])?;
    split(m, 2, 5, 6)?;
    let module = "UnjwModule";
    m.load(1)?;
    m.constant(STANDARD, "PLATFORM_CLASS_PATH")?;
    let modular = m.branch(DIFFERENT)?;
    // With --release 8 javac exposes signatures, not .class resources.
    m.get("releaseView", "Z")?;
    let runtime = m.branch(FALSE)?;
    m.get("version", VERSION)?;
    m.constant(VERSION, "RELEASE_8")?;
    let modern = m.branch(DIFFERENT)?;
    missing_resource(m, 6)?;
    m.join(&[runtime, modern])?;
    m.empty_local(7, module)?;
    let unqualified = m.branch(0xa7)?;
    m.end_scope(7);
    m.join(&[modular])?;
    module_or_default(m, 5)?;
    for (location, prefix) in [
        ("MODULE_SOURCE_PATH", "source/"),
        ("PATCH_MODULE_PATH", "patch/"),
        ("MODULE_PATH", ""),
    ] {
        m.load(1)?;
        m.constant(STANDARD, location)?;
        let next = m.branch(DIFFERENT)?;
        m.model_field("inputs", INPUTS)?;
        m.literal(prefix)?;
        m.load(5)?;
        m.concat()?;
        find_resource(m, 6, 7)?;
        m.join(&[next])?;
    }
    // Project builds use a processor class path and no upgrade path.
    // javac cannot resolve a module location on either unset path.
    m.load(1)?;
    m.constant(STANDARD, "SYSTEM_MODULES")?;
    let system = m.branch(EQUAL)?;
    m.error("java/lang/NullPointerException", "location")?;
    m.join(&[system])?;
    m.model_field("modules", MAP)?;
    m.load(5)?;
    m.interface(MAP, "get", &[OBJ], OBJ)?;
    m.cast(module)?;
    m.store(7, module)?;
    m.load(7)?;
    let absent = m.branch(NULL)?;
    m.model_field("inputs", INPUTS)?;
    m.read_from(INPUTS, "modules", LIST)?;
    m.load(5)?;
    m.interface(LIST, "contains", &[OBJ], "Z")?;
    let library = m.branch(TRUE)?;
    m.model_field("sourceModules", SET)?;
    m.load(7)?;
    m.interface(SET, "contains", &[OBJ], "Z")?;
    let platform = m.branch(FALSE)?;
    m.join(&[absent, library])?;
    m.fail(FILER_ERROR, 5)?;
    m.join(&[platform, unqualified])?;
    m.load(4)?;
    m.substring("/classpath/".len())?;
    m.store(8, STR)?;
    m.load(8)?;
    m.literal(".class")?;
    m.call(STR, "endsWith", &[STR], "Z")?;
    let binary = m.branch(TRUE)?;
    missing_resource(m, 6)?;
    m.join(&[binary])?;
    m.get("model", MODEL)?;
    m.load(7)?;
    m.load(8)?;
    m.integer(0)?;
    m.load(8)?;
    m.call(STR, "length", &[], "I")?;
    m.integer(6)?;
    m.op(0x64, 2, 1)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.literal("/")?;
    m.literal(".")?;
    m.call(STR, "replace", &[SEQ, SEQ], STR)?;
    m.call(MODEL, "platformFile", &[module, STR], JAVA)?;
    m.store(9, JAVA)?;
    m.load(9)?;
    let found = m.branch(NONNULL)?;
    missing_resource(m, 6)?;
    m.join(&[found])?;
    m.load(7)?;
    let boot = m.branch(NULL)?;
    m.get("releaseView", "Z")?;
    let runtime = m.branch(FALSE)?;
    m.fail("java/nio/file/NoSuchFileException", 8)?;
    m.join(&[boot, runtime])?;
    m.load(9)?;
    m.ret(JAVA)
}
