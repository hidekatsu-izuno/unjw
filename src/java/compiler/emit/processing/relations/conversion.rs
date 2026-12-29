//! Subtyping, wildcard containment and assignment conversion.
use super::*;
const WRAPPERS: [(&str, &str); 8] = [
    ("BYTE", "java.lang.Byte"),
    ("SHORT", "java.lang.Short"),
    ("INT", "java.lang.Integer"),
    ("LONG", "java.lang.Long"),
    ("CHAR", "java.lang.Character"),
    ("BOOLEAN", "java.lang.Boolean"),
    ("FLOAT", "java.lang.Float"),
    ("DOUBLE", "java.lang.Double"),
];
pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(0, "subtype", PAIR, "Z", subtype)?;
    b.method(STATIC, "widen", PAIR, "Z", widen)?;
    b.method(0, "declaredSubtype", &[REF, REF, "Z"], "Z", declared)?;
    b.method(0, "containedArguments", &[LIST, LIST], "Z", arguments)?;
    b.method(0, "assignable", PAIR, "Z", assignable)?;
    b.method(0, "containsType", PAIR, "Z", contains)?;
    b.method(STATIC, "reference", &[TYPE], "Z", |m| {
        let mut refs = vec![];
        for ty in [DT, AT, TV] {
            refs.push(is(m, 0, ty, true)?);
        }
        m.bool_result(false)?;
        m.join(&refs)?;
        m.bool_result(true)
    })?;
    b.method(PUBLIC, "boxedClass", &[PT], TE, |m| {
        for (k, name) in WRAPPERS {
            kind(m, 1)?;
            m.constant(KIND, k)?;
            let other = m.branch(DIFFERENT)?;
            m.load(0)?;
            m.literal(name)?;
            m.constant(EK, "CLASS")?;
            m.call(MODEL, "external", &[STR, EK], DECL)?;
            m.ret(TE)?;
            m.join(&[other])?;
        }
        invalid(m, 1, "")
    })?;
    b.method(STATIC, "unbox", &[TYPE], PT, |m| {
        for (k, name) in WRAPPERS {
            named(m, 0, name)?;
            let other = m.branch(FALSE)?;
            m.new_object(PRIMITIVE)?;
            m.constant(KIND, k)?;
            m.init(PRIMITIVE, &[KIND])?;
            m.ret(PT)?;
            m.join(&[other])?;
        }
        m.null()?;
        m.ret(PT)
    })?;
    b.method(PUBLIC, "unboxedType", &[TYPE], PT, |m| {
        m.load(1)?;
        m.static_call(MODEL, "unbox", &[TYPE], PT)?;
        m.store(2, PT)?;
        m.load(2)?;
        let found = m.branch(NONNULL)?;
        invalid(m, 1, "")?;
        m.join(&[found])?;
        m.load(2)?;
        m.ret(PT)
    })
}
fn subtype(m: &mut Method) -> Result<()> {
    m.load_all(&[0, 1, 2])?;
    m.call(MODEL, "isSameType", PAIR, "Z")?;
    let different = m.branch(FALSE)?;
    m.bool_result(true)?;
    m.join(&[different])?;
    kind(m, 1)?;
    m.constant(KIND, "NULL")?;
    let nonnull = m.branch(DIFFERENT)?;
    m.load(2)?;
    m.static_call(MODEL, "reference", &[TYPE], "Z")?;
    m.ret("Z")?;
    m.join(&[nonnull])?;
    m.empty_local(3, "java/util/Iterator")?;
    for i in [2, 1] {
        let other = is(m, i, BOUNDS, false)?;
        field(m, i, BOUNDS, "bounds", LIST)?;
        m.for_each(3, |m| {
            m.load(0)?;
            for j in [1, 2] {
                if j == i {
                    m.next(3)?;
                    m.cast(TYPE)?;
                } else {
                    m.load(j)?;
                }
            }
            m.call(MODEL, "isSubtype", PAIR, "Z")?;
            let next = m.branch(if i == 2 { TRUE } else { FALSE })?;
            m.bool_result(i == 1)?;
            m.join(&[next])
        })?;
        m.bool_result(i == 2)?;
        m.join(&[other])?;
    }
    let other = is(m, 1, ARRAY, false)?;
    named(m, 2, "java.lang.Cloneable")?;
    let cloneable = m.branch(TRUE)?;
    named(m, 2, "java.io.Serializable")?;
    let ordinary = m.branch(FALSE)?;
    m.join(&[cloneable])?;
    m.bool_result(true)?;
    m.join(&[other, ordinary])?;
    kind(m, 1)?;
    m.call(KIND, "isPrimitive", &[], "Z")?;
    let reference = m.branch(FALSE)?;
    m.load_all(&[1, 2])?;
    m.static_call(MODEL, "widen", PAIR, "Z")?;
    m.ret("Z")?;
    m.join(&[reference])?;
    let a = is(m, 1, AT, false)?;
    let b = is(m, 2, AT, false)?;
    interface(m, 1, AT, "getComponentType", TYPE)?;
    m.store(1, TYPE)?;
    kind(m, 1)?;
    m.call(KIND, "isPrimitive", &[], "Z")?;
    let primitive = m.branch(TRUE)?;
    m.load_all(&[0, 1])?;
    interface(m, 2, AT, "getComponentType", TYPE)?;
    m.call(MODEL, "isSubtype", PAIR, "Z")?;
    m.ret("Z")?;
    m.join(&[primitive])?;
    m.bool_result(false)?;
    m.join(&[a, b])?;
    let other = is(m, 1, TV, false)?;
    m.load(0)?;
    interface(m, 1, TV, "getUpperBound", TYPE)?;
    m.load(2)?;
    m.call(MODEL, "isSubtype", PAIR, "Z")?;
    m.ret("Z")?;
    m.join(&[other])?;
    named(m, 2, "java.lang.Object")?;
    let other = m.branch(FALSE)?;
    m.load(1)?;
    m.static_call(MODEL, "reference", &[TYPE], "Z")?;
    m.ret("Z")?;
    m.join(&[other])?;
    let a = is(m, 1, REF, false)?;
    let b = is(m, 2, REF, false)?;
    hierarchy(m, false)?;
    m.ret("Z")?;
    m.join(&[a, b])?;
    m.bool_result(false)
}
fn hierarchy(m: &mut Method, raw: bool) -> Result<()> {
    m.load(0)?;
    for i in [1, 2] {
        m.load(i)?;
        m.cast(REF)?;
    }
    m.integer(i32::from(raw))?;
    m.call(MODEL, "declaredSubtype", &[REF, REF, "Z"], "Z")
}
fn widen(m: &mut Method) -> Result<()> {
    // char widens to the same targets as short, never to short itself.
    let order = ["BYTE", "SHORT", "INT", "LONG", "FLOAT", "DOUBLE"];
    for (i, source) in order.iter().enumerate().take(5) {
        kind(m, 0)?;
        m.constant(KIND, source)?;
        let mut matched = vec![m.branch(EQUAL)?];
        if *source == "SHORT" {
            kind(m, 0)?;
            m.constant(KIND, "CHAR")?;
            matched.push(m.branch(EQUAL)?);
        }
        let next = m.branch(0xa7)?;
        m.join(&matched)?;
        let mut yes = vec![];
        for target in &order[i + 1..] {
            kind(m, 1)?;
            m.constant(KIND, target)?;
            yes.push(m.branch(EQUAL)?);
        }
        m.bool_result(false)?;
        m.join(&yes)?;
        m.bool_result(true)?;
        m.join(&[next])?;
    }
    m.bool_result(false)
}
fn arguments(m: &mut Method) -> Result<()> {
    m.int_local(3, 0)?;
    m.load(2)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let raw = m.branch(TRUE)?;
    size(m, 1)?;
    size(m, 2)?;
    let mismatch = m.branch(0xa0)?;
    let start = m.loop_start()?;
    m.load(3)?;
    size(m, 1)?;
    let done = m.branch(0xa2)?;
    m.load(0)?;
    for i in [2, 1] {
        m.load(i)?;
        m.item(3, TYPE)?;
    }
    m.call(MODEL, "contains", PAIR, "Z")?;
    let different = m.branch(FALSE)?;
    m.step(3, 1)?;
    m.repeat(start)?;
    m.join(&[done, raw])?;
    m.bool_result(true)?;
    m.join(&[mismatch, different])?;
    m.bool_result(false)
}
// The unchecked conversion pass accepts only a raw occurrence of the
// target declaration. Ordinary subtyping must compare enclosing arguments.
fn declared(m: &mut Method) -> Result<()> {
    m.create(ARRAY_LIST)?;
    m.store(4, LIST)?;
    m.load_all(&[4, 1])?;
    m.change(LIST, "add")?;
    m.create("java/util/HashSet")?;
    m.store(5, SET)?;
    m.int_local(6, 0)?;
    m.empty_local(7, TYPE)?;
    m.empty_local(8, REF)?;
    field(m, 2, REF, "outer", REF)?;
    m.store(9, REF)?;
    let start = m.loop_start()?;
    m.load(6)?;
    size(m, 4)?;
    let done = m.branch(0xa2)?;
    m.load(4)?;
    m.item(6, TYPE)?;
    m.store(7, TYPE)?;
    m.step(6, 1)?;
    let other = is(m, 7, REF, false)?;
    m.load(7)?;
    m.cast(REF)?;
    m.store(8, REF)?;
    m.load(3)?;
    let normal = m.branch(FALSE)?;
    m.load(5)?;
    field(m, 8, REF, "decl", DECL)?;
    m.interface(SET, "add", &[OBJ], "Z")?;
    let seen = m.branch(FALSE)?;
    field(m, 8, REF, "decl", DECL)?;
    field(m, 2, REF, "decl", DECL)?;
    let parent = m.branch(DIFFERENT)?;
    field(m, 8, REF, "args", LIST)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let raw = m.branch(TRUE)?;
    let expand = m.branch(0xa7)?;
    m.join(&[normal])?;
    m.load_all(&[0, 7, 2])?;
    m.call(MODEL, "isSameType", PAIR, "Z")?;
    let exact = m.branch(TRUE)?;
    for i in [8, 2] {
        field(m, i, REF, "decl", DECL)?;
    }
    let different = m.branch(DIFFERENT)?;
    m.load(9)?;
    let top = m.branch(NULL)?;
    field(m, 8, REF, "outer", REF)?;
    let missing = m.branch(NULL)?;
    m.load(0)?;
    field(m, 8, REF, "outer", REF)?;
    m.load(9)?;
    m.call(MODEL, "isSubtype", PAIR, "Z")?;
    let unrelated = m.branch(FALSE)?;
    m.join(&[top])?;
    m.load(0)?;
    for i in [8, 2] {
        field(m, i, REF, "args", LIST)?;
    }
    m.call(MODEL, "containedArguments", &[LIST, LIST], "Z")?;
    let matched = m.branch(TRUE)?;
    m.join(&[other, different])?;
    m.load_all(&[5, 7])?;
    m.text()?;
    m.interface(SET, "add", &[OBJ], "Z")?;
    let duplicate = m.branch(FALSE)?;
    m.join(&[parent, expand])?;
    m.load_all(&[4, 0, 7])?;
    m.call(MODEL, "directSupertypes", &[TYPE], LIST)?;
    m.interface(LIST, "addAll", &["java/util/Collection"], "Z")?;
    m.pop()?;
    m.join(&[seen, missing, unrelated, duplicate])?;
    m.repeat(start)?;
    m.join(&[raw, exact, matched])?;
    m.bool_result(true)?;
    m.join(&[done])?;
    m.bool_result(false)
}
fn assignable(m: &mut Method) -> Result<()> {
    m.load_all(&[0, 1, 2])?;
    m.call(MODEL, "isSubtype", PAIR, "Z")?;
    let subtype = m.branch(TRUE)?;
    let other = is(m, 1, REF, false)?;
    let target = is(m, 2, REF, false)?;
    field(m, 2, REF, "args", LIST)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let empty = m.branch(TRUE)?;
    hierarchy(m, true)?;
    m.ret("Z")?;
    m.join(&[other, target, empty])?;
    let other = is(m, 1, PT, false)?;
    let target = is(m, 2, DT, false)?;
    m.load_all(&[0, 0, 1])?;
    m.cast(PT)?;
    m.call(MODEL, "boxedClass", &[PT], TE)?;
    m.interface(ELEMENT, "asType", &[], TYPE)?;
    m.load(2)?;
    m.call(MODEL, "isSubtype", PAIR, "Z")?;
    m.ret("Z")?;
    m.join(&[other, target])?;
    let reference = is(m, 2, PT, false)?;
    // Assignment can unbox a variable through its bound. unboxedType alone
    // requires a wrapper declaration.
    let direct = is(m, 1, TV, false)?;
    m.load_all(&[0, 1])?;
    m.call(MODEL, "erasure", &[TYPE], TYPE)?;
    m.store(1, TYPE)?;
    m.join(&[direct])?;
    m.load(1)?;
    m.static_call(MODEL, "unbox", &[TYPE], PT)?;
    m.store(1, TYPE)?;
    m.load(1)?;
    let missing = m.branch(NULL)?;
    m.load_all(&[0, 1, 2])?;
    m.call(MODEL, "isSubtype", PAIR, "Z")?;
    m.ret("Z")?;
    m.join(&[reference, missing])?;
    m.bool_result(false)?;
    m.join(&[subtype])?;
    m.bool_result(true)
}
fn contains(m: &mut Method) -> Result<()> {
    let wildcard = is(m, 1, WILD, true)?;
    m.load_all(&[0, 1, 2])?;
    m.call(MODEL, "isSameType", PAIR, "Z")?;
    m.ret("Z")?;
    m.join(&[wildcard])?;
    field(m, 1, WILD, "upper", TYPE)?;
    m.store(3, TYPE)?;
    field(m, 1, WILD, "lower", TYPE)?;
    m.store(4, TYPE)?;
    m.load(4)?;
    let upper = m.branch(NULL)?;
    let plain = is(m, 2, WILD, false)?;
    field(m, 2, WILD, "lower", TYPE)?;
    m.store(2, TYPE)?;
    m.load(2)?;
    let absent = m.branch(NULL)?;
    m.join(&[plain])?;
    m.load_all(&[0, 4, 2])?;
    m.call(MODEL, "isSubtype", PAIR, "Z")?;
    m.ret("Z")?;
    m.join(&[absent])?;
    m.bool_result(false)?;
    m.join(&[upper])?;
    m.load(3)?;
    let any = m.branch(NULL)?;
    let plain = is(m, 2, WILD, false)?;
    field(m, 2, WILD, "upper", TYPE)?;
    m.store(2, TYPE)?;
    m.load(2)?;
    let known = m.branch(NONNULL)?;
    object(m)?;
    m.store(2, TYPE)?;
    m.join(&[known, plain])?;
    m.load_all(&[0, 2, 3])?;
    m.call(MODEL, "isSubtype", PAIR, "Z")?;
    m.ret("Z")?;
    m.join(&[any])?;
    m.bool_result(true)
}
