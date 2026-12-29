//! Language model values exposed to processors.
use super::files::{FILE, FILE_KIND};
use super::*;
pub(super) const TEXT: &str = "UnjwName";
pub(super) const SOURCE: &str = "UnjwSourceFile";
pub(super) const DEFERRED: &str = "UnjwDeferredAnnotation";

pub(super) fn name() -> Result<Vec<u8>> {
    let mut b = Binding::new(TEXT, OBJ);
    b.implement(NAME);
    b.field(0, "s", STR);
    b.method(PUBLIC, "<init>", &[STR], "V", |m| {
        m.load(0)?;
        m.init(OBJ, &[])?;
        m.load(0)?;
        m.load(1)?;
        m.put("s", STR)?;
        m.ret("V")
    })?;
    for method in ["length", "hashCode"] {
        b.method(PUBLIC, method, &[], "I", |m| {
            m.get("s", STR)?;
            m.call(STR, method, &[], "I")?;
            m.ret("I")
        })?;
    }
    b.method(PUBLIC, "toString", &[], STR, |m| {
        m.get("s", STR)?;
        m.ret(STR)
    })?;
    b.method(PUBLIC, "charAt", &["I"], "C", |m| {
        m.get("s", STR)?;
        m.load(1)?;
        m.call(STR, "charAt", &["I"], "C")?;
        m.ret("C")
    })?;
    b.method(PUBLIC, "subSequence", &["I", "I"], SEQ, |m| {
        m.get("s", STR)?;
        m.load(1)?;
        m.load(2)?;
        m.call(STR, "substring", &["I", "I"], STR)?;
        m.ret(SEQ)
    })?;
    for (method, arg) in [("equals", OBJ), ("contentEquals", SEQ)] {
        b.method(PUBLIC, method, &[arg], "Z", |m| {
            if arg == OBJ {
                m.load(1)?;
                m.instance(TEXT)?;
                let same = m.branch(TRUE)?;
                m.integer(0)?;
                m.ret("Z")?;
                m.join(&[same])?;
            }
            m.get("s", STR)?;
            m.load(1)?;
            m.text()?;
            m.call(STR, "equals", &[OBJ], "Z")?;
            m.ret("Z")
        })?;
    }
    b.finish(25)
}

pub(super) fn source() -> Result<Vec<u8>> {
    const SIMPLE: &str = "javax/tools/SimpleJavaFileObject";
    const READER: &str = "java/io/StringReader";
    const BYTES: &str = "java/io/ByteArrayInputStream";
    let mut b = Binding::new(SOURCE, SIMPLE);
    let fields = [("path", STR), ("contents", STR), ("implicit", "Z")];
    for (field, ty) in fields {
        b.field(0, field, ty);
    }
    b.method(PUBLIC, "<init>", &[STR, STR, "Z"], "V", |m| {
        m.load(0)?;
        m.new_object(FILE)?;
        m.load(1)?;
        m.init(FILE, &[STR])?;
        m.call(FILE, "toURI", &[], "java/net/URI")?;
        m.constant(FILE_KIND, "SOURCE")?;
        m.init(SIMPLE, &["java/net/URI", FILE_KIND])?;
        for (i, (field, ty)) in fields.into_iter().enumerate() {
            m.load(0)?;
            m.load(1 + i as u16)?;
            m.put(field, ty)?;
        }
        m.ret("V")
    })?;
    b.method(PUBLIC, "getName", &[], STR, |m| {
        m.get("path", STR)?;
        m.ret(STR)
    })?;
    b.method(PUBLIC, "getCharContent", &["Z"], SEQ, |m| {
        m.get("contents", STR)?;
        m.ret(SEQ)
    })?;
    b.method(PUBLIC, "openReader", &["Z"], "java/io/Reader", |m| {
        m.new_object(READER)?;
        m.get("contents", STR)?;
        m.init(READER, &[STR])?;
        m.ret(READER)
    })?;
    b.method(PUBLIC, "openInputStream", &[], "java/io/InputStream", |m| {
        m.new_object(BYTES)?;
        m.get("contents", STR)?;
        files::utf8(m)?;
        m.call(STR, "getBytes", &["java/nio/charset/Charset"], "[B")?;
        m.init(BYTES, &["[B"])?;
        m.ret(BYTES)
    })?;
    b.finish(25)
}

