//! Each processing round owns its indices. A processor may retain a previous
//! RoundEnvironment or its root set while a later round is running.
use super::*;
const TYPE_ELEMENT: &str = "javax/lang/model/element/TypeElement";
const CLASS: &str = "java/lang/Class";
const MODULE: &str = "javax/lang/model/element/ModuleElement";

pub(super) fn emit() -> Result<Vec<u8>> {
    const ELEMENT_KIND: &str = "javax/lang/model/element/ElementKind";
    const TYPE_ARRAY: &str = "[Ljavax/lang/model/element/TypeElement;";
    const HASH: &str = "java/util/HashSet";
    const ORDERED: &str = "java/util/LinkedHashSet";
    let mut b = Binding::new(ROUND_ENV, OBJ);
    b.implement(ROUND);
    let state = [("model", MODEL), ("over", "Z"), ("previousError", "Z")];
    for (field, ty) in state {
        b.field(crate::java::classfile::FINAL, field, ty);
    }
    let tables = [
        ("roots", SET, ORDERED, format!("L{ELEMENT};")),
        (
            "annotated",
            MAP,
            "java/util/LinkedHashMap",
            format!("L{TYPE_ELEMENT};L{SET}<L{ELEMENT};>;"),
        ),
        ("annotatedElements", SET, ORDERED, format!("L{ELEMENT};")),
    ];
    for (field, ty, _, signature) in &tables {
        b.generic_field(field, ty, signature);
    }
    b.method(0, "<init>", &[MODEL, "Z", "Z"], "V", |m| {
        m.load(0)?;
        m.init(OBJ, &[])?;
        for (i, (field, ty)) in state.into_iter().enumerate() {
            m.load(0)?;
            m.load(i as u16 + 1)?;
            m.put(field, ty)?;
        }
        for (field, ty, implementation, _) in tables {
            m.initialize(field, ty, implementation)?;
        }
        m.ret("V")
    })?;
    for (name, field) in [("processingOver", "over"), ("errorRaised", "previousError")] {
        b.method(PUBLIC, name, &[], "Z", |m| {
            m.get(field, "Z")?;
            m.ret("Z")
        })?;
    }
    b.method(PUBLIC, "toString", &[], STR, |m| {
        m.literal("[errorRaised=")?;
        m.get("previousError", "Z")?;
        m.static_call(STR, "valueOf", &["Z"], STR)?;
        m.concat()?;
        m.append(", rootElements=")?;
        m.get("roots", SET)?;
        m.text()?;
        m.concat()?;
        m.append(", processingOver=")?;
        m.get("over", "Z")?;
        m.static_call(STR, "valueOf", &["Z"], STR)?;
        m.concat()?;
        m.append("]")?;
        m.ret(STR)
    })?;
    b.method(PUBLIC, "getRootElements", &[], SET, |m| {
        m.get("roots", SET)?;
        m.static_call(COLLECTIONS, "unmodifiableSet", &[SET], SET)?;
        m.ret(SET)
    })?;
    b.method(STATIC, "annotationName", &[CLASS], STR, |m| {
        m.load(0)?;
        m.call(CLASS, "isAnnotation", &[], "Z")?;
        let valid = m.branch(TRUE)?;
        invalid(m, 0, NOT_ANNOTATION)?;
        m.join(&[valid])?;
        m.load(0)?;
        m.call(CLASS, "getCanonicalName", &[], STR)?;
        m.ret(STR)
    })?;
    b.method(
        0,
        "annotationType",
        &[CLASS, STR],
        TYPE_ELEMENT,
        annotation_type,
    )?;
    b.method(PUBLIC, "getElementsAnnotatedWith", &[CLASS], SET, |m| {
        m.load(1)?;
        m.static_call(ROUND_ENV, "annotationName", &[CLASS], STR)?;
        m.store(2, STR)?;
        m.empty_local(3, TYPE_ELEMENT)?;
        m.load(2)?;
        let anonymous = m.branch(NULL)?;
        m.load_all(&[0, 1, 2])?;
        m.call(ROUND_ENV, "annotationType", &[CLASS, STR], TYPE_ELEMENT)?;
        m.store(3, TYPE_ELEMENT)?;
        m.load(3)?;
        let found = m.branch(NONNULL)?;
        m.join(&[anonymous])?;
        m.static_call(COLLECTIONS, "emptySet", &[], SET)?;
        m.ret(SET)?;
        m.join(&[found])?;
        m.load_all(&[0, 3])?;
        m.call(ROUND_ENV, "getElementsAnnotatedWith", &[TYPE_ELEMENT], SET)?;
        m.ret(SET)
    })?;
    b.method(
        PUBLIC,
        "getElementsAnnotatedWith",
        &[TYPE_ELEMENT],
        SET,
        |m| {
            m.load(1)?;
            m.interface(TYPE_ELEMENT, "getKind", &[], ELEMENT_KIND)?;
            m.constant(ELEMENT_KIND, "ANNOTATION_TYPE")?;
            let valid = m.branch(EQUAL)?;
            invalid(m, 1, NOT_ANNOTATION)?;
            m.join(&[valid])?;
            m.get("annotated", MAP)?;
            m.map_get(1, SET)?;
            m.store(2, SET)?;
            m.load(2)?;
            let found = m.branch(NONNULL)?;
            m.static_call(COLLECTIONS, "emptySet", &[], SET)?;
            m.ret(SET)?;
            m.join(&[found])?;
            m.load(2)?;
            m.static_call(COLLECTIONS, "unmodifiableSet", &[SET], SET)?;
            m.ret(SET)
        },
    )?;
    // Collect matching declarations, then visit them in source traversal
    // order regardless of the order of the requested annotations.
    b.method(PUBLIC, "getElementsAnnotatedWithAny", &[SET], SET, |m| {
        // Resolve all classes first. An unresolved name has different semantics
        // in the single-class overload and in the TypeElement varargs lookup.
        m.create(ARRAY_LIST)?;
        m.store(2, LIST)?;
        m.empty_local(3, CLASS)?;
        m.empty_local(4, STR)?;
        m.load(1)?;
        m.for_each(5, |m| {
            m.next(5)?;
            m.cast(CLASS)?;
            m.store(3, CLASS)?;
            m.load(3)?;
            m.static_call(ROUND_ENV, "annotationName", &[CLASS], STR)?;
            m.store(4, STR)?;
            m.load(4)?;
            let anonymous = m.branch(NULL)?;
            m.load_all(&[2, 0, 3, 4])?;
            m.call(ROUND_ENV, "annotationType", &[CLASS, STR], TYPE_ELEMENT)?;
            m.change(LIST, "add")?;
            m.join(&[anonymous])
        })?;
        const OBJECTS: &str = "[Ljava/lang/Object;";
        m.load_all(&[0, 2])?;
        m.integer(0)?;
        m.new_array(TYPE_ELEMENT)?;
        m.interface(LIST, "toArray", &[OBJECTS], OBJECTS)?;
        m.cast(TYPE_ARRAY)?;
        m.call(ROUND_ENV, "getElementsAnnotatedWithAny", &[TYPE_ARRAY], SET)?;
        m.ret(SET)
    })?;
    b.method(
        PUBLIC | crate::java::classfile::VARARGS,
        "getElementsAnnotatedWithAny",
        &[TYPE_ARRAY],
        SET,
        |m| {
            for (i, class) in [(2, HASH), (3, ORDERED)] {
                m.new_object(class)?;
                m.call(class, "<init>", &[], "V")?;
                m.store(i, SET)?;
            }
            m.load(1)?;
            m.static_call(
                "java/util/Arrays",
                "asList",
                &["[Ljava/lang/Object;"],
                "java/util/List",
            )?;
            m.for_each(4, |m| {
                m.load(2)?;
                m.load(0)?;
                m.next(4)?;
                m.cast(TYPE_ELEMENT)?;
                m.call(ROUND_ENV, "getElementsAnnotatedWith", &[TYPE_ELEMENT], SET)?;
                m.interface(SET, "addAll", &["java/util/Collection"], "Z")?;
                m.op(0x57, 1, 0)
            })?;
            m.get("annotatedElements", SET)?;
            m.op(0x01, 0, 1)?;
            m.store(5, OBJ)?;
            m.for_each(4, |m| {
                m.next(4)?;
                m.store(5, OBJ)?;
                m.load(2)?;
                m.load(5)?;
                m.interface(SET, "contains", &[OBJ], "Z")?;
                let skip = m.branch(0x99)?;
                m.load(3)?;
                m.load(5)?;
                m.interface(SET, "add", &[OBJ], "Z")?;
                m.op(0x57, 1, 0)?;
                m.join(&[skip])
            })?;
            m.load(3)?;
            m.static_call(COLLECTIONS, "unmodifiableSet", &[SET], SET)?;
            m.ret(SET)
        },
    )?;
    b.finish(25)
}

