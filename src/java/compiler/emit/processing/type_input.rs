//! Resolve encoded signatures relative to their lexical and module scopes.
use super::mirrors::{ARRAY, MISSING, WILD};
use super::*;
const MOD: &str = "UnjwModule";
const PKG: &str = "UnjwPackage";
const EK: &str = "javax/lang/model/element/ElementKind";
const SIG: &[&str] = &[STR, NODE];
const PRIMITIVE: &str = "javax/lang/model/type/PrimitiveType";
pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(0, "mirror", &[STR], TYPE, |m| {
        m.load_all(&[0, 1])?;
        m.null()?;
        m.call(MODEL, "mirror", SIG, TYPE)?;
        m.ret(TYPE)
    })?;
    b.method(0, "mirror", SIG, TYPE, mirror)?;
    b.method(0, "decorated", SIG, TYPE, decorated)?;
    b.method(STATIC, "lexical", SIG, TYPE, lexical)?;
    b.method(0, "declared", SIG, TYPE, declared)?;
    b.method(0, "inner", &[STR, NODE, "I"], TYPE, inner)?;
    b.method(0, "withOuter", &[REF, REF, STR], REF, with_outer)?;
    b.method(0, "resolveType", &[STR, NODE, LIST], TYPE, resolve)?;
    b.method(STATIC, "named", &[TYPE, STR], "Z", |m| {
        m.load(0)?;
        m.instance(REF)?;
        let other = m.branch(FALSE)?;
        m.load(0)?;
        m.cast(REF)?;
        m.read_from(REF, "decl", DECL)?;
        m.read_from(NODE, "name", STR)?;
        m.load(1)?;
        m.call(STR, "equals", &[OBJ], "Z")?;
        let different = m.branch(FALSE)?;
        m.load(0)?;
        m.cast(REF)?;
        m.read_from(REF, "args", LIST)?;
        m.interface(LIST, "isEmpty", &[], "Z")?;
        m.ret("Z")?;
        m.join(&[other, different])?;
        m.bool_result(false)
    })
}
fn starts(m: &mut Method, s: &str) -> Result<()> {
    m.load(1)?;
    m.literal(s)?;
    m.call(STR, "startsWith", &[STR], "Z")
}
fn ends(m: &mut Method, s: &str) -> Result<()> {
    m.load(1)?;
    m.literal(s)?;
    m.call(STR, "endsWith", &[STR], "Z")
}
fn array(m: &mut Method, from: i32) -> Result<()> {
    m.new_object(ARRAY)?;
    m.load_all(&[0, 1])?;
    m.integer(from)?;
    m.length(1)?;
    m.integer(2 - from)?;
    m.op(0x64, 2, 1)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.load(2)?;
    m.call(MODEL, "mirror", SIG, TYPE)?;
    m.init(ARRAY, &[TYPE])?;
    m.ret(TYPE)
}
fn mirror(m: &mut Method) -> Result<()> {
    starts(m, "@{")?;
    let annotated = m.branch(TRUE)?;
    starts(m, "^{")?;
    let simple = m.branch(FALSE)?;
    m.join(&[annotated])?;
    m.load_all(&[0, 1, 2])?;
    m.call(MODEL, "decorated", SIG, TYPE)?;
    m.ret(TYPE)?;
    m.join(&[simple])?;
    starts(m, "[")?;
    let plain = m.branch(FALSE)?;
    ends(m, "]")?;
    let incomplete = m.branch(FALSE)?;
    array(m, 1)?;
    m.join(&[plain, incomplete])?;
    m.load_all(&[1, 2])?;
    m.static_call(MODEL, "lexical", SIG, TYPE)?;
    m.store(3, TYPE)?;
    m.load(3)?;
    let unknown = m.branch(NULL)?;
    m.load(3)?;
    m.ret(TYPE)?;
    m.join(&[unknown])?;
    for (s, k) in [("", "NONE"), ("void", "VOID")] {
        m.load(1)?;
        m.equals(s)?;
        let next = m.branch(FALSE)?;
        m.load(0)?;
        m.constant(KIND, k)?;
        m.call(MODEL, "getNoType", &[KIND], NO_TYPE)?;
        m.ret(TYPE)?;
        m.join(&[next])?;
    }
    ends(m, "[]")?;
    let scalar = m.branch(FALSE)?;
    array(m, 0)?;
    m.join(&[scalar])?;
    for (prefix, position) in [("?", 0), ("? extends ", 1), ("? super ", 2)] {
        if position == 0 {
            m.load(1)?;
            m.equals(prefix)?;
        } else {
            starts(m, prefix)?;
        }
        let other = m.branch(FALSE)?;
        m.new_object(WILD)?;
        for i in 1..=2 {
            if i == position {
                m.load_all(&[0, 1])?;
                m.substring(prefix.len())?;
                m.load(2)?;
                m.call(MODEL, "mirror", SIG, TYPE)?;
            } else {
                m.null()?;
            }
        }
        m.init(WILD, &[TYPE, TYPE])?;
        m.ret(TYPE)?;
        m.join(&[other])?;
    }
    m.load(1)?;
    m.integer('.' as i32)?;
    m.call(STR, "indexOf", &["I"], "I")?;
    let qualified = m.branch(0x9c)?;
    for k in [
        "BYTE", "SHORT", "INT", "LONG", "FLOAT", "DOUBLE", "BOOLEAN", "CHAR",
    ] {
        m.load(1)?;
        m.literal(k)?;
        m.call(STR, "equalsIgnoreCase", &[STR], "Z")?;
        let other = m.branch(FALSE)?;
        m.load(0)?;
        m.constant(KIND, k)?;
        m.call(MODEL, "getPrimitiveType", &[KIND], PRIMITIVE)?;
        m.ret(TYPE)?;
        m.join(&[other])?;
    }
    m.join(&[qualified])?;
    m.load_all(&[0, 1, 2])?;
    m.call(MODEL, "declared", SIG, TYPE)?;
    m.ret(TYPE)
}
fn lexical(m: &mut Method) -> Result<()> {
    m.empty_local(2, "java/util/Iterator")?;
    m.empty_local(3, ELEMENT)?;
    let start = m.loop_start()?;
    m.load(1)?;
    let root = m.branch(NULL)?;
    m.load(1)?;
    m.read_from(NODE, "params", LIST)?;
    m.for_each(2, |m| {
        m.next(2)?;
        m.cast(ELEMENT)?;
        m.store(3, ELEMENT)?;
        m.load(3)?;
        m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
        m.load(0)?;
        m.interface(NAME, "contentEquals", &[SEQ], "Z")?;
        let other = m.branch(FALSE)?;
        m.load(3)?;
        m.interface(ELEMENT, "asType", &[], TYPE)?;
        m.ret(TYPE)?;
        m.join(&[other])
    })?;
    m.load(1)?;
    m.read_from(NODE, "owner", NODE)?;
    m.store(1, NODE)?;
    m.repeat(start)?;
    m.join(&[root])?;
    m.null()?;
    m.ret(TYPE)
}
fn deferred_size(m: &mut Method) -> Result<()> {
    m.get("deferred", LIST)?;
    m.interface(LIST, "size", &[], "I")
}
fn decorated(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.integer('}' as i32)?;
    m.call(STR, "indexOf", &["I"], "I")?;
    m.store(3, "I")?;
    m.load(1)?;
    m.integer(2)?;
    m.load(3)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    for (a, b) in [("%2C", ","), ("%3C", "<"), ("%3E", ">"), ("%7D", "}")] {
        m.literal(a)?;
        m.literal(b)?;
        m.call(STR, "replace", &[SEQ, SEQ], STR)?;
    }
    m.static_call(MODEL, "decode", &[STR], STR)?;
    m.store(4, STR)?;
    m.step(3, 1)?;
    m.load_all(&[1, 3])?;
    m.call(STR, "substring", &["I"], STR)?;
    m.store(5, STR)?;
    starts(m, "^{")?;
    let annotated = m.branch(FALSE)?;
    for (name, slot) in [(4, 6), (5, 7)] {
        m.load_all(&[0, name, 2])?;
        m.call(MODEL, "mirror", SIG, TYPE)?;
        m.cast(REF)?;
        m.store(slot, REF)?;
    }
    m.load_all(&[0, 7, 6])?;
    m.null()?;
    m.call(MODEL, "withOuter", &[REF, REF, STR], REF)?;
    m.ret(TYPE)?;
    m.end_scope(6);
    m.join(&[annotated])?;
    // Reserve this position before entering nested types so diagnostics
    // retain source order even though the target must be constructed first.
    deferred_size(m)?;
    m.store(6, "I")?;
    m.load_all(&[0, 5, 2])?;
    m.call(MODEL, "mirror", SIG, TYPE)?;
    m.cast(MIRROR)?;
    m.store(7, MIRROR)?;
    m.int_local(8, 0)?;
    m.load(4)?;
    round_input::split(m, ";")?;
    m.for_each(9, |m| {
        deferred_size(m)?;
        m.store(8, "I")?;
        m.load(7)?;
        m.read_from(ANNOTATED, "annotations", LIST)?;
        m.load_all(&[0, 2, 7])?;
        m.next(9)?;
        m.cast(STR)?;
        m.literal("[|]")?;
        m.call(STR, "split", &[STR], STRINGS)?;
        m.load(6)?;
        m.call(MODEL, "annotation", &[NODE, ANNOTATED, STRINGS, "I"], USE)?;
        m.change(LIST, "add")?;
        deferred_size(m)?;
        m.load(8)?;
        let known = m.branch(0xa4)?;
        m.step(6, 1)?;
        m.join(&[known])
    })?;
    m.load(7)?;
    m.ret(TYPE)
}
fn declared(m: &mut Method) -> Result<()> {
    m.create(ARRAY_LIST)?;
    m.store(3, LIST)?;
    m.load(1)?;
    m.integer('<' as i32)?;
    m.call(STR, "indexOf", &["I"], "I")?;
    m.store(4, "I")?;
    m.load(4)?;
    m.store(5, "I")?;
    m.step(5, 1)?;
    m.int_local(6, 0)?;
    m.load(5)?;
    m.store(7, "I")?;
    m.int_local(8, 0)?;
    m.load(4)?;
    let raw = m.branch(0x9b)?;
    let start = m.loop_start()?;
    m.load(7)?;
    m.length(1)?;
    let done = m.branch(0xa2)?;
    m.char_at(1, 7)?;
    m.store(8, "I")?;
    m.load(6)?;
    let nested = m.branch(TRUE)?;
    m.load(8)?;
    m.integer(',' as i32)?;
    let comma = m.branch(0x9f)?;
    m.load(8)?;
    m.integer('>' as i32)?;
    let ordinary = m.branch(0xa0)?;
    m.join(&[comma])?;
    m.load_all(&[3, 0, 1, 5, 7])?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.load(2)?;
    m.call(MODEL, "mirror", SIG, TYPE)?;
    m.change(LIST, "add")?;
    m.load(7)?;
    m.store(5, "I")?;
    m.step(5, 1)?;
    m.load(8)?;
    m.integer('>' as i32)?;
    let next = m.branch(0xa0)?;
    m.load(5)?;
    m.length(1)?;
    let last = m.branch(0xa2)?;
    m.char_at(1, 5)?;
    m.integer('.' as i32)?;
    let end = m.branch(0xa0)?;
    m.load_all(&[0, 1, 2, 5])?;
    m.call(MODEL, "inner", &[STR, NODE, "I"], TYPE)?;
    m.ret(TYPE)?;
    m.join(&[nested, ordinary, next, last, end])?;
    for (ch, delta) in [('<', 1), ('>', -1)] {
        m.load(8)?;
        m.integer(ch as i32)?;
        let skip = m.branch(0xa0)?;
        m.step(6, delta)?;
        m.join(&[skip])?;
    }
    m.step(7, 1)?;
    m.repeat(start)?;
    m.join(&[done])?;
    m.load(1)?;
    m.integer(0)?;
    m.load(4)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.store(1, STR)?;
    m.join(&[raw])?;
    m.load_all(&[0, 1, 2, 3])?;
    m.call(MODEL, "resolveType", &[STR, NODE, LIST], TYPE)?;
    m.ret(TYPE)
}
fn inner(m: &mut Method) -> Result<()> {
    m.load_all(&[0, 1])?;
    m.integer(0)?;
    m.load(3)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.load(2)?;
    m.call(MODEL, "mirror", SIG, TYPE)?;
    m.cast(REF)?;
    m.store(4, REF)?;
    m.step(3, 1)?;
    m.load_all(&[1, 3])?;
    m.call(STR, "substring", &["I"], STR)?;
    m.store(5, STR)?;
    m.load(5)?;
    m.integer('<' as i32)?;
    m.call(STR, "indexOf", &["I"], "I")?;
    m.store(6, "I")?;
    m.load(5)?;
    m.store(7, STR)?;
    m.load(6)?;
    let raw = m.branch(0x9b)?;
    m.load(5)?;
    m.integer(0)?;
    m.load(6)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.store(7, STR)?;
    m.join(&[raw])?;
    m.load(4)?;
    m.read_from(REF, "decl", DECL)?;
    m.read_from(NODE, "name", STR)?;
    m.append(".")?;
    m.store(8, STR)?;
    m.load_all(&[0, 0, 8, 5])?;
    m.concat()?;
    m.load(2)?;
    m.call(MODEL, "mirror", SIG, TYPE)?;
    m.cast(REF)?;
    m.load_all(&[4, 8, 7])?;
    m.concat()?;
    m.call(MODEL, "withOuter", &[REF, REF, STR], REF)?;
    m.ret(TYPE)
}
fn with_outer(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.read_from(REF, "decl", DECL)?;
    m.store(4, DECL)?;
    m.load(4)?;
    m.read_from(NODE, "flags", SET)?;
    m.constant("javax/lang/model/element/Modifier", "STATIC")?;
    m.interface(SET, "contains", &[OBJ], "Z")?;
    let member = m.branch(FALSE)?;
    m.load(1)?;
    m.ret(REF)?;
    m.join(&[member])?;
    m.load(3)?;
    let explicit = m.branch(NULL)?;
    m.load(1)?;
    m.read_from(REF, "outer", REF)?;
    let top = m.branch(NULL)?;
    m.load(4)?;
    m.read_from(NODE, "name", STR)?;
    m.load(3)?;
    m.call(STR, "equals", &[OBJ], "Z")?;
    let immediate = m.branch(TRUE)?;
    m.load_all(&[0, 1])?;
    m.read_from(REF, "outer", REF)?;
    m.load_all(&[2, 3])?;
    m.call(MODEL, "withOuter", &[REF, REF, STR], REF)?;
    m.store(2, REF)?;
    m.join(&[explicit, top, immediate])?;
    m.new_object(REF)?;
    m.load_all(&[4, 1])?;
    m.read_from(REF, "args", LIST)?;
    m.load(2)?;
    m.init(REF, &[DECL, LIST, REF])?;
    m.ret(REF)
}
fn resolve(m: &mut Method) -> Result<()> {
    m.load_all(&[0, 2])?;
    m.call(MODEL, "context", &[NODE], MOD)?;
    m.store(4, MOD)?;
    starts(m, "~")?;
    m.store(5, "Z")?;
    m.load(5)?;
    let qualified = m.branch(FALSE)?;
    m.load(1)?;
    m.substring(1)?;
    m.store(1, STR)?;
    m.join(&[qualified])?;
    m.load(2)?;
    let platform = m.branch(NULL)?;
    m.get("owners", MAP)?;
    m.load(1)?;
    m.interface(MAP, "containsKey", &[OBJ], "Z")?;
    let known = m.branch(TRUE)?;
    m.load(1)?;
    m.store(6, STR)?;
    m.load(5)?;
    let full = m.branch(FALSE)?;
    m.load_all(&[1, 1])?;
    m.integer('.' as i32)?;
    m.call(STR, "lastIndexOf", &["I"], "I")?;
    m.integer(1)?;
    m.op(0x60, 2, 1)?;
    m.call(STR, "substring", &["I"], STR)?;
    m.store(6, STR)?;
    m.join(&[full])?;
    m.new_object(MISSING)?;
    m.new_object(DECL)?;
    m.load(0)?;
    m.load_all(&[0, 4, 1])?;
    m.static_call(MODEL, "prefix", &[STR], STR)?;
    m.call(MODEL, "pkg", &[MOD, STR], PKG)?;
    m.constant(EK, "CLASS")?;
    m.load(6)?;
    m.literal("java.lang.Object")?;
    m.init(DECL, &[MODEL, NODE, EK, STR, STR])?;
    m.load(3)?;
    m.init(MISSING, &[DECL, LIST])?;
    m.ret(TYPE)?;
    m.end_scope(6);
    m.join(&[platform, known])?;
    m.new_object(REF)?;
    m.load_all(&[0, 4, 1])?;
    m.constant(EK, "CLASS")?;
    m.call(MODEL, "external", &[MOD, STR, EK], DECL)?;
    m.load(3)?;
    m.init(REF, &[DECL, LIST])?;
    m.ret(TYPE)
}