pub(super) fn deferred() -> Result<Vec<u8>> {
    let mut b = Binding::new(DEFERRED, OBJ);
    let fields = [
        ("node", NODE),
        ("target", ANNOTATED),
        ("parts", STRINGS),
        ("use", USE),
    ];
    for (field, ty) in fields {
        b.field(0, field, ty);
    }
    b.method(PUBLIC, "<init>", &fields.map(|(_, t)| t), "V", |m| {
        m.load(0)?;
        m.init(OBJ, &[])?;
        for (i, (field, ty)) in fields.into_iter().enumerate() {
            m.load(0)?;
            m.load(1 + i as u16)?;
            m.put(field, ty)?;
        }
        m.ret("V")
    })?;
    b.finish(25)
}

// Keep declaration identity across rounds. Only the roots and annotation
// index describe the current round. Error symbols have a separate namespace.
pub(super) fn base() -> Result<Binding> {
    const HASH: &str = "java/util/HashMap";
    const LINKED: &str = "java/util/LinkedHashMap";
    const ORDERED: &str = "java/util/LinkedHashSet";
    const MOD: &str = "UnjwModule";
    const TYPE_ELEMENT: &str = "javax/lang/model/element/TypeElement";
    let mut b = Binding::new(MODEL, OBJ);
    b.implement("javax/lang/model/util/Elements");
    b.implement("javax/lang/model/util/Types");
    let tables = [
        ("owners", MAP, HASH, format!("L{STR};L{MOD};")),
        ("ambiguous", SET, "java/util/HashSet", format!("L{STR};")),
        ("sourceModules", SET, ORDERED, format!("L{MOD};")),
        ("resolvedModules", SET, ORDERED, format!("L{MOD};")),
        (
            "inherited",
            SET,
            "java/util/HashSet",
            format!("L{TYPE_ELEMENT};"),
        ),
        ("modules", MAP, LINKED, format!("L{STR};L{MOD};")),
        ("deferred", LIST, ARRAY_LIST, format!("L{DEFERRED};")),
        (
            "pendingAnnotations",
            MAP,
            LINKED,
            format!("L{NODE};L{LIST}<L{ANNOTATION_MIRROR};>;"),
        ),
        (
            "errors",
            MAP,
            HASH,
            format!("L{MOD};L{MAP}<L{STR};L{DECL};>;"),
        ),
        (
            "unresolvedSignatures",
            MAP,
            LINKED,
            format!("L{STR};L{LIST}<L{STR};>;"),
        ),
    ];
    for (name, ty, _, args) in &tables {
        b.generic_field(name, ty, args);
    }
    for (name, ty) in [
        ("round", ROUND_ENV),
        ("multiModule", "Z"),
        ("moduleAware", "Z"),
        ("current", MOD),
        ("nextCapture", "I"),
        ("platformFiles", "javax/tools/JavaFileManager"),
        ("inputs", files::INPUTS),
    ] {
        b.field(0, name, ty);
    }
    b.method(0, "<init>", &[], "V", |m| {
        m.load(0)?;
        m.init(OBJ, &[])?;
        for (name, ty, implementation, _) in tables {
            m.initialize(name, ty, implementation)?;
        }
        m.initialize("inputs", files::INPUTS, files::INPUTS)?;
        m.ret("V")
    })?;
    b.method(0, "beginRound", &["Z", "Z"], "V", |m| {
        m.load(0)?;
        m.new_object(ROUND_ENV)?;
        m.load_all(&[0, 1, 2])?;
        m.init(ROUND_ENV, &[MODEL, "Z", "Z"])?;
        m.put("round", ROUND_ENV)?;
        m.ret("V")
    })?;
    b.method(STATIC, "decode", &[STR], STR, |m| {
        m.load(0)?;
        for (from, to) in [
            ("%09", "\t"),
            ("%0D", "\r"),
            ("%0C", "\u{c}"),
            ("%0A", "\n"),
            ("%3B", ";"),
            ("%7C", "|"),
            ("%25", "%"),
        ] {
            m.literal(from)?;
            m.literal(to)?;
            m.call(STR, "replace", &[SEQ, SEQ], STR)?;
        }
        m.ret(STR)
    })?;
    b.method(STATIC, "container", &[DECL], STR, container)?;
    b.method(
        PUBLIC,
        "getElementValuesWithDefaults",
        &[ANNOTATION_MIRROR],
        MAP,
        defaults,
    )?;
    b.return_signature(
        MAP,
        "+Ljavax/lang/model/element/ExecutableElement;+Ljavax/lang/model/element/AnnotationValue;",
    );
    Ok(b)
}
fn container(m: &mut Method) -> Result<()> {
    const DECLARED: &str = "javax/lang/model/type/DeclaredType";
    m.null()?;
    m.store(1, ANNOTATION_MIRROR)?;
    m.null()?;
    m.store(2, "java/util/Iterator")?;
    m.load(0)?;
    m.read_from(ANNOTATED, "annotations", LIST)?;
    m.for_each(3, |m| {
        m.next(3)?;
        m.cast(ANNOTATION_MIRROR)?;
        m.store(1, ANNOTATION_MIRROR)?;
        m.load(1)?;
        m.interface(ANNOTATION_MIRROR, "getAnnotationType", &[], DECLARED)?;
        m.text()?;
        m.equals("java.lang.annotation.Repeatable")?;
        let other = m.branch(FALSE)?;
        m.load(1)?;
        m.interface(ANNOTATION_MIRROR, "getElementValues", &[], MAP)?;
        m.interface(MAP, "values", &[], "java/util/Collection")?;
        m.interface("java/lang/Iterable", "iterator", &[], "java/util/Iterator")?;
        m.store(2, "java/util/Iterator")?;
        m.load(2)?;
        m.interface("java/util/Iterator", "hasNext", &[], "Z")?;
        let empty = m.branch(FALSE)?;
        let value = "javax/lang/model/element/AnnotationValue";
        m.next(2)?;
        m.cast(value)?;
        m.interface(value, "getValue", &[], OBJ)?;
        m.text()?;
        m.ret(STR)?;
        m.join(&[other, empty])
    })?;
    m.null()?;
    m.ret(STR)
}
fn defaults(m: &mut Method) -> Result<()> {
    const EXEC: &str = "javax/lang/model/element/ExecutableElement";
    const DECLARED: &str = "javax/lang/model/type/DeclaredType";
    const AV: &str = "javax/lang/model/element/AnnotationValue";
    const LINKED: &str = "java/util/LinkedHashMap";
    m.new_object(LINKED)?;
    m.load(1)?;
    m.interface(ANNOTATION_MIRROR, "getElementValues", &[], MAP)?;
    m.init(LINKED, &[MAP])?;
    m.store(2, MAP)?;
    m.null()?;
    m.store(3, OBJ)?;
    m.null()?;
    m.store(4, AV)?;
    m.load(1)?;
    m.interface(ANNOTATION_MIRROR, "getAnnotationType", &[], DECLARED)?;
    m.interface(DECLARED, "asElement", &[], ELEMENT)?;
    m.interface(ELEMENT, "getEnclosedElements", &[], LIST)?;
    m.for_each(5, |m| {
        m.next(5)?;
        m.store(3, OBJ)?;
        m.load(3)?;
        m.instance(EXEC)?;
        let skip = m.branch(FALSE)?;
        m.load(2)?;
        m.load(3)?;
        m.interface(MAP, "containsKey", &[OBJ], "Z")?;
        let explicit = m.branch(TRUE)?;
        m.load(3)?;
        m.cast(EXEC)?;
        m.interface(EXEC, "getDefaultValue", &[], AV)?;
        m.store(4, AV)?;
        m.load(4)?;
        let absent = m.branch(NULL)?;
        m.load(2)?;
        m.load(3)?;
        m.load(4)?;
        m.interface(MAP, "put", &[OBJ, OBJ], OBJ)?;
        m.pop()?;
        m.join(&[skip, explicit, absent])
    })?;
    m.load(2)?;
    m.static_call(COLLECTIONS, "unmodifiableMap", &[MAP], MAP)?;
    m.ret(MAP)
}
