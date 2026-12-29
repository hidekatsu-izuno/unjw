//! Annotation lookup on declarations and type uses. A repeatable container
//! and a direct occurrence both stop the search up the superclass chain.
use super::*;
const CLASS: &str = "java/lang/Class";
const ANNOTATION: &str = "java/lang/annotation/Annotation";
const ARRAY: &str = "[Ljava/lang/annotation/Annotation;";
const TYPE_ELEMENT: &str = "javax/lang/model/element/TypeElement";
const VALUE: &str = "javax/lang/model/element/AnnotationValue";
const HASH: &str = "java/util/HashSet";

pub(super) fn annotated() -> Result<Vec<u8>> {
    let mut b = Binding::new(ANNOTATED, OBJ);
    b.implement("javax/lang/model/AnnotatedConstruct");
    b.list_field("annotations", ANNOTATION_MIRROR);
    b.method(0, "<init>", &[], "V", |m| {
        m.load(0)?;
        m.init(OBJ, &[])?;
        m.initialize("annotations", LIST, ARRAY_LIST)?;
        m.ret("V")
    })?;
    b.list_view("getAnnotationMirrors", "annotations", ANNOTATION_MIRROR)?;
    b.method(PUBLIC, "getAnnotation", &[CLASS], ANNOTATION, |m| {
        m.get("annotations", LIST)?;
        m.store(2, LIST)?;
        m.load(0)?;
        m.instance(DECL)?;
        let direct = m.branch(FALSE)?;
        m.load(0)?;
        m.cast(DECL)?;
        m.read_from(NODE, "model", MODEL)?;
        m.load(0)?;
        m.cast(DECL)?;
        m.call(MODEL, "getAllAnnotationMirrors", &[ELEMENT], LIST)?;
        m.store(2, LIST)?;
        m.join(&[direct])?;
        m.null()?;
        m.store(3, USE)?;
        m.load(2)?;
        m.for_each(4, |m| {
            m.next(4)?;
            m.cast(USE)?;
            m.store(3, USE)?;
            m.load(3)?;
            m.read_from(USE, "type", DECL)?;
            m.read_from(NODE, "name", STR)?;
            m.load(1)?;
            m.call(CLASS, "getCanonicalName", &[], STR)?;
            m.call(STR, "equals", &[OBJ], "Z")?;
            let skip = m.branch(FALSE)?;
            m.load(3)?;
            m.load(1)?;
            m.call(USE, "instance", &[CLASS], OBJ)?;
            m.cast(ANNOTATION)?;
            m.ret(ANNOTATION)?;
            m.join(&[skip])
        })?;
        m.null()?;
        m.ret(ANNOTATION)
    })?;
    b.method(STATIC, "collect", &[USE, STR, LIST], "V", collect)?;
    b.method(STATIC, "unpack", &[USE, ELEMENT, LIST], "V", |m| {
        m.load(1)?;
        m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
        m.literal("value")?;
        m.interface(NAME, "contentEquals", &[SEQ], "Z")?;
        let skip = m.branch(FALSE)?;
        m.load(0)?;
        m.read_from(USE, "values", MAP)?;
        m.load(1)?;
        m.interface(MAP, "get", &[OBJ], OBJ)?;
        m.cast(VALUE)?;
        m.interface(VALUE, "getValue", &[], OBJ)?;
        m.cast(LIST)?;
        m.for_each(3, |m| {
            m.load(2)?;
            m.next(3)?;
            m.cast(VALUE)?;
            m.interface(VALUE, "getValue", &[], OBJ)?;
            m.cast(USE)?;
            m.change(LIST, "add")
        })?;
        m.end_scope(3);
        m.ret("V")?;
        m.join(&[skip])?;
        m.ret("V")
    })?;
    b.method(0, "inheritedFrom", &[STR], ANNOTATED, |m| {
        m.load(0)?;
        m.instance(DECL)?;
        let other = m.branch(FALSE)?;
        m.load(0)?;
        m.cast(DECL)?;
        m.read_from(NODE, "model", MODEL)?;
        m.read_from(MODEL, "inherited", SET)?;
        m.load(0)?;
        m.cast(DECL)?;
        m.read_from(NODE, "model", MODEL)?;
        m.load(1)?;
        m.call(MODEL, "getTypeElement", &[SEQ], TYPE_ELEMENT)?;
        m.interface(SET, "contains", &[OBJ], "Z")?;
        let inherited = m.branch(TRUE)?;
        m.join(&[other])?;
        m.null()?;
        m.ret(ANNOTATED)?;
        m.join(&[inherited])?;
        m.load(0)?;
        m.cast(DECL)?;
        m.read_from(NODE, "model", MODEL)?;
        m.load(0)?;
        m.cast(DECL)?;
        m.call(DECL, "getSuperclass", &[], TYPE)?;
        m.call(MODEL, "asElement", &[TYPE], ELEMENT)?;
        m.cast(DECL)?;
        m.ret(ANNOTATED)
    })?;
    b.method(PUBLIC, "getAnnotationsByType", &[CLASS], ARRAY, by_type)?;
    b.finish_base(25)
}

