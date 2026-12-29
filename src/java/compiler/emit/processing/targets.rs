//! Separate annotations by declaration target and type use. Preserve the
//! original mirrors when synthesizing repeatable containers for diagnostics.
use super::*;
const EK: &str = "javax/lang/model/element/ElementKind";
const METHOD: &str = "UnjwExecutable";
const COMPONENT: &str = "UnjwRecordComponent";
const CHARACTER: &str = "java/lang/Character";

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(0, "groupRepeated", &[NODE], "V", group)?;
    b.method(0, "gather", &[LIST, "I"], "V", gather)?;
    b.method(
        STATIC,
        "containerEntries",
        &[USE, METHOD, LIST],
        "V",
        entries,
    )?;
    b.method(STATIC, "hasTarget", &[STR, STR], "Z", has_target)?;
    b.method(0, "separateTypeUses", &[NODE], "V", separate)?;
    b.method(STATIC, "applyTargets", &[NODE, USE, "Z"], "Z", apply)?;
    b.method(STATIC, "keepDeclaration", &[NODE, USE, "Z", STR], "Z", keep)
}

fn group(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.read_from(ANNOTATED, "annotations", LIST)?;
    m.store(2, LIST)?;
    m.load(2)?;
    m.interface(LIST, "size", &[], "I")?;
    m.integer(2)?;
    let multiple = m.branch(0xa2)?;
    m.ret("V")?;
    m.join(&[multiple])?;
    m.int_local(3, 0)?;
    let start = m.loop_start()?;
    m.load_all(&[3, 2])?;
    m.interface(LIST, "size", &[], "I")?;
    let done = m.branch(0xa2)?;
    m.load_all(&[0, 2, 3])?;
    m.call(MODEL, "gather", &[LIST, "I"], "V")?;
    m.step(3, 1)?;
    m.repeat(start)?;
    m.join(&[done])?;
    m.ret("V")
}
fn gather(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.item(2, USE)?;
    m.store(3, USE)?;
    m.load(3)?;
    m.read_from(USE, "type", DECL)?;
    m.static_call(MODEL, "container", &[DECL], STR)?;
    m.store(4, STR)?;
    m.load(4)?;
    let repeatable = m.branch(NONNULL)?;
    m.ret("V")?;
    m.join(&[repeatable])?;
    m.create(ARRAY_LIST)?;
    m.store(5, LIST)?;
    m.load_all(&[5, 3])?;
    m.change(LIST, "add")?;
    m.load(2)?;
    m.store(6, "I")?;
    m.step(6, 1)?;
    m.empty_local(7, USE)?;
    let start = m.loop_start()?;
    m.load_all(&[6, 1])?;
    m.interface(LIST, "size", &[], "I")?;
    let end = m.branch(0xa2)?;
    m.load(1)?;
    m.item(6, USE)?;
    m.store(7, USE)?;
    for local in [3, 7] {
        m.load(local)?;
        m.read_from(USE, "type", DECL)?;
    }
    let same = m.branch(EQUAL)?;
    m.step(6, 1)?;
    m.repeat(start)?;
    m.join(&[same])?;
    m.load_all(&[5, 7])?;
    m.change(LIST, "add")?;
    m.load_all(&[1, 6])?;
    m.interface(LIST, "remove", &["I"], OBJ)?;
    m.pop()?;
    m.repeat(start)?;
    m.join(&[end])?;
    m.load(5)?;
    m.interface(LIST, "size", &[], "I")?;
    m.integer(1)?;
    let repeated = m.branch(0xa3)?;
    m.ret("V")?;
    m.join(&[repeated])?;
    m.load_all(&[0, 4])?;
    m.constant(EK, "ANNOTATION_TYPE")?;
    m.call(MODEL, "external", &[STR, EK], DECL)?;
    m.store(8, DECL)?;
    m.new_object(USE)?;
    m.load(8)?;
    m.integer(1)?;
    m.new_array(STR)?;
    m.op(0x59, 1, 2)?;
    m.integer(0)?;
    m.load(4)?;
    m.op(0x53, 3, 0)?;
    m.init(USE, &[DECL, STRINGS])?;
    m.store(9, USE)?;
    m.empty_local(10, ELEMENT)?;
    m.load(8)?;
    m.read_from(NODE, "members", LIST)?;
    m.for_each(11, |m| {
        m.next(11)?;
        m.cast(ELEMENT)?;
        m.store(10, ELEMENT)?;
        m.load(10)?;
        m.instance(METHOD)?;
        let skip = m.branch(FALSE)?;
        m.load(10)?;
        m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
        m.literal("value")?;
        m.interface(NAME, "contentEquals", &[SEQ], "Z")?;
        let other = m.branch(FALSE)?;
        m.load_all(&[9, 10])?;
        m.cast(METHOD)?;
        m.load(5)?;
        m.static_call(MODEL, "containerEntries", &[USE, METHOD, LIST], "V")?;
        m.join(&[skip, other])
    })?;
    m.load(9)?;
    m.integer(1)?;
    m.put_on(USE, "mandated", "Z")?;
    m.load_all(&[1, 2, 9])?;
    m.interface(LIST, "set", &["I", OBJ], OBJ)?;
    m.pop()?;
    m.ret("V")
}
fn entries(m: &mut Method) -> Result<()> {
    m.create(ARRAY_LIST)?;
    m.store(3, LIST)?;
    m.load(2)?;
    m.for_each(4, |m| {
        m.load(3)?;
        m.new_object(VALUE)?;
        m.load(1)?;
        m.next(4)?;
        m.init(VALUE, &[NODE, OBJ])?;
        m.change(LIST, "add")
    })?;
    m.load(0)?;
    m.read_from(USE, "values", MAP)?;
    m.load(1)?;
    m.new_object(VALUE)?;
    m.load_all(&[1, 3])?;
    m.static_call(COLLECTIONS, "unmodifiableList", &[LIST], LIST)?;
    m.init(VALUE, &[NODE, OBJ])?;
    m.map_put()?;
    m.ret("V")
}

