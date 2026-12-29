//! Enum and record members synthesized after declaration entry. Preserve
//! member order for RoundEnvironment queries and declaration printing.
use super::*;
const EK: &str = "javax/lang/model/element/ElementKind";
const MODIFIER: &str = "javax/lang/model/element/Modifier";
const METHOD: &str = "UnjwExecutable";
const VARIABLE: &str = "UnjwVariable";
const COMPONENT: &str = "UnjwRecordComponent";
const EXEC: &str = "javax/lang/model/element/ExecutableElement";
const RECORD_COMPONENT: &str = "javax/lang/model/element/RecordComponentElement";
const ARGS: &[&str] = &[NODE, EK, STR, STR];

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(PUBLIC, "isCompactConstructor", &[EXEC], "Z", |m| {
        m.load(1)?;
        m.cast(METHOD)?;
        m.read_from(METHOD, "compact", "Z")?;
        m.ret("Z")
    })?;
    b.method(PUBLIC, "isCanonicalConstructor", &[EXEC], "Z", canonical)?;
    b.method(
        PUBLIC,
        "recordComponentFor",
        &[EXEC],
        RECORD_COMPONENT,
        component_for,
    )?;
    b.method(0, "completeEnum", &[DECL], "V", enumeration)?;
    b.method(0, "completeRecord", &[DECL, LIST], "V", record)?;
    b.method(STATIC, "copyComponent", &[NODE, NODE], "V", copy)?;
    b.method(
        STATIC,
        "copyParameters",
        &[DECL, METHOD],
        "V",
        copy_parameters,
    )?;
    b.method(STATIC, "recordConstructor", &[DECL, LIST], "V", constructor)?;
    b.method(
        STATIC,
        "recordField",
        &[DECL, LIST, COMPONENT, "I"],
        "V",
        field,
    )?;
    b.method(
        STATIC,
        "recordAccessor",
        &[DECL, LIST, COMPONENT],
        "V",
        accessor,
    )?;
    b.method(
        STATIC,
        "objectMethod",
        &[DECL, STR, STR],
        "V",
        object_method,
    )
}