fn collect(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.read_from(USE, "type", DECL)?;
    m.store(3, DECL)?;
    m.load(3)?;
    m.read_from(NODE, "name", STR)?;
    m.load(1)?;
    m.call(STR, "equals", &[OBJ], "Z")?;
    let container = m.branch(FALSE)?;
    m.load(2)?;
    m.load(0)?;
    m.change(LIST, "add")?;
    m.ret("V")?;
    m.join(&[container])?;
    m.load(3)?;
    m.read_from(NODE, "model", MODEL)?;
    m.load(1)?;
    m.call(MODEL, "getTypeElement", &[SEQ], TYPE_ELEMENT)?;
    m.cast(DECL)?;
    m.store(4, DECL)?;
    m.load(4)?;
    let absent = m.branch(NULL)?;
    m.load(3)?;
    m.read_from(NODE, "name", STR)?;
    m.load(4)?;
    m.static_call(MODEL, "container", &[DECL], STR)?;
    m.call(STR, "equals", &[OBJ], "Z")?;
    let other = m.branch(FALSE)?;
    m.load(0)?;
    m.read_from(USE, "values", MAP)?;
    m.interface(MAP, "keySet", &[], SET)?;
    m.for_each(5, |m| {
        m.load(0)?;
        m.next(5)?;
        m.cast(ELEMENT)?;
        m.load(2)?;
        m.static_call(ANNOTATED, "unpack", &[USE, ELEMENT, LIST], "V")
    })?;
    m.end_scope(5);
    m.ret("V")?;
    m.join(&[absent, other])?;
    m.ret("V")
}
fn by_type(m: &mut Method) -> Result<()> {
    m.create(ARRAY_LIST)?;
    m.store(2, LIST)?;
    m.load(1)?;
    m.call(CLASS, "getCanonicalName", &[], STR)?;
    m.store(3, STR)?;
    m.load(0)?;
    m.store(4, ANNOTATED)?;
    m.create(HASH)?;
    m.store(5, SET)?;
    m.null()?;
    m.store(6, "java/util/Iterator")?;
    let start = m.loop_start()?;
    m.load(4)?;
    let root = m.branch(NULL)?;
    m.load(5)?;
    m.load(4)?;
    m.interface(SET, "add", &[OBJ], "Z")?;
    let cycle = m.branch(FALSE)?;
    m.load(4)?;
    m.read("annotations", LIST)?;
    m.for_each(6, |m| {
        m.next(6)?;
        m.cast(USE)?;
        m.load(3)?;
        m.load(2)?;
        m.static_call(ANNOTATED, "collect", &[USE, STR, LIST], "V")
    })?;
    m.load(2)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let found = m.branch(FALSE)?;
    m.load(4)?;
    m.load(3)?;
    m.call(ANNOTATED, "inheritedFrom", &[STR], ANNOTATED)?;
    m.store(4, ANNOTATED)?;
    m.repeat(start)?;
    m.join(&[root, cycle, found])?;
    m.load(1)?;
    m.load(2)?;
    m.interface(LIST, "size", &[], "I")?;
    m.static_call("java/lang/reflect/Array", "newInstance", &[CLASS, "I"], OBJ)?;
    m.cast(ARRAY)?;
    m.store(7, ARRAY)?;
    m.integer(0)?;
    m.store(8, "I")?;
    m.load(2)?;
    m.for_each(6, |m| {
        m.load(7)?;
        m.load(8)?;
        m.next(6)?;
        m.cast(USE)?;
        m.load(1)?;
        m.call(USE, "instance", &[CLASS], OBJ)?;
        m.cast(ANNOTATION)?;
        m.op(0x53, 3, 0)?;
        m.load(8)?;
        m.integer(1)?;
        m.op(0x60, 2, 1)?;
        m.store(8, "I")
    })?;
    m.load(7)?;
    m.ret(ARRAY)
}