const NOT_ANNOTATION: &str = "The argument does not represent an annotation type: ";

// A processor can load an annotation from a different module than the
// compilation unit. Prefer a unique canonical name before consulting the
// runtime module, including the unnamed module of a processor-path JAR.
fn annotation_type(m: &mut Method) -> Result<()> {
    m.get("model", MODEL)?;
    m.load(2)?;
    m.call(MODEL, "getTypeElement", &[SEQ], TYPE_ELEMENT)?;
    m.store(3, TYPE_ELEMENT)?;
    m.load(3)?;
    let resolved = m.branch(NONNULL)?;
    m.model_field("moduleAware", "Z")?;
    let modular = m.branch(TRUE)?;
    m.join(&[resolved])?;
    m.load(3)?;
    m.ret(TYPE_ELEMENT)?;
    m.join(&[modular])?;
    m.load(1)?;
    m.call(CLASS, "getModule", &[], "java/lang/Module")?;
    m.call("java/lang/Module", "getName", &[], STR)?;
    m.store(4, STR)?;
    m.load(4)?;
    let named_module = m.branch(NONNULL)?;
    m.literal("")?;
    m.store(4, STR)?;
    m.join(&[named_module])?;
    m.get("model", MODEL)?;
    m.get("model", MODEL)?;
    m.load(4)?;
    m.call(MODEL, "getModuleElement", &[SEQ], MODULE)?;
    m.load(2)?;
    m.call(MODEL, "getTypeElement", &[MODULE, SEQ], TYPE_ELEMENT)?;
    m.ret(TYPE_ELEMENT)
}