// PARAMETER must not match the suffix of TYPE_PARAMETER.
fn has_target(m: &mut Method) -> Result<()> {
    m.int_local(2, 0)?;
    m.int_local(3, 0)?;
    let start = m.loop_start()?;
    m.load_all(&[0, 1, 3])?;
    m.call(STR, "indexOf", &[STR, "I"], "I")?;
    m.store(2, "I")?;
    m.load(2)?;
    let absent = m.branch(0x9b)?;
    m.load(2)?;
    m.length(1)?;
    m.op(0x60, 2, 1)?;
    m.store(3, "I")?;
    m.load(2)?;
    let first = m.branch(FALSE)?;
    m.load_all(&[0, 2])?;
    m.integer(1)?;
    m.op(0x64, 2, 1)?;
    m.call(STR, "charAt", &["I"], "C")?;
    m.static_call(CHARACTER, "isJavaIdentifierPart", &["C"], "Z")?;
    let suffix = m.branch(TRUE)?;
    m.join(&[first])?;
    m.load(3)?;
    m.length(0)?;
    let last = m.branch(0x9f)?;
    m.char_at(0, 3)?;
    m.static_call(CHARACTER, "isJavaIdentifierPart", &["C"], "Z")?;
    let prefix = m.branch(TRUE)?;
    m.join(&[last])?;
    m.bool_result(true)?;
    m.join(&[suffix, prefix])?;
    m.repeat(start)?;
    m.join(&[absent])?;
    m.bool_result(false)
}
fn separate(m: &mut Method) -> Result<()> {
    let mut accepted = vec![];
    for class in ["UnjwVariable", METHOD, COMPONENT] {
        m.load(1)?;
        m.instance(class)?;
        accepted.push(m.branch(TRUE)?);
    }
    m.ret("V")?;
    m.join(&accepted)?;
    m.load(1)?;
    m.read_from(ANNOTATED, "annotations", LIST)?;
    m.store(2, LIST)?;
    m.load(1)?;
    m.instance(COMPONENT)?;
    m.load(1)?;
    m.read_from(NODE, "componentMember", "Z")?;
    m.op(0x80, 2, 1)?;
    m.store(3, "Z")?;
    m.load(2)?;
    m.interface(LIST, "size", &[], "I")?;
    m.store(4, "I")?;
    let start = m.loop_start()?;
    m.load(4)?;
    let done = m.branch(FALSE)?;
    m.step(4, -1)?;
    m.load_all(&[1, 2])?;
    m.item(4, USE)?;
    m.load(3)?;
    m.static_call(MODEL, "applyTargets", &[NODE, USE, "Z"], "Z")?;
    let keep = m.branch(TRUE)?;
    m.load_all(&[2, 4])?;
    m.interface(LIST, "remove", &["I"], OBJ)?;
    m.pop()?;
    m.join(&[keep])?;
    m.repeat(start)?;
    m.join(&[done])?;
    m.ret("V")
}
fn apply(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.read_from(USE, "type", DECL)?;
    m.store(3, DECL)?;
    m.load(3)?;
    m.read_from(DECL, "unresolved", "Z")?;
    m.load(2)?;
    m.op(0x7e, 2, 1)?;
    let visible = m.branch(FALSE)?;
    m.bool_result(false)?;
    m.join(&[visible])?;
    m.empty_local(4, ANNOTATION_MIRROR)?;
    m.empty_local(5, "java/util/Iterator")?;
    m.load(3)?;
    m.read_from(ANNOTATED, "annotations", LIST)?;
    m.for_each(6, |m| {
        m.next(6)?;
        m.cast(ANNOTATION_MIRROR)?;
        m.store(4, ANNOTATION_MIRROR)?;
        m.load(4)?;
        m.interface(
            ANNOTATION_MIRROR,
            "getAnnotationType",
            &[],
            "javax/lang/model/type/DeclaredType",
        )?;
        m.text()?;
        m.equals("java.lang.annotation.Target")?;
        let other = m.branch(FALSE)?;
        m.load(4)?;
        m.interface(ANNOTATION_MIRROR, "getElementValues", &[], MAP)?;
        m.interface(MAP, "values", &[], "java/util/Collection")?;
        m.for_each(5, |m| {
            m.load_all(&[0, 1, 2])?;
            m.next(5)?;
            m.text()?;
            m.static_call(MODEL, "keepDeclaration", &[NODE, USE, "Z", STR], "Z")?;
            let allowed = m.branch(TRUE)?;
            m.bool_result(false)?;
            m.join(&[allowed])
        })?;
        m.join(&[other])
    })?;
    m.bool_result(true)
}
fn keep(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.read_from(NODE, "typeUses", LIST)?;
    m.store(4, LIST)?;
    m.load(3)?;
    m.literal("TYPE_USE")?;
    m.static_call(MODEL, "hasTarget", &[STR, STR], "Z")?;
    let declaration = m.branch(FALSE)?;
    m.load_all(&[4, 1])?;
    m.interface(LIST, "contains", &[OBJ], "Z")?;
    let known = m.branch(TRUE)?;
    m.load(4)?;
    m.integer(0)?;
    m.load(1)?;
    m.interface(LIST, "add", &["I", OBJ], "V")?;
    let check = m.branch(0xa7)?;
    m.join(&[declaration])?;
    m.load(2)?;
    let record = m.branch(TRUE)?;
    m.bool_result(true)?;
    m.join(&[known, check, record])?;
    m.load_all(&[3, 0])?;
    m.read_from(NODE, "kind", EK)?;
    m.call(EK, "name", &[], STR)?;
    m.static_call(MODEL, "hasTarget", &[STR, STR], "Z")?;
    m.ret("Z")
}
