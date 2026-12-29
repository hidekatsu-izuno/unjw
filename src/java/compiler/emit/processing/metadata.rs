//! Elements metadata and file provenance. Platform classes are supplied by
//! the built-in file manager. Patched modules take precedence over it.
use super::files::{FILE_KIND, INPUTS, JAVA, NOT_FOUND};
use super::*;
const MOD: &str = "UnjwModule";
const MODULE: &str = "javax/lang/model/element/ModuleElement";
const PACKAGE: &str = "javax/lang/model/element/PackageElement";
const TYPE_ELEMENT: &str = "javax/lang/model/element/TypeElement";
const MANAGER: &str = "javax/tools/JavaFileManager";
const LOCATION: &str = "javax/tools/JavaFileManager$Location";
const ORIGIN: &str = "javax/lang/model/util/Elements$Origin";
const DOC: &str = "javax/lang/model/util/Elements$DocCommentKind";

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(0, "platformFile", &[MOD, STR], JAVA, platform)?;
    b.method(PUBLIC, "getFileObjectOf", &[ELEMENT], JAVA, file)?;
    b.method(0, "binaryFile", &[NODE, MOD, STR], JAVA, binary)?;
    b.method(PUBLIC, "getBinaryName", &[TYPE_ELEMENT], NAME, binary_name)?;
    b.method(PUBLIC, "getPackageOf", &[ELEMENT], PACKAGE, |m| {
        let start = m.loop_start()?;
        m.load(1)?;
        let absent = m.branch(NULL)?;
        m.load(1)?;
        m.instance(PACKAGE)?;
        let found = m.branch(TRUE)?;
        m.load(1)?;
        m.interface(ELEMENT, "getEnclosingElement", &[], ELEMENT)?;
        m.store(1, ELEMENT)?;
        m.repeat(start)?;
        m.join(&[absent, found])?;
        m.load(1)?;
        m.cast(PACKAGE)?;
        m.ret(PACKAGE)
    })?;
    b.method(
        PUBLIC,
        "getEnumConstantBody",
        &["javax/lang/model/element/VariableElement"],
        TYPE_ELEMENT,
        |m| {
            let kind = "javax/lang/model/element/ElementKind";
            m.load(1)?;
            m.interface(ELEMENT, "getKind", &[], kind)?;
            m.constant(kind, "ENUM_CONSTANT")?;
            let valid = m.branch(EQUAL)?;
            m.null()?;
            m.ret(TYPE_ELEMENT)?;
            m.join(&[valid])?;
            m.load(1)?;
            m.cast("UnjwVariable")?;
            m.read_from("UnjwVariable", "body", DECL)?;
            m.ret(TYPE_ELEMENT)
        },
    )?;
    for (args, ty) in [
        (&[ELEMENT][..], NODE),
        (
            &[MODULE, "javax/lang/model/element/ModuleElement$Directive"][..],
            "UnjwRequires",
        ),
        (
            &["javax/lang/model/AnnotatedConstruct", ANNOTATION_MIRROR][..],
            USE,
        ),
    ] {
        b.method(PUBLIC, "getOrigin", args, ORIGIN, |m| {
            let i = args.len() as u16;
            let mut explicit = vec![];
            if ty != NODE {
                m.load(i)?;
                m.instance(ty)?;
                explicit.push(m.branch(FALSE)?);
            }
            m.load(i)?;
            m.cast(ty)?;
            m.read_from(ty, "mandated", "Z")?;
            explicit.push(m.branch(FALSE)?);
            m.constant(ORIGIN, "MANDATED")?;
            m.ret(ORIGIN)?;
            m.join(&explicit)?;
            m.constant(ORIGIN, "EXPLICIT")?;
            m.ret(ORIGIN)
        })?;
    }
    b.method(PUBLIC, "getDocComment", &[ELEMENT], STR, |m| {
        m.load(1)?;
        m.cast(NODE)?;
        m.read_from(NODE, "doc", STR)?;
        m.ret(STR)
    })?;
    b.method(PUBLIC, "getDocCommentKind", &[ELEMENT], DOC, |m| {
        m.load(1)?;
        m.cast(NODE)?;
        m.read_from(NODE, "doc", STR)?;
        let present = m.branch(NONNULL)?;
        m.null()?;
        m.ret(DOC)?;
        m.join(&[present])?;
        m.load(1)?;
        m.cast(NODE)?;
        m.read_from(NODE, "markdown", "Z")?;
        let normal = m.branch(FALSE)?;
        m.constant(DOC, "END_OF_LINE")?;
        m.ret(DOC)?;
        m.join(&[normal])?;
        m.constant(DOC, "TRADITIONAL")?;
        m.ret(DOC)
    })?;
    b.method(PUBLIC, "isDeprecated", &[ELEMENT], "Z", deprecated)
}
fn platform(m: &mut Method) -> Result<()> {
    let compiler = "javax/tools/JavaCompiler";
    m.get("platformFiles", MANAGER)?;
    let ready = m.branch(NONNULL)?;
    m.load(0)?;
    m.static_call(
        "javax/tools/ToolProvider",
        "getSystemJavaCompiler",
        &[],
        compiler,
    )?;
    m.null()?;
    m.null()?;
    m.null()?;
    m.interface(
        compiler,
        "getStandardFileManager",
        &[
            "javax/tools/DiagnosticListener",
            "java/util/Locale",
            "java/nio/charset/Charset",
        ],
        "javax/tools/StandardJavaFileManager",
    )?;
    m.put("platformFiles", MANAGER)?;
    m.join(&[ready])?;
    // PLATFORM_CLASS_PATH has no module qualifier. Search only the
    // built-in system locations, never project or processor dependencies.
    m.load(1)?;
    let qualified = m.branch(NONNULL)?;
    m.empty_local(3, JAVA)?;
    m.get("platformFiles", MANAGER)?;
    m.constant("javax/tools/StandardLocation", "SYSTEM_MODULES")?;
    m.interface(
        MANAGER,
        "listLocationsForModules",
        &[LOCATION],
        "java/lang/Iterable",
    )?;
    m.for_each(4, |m| {
        m.next(4)?;
        m.cast(SET)?;
        m.for_each(5, |m| {
            m.get("platformFiles", MANAGER)?;
            m.next(5)?;
            m.cast(LOCATION)?;
            m.load(2)?;
            platform_class(m)?;
            m.store(3, JAVA)?;
            m.load(3)?;
            let absent = m.branch(NULL)?;
            m.load(3)?;
            m.ret(JAVA)?;
            m.join(&[absent])
        })?;
        m.end_scope(5);
        Ok(())
    })?;
    m.null()?;
    m.ret(JAVA)?;
    m.end_scope(3);
    m.join(&[qualified])?;
    m.get("platformFiles", MANAGER)?;
    m.constant("javax/tools/StandardLocation", "SYSTEM_MODULES")?;
    m.load(1)?;
    m.read_from(NODE, "name", STR)?;
    m.interface(MANAGER, "getLocationForModule", &[LOCATION, STR], LOCATION)?;
    m.store(3, LOCATION)?;
    m.load(3)?;
    let found = m.branch(NONNULL)?;
    m.null()?;
    m.ret(JAVA)?;
    m.join(&[found])?;
    m.get("platformFiles", MANAGER)?;
    m.load_all(&[3, 2])?;
    platform_class(m)?;
    m.ret(JAVA)
}
fn platform_class(m: &mut Method) -> Result<()> {
    m.constant(FILE_KIND, "CLASS")?;
    m.interface(
        MANAGER,
        "getJavaFileForInput",
        &[LOCATION, STR, FILE_KIND],
        JAVA,
    )
}
fn file(m: &mut Method) -> Result<()> {
    m.empty_local(2, NODE)?;
    m.empty_local(3, STR)?;
    let start = m.loop_start()?;
    m.load(1)?;
    m.instance(NODE)?;
    let absent = m.branch(FALSE)?;
    m.load(1)?;
    m.cast(NODE)?;
    m.store(2, NODE)?;
    m.load(2)?;
    m.read_from(NODE, "source", JAVA)?;
    let cached = m.branch(NONNULL)?;
    m.load(2)?;
    m.instance(MOD)?;
    let ty = m.branch(FALSE)?;
    m.literal("module-info")?;
    m.store(3, STR)?;
    let named = m.branch(0xa7)?;
    m.join(&[ty])?;
    m.load(2)?;
    m.instance(DECL)?;
    let enclosing = m.branch(FALSE)?;
    m.load_all(&[0, 2])?;
    m.cast(DECL)?;
    m.call(MODEL, "getBinaryName", &[TYPE_ELEMENT], NAME)?;
    m.text()?;
    m.store(3, STR)?;
    m.join(&[named])?;
    let begin = m.position();
    m.load_all(&[2, 0, 2, 0, 2])?;
    m.call(MODEL, "getModuleOf", &[ELEMENT], MODULE)?;
    m.cast(MOD)?;
    m.load(3)?;
    m.call(MODEL, "binaryFile", &[NODE, MOD, STR], JAVA)?;
    m.put_on(NODE, "source", JAVA)?;
    let end = m.position();
    m.join(&[cached])?;
    m.load(2)?;
    m.read_from(NODE, "source", JAVA)?;
    m.ret(JAVA)?;
    m.join(&[enclosing])?;
    m.load(2)?;
    m.read_from(NODE, "owner", NODE)?;
    m.store(1, ELEMENT)?;
    m.repeat(start)?;
    m.join(&[absent])?;
    m.null()?;
    m.ret(JAVA)?;
    m.catch(begin, end, NOT_FOUND)?;
    m.pop()?;
    m.null()?;
    m.ret(JAVA)?;
    let io = "java/io/IOException";
    let unchecked = "java/io/UncheckedIOException";
    m.catch(begin, end, io)?;
    m.store(4, io)?;
    m.new_object(unchecked)?;
    m.load(4)?;
    m.init(unchecked, &[io])?;
    m.op(0xbf, 1, 0)
}
fn binary(m: &mut Method) -> Result<()> {
    m.literal("")?;
    m.store(4, STR)?;
    m.load(2)?;
    let legacy = m.branch(NULL)?;
    m.load(2)?;
    m.read_from(NODE, "name", STR)?;
    m.store(4, STR)?;
    m.join(&[legacy])?;
    m.literal("/classpath/")?;
    m.load(3)?;
    m.literal(".")?;
    m.literal("/")?;
    m.call(STR, "replace", &[SEQ, SEQ], STR)?;
    m.concat()?;
    m.append(".class")?;
    m.store(5, STR)?;
    m.empty_local(6, JAVA)?;
    m.load(4)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let unnamed = m.branch(TRUE)?;
    m.load(1)?;
    m.instance(DECL)?;
    let descriptor = m.branch(FALSE)?;
    m.get("inputs", INPUTS)?;
    m.literal("patch/")?;
    m.load(4)?;
    m.concat()?;
    m.load(5)?;
    m.constant(FILE_KIND, "CLASS")?;
    m.call(INPUTS, "find", &[STR, STR, FILE_KIND], JAVA)?;
    m.store(6, JAVA)?;
    m.load(6)?;
    let found = m.branch(NONNULL)?;
    m.join(&[descriptor])?;
    m.get("inputs", INPUTS)?;
    m.read_from(INPUTS, "modules", LIST)?;
    m.load(4)?;
    m.interface(LIST, "contains", &[OBJ], "Z")?;
    let dependency = m.branch(TRUE)?;
    m.load_all(&[0, 2, 3])?;
    m.call(MODEL, "platformFile", &[MOD, STR], JAVA)?;
    m.ret(JAVA)?;
    m.join(&[unnamed])?;
    m.load(1)?;
    m.instance(DECL)?;
    let missing = m.branch(FALSE)?;
    m.join(&[dependency])?;
    m.get("inputs", INPUTS)?;
    m.load_all(&[4, 5])?;
    m.constant(FILE_KIND, "CLASS")?;
    m.call(INPUTS, "lookup", &[STR, STR, FILE_KIND], JAVA)?;
    m.ret(JAVA)?;
    m.join(&[found, missing])?;
    m.load(6)?;
    m.ret(JAVA)
}
fn binary_name(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.cast(DECL)?;
    m.read_from(DECL, "anonymous", "Z")?;
    let normal = m.branch(FALSE)?;
    m.load_all(&[0, 1])?;
    m.cast(DECL)?;
    m.read_from(NODE, "name", STR)?;
    m.call(MODEL, "getName", &[SEQ], NAME)?;
    m.ret(NAME)?;
    m.join(&[normal])?;
    m.load(1)?;
    m.interface(ELEMENT, "getEnclosingElement", &[], ELEMENT)?;
    m.store(2, ELEMENT)?;
    m.load(2)?;
    m.instance(TYPE_ELEMENT)?;
    let top = m.branch(FALSE)?;
    m.load_all(&[0, 0, 2])?;
    m.cast(TYPE_ELEMENT)?;
    m.call(MODEL, "getBinaryName", &[TYPE_ELEMENT], NAME)?;
    m.text()?;
    m.append("$")?;
    m.load(1)?;
    m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
    m.text()?;
    m.concat()?;
    m.call(MODEL, "getName", &[SEQ], NAME)?;
    m.ret(NAME)?;
    m.join(&[top])?;
    m.load(1)?;
    m.interface(TYPE_ELEMENT, "getQualifiedName", &[], NAME)?;
    m.ret(NAME)
}
fn deprecated(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.cast(NODE)?;
    m.store(2, NODE)?;
    // Binary package-info attributes belong to the class file itself.
    m.load(2)?;
    m.instance("UnjwPackage")?;
    let ordinary = m.branch(FALSE)?;
    m.load(2)?;
    m.read_from(NODE, "source", JAVA)?;
    let source = m.branch(NONNULL)?;
    m.bool_result(false)?;
    m.join(&[ordinary, source])?;
    m.load(2)?;
    m.read_from(NODE, "deprecated", "Z")?;
    let check = m.branch(FALSE)?;
    m.bool_result(true)?;
    m.join(&[check])?;
    m.empty_local(3, STR)?;
    m.empty_local(4, "java/util/Iterator")?;
    m.load(2)?;
    m.read_from(NODE, "doc", STR)?;
    let absent = m.branch(NULL)?;
    m.load(2)?;
    m.read_from(NODE, "doc", STR)?;
    round_input::split(m, "\n")?;
    m.for_each(4, |m| {
        m.next(4)?;
        m.cast(STR)?;
        m.call(STR, "trim", &[], STR)?;
        m.store(3, STR)?;
        m.load(3)?;
        m.literal("@deprecated")?;
        m.call(STR, "startsWith", &[STR], "Z")?;
        let other = m.branch(FALSE)?;
        m.length(3)?;
        m.integer(11)?;
        let exact = m.branch(0x9f)?;
        m.load(3)?;
        m.integer(11)?;
        m.call(STR, "charAt", &["I"], "C")?;
        m.static_call("java/lang/Character", "isWhitespace", &["C"], "Z")?;
        let skip = m.branch(FALSE)?;
        m.join(&[exact])?;
        m.bool_result(true)?;
        m.join(&[other, skip])
    })?;
    m.join(&[absent])?;
    m.load(1)?;
    m.interface(ELEMENT, "getAnnotationMirrors", &[], LIST)?;
    m.for_each(4, |m| {
        m.next(4)?;
        m.cast(ANNOTATION_MIRROR)?;
        m.interface(
            ANNOTATION_MIRROR,
            "getAnnotationType",
            &[],
            "javax/lang/model/type/DeclaredType",
        )?;
        m.text()?;
        m.equals("java.lang.Deprecated")?;
        let next = m.branch(FALSE)?;
        m.bool_result(true)?;
        m.join(&[next])
    })?;
    m.bool_result(false)
}
