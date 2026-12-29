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

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(0, "outputPrefix", &[STR, STR], STR, prefix)?;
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
        m.fail(INVALID, 1)?;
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
                m.call(ENV, "outputPrefix", &[STR, STR], STR)?;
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
                m.get("created", SET)?;
                m.load(6)?;
                m.interface(SET, "add", &[OBJ], "Z")?;
                let fresh = m.branch(TRUE)?;
                m.join(&conflicts)?;
                failure(m, "Attempt to recreate a file for type ", 4)?;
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
        for name in [
            "MODULE_PATH",
            "MODULE_SOURCE_PATH",
            "PATCH_MODULE_PATH",
            "SYSTEM_MODULES",
        ] {
            m.load(0)?;
            m.constant(STANDARD, name)?;
            let next = m.branch(DIFFERENT)?;
            m.integer(1)?;
            m.ret("Z")?;
            m.join(&[next])?;
        }
        m.integer(0)?;
        m.ret("Z")
    })?;
    b.method(0, "resource", &[LOCATION, SEQ, SEQ], STR, resource)?;
    b.method(
        PUBLIC | crate::java::classfile::VARARGS,
        "createResource",
        &[LOCATION, SEQ, SEQ, ORIGINS],
        FILE_OBJ,
        |m| {
            m.load(1)?;
            m.interface(LOCATION, "isOutputLocation", &[], "Z")?;
            let valid = m.branch(TRUE)?;
            m.raise(INVALID)?;
            m.join(&[valid])?;
            path(m, 5)?;
            m.get("created", SET)?;
            m.load(5)?;
            m.interface(SET, "add", &[OBJ], "Z")?;
            let fresh = m.branch(TRUE)?;
            m.fail(FILER_ERROR, 5)?;
            m.join(&[fresh])?;
            file(m, 5, true)
        },
    )?;
    b.method(
        PUBLIC,
        "getResource",
        &[LOCATION, SEQ, SEQ],
        FILE_OBJ,
        get_resource,
    )
}

fn file(m: &mut Method, index: u16, writable: bool) -> Result<()> {
    m.new_object(OUTPUT)?;
    m.load(index)?;
    m.constant(FILE_KIND, OTHER)?;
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
    m.store(3, MODULE)?;
    m.load(1)?;
    let implicit = m.branch(NULL)?;
    m.model_field("moduleAware", "Z")?;
    let no_modules = m.branch(FALSE)?;
    m.model_field("modules", MAP)?;
    m.load(1)?;
    m.interface(MAP, "get", &[OBJ], OBJ)?;
    m.cast(MODULE)?;
    m.store(3, MODULE)?;
    m.load(3)?;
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
    m.load(3)?;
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
    m.store(3, MODULE)?;
    let known = m.branch(0xa7)?;
    m.join(&[infer])?;
    m.get("model", MODEL)?;
    m.get("model", MODEL)?;
    m.load(2)?;
    m.call(MODEL, "getPackageElement", &[SEQ], PACKAGE)?;
    m.call(MODEL, "getModuleOf", &[ELEMENT], MODULE)?;
    m.store(3, MODULE)?;
    m.model_field("sourceModules", SET)?;
    m.load(3)?;
    m.interface(SET, "contains", &[OBJ], "Z")?;
    let valid = m.branch(TRUE)?;
    m.error(FILER_ERROR, "Cannot determine target module.")?;
    m.join(&[known, valid])?;
    m.load(3)?;
    m.interface(MODULE, "getQualifiedName", &[], NAME)?;
    m.text()?;
    m.append("/")?;
    m.ret(STR)
}