fn canonical(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.interface(ELEMENT, "getKind", &[], EK)?;
    m.constant(EK, "CONSTRUCTOR")?;
    let other = m.branch(DIFFERENT)?;
    m.load(1)?;
    m.interface(ELEMENT, "getEnclosingElement", &[], ELEMENT)?;
    m.interface(ELEMENT, "getKind", &[], EK)?;
    m.constant(EK, "RECORD")?;
    let record = m.branch(EQUAL)?;
    m.join(&[other])?;
    m.bool_result(false)?;
    m.join(&[record])?;
    m.load(1)?;
    m.interface(ELEMENT, "getEnclosingElement", &[], ELEMENT)?;
    m.cast(DECL)?;
    m.read_from(DECL, "components", LIST)?;
    m.store(2, LIST)?;
    m.load(1)?;
    m.interface(EXEC, "getParameters", &[], LIST)?;
    m.store(3, LIST)?;
    m.int_local(4, 0)?;
    for local in [2, 3] {
        m.load(local)?;
        m.interface(LIST, "size", &[], "I")?;
    }
    let count = m.branch(0xa0)?;
    let start = m.loop_start()?;
    m.load_all(&[4, 2])?;
    m.interface(LIST, "size", &[], "I")?;
    let end = m.branch(0xa2)?;
    m.load(0)?;
    for local in [2, 3] {
        m.load(local)?;
        m.item(4, ELEMENT)?;
        m.interface(ELEMENT, "asType", &[], TYPE)?;
    }
    m.call(MODEL, "isSameType", &[TYPE, TYPE], "Z")?;
    let mismatch = m.branch(FALSE)?;
    m.step(4, 1)?;
    m.repeat(start)?;
    m.join(&[end])?;
    m.bool_result(true)?;
    m.join(&[count, mismatch])?;
    m.bool_result(false)
}
fn component_for(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.interface(ELEMENT, "getEnclosingElement", &[], ELEMENT)?;
    m.store(2, ELEMENT)?;
    m.load(2)?;
    m.instance(DECL)?;
    let record = m.branch(TRUE)?;
    m.null()?;
    m.ret(RECORD_COMPONENT)?;
    m.join(&[record])?;
    m.empty_local(3, RECORD_COMPONENT)?;
    m.load(2)?;
    m.cast(DECL)?;
    m.read_from(DECL, "components", LIST)?;
    m.for_each(4, |m| {
        m.next(4)?;
        m.cast(RECORD_COMPONENT)?;
        m.store(3, RECORD_COMPONENT)?;
        m.load(3)?;
        m.interface(RECORD_COMPONENT, "getAccessor", &[], EXEC)?;
        m.load(1)?;
        let other = m.branch(DIFFERENT)?;
        m.load(3)?;
        m.ret(RECORD_COMPONENT)?;
        m.join(&[other])
    })?;
    m.null()?;
    m.ret(RECORD_COMPONENT)
}
fn flags(m: &mut Method, local: u16, names: &[&str]) -> Result<()> {
    for name in names {
        m.load(local)?;
        m.read_from(NODE, "flags", SET)?;
        m.constant(MODIFIER, name)?;
        m.change(SET, "add")?;
    }
    Ok(())
}
fn default_ctor(m: &mut Method, record: u16, local: u16) -> Result<()> {
    m.new_object(METHOD)?;
    m.load(record)?;
    m.constant(EK, "CONSTRUCTOR")?;
    m.literal("<init>")?;
    m.literal("void")?;
    m.init(METHOD, ARGS)?;
    m.store(local, METHOD)?;
    m.load(local)?;
    m.integer(1)?;
    m.put_on(NODE, "mandated", "Z")
}
fn argument(m: &mut Method, method: u16, name: &str, ty: &str) -> Result<()> {
    m.load(method)?;
    m.read_from(METHOD, "arguments", LIST)?;
    m.new_object(VARIABLE)?;
    m.load(method)?;
    m.constant(EK, "PARAMETER")?;
    m.literal(name)?;
    m.literal(ty)?;
    m.init(VARIABLE, ARGS)?;
    m.change(LIST, "add")
}
fn prepend(m: &mut Method, method: u16) -> Result<()> {
    m.load(1)?;
    m.read_from(NODE, "members", LIST)?;
    m.integer(0)?;
    m.load(method)?;
    m.interface(LIST, "add", &["I", OBJ], "V")
}
fn enumeration(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.read_from(DECL, "permitted", LIST)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let subclasses = m.branch(FALSE)?;
    flags(m, 1, &["FINAL"])?;
    let ready = m.branch(0xa7)?;
    m.join(&[subclasses])?;
    flags(m, 1, &["SEALED"])?;
    m.join(&[ready])?;
    m.int_local(2, 0)?;
    m.empty_local(3, NODE)?;
    m.load(1)?;
    m.read_from(NODE, "members", LIST)?;
    m.for_each(4, |m| {
        m.next(4)?;
        m.cast(NODE)?;
        m.store(3, NODE)?;
        m.load(3)?;
        m.read_from(NODE, "kind", EK)?;
        m.constant(EK, "CONSTRUCTOR")?;
        let other = m.branch(DIFFERENT)?;
        m.int_local(2, 1)?;
        flags(m, 3, &["PRIVATE"])?;
        m.join(&[other])?;
        m.load(3)?;
        m.read_from(NODE, "kind", EK)?;
        m.constant(EK, "METHOD")?;
        let skip = m.branch(DIFFERENT)?;
        m.load(3)?;
        m.read_from(NODE, "flags", SET)?;
        m.constant(MODIFIER, "ABSTRACT")?;
        m.interface(SET, "contains", &[OBJ], "Z")?;
        let concrete = m.branch(FALSE)?;
        flags(m, 1, &["ABSTRACT"])?;
        m.join(&[skip, concrete])
    })?;
    m.empty_local(5, METHOD)?;
    m.load(2)?;
    let existing = m.branch(TRUE)?;
    default_ctor(m, 1, 5)?;
    flags(m, 5, &["PRIVATE"])?;
    prepend(m, 5)?;
    m.join(&[existing])?;
    for name in ["valueOf", "values"] {
        m.new_object(METHOD)?;
        m.load(1)?;
        m.constant(EK, "METHOD")?;
        m.literal(name)?;
        m.load(1)?;
        m.read_from(NODE, "name", STR)?;
        if name == "values" {
            m.append("[]")?;
        }
        m.init(METHOD, ARGS)?;
        m.store(5, METHOD)?;
        if name == "valueOf" {
            argument(m, 5, "name", "java.lang.String")?;
        }
        flags(m, 5, &["PUBLIC", "STATIC"])?;
        prepend(m, 5)?;
    }
    m.ret("V")
}
// Each generated declaration needs its own copy before @Target filtering.
fn copy(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.integer(1)?;
    m.put_on(NODE, "componentMember", "Z")?;
    m.load_all(&[1, 0])?;
    m.read_from(NODE, "source", files::JAVA)?;
    m.put_on(NODE, "source", files::JAVA)?;
    for i in [1, 0] {
        m.load(i)?;
        m.read_from(ANNOTATED, "annotations", LIST)?;
    }
    m.interface(LIST, "addAll", &["java/util/Collection"], "Z")?;
    m.pop()?;
    m.ret("V")
}
fn copy_parameters(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.read_from(DECL, "components", LIST)?;
    m.store(2, LIST)?;
    m.load(1)?;
    m.read_from(METHOD, "arguments", LIST)?;
    m.store(3, LIST)?;
    m.int_local(4, 0)?;
    let start = m.loop_start()?;
    m.load_all(&[4, 2])?;
    m.interface(LIST, "size", &[], "I")?;
    let end = m.branch(0xa2)?;
    for local in [2, 3] {
        m.load(local)?;
        m.item(4, NODE)?;
    }
    m.static_call(MODEL, "copyComponent", &[NODE, NODE], "V")?;
    m.step(4, 1)?;
    m.repeat(start)?;
    m.join(&[end])?;
    m.ret("V")
}
fn record(m: &mut Method) -> Result<()> {
    m.int_local(3, 0)?;
    m.empty_local(4, OBJ)?;
    m.load(1)?;
    m.read_from(NODE, "members", LIST)?;
    m.for_each(5, |m| {
        m.next(5)?;
        m.store(4, OBJ)?;
        m.load(4)?;
        m.instance(METHOD)?;
        let skip = m.branch(FALSE)?;
        m.load_all(&[0, 4])?;
        m.cast(METHOD)?;
        m.call(MODEL, "isCanonicalConstructor", &[EXEC], "Z")?;
        let other = m.branch(FALSE)?;
        m.int_local(3, 1)?;
        m.load(4)?;
        m.cast(METHOD)?;
        m.read_from(METHOD, "compact", "Z")?;
        let explicit = m.branch(FALSE)?;
        m.load_all(&[1, 4])?;
        m.cast(METHOD)?;
        m.static_call(MODEL, "copyParameters", &[DECL, METHOD], "V")?;
        m.join(&[skip, other, explicit])
    })?;
    m.load(3)?;
    let canonical = m.branch(TRUE)?;
    m.load_all(&[1, 2])?;
    m.static_call(MODEL, "recordConstructor", &[DECL, LIST], "V")?;
    m.join(&[canonical])?;
    m.load(1)?;
    m.read_from(DECL, "components", LIST)?;
    m.interface(LIST, "size", &[], "I")?;
    m.store(6, "I")?;
    m.load(1)?;
    m.read_from(DECL, "components", LIST)?;
    m.for_each(5, |m| {
        m.load_all(&[1, 2])?;
        m.next(5)?;
        m.cast(COMPONENT)?;
        m.load(6)?;
        m.static_call(MODEL, "recordField", &[DECL, LIST, COMPONENT, "I"], "V")?;
        m.step(6, 1)
    })?;
    for (name, result) in [
        ("toString", "java.lang.String"),
        ("hashCode", "int"),
        ("equals", "boolean"),
    ] {
        m.load(1)?;
        m.literal(name)?;
        m.literal(result)?;
        m.static_call(MODEL, "objectMethod", &[DECL, STR, STR], "V")?;
    }
    m.load(1)?;
    m.read_from(DECL, "components", LIST)?;
    m.for_each(5, |m| {
        m.load_all(&[1, 2])?;
        m.next(5)?;
        m.cast(COMPONENT)?;
        m.static_call(MODEL, "recordAccessor", &[DECL, LIST, COMPONENT], "V")
    })?;
    m.ret("V")
}
fn generated(m: &mut Method, owner: u16, component: u16, kind: &str, result: u16) -> Result<()> {
    let class = if kind == "METHOD" { METHOD } else { VARIABLE };
    m.new_object(class)?;
    m.load(owner)?;
    m.constant(EK, kind)?;
    for field in ["name", "signature"] {
        m.load(component)?;
        m.read_from(NODE, field, STR)?;
    }
    m.init(class, ARGS)?;
    m.store(result, class)?;
    m.load_all(&[component, result])?;
    m.static_call(MODEL, "copyComponent", &[NODE, NODE], "V")?;
    m.load_all(&[1, result])?;
    m.change(LIST, "add")
}
fn constructor(m: &mut Method) -> Result<()> {
    default_ctor(m, 0, 2)?;
    for flag in ["PUBLIC", "PROTECTED", "PRIVATE"] {
        m.load(0)?;
        m.read_from(NODE, "flags", SET)?;
        m.constant(MODIFIER, flag)?;
        m.interface(SET, "contains", &[OBJ], "Z")?;
        let skip = m.branch(FALSE)?;
        flags(m, 2, &[flag])?;
        m.join(&[skip])?;
    }
    m.empty_local(3, COMPONENT)?;
    m.empty_local(4, VARIABLE)?;
    m.load(0)?;
    m.read_from(DECL, "components", LIST)?;
    m.for_each(5, |m| {
        m.next(5)?;
        m.cast(COMPONENT)?;
        m.store(3, COMPONENT)?;
        generated(m, 2, 3, "PARAMETER", 4)?;
        m.load(2)?;
        m.read_from(METHOD, "arguments", LIST)?;
        m.load(4)?;
        m.change(LIST, "add")
    })?;
    m.load(0)?;
    m.read_from(NODE, "members", LIST)?;
    m.load(0)?;
    m.read_from(DECL, "components", LIST)?;
    m.interface(LIST, "size", &[], "I")?;
    m.load(2)?;
    m.interface(LIST, "add", &["I", OBJ], "V")?;
    m.ret("V")
}
fn field(m: &mut Method) -> Result<()> {
    generated(m, 0, 2, "FIELD", 4)?;
    flags(m, 4, &["PRIVATE", "FINAL"])?;
    m.load_all(&[4, 2])?;
    m.read_from(NODE, "location", STR)?;
    m.put_on(NODE, "location", STR)?;
    m.load(0)?;
    m.read_from(NODE, "members", LIST)?;
    m.load_all(&[3, 4])?;
    m.interface(LIST, "add", &["I", OBJ], "V")?;
    m.ret("V")
}
fn accessor(m: &mut Method) -> Result<()> {
    m.load(2)?;
    m.call(COMPONENT, "getAccessor", &[], EXEC)?;
    let missing = m.branch(NULL)?;
    m.ret("V")?;
    m.join(&[missing])?;
    generated(m, 0, 2, "METHOD", 3)?;
    flags(m, 3, &["PUBLIC"])?;
    m.load(0)?;
    m.read_from(NODE, "members", LIST)?;
    m.load(3)?;
    m.change(LIST, "add")?;
    m.ret("V")
}
fn object_method(m: &mut Method) -> Result<()> {
    m.empty_local(3, OBJ)?;
    m.empty_local(4, LIST)?;
    m.load(0)?;
    m.read_from(NODE, "members", LIST)?;
    m.for_each(5, |m| {
        m.next(5)?;
        m.store(3, OBJ)?;
        m.load(3)?;
        m.instance(METHOD)?;
        let other = m.branch(FALSE)?;
        m.load(3)?;
        m.cast(METHOD)?;
        m.call(NODE, "getSimpleName", &[], NAME)?;
        m.load(1)?;
        m.interface(NAME, "contentEquals", &[SEQ], "Z")?;
        let different = m.branch(FALSE)?;
        m.load(3)?;
        m.cast(METHOD)?;
        m.read_from(METHOD, "arguments", LIST)?;
        m.store(4, LIST)?;
        m.load(1)?;
        m.equals("equals")?;
        let no_args = m.branch(FALSE)?;
        m.load(4)?;
        m.interface(LIST, "size", &[], "I")?;
        m.integer(1)?;
        let count = m.branch(0xa0)?;
        m.load(4)?;
        m.integer(0)?;
        m.interface(LIST, "get", &["I"], OBJ)?;
        m.cast(ELEMENT)?;
        m.interface(ELEMENT, "asType", &[], TYPE)?;
        m.literal("java.lang.Object")?;
        m.static_call(MODEL, "named", &[TYPE, STR], "Z")?;
        let overload = m.branch(FALSE)?;
        m.ret("V")?;
        m.join(&[no_args])?;
        m.load(4)?;
        m.interface(LIST, "isEmpty", &[], "Z")?;
        let arguments = m.branch(FALSE)?;
        m.ret("V")?;
        m.join(&[other, different, count, overload, arguments])
    })?;
    m.new_object(METHOD)?;
    m.load(0)?;
    m.constant(EK, "METHOD")?;
    m.load_all(&[1, 2])?;
    m.init(METHOD, ARGS)?;
    m.store(6, METHOD)?;
    flags(m, 6, &["PUBLIC", "FINAL"])?;
    m.load(1)?;
    m.equals("equals")?;
    let no_args = m.branch(FALSE)?;
    argument(m, 6, "o", "java.lang.Object")?;
    m.join(&[no_args])?;
    m.load(0)?;
    m.read_from(NODE, "members", LIST)?;
    m.load(6)?;
    m.change(LIST, "add")?;
    m.ret("V")
}
