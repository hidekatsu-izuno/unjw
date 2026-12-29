//! Substitute owner arguments and method variables in member types. Reuse
//! the structural walk for stripAnnotations without substituting variables.
use super::*;
const WALK: &[&str] = &[TYPE, REF, MAP];
const WALK_LIST: &[&str] = &[LIST, REF, MAP];
const EXEC: &str = "UnjwExecutable";
const COLLECTION: &str = "java/util/Collection";

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(PUBLIC, "asMemberOf", &[DT, ELEMENT], TYPE, as_member)?;
    b.method(0, "adapt", &[TYPE, REF], TYPE, adapt)?;
    b.method(0, "transform", &[TYPE, REF], TYPE, |m| {
        let other = is(m, 1, FUNCTION, false)?;
        m.load_all(&[0, 1])?;
        m.cast(FUNCTION)?;
        m.load(2)?;
        m.call(MODEL, "transformMethod", &[FUNCTION, REF], FUNCTION)?;
        m.ret(TYPE)?;
        m.join(&[other])?;
        m.load_all(&[0, 1, 2])?;
        m.null()?;
        m.call(MODEL, "transform", WALK, TYPE)?;
        m.ret(TYPE)
    })?;
    b.method(0, "transformMethod", &[FUNCTION, REF], FUNCTION, method)?;
    b.method(0, "methodVariables", &[FUNCTION, REF, MAP], "V", variables)?;
    b.method(0, "replaceVariables", &[FUNCTION, REF, MAP], "V", replace)?;
    b.method(STATIC, "substitute", WALK, TYPE, substitute)?;
    b.method(PUBLIC, "stripAnnotations", &[TYPE], TYPE, |m| {
        m.load_all(&[0, 1])?;
        m.null()?;
        m.null()?;
        m.call(MODEL, "strip", WALK, TYPE)?;
        m.ret(TYPE)
    })?;
    for strip in [true, false] {
        let name = if strip { "strip" } else { "transform" };
        b.method(0, name, WALK, TYPE, |m| walk(m, strip, name))?;
        b.method(0, &format!("{name}List"), WALK_LIST, LIST, |m| {
            m.create(ARRAY_LIST)?;
            m.store(4, LIST)?;
            m.load(1)?;
            m.for_each(5, |m| {
                m.load_all(&[4, 0])?;
                m.next(5)?;
                m.cast(TYPE)?;
                m.load_all(&[2, 3])?;
                m.call(MODEL, name, WALK, TYPE)?;
                m.change(LIST, "add")
            })?;
            m.load(4)?;
            m.ret(LIST)
        })?;
    }
    Ok(())
}
fn as_member(m: &mut Method) -> Result<()> {
    m.create(ARRAY_LIST)?;
    m.store(3, LIST)?;
    m.create("java/util/HashSet")?;
    m.store(4, SET)?;
    m.load_all(&[3, 1])?;
    m.change(LIST, "add")?;
    m.int_local(5, 0)?;
    m.empty_local(6, REF)?;
    let start = m.loop_start()?;
    m.load(5)?;
    size(m, 3)?;
    let done = m.branch(0xa2)?;
    m.load(3)?;
    m.item(5, REF)?;
    m.store(6, REF)?;
    m.step(5, 1)?;
    m.load(4)?;
    field(m, 6, REF, "decl", DECL)?;
    m.interface(SET, "add", &[OBJ], "Z")?;
    let seen = m.branch(FALSE)?;
    m.load(2)?;
    m.interface(ELEMENT, "getEnclosingElement", &[], ELEMENT)?;
    field(m, 6, REF, "decl", DECL)?;
    let inherited = m.branch(DIFFERENT)?;
    m.load(2)?;
    m.interface(ELEMENT, "getModifiers", &[], SET)?;
    m.constant("javax/lang/model/element/Modifier", "STATIC")?;
    m.interface(SET, "contains", &[OBJ], "Z")?;
    let instance = m.branch(FALSE)?;
    m.load(2)?;
    m.interface(ELEMENT, "asType", &[], TYPE)?;
    m.ret(TYPE)?;
    m.join(&[instance])?;
    m.load_all(&[0, 2])?;
    m.interface(ELEMENT, "asType", &[], TYPE)?;
    m.load(6)?;
    m.call(MODEL, "adapt", &[TYPE, REF], TYPE)?;
    m.ret(TYPE)?;
    m.join(&[inherited])?;
    m.load_all(&[3, 0, 6])?;
    m.call(MODEL, "directSupertypes", &[TYPE], LIST)?;
    m.interface(LIST, "addAll", &[COLLECTION], "Z")?;
    m.pop()?;
    m.join(&[seen])?;
    m.repeat(start)?;
    m.join(&[done])?;
    invalid(m, 2, "")
}
fn adapt(m: &mut Method) -> Result<()> {
    m.load(2)?;
    m.store(3, REF)?;
    let start = m.loop_start()?;
    m.load(3)?;
    let end = m.branch(NULL)?;
    field(m, 3, REF, "args", LIST)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let generic = m.branch(FALSE)?;
    field(m, 3, REF, "decl", DECL)?;
    m.read_from(NODE, "params", LIST)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let plain = m.branch(TRUE)?;
    m.load_all(&[0, 1])?;
    m.call(MODEL, "erasure", &[TYPE], TYPE)?;
    m.ret(TYPE)?;
    m.join(&[generic, plain])?;
    field(m, 3, REF, "outer", REF)?;
    m.store(3, REF)?;
    m.repeat(start)?;
    m.join(&[end])?;
    m.load_all(&[0, 1, 2])?;
    m.call(MODEL, "transform", &[TYPE, REF], TYPE)?;
    m.ret(TYPE)
}
fn substitute(m: &mut Method) -> Result<()> {
    field(m, 0, GENERIC, "param", PARAM)?;
    m.store(3, PARAM)?;
    m.load(2)?;
    let no_vars = m.branch(NULL)?;
    m.load_all(&[2, 3])?;
    m.interface(MAP, "containsKey", &[OBJ], "Z")?;
    let unknown = m.branch(FALSE)?;
    m.load(2)?;
    m.map_get(3, GENERIC)?;
    m.ret(TYPE)?;
    m.join(&[no_vars, unknown])?;
    m.int_local(4, -1)?;
    let start = m.loop_start()?;
    m.load(1)?;
    let end = m.branch(NULL)?;
    field(m, 1, REF, "decl", DECL)?;
    m.read_from(NODE, "params", LIST)?;
    m.load(3)?;
    m.interface(LIST, "indexOf", &[OBJ], "I")?;
    m.store(4, "I")?;
    m.load(4)?;
    let absent = m.branch(0x9b)?;
    m.load(4)?;
    field(m, 1, REF, "args", LIST)?;
    m.interface(LIST, "size", &[], "I")?;
    let raw = m.branch(0xa2)?;
    field(m, 1, REF, "args", LIST)?;
    m.item(4, TYPE)?;
    m.ret(TYPE)?;
    m.join(&[absent, raw])?;
    field(m, 1, REF, "outer", REF)?;
    m.store(1, REF)?;
    m.repeat(start)?;
    m.join(&[end])?;
    m.load(0)?;
    m.ret(TYPE)
}
fn walk(m: &mut Method, strip: bool, name: &str) -> Result<()> {
    m.load(1)?;
    let valid = m.branch(NONNULL)?;
    m.null()?;
    m.ret(TYPE)?;
    m.join(&[valid])?;
    if !strip {
        m.load(2)?;
        let generic = m.branch(NONNULL)?;
        m.load_all(&[0, 1])?;
        m.call(MODEL, "erasure", &[TYPE], TYPE)?;
        m.ret(TYPE)?;
        m.join(&[generic])?;
    }
    let other = is(m, 1, GENERIC, false)?;
    if strip {
        m.new_object(GENERIC)?;
        field(m, 1, GENERIC, "param", PARAM)?;
        field(m, 1, GENERIC, "bounds", LIST)?;
        m.init(GENERIC, &[PARAM, LIST])?;
    } else {
        m.load_all(&[1, 2, 3])?;
        m.static_call(MODEL, "substitute", WALK, TYPE)?;
    }
    m.ret(TYPE)?;
    m.join(&[other])?;
    if strip {
        let other = is(m, 1, PRIMITIVE, false)?;
        m.new_object(PRIMITIVE)?;
        kind(m, 1)?;
        m.init(PRIMITIVE, &[KIND])?;
        m.ret(TYPE)?;
        m.join(&[other])?;
    }
    m.empty_local(4, MIRROR)?;
    m.empty_local(5, LIST)?;
    let mut completed = vec![];
    for (ty, fields) in [(ARRAY, &["component"][..]), (WILD, &["upper", "lower"][..])] {
        let other = is(m, 1, ty, false)?;
        m.new_object(ty)?;
        for f in fields {
            m.load(0)?;
            field(m, 1, ty, f, TYPE)?;
            m.load_all(&[2, 3])?;
            m.call(MODEL, name, WALK, TYPE)?;
        }
        m.init(ty, &PAIR[..fields.len()])?;
        m.store(4, MIRROR)?;
        completed.push(m.branch(0xa7)?);
        m.join(&[other])?;
    }
    let declared = is(m, 1, REF, true)?;
    m.load(1)?;
    m.ret(TYPE)?;
    m.join(&[declared])?;
    m.load(0)?;
    field(m, 1, REF, "args", LIST)?;
    m.load_all(&[2, 3])?;
    m.call(MODEL, &format!("{name}List"), WALK_LIST, LIST)?;
    m.store(5, LIST)?;
    let ordinary = is(m, 1, MISSING, false)?;
    m.new_object(MISSING)?;
    field(m, 1, REF, "decl", DECL)?;
    m.load(5)?;
    m.init(MISSING, &[DECL, LIST])?;
    m.store(4, MIRROR)?;
    completed.push(m.branch(0xa7)?);
    m.join(&[ordinary])?;
    m.new_object(REF)?;
    field(m, 1, REF, "decl", DECL)?;
    m.load_all(&[5, 0])?;
    field(m, 1, REF, "outer", REF)?;
    m.load_all(&[2, 3])?;
    m.call(MODEL, name, WALK, TYPE)?;
    m.cast(REF)?;
    m.init(REF, &[DECL, LIST, REF])?;
    m.store(4, MIRROR)?;
    m.join(&completed)?;
    if !strip {
        // The surrounding type keeps its annotations. A substituted
        // variable returned above carries the actual argument's annotations.
        for i in [4, 1] {
            field(m, i, ANNOTATED, "annotations", LIST)?;
        }
        m.interface(LIST, "addAll", &[COLLECTION], "Z")?;
        m.pop()?;
    }
    m.load(4)?;
    m.ret(TYPE)
}