fn path(m: &mut Method, i: u16) -> Result<()> {
    for n in 0..=3 {
        m.load(n)?;
    }
    m.call(ENV, "resource", &[LOCATION, SEQ, SEQ], STR)?;
    m.store(i, STR)
}
fn resource(m: &mut Method) -> Result<()> {
    split(m, 2, 4, 5)?;
    m.load(4)?;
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
    m.load(5)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let empty = m.branch(TRUE)?;
    m.load(5)?;
    m.static_call(VERSION, "isName", &[SEQ], "Z")?;
    let valid = m.branch(TRUE)?;
    failure(m, "Illegal name ", 5)?;
    m.join(&[empty, valid])?;
    m.load(3)?;
    m.text()?;
    m.store(6, STR)?;
    index(m, 6, '\\')?;
    let safe = m.branch(0x9b)?;
    m.fail(INVALID, 6)?;
    m.join(&[safe])?;
    m.load(6)?;
    m.literal("/")?;
    m.integer(-1)?;
    m.call(STR, "split", &[STR, "I"], STRINGS)?;
    m.static_call("java/util/Arrays", "asList", &["[Ljava/lang/Object;"], LIST)?;
    m.for_each(7, |m| {
        m.next(7)?;
        m.cast(STR)?;
        m.load(6)?;
        m.static_call(ENV, "checkSegment", &[STR, STR], "V")
    })?;
    m.literal("/classpath/")?;
    m.store(8, STR)?;
    let mut ready = vec![];
    for (name, dir) in [
        ("CLASS_OUTPUT", "/classes/"),
        ("SOURCE_OUTPUT", "/generated/"),
    ] {
        m.load(1)?;
        m.constant(STANDARD, name)?;
        let next = m.branch(DIFFERENT)?;
        m.literal(dir)?;
        m.load(0)?;
        m.load(4)?;
        m.load(5)?;
        m.call(ENV, "outputPrefix", &[STR, STR], STR)?;
        m.concat()?;
        m.store(8, STR)?;
        ready.push(m.branch(0xa7)?);
        m.join(&[next])?;
    }
    for name in ["CLASS_PATH", "SOURCE_PATH"] {
        m.load(1)?;
        m.constant(STANDARD, name)?;
        ready.push(m.branch(EQUAL)?);
    }
    m.load(1)?;
    m.static_call(ENV, "moduleInput", &[LOCATION], "Z")?;
    let module = m.branch(TRUE)?;
    m.new_object(NOT_FOUND)?;
    m.load(1)?;
    m.interface(LOCATION, "getName", &[], STR)?;
    m.append("/")?;
    m.load(6)?;
    m.concat()?;
    m.throw_message(NOT_FOUND)?;
    m.join(&[module])?;
    m.load(4)?;
    let missing = m.branch(NULL)?;
    m.load(4)?;
    m.static_call(VERSION, "isName", &[SEQ], "Z")?;
    ready.push(m.branch(TRUE)?);
    m.join(&[missing])?;
    m.fail(FILER_ERROR, 5)?;
    m.join(&ready)?;
    m.load(5)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let named = m.branch(FALSE)?;
    let mut reserved = vec![];
    for (name, op) in [
        (".unjw-input", "startsWith"),
        (".unjw-round", "equals"),
        (".unjw-sources", "equals"),
    ] {
        m.load(6)?;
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
    m.fail(FILER_ERROR, 6)?;
    m.join(&[named])?;
    m.load(8)?;
    folder(m, 5)?;
    m.concat()?;
    m.append("/")?;
    m.store(8, STR)?;
    m.join(&[root])?;
    m.load(8)?;
    m.load(6)?;
    m.concat()?;
    m.ret(STR)
}
fn get_resource(m: &mut Method) -> Result<()> {
    path(m, 4)?;
    m.load(1)?;
    m.constant(STANDARD, "SOURCE_PATH")?;
    let other = m.branch(DIFFERENT)?;
    m.model_field("inputs", INPUTS)?;
    m.literal("source/")?;
    m.load(4)?;
    m.constant(FILE_KIND, OTHER)?;
    m.call(INPUTS, "find", &[STR, STR, FILE_KIND], JAVA)?;
    m.store(5, JAVA)?;
    m.load(5)?;
    let found = m.branch(NONNULL)?;
    m.fail(NOT_FOUND, 4)?;
    m.join(&[found])?;
    m.load(5)?;
    m.ret(JAVA)?;
    m.end_scope(5);
    m.join(&[other])?;
    m.load(1)?;
    m.constant(STANDARD, "CLASS_PATH")?;
    let other = m.branch(DIFFERENT)?;
    m.model_field("inputs", INPUTS)?;
    m.literal("")?;
    m.load(4)?;
    m.constant(FILE_KIND, OTHER)?;
    m.call(INPUTS, "lookup", &[STR, STR, FILE_KIND], JAVA)?;
    m.ret(JAVA)?;
    m.join(&[other])?;
    m.load(1)?;
    m.static_call(ENV, "moduleInput", &[LOCATION], "Z")?;
    let input = m.branch(TRUE)?;
    m.get("created", SET)?;
    m.load(4)?;
    m.interface(SET, "contains", &[OBJ], "Z")?;
    let readable = m.branch(FALSE)?;
    m.fail(FILER_ERROR, 4)?;
    m.join(&[readable])?;
    m.new_object(FILE)?;
    m.load(4)?;
    m.init(FILE, &[STR])?;
    m.call(FILE, "isFile", &[], "Z")?;
    let exists = m.branch(TRUE)?;
    m.fail(NOT_FOUND, 4)?;
    m.join(&[exists])?;
    file(m, 4, false)?;
    m.join(&[input])?;
    split(m, 2, 5, 6)?;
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
        m.load(4)?;
        m.constant(FILE_KIND, OTHER)?;
        m.call(INPUTS, "lookup", &[STR, STR, FILE_KIND], JAVA)?;
        m.ret(JAVA)?;
        m.join(&[next])?;
    }
    let module = "UnjwModule";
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
    m.join(&[platform])?;
    m.load(4)?;
    m.substring("/classpath/".len())?;
    m.store(6, STR)?;
    m.load(6)?;
    m.literal(".class")?;
    m.call(STR, "endsWith", &[STR], "Z")?;
    let binary = m.branch(TRUE)?;
    m.fail(NOT_FOUND, 6)?;
    m.join(&[binary])?;
    m.get("model", MODEL)?;
    m.load(7)?;
    m.load(6)?;
    m.integer(0)?;
    m.load(6)?;
    m.call(STR, "length", &[], "I")?;
    m.integer(6)?;
    m.op(0x64, 2, 1)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.literal("/")?;
    m.literal(".")?;
    m.call(STR, "replace", &[SEQ, SEQ], STR)?;
    m.call(MODEL, "platformFile", &[module, STR], JAVA)?;
    m.store(8, JAVA)?;
    m.load(8)?;
    let found = m.branch(NONNULL)?;
    m.fail(NOT_FOUND, 6)?;
    m.join(&[found])?;
    m.get("releaseView", "Z")?;
    let runtime = m.branch(FALSE)?;
    m.fail("java/nio/file/NoSuchFileException", 6)?;
    m.join(&[runtime])?;
    m.load(8)?;
    m.ret(JAVA)
}
