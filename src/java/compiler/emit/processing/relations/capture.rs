//! Capture conversion. Allocate every fresh variable before substituting
//! formal bounds so recursive references share the same variable identities.
use super::*;
pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(0, "captured", &[TYPE], TYPE, capture)?;
    b.method(0, "captureBound", &[REF, "I", WILD], "V", bound)?;
    b.method(0, "greatestLowerBound", &[LIST, TYPE], "V", glb)
}
fn new_site(m: &mut Method) -> Result<()> {
    m.new_object(REF)?;
    field(m, 1, REF, "decl", DECL)?;
    m.load(3)?;
    field(m, 1, REF, "outer", REF)?;
    m.init(REF, &[DECL, LIST, REF])
}
fn capture(m: &mut Method) -> Result<()> {
    let declared = is(m, 1, REF, true)?;
    m.load(1)?;
    m.ret(TYPE)?;
    m.join(&[declared])?;
    field(m, 1, REF, "args", LIST)?;
    m.store(2, LIST)?;
    m.new_object(ARRAY_LIST)?;
    m.load(2)?;
    m.init(ARRAY_LIST, &["java/util/Collection"])?;
    m.store(3, LIST)?;
    new_site(m)?;
    m.store(4, REF)?;
    m.empty_local(5, TYPE)?;
    m.empty_local(6, PARAM)?;
    for allocate in [true, false] {
        m.int_local(7, 0)?;
        let start = m.loop_start()?;
        m.load(7)?;
        size(m, 2)?;
        let done = m.branch(0xa2)?;
        m.load(2)?;
        m.item(7, TYPE)?;
        m.store(5, TYPE)?;
        let concrete = is(m, 5, WILD, false)?;
        if allocate {
            m.load(0)?;
            m.get("nextCapture", "I")?;
            m.integer(1)?;
            m.op(0x60, 2, 1)?;
            m.put("nextCapture", "I")?;
            m.new_object(PARAM)?;
            field(m, 1, REF, "decl", DECL)?;
            m.literal("capture#")?;
            m.get("nextCapture", "I")?;
            m.static_call(STR, "valueOf", &["I"], STR)?;
            m.concat()?;
            m.append(" of ")?;
            m.load(5)?;
            m.text()?;
            m.concat()?;
            m.init(PARAM, &[NODE, STR])?;
            m.store(6, PARAM)?;
            field(m, 6, PARAM, "bounds", LIST)?;
            object(m)?;
            m.change(LIST, "add")?;
            m.load_all(&[3, 7, 6])?;
            m.call(PARAM, "asType", &[], TYPE)?;
            m.interface(LIST, "set", &["I", OBJ], OBJ)?;
            m.pop()?;
        } else {
            m.load_all(&[0, 4, 7, 5])?;
            m.cast(WILD)?;
            m.call(MODEL, "captureBound", &[REF, "I", WILD], "V")?;
        }
        m.join(&[concrete])?;
        m.step(7, 1)?;
        m.repeat(start)?;
        m.join(&[done])?;
    }
    new_site(m)?;
    m.ret(TYPE)
}
fn bound(m: &mut Method) -> Result<()> {
    field(m, 1, REF, "args", LIST)?;
    m.item(2, GENERIC)?;
    m.read_from(GENERIC, "param", PARAM)?;
    m.store(4, PARAM)?;
    field(m, 3, WILD, "lower", TYPE)?;
    let absent = m.branch(NULL)?;
    m.load(4)?;
    field(m, 3, WILD, "lower", TYPE)?;
    m.put_on(PARAM, "lower", TYPE)?;
    m.join(&[absent])?;
    field(m, 1, REF, "decl", DECL)?;
    m.read_from(NODE, "params", LIST)?;
    m.store(5, LIST)?;
    field(m, 4, PARAM, "bounds", LIST)?;
    m.store(6, LIST)?;
    m.empty_local(7, "java/util/Iterator")?;
    m.load(2)?;
    size(m, 5)?;
    let skip = m.branch(0xa2)?;
    m.load(6)?;
    m.interface(LIST, "clear", &[], "V")?;
    m.load(5)?;
    m.item(2, TP)?;
    m.interface(TP, "getBounds", &[], LIST)?;
    m.for_each(7, |m| {
        m.load_all(&[6, 0])?;
        m.next(7)?;
        m.cast(TYPE)?;
        m.load(1)?;
        m.call(MODEL, "transform", &[TYPE, REF], TYPE)?;
        m.change(LIST, "add")
    })?;
    m.join(&[skip])?;
    field(m, 3, WILD, "upper", TYPE)?;
    let none = m.branch(NULL)?;
    m.load_all(&[0, 6])?;
    field(m, 3, WILD, "upper", TYPE)?;
    m.call(MODEL, "greatestLowerBound", &[LIST, TYPE], "V")?;
    m.join(&[none])?;
    m.ret("V")
}
fn glb(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.for_each(3, |m| {
        m.load(0)?;
        m.next(3)?;
        m.cast(TYPE)?;
        m.load(2)?;
        m.call(MODEL, "isSubtype", PAIR, "Z")?;
        let next = m.branch(FALSE)?;
        m.ret("V")?;
        m.join(&[next])
    })?;
    size(m, 1)?;
    m.store(4, "I")?;
    let start = m.loop_start()?;
    m.load(4)?;
    let end = m.branch(FALSE)?;
    m.step(4, -1)?;
    m.load_all(&[0, 2, 1])?;
    m.item(4, TYPE)?;
    m.call(MODEL, "isSubtype", PAIR, "Z")?;
    let keep = m.branch(FALSE)?;
    m.load_all(&[1, 4])?;
    m.interface(LIST, "remove", &["I"], OBJ)?;
    m.pop()?;
    m.join(&[keep])?;
    m.repeat(start)?;
    m.join(&[end])?;
    // The class bound must precede all interface bounds.
    m.load_all(&[0, 2])?;
    m.call(MODEL, "asElement", &[TYPE], ELEMENT)?;
    m.store(5, ELEMENT)?;
    m.load(5)?;
    let other = m.branch(NULL)?;
    m.load(5)?;
    m.interface(ELEMENT, "getKind", &[], EK)?;
    m.call(EK, "isInterface", &[], "Z")?;
    let class = m.branch(FALSE)?;
    m.load_all(&[1, 2])?;
    m.change(LIST, "add")?;
    m.ret("V")?;
    m.join(&[other, class])?;
    m.load(1)?;
    m.integer(0)?;
    m.load(2)?;
    m.interface(LIST, "add", &["I", OBJ], "V")?;
    m.ret("V")
}