// If owner substitution affects a bound, every method variable needs a
// fresh identity. Allocate them together before resolving recursive bounds.
fn variables(m: &mut Method) -> Result<()> {
    m.load(2)?;
    let parameterized = m.branch(NONNULL)?;
    m.ret("V")?;
    m.join(&[parameterized])?;
    m.empty_local(4, LIST)?;
    field(m, 1, FUNCTION, "vars", LIST)?;
    m.for_each(5, |m| {
        m.next(5)?;
        m.cast(GENERIC)?;
        m.read_from(GENERIC, "bounds", LIST)?;
        m.store(4, LIST)?;
        m.load_all(&[0, 1, 4, 1, 0, 4, 2, 3])?;
        m.call(MODEL, "transformList", WALK_LIST, LIST)?;
        m.call(MODEL, "sameList", LISTS, "Z")?;
        let unchanged = m.branch(TRUE)?;
        m.load_all(&[0, 1, 2, 3])?;
        m.call(MODEL, "replaceVariables", &[FUNCTION, REF, MAP], "V")?;
        m.ret("V")?;
        m.join(&[unchanged])
    })?;
    m.ret("V")
}
fn replace(m: &mut Method) -> Result<()> {
    m.empty_local(4, GENERIC)?;
    m.empty_local(5, PARAM)?;
    for allocate in [true, false] {
        field(m, 1, FUNCTION, "vars", LIST)?;
        m.for_each(6, |m| {
            m.next(6)?;
            m.cast(GENERIC)?;
            m.store(4, GENERIC)?;
            field(m, 4, GENERIC, "param", PARAM)?;
            m.store(5, PARAM)?;
            if allocate {
                m.load_all(&[3, 5])?;
                m.new_object(GENERIC)?;
                m.load(5)?;
                m.create(ARRAY_LIST)?;
                m.init(GENERIC, &[PARAM, LIST])?;
                m.map_put()
            } else {
                m.load(3)?;
                m.map_get(5, GENERIC)?;
                m.read_from(GENERIC, "bounds", LIST)?;
                m.load(0)?;
                field(m, 4, GENERIC, "bounds", LIST)?;
                m.load_all(&[2, 3])?;
                m.call(MODEL, "transformList", WALK_LIST, LIST)?;
                m.interface(LIST, "addAll", &[COLLECTION], "Z")?;
                m.pop()
            }
        })?;
    }
    m.ret("V")
}
fn method(m: &mut Method) -> Result<()> {
    m.create("java/util/LinkedHashMap")?;
    m.store(3, MAP)?;
    m.load_all(&[0, 1, 2, 3])?;
    m.call(MODEL, "methodVariables", &[FUNCTION, REF, MAP], "V")?;
    m.int_local(4, 0)?;
    m.load(2)?;
    let regular = m.branch(NONNULL)?;
    m.int_local(4, 1)?;
    m.join(&[regular])?;
    m.new_object(FUNCTION)?;
    field(m, 1, FUNCTION, "method", EXEC)?;
    for (f, ty) in [("args", LIST), ("result", TYPE), ("thrown", LIST)] {
        m.load(0)?;
        field(m, 1, FUNCTION, f, ty)?;
        m.load_all(&[2, 3])?;
        if ty == LIST {
            m.call(MODEL, "transformList", WALK_LIST, LIST)?;
        } else {
            m.call(MODEL, "transform", WALK, TYPE)?;
        }
    }
    m.load(4)?;
    m.init(FUNCTION, &[EXEC, LIST, TYPE, LIST, "Z"])?;
    m.store(5, FUNCTION)?;
    m.load(3)?;
    m.interface(MAP, "isEmpty", &[], "Z")?;
    let check = m.branch(TRUE)?;
    field(m, 5, FUNCTION, "vars", LIST)?;
    m.interface(LIST, "clear", &[], "V")?;
    field(m, 5, FUNCTION, "vars", LIST)?;
    m.load(3)?;
    m.interface(MAP, "values", &[], COLLECTION)?;
    m.interface(LIST, "addAll", &[COLLECTION], "Z")?;
    m.pop()?;
    m.load(5)?;
    m.ret(FUNCTION)?;
    // Retain an explicit receiver when the signature is unchanged.
    m.join(&[check])?;
    for i in [1, 5] {
        field(m, i, FUNCTION, "vars", LIST)?;
        m.interface(LIST, "size", &[], "I")?;
    }
    let mut changed = vec![m.branch(0xa0)?];
    for (f, ty) in [("args", LIST), ("result", TYPE), ("thrown", LIST)] {
        m.load(0)?;
        for i in [1, 5] {
            m.load(i)?;
            field(m, i, FUNCTION, f, ty)?;
        }
        if ty == LIST {
            m.call(MODEL, "sameList", LISTS, "Z")?;
        } else {
            m.call(MODEL, "sameInMethod", SAME, "Z")?;
        }
        changed.push(m.branch(FALSE)?);
    }
    m.load(1)?;
    m.ret(FUNCTION)?;
    m.join(&changed)?;
    m.load(5)?;
    m.ret(FUNCTION)
}
