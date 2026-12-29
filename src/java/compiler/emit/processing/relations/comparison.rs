//! Structural comparison. A method variable is identified by its position
//! in the signature. Other variables keep their declaration identity.
use super::*;

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(PUBLIC, "isSameType", PAIR, "Z", |m| {
        // A wildcard never denotes the same type in a top-level query,
        // but its bounds participate in comparison of declared arguments.
        let wildcard = is(m, 1, WILD, true)?;
        m.load(0)?;
        m.null()?;
        m.load(1)?;
        m.null()?;
        m.load(2)?;
        m.call(MODEL, "sameInMethod", SAME, "Z")?;
        m.ret("Z")?;
        m.join(&[wildcard])?;
        m.bool_result(false)
    })?;
    b.method(0, "sameInMethod", SAME, "Z", same)?;
    b.method(STATIC, "variableIndex", &[ET, TV], "I", variable_index)?;
    b.method(0, "sameVariable", SAME, "Z", variable)?;
    b.method(0, "sameList", LISTS, "Z", |m| list(m, false))?;
    b.method(0, "sameBounds", LISTS, "Z", |m| list(m, true))?;
    b.method(0, "sameSignature", &[ET, ET], "Z", |m| {
        for (name, getter) in [
            ("sameBounds", "getTypeVariables"),
            ("sameList", "getParameterTypes"),
        ] {
            m.load(0)?;
            for i in [1, 2] {
                m.load_all(&[i, i])?;
                m.interface(ET, getter, &[], LIST)?;
            }
            m.call(MODEL, name, LISTS, "Z")?;
            let ok = m.branch(TRUE)?;
            m.bool_result(false)?;
            m.join(&[ok])?;
        }
        m.bool_result(true)
    })?;
    b.method(PUBLIC, "isSubsignature", &[ET, ET], "Z", |m| {
        m.load_all(&[0, 1, 2])?;
        m.call(MODEL, "sameSignature", &[ET, ET], "Z")?;
        let exact = m.branch(TRUE)?;
        m.load_all(&[0, 1, 0, 2])?;
        m.call(MODEL, "erasure", &[TYPE], TYPE)?;
        m.cast(ET)?;
        m.call(MODEL, "sameSignature", &[ET, ET], "Z")?;
        m.ret("Z")?;
        m.join(&[exact])?;
        m.bool_result(true)
    })
}
fn variable_index(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.interface(ET, "getTypeVariables", &[], LIST)?;
    m.store(2, LIST)?;
    m.int_local(3, 0)?;
    let start = m.loop_start()?;
    m.load(3)?;
    size(m, 2)?;
    let done = m.branch(0xa2)?;
    m.load(2)?;
    m.item(3, TV)?;
    m.interface(TV, "asElement", &[], ELEMENT)?;
    m.load(1)?;
    m.interface(TV, "asElement", &[], ELEMENT)?;
    let next = m.branch(DIFFERENT)?;
    m.load(3)?;
    m.ret("I")?;
    m.join(&[next])?;
    m.step(3, 1)?;
    m.repeat(start)?;
    m.join(&[done])?;
    m.integer(-1)?;
    m.ret("I")
}
fn variable(m: &mut Method) -> Result<()> {
    m.int_local(5, -1)?;
    m.int_local(6, -1)?;
    m.load(1)?;
    let plain = m.branch(NULL)?;
    for (i, j) in [(1, 5), (3, 6)] {
        m.load_all(&[i, i + 1])?;
        m.cast(TV)?;
        m.static_call(MODEL, "variableIndex", &[ET, TV], "I")?;
        m.store(j, "I")?;
    }
    m.load_all(&[5, 6])?;
    let distinct = m.branch(0xa0)?;
    m.load(5)?;
    let local = m.branch(0x9c)?;
    m.join(&[plain])?;
    for i in [2, 4] {
        m.load_all(&[0, i])?;
        m.call(MODEL, "asElement", &[TYPE], ELEMENT)?;
    }
    let different = m.branch(DIFFERENT)?;
    m.load(1)?;
    let external = m.branch(NONNULL)?;
    for i in [2, 4] {
        field(m, i, GENERIC, "bounds", LIST)?;
    }
    let changed = m.branch(DIFFERENT)?;
    m.join(&[local, external])?;
    m.bool_result(true)?;
    m.join(&[changed, different, distinct])?;
    m.bool_result(false)
}
fn list(m: &mut Method, bounds: bool) -> Result<()> {
    m.int_local(5, 0)?;
    size(m, 2)?;
    size(m, 4)?;
    let different = m.branch(0xa0)?;
    let start = m.loop_start()?;
    m.load(5)?;
    size(m, 2)?;
    let done = m.branch(0xa2)?;
    m.load(0)?;
    for i in [1, 3] {
        m.load_all(&[i, i + 1])?;
        m.item(5, if bounds { TV } else { TYPE })?;
        if bounds {
            m.interface(TV, "getUpperBound", &[], TYPE)?;
        }
    }
    m.call(MODEL, "sameInMethod", SAME, "Z")?;
    let mismatch = m.branch(FALSE)?;
    m.step(5, 1)?;
    m.repeat(start)?;
    m.join(&[done])?;
    m.bool_result(true)?;
    m.join(&[different, mismatch])?;
    m.bool_result(false)
}
fn same(m: &mut Method) -> Result<()> {
    m.load(2)?;
    let missing = m.branch(NULL)?;
    m.load(4)?;
    let present = m.branch(NONNULL)?;
    m.join(&[missing])?;
    m.load_all(&[2, 4])?;
    compare(m, EQUAL)?;
    m.join(&[present])?;
    kind(m, 2)?;
    kind(m, 4)?;
    let different = m.branch(DIFFERENT)?;
    kind(m, 2)?;
    m.call(KIND, "isPrimitive", &[], "Z")?;
    let primitive = m.branch(TRUE)?;
    let other = is(m, 2, GENERIC, false)?;
    m.load_all(&[0, 1, 2, 3, 4])?;
    m.call(MODEL, "sameVariable", SAME, "Z")?;
    m.ret("Z")?;
    m.join(&[other])?;
    let other = is(m, 2, ET, false)?;
    m.load(0)?;
    for i in [2, 4] {
        m.load(i)?;
        m.cast(ET)?;
    }
    m.call(MODEL, "sameSignature", &[ET, ET], "Z")?;
    let mismatch = m.branch(FALSE)?;
    m.load(0)?;
    for i in [2, 4] {
        m.load(i)?;
        m.cast(ET)?;
        interface(m, i, ET, "getReturnType", TYPE)?;
    }
    m.call(MODEL, "sameInMethod", SAME, "Z")?;
    m.ret("Z")?;
    m.join(&[other])?;
    for (ty, parts) in [
        (ARRAY, &[("component", TYPE)][..]),
        (REF, &[("outer", REF), ("args", LIST)][..]),
        (WILD, &[("upper", TYPE), ("lower", TYPE)][..]),
        (BOUNDS, &[("bounds", LIST)][..]),
    ] {
        let other = is(m, 2, ty, false)?;
        let mut failed = vec![];
        if ty == REF {
            for i in [2, 4] {
                field(m, i, REF, "decl", DECL)?;
            }
            failed.push(m.branch(DIFFERENT)?);
        }
        for &(name, result) in parts {
            m.load(0)?;
            for i in [1, 3] {
                m.load(i)?;
                field(m, i + 1, ty, name, result)?;
            }
            if result == LIST {
                m.call(MODEL, "sameList", LISTS, "Z")?;
            } else {
                m.call(MODEL, "sameInMethod", SAME, "Z")?;
            }
            failed.push(m.branch(FALSE)?);
        }
        m.bool_result(true)?;
        m.join(&failed)?;
        m.bool_result(false)?;
        m.join(&[other])?;
    }
    m.load(2)?;
    m.text()?;
    m.load(4)?;
    m.text()?;
    m.call(STR, "equals", &[OBJ], "Z")?;
    m.ret("Z")?;
    m.join(&[primitive])?;
    m.bool_result(true)?;
    m.join(&[different, mismatch])?;
    m.bool_result(false)
}
