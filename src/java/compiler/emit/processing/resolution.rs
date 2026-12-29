//! Enter binary declarations on demand and revisit missing annotation types
//! after later rounds add sources. Never publish error symbols as declarations.
use super::model::DEFERRED;
use super::*;
const EK: &str = "javax/lang/model/element/ElementKind";
const MOD: &str = "UnjwModule";
const PKG: &str = "UnjwPackage";
const MODULE: &str = "javax/lang/model/element/ModuleElement";
const TYPE_ELEMENT: &str = "javax/lang/model/element/TypeElement";
const HASH: &str = "java/util/HashMap";
const EXTERNAL: &[&str] = &[MOD, STR, EK];

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(0, "external", &[STR, EK], DECL, |m| {
        m.load(0)?;
        m.get("current", MOD)?;
        m.load_all(&[1, 2])?;
        m.call(MODEL, "external", EXTERNAL, DECL)?;
        m.ret(DECL)
    })?;
    b.method(0, "external", EXTERNAL, DECL, external)?;
    b.method(
        0,
        "annotation",
        &[NODE, ANNOTATED, STRINGS, "I"],
        USE,
        annotation,
    )?;
    b.method(0, "errorSymbol", &[MOD, STR, STR], DECL, symbol)?;
    b.method(
        0,
        "defer",
        &[NODE, ANNOTATED, STRINGS, "I", USE],
        USE,
        defer,
    )?;
    b.method(0, "resolveDeferred", &[], "V", resolve)?;
    b.method(0, "resolveOne", &["I", MAP], "V", one)?;
    b.method(0, "restoreAnnotations", &[NODE, MAP], "Z", restore)
}
fn external(m: &mut Method) -> Result<()> {
    m.load_all(&[1, 2])?;
    m.call(MOD, "has", &[STR], "Z")?;
    let local = m.branch(TRUE)?;
    m.get("owners", MAP)?;
    m.load(2)?;
    m.interface(MAP, "containsKey", &[OBJ], "Z")?;
    let unknown = m.branch(FALSE)?;
    m.get("owners", MAP)?;
    m.map_get(2, MOD)?;
    m.store(1, MOD)?;
    m.join(&[local, unknown])?;
    m.load(1)?;
    m.read_from(MOD, "declarations", MAP)?;
    m.map_get(2, DECL)?;
    m.store(4, DECL)?;
    m.load(4)?;
    let missing = m.branch(NULL)?;
    m.load(4)?;
    m.ret(DECL)?;
    m.join(&[missing])?;
    m.load(1)?;
    m.read_from(MOD, "binaries", MAP)?;
    m.map_get(2, STR)?;
    m.store(5, STR)?;
    m.load(5)?;
    let synthetic = m.branch(NULL)?;
    m.load(0)?;
    m.load(5)?;
    m.literal("\u{c}")?;
    m.integer(-1)?;
    m.call(STR, "split", &[STR, "I"], STRINGS)?;
    m.static_call("java/util/Arrays", "asList", &["[Ljava/lang/Object;"], LIST)?;
    m.integer(1)?;
    m.call(MODEL, "enter", &[LIST, "Z"], "V")?;
    m.load(1)?;
    m.read_from(MOD, "declarations", MAP)?;
    m.map_get(2, DECL)?;
    m.ret(DECL)?;
    m.join(&[synthetic])?;
    m.literal("")?;
    m.store(6, STR)?;
    m.load(2)?;
    m.equals("java.lang.Object")?;
    let object = m.branch(TRUE)?;
    m.load(3)?;
    m.call(EK, "isInterface", &[], "Z")?;
    let interface = m.branch(TRUE)?;
    m.literal("java.lang.Object")?;
    m.store(6, STR)?;
    m.join(&[object, interface])?;
    m.new_object(DECL)?;
    m.load(0)?;
    m.load_all(&[0, 1, 2])?;
    m.static_call(MODEL, "prefix", &[STR], STR)?;
    m.call(MODEL, "pkg", &[MOD, STR], PKG)?;
    m.load_all(&[3, 2, 6])?;
    m.init(DECL, &[MODEL, NODE, EK, STR, STR])?;
    m.store(4, DECL)?;
    m.load(1)?;
    m.read_from(MOD, "declarations", MAP)?;
    m.load_all(&[2, 4])?;
    m.map_put()?;
    m.load_all(&[0, 1, 2])?;
    m.call(MODEL, "index", &[MOD, STR], "V")?;
    m.load(4)?;
    m.ret(DECL)
}

fn annotation(m: &mut Method) -> Result<()> {
    m.load_all(&[0, 1])?;
    m.call(MODEL, "context", &[NODE], MOD)?;
    m.store(5, MOD)?;
    m.string_at(3, 0)?;
    m.store(6, STR)?;
    m.load(3)?;
    m.op(0xbe, 1, 1)?;
    m.integer(2)?;
    let short = m.branch(0xa4)?;
    m.string_at(3, 2)?;
    m.literal("@written=")?;
    m.call(STR, "startsWith", &[STR], "Z")?;
    let written = m.branch(TRUE)?;
    m.join(&[short])?;
    m.new_object(USE)?;
    m.load_all(&[0, 5, 6])?;
    m.constant(EK, "ANNOTATION_TYPE")?;
    m.call(MODEL, "external", EXTERNAL, DECL)?;
    m.load(3)?;
    m.init(USE, &[DECL, STRINGS])?;
    m.ret(USE)?;
    m.join(&[written])?;
    // A declaration in an unreadable module cannot satisfy this use.
    m.load_all(&[0, 5, 6])?;
    m.call(MODEL, "getTypeElement", &[MODULE, SEQ], TYPE_ELEMENT)?;
    m.cast(DECL)?;
    m.store(7, DECL)?;
    m.load(7)?;
    let missing = m.branch(NULL)?;
    m.new_object(USE)?;
    m.load_all(&[7, 3])?;
    m.init(USE, &[DECL, STRINGS])?;
    m.ret(USE)?;
    m.join(&[missing])?;
    m.load_all(&[0, 1, 2, 3, 4])?;
    m.new_object(USE)?;
    m.load_all(&[0, 5, 6])?;
    m.string_at(3, 2)?;
    m.substring(9)?;
    m.static_call(MODEL, "decode", &[STR], STR)?;
    m.call(MODEL, "errorSymbol", &[MOD, STR, STR], DECL)?;
    m.load(3)?;
    m.init(USE, &[DECL, STRINGS])?;
    m.call(MODEL, "defer", &[NODE, ANNOTATED, STRINGS, "I", USE], USE)?;
    m.ret(USE)
}
fn symbol(m: &mut Method) -> Result<()> {
    m.get("errors", MAP)?;
    m.map_get(1, MAP)?;
    m.store(4, MAP)?;
    m.load(4)?;
    let known = m.branch(NONNULL)?;
    m.create(HASH)?;
    m.store(4, MAP)?;
    m.get("errors", MAP)?;
    m.load_all(&[1, 4])?;
    m.map_put()?;
    m.join(&[known])?;
    m.load(2)?;
    m.append("|")?;
    m.load(3)?;
    m.concat()?;
    m.store(5, STR)?;
    m.load(4)?;
    m.map_get(5, DECL)?;
    m.store(6, DECL)?;
    m.load(6)?;
    let create = m.branch(NULL)?;
    m.load(6)?;
    m.ret(DECL)?;
    m.join(&[create])?;
    m.load(2)?;
    m.static_call(MODEL, "prefix", &[STR], STR)?;
    m.store(7, STR)?;
    m.load(1)?;
    m.read_from(MOD, "packages", MAP)?;
    m.map_get(7, PKG)?;
    m.store(8, PKG)?;
    m.load(8)?;
    let attached = m.branch(NONNULL)?;
    m.new_object(PKG)?;
    m.load(0)?;
    m.load(7)?;
    m.init(PKG, &[MODEL, STR])?;
    m.store(8, PKG)?;
    m.load_all(&[8, 1])?;
    m.put_on(PKG, "module", MOD)?;
    m.join(&[attached])?;
    m.new_object(DECL)?;
    m.load(0)?;
    m.load(8)?;
    m.constant(EK, "CLASS")?;
    m.load(3)?;
    m.literal("java.lang.Object")?;
    m.init(DECL, &[MODEL, NODE, EK, STR, STR])?;
    m.store(6, DECL)?;
    m.load(6)?;
    m.integer(1)?;
    m.put_on(DECL, "unresolved", "Z")?;
    m.load_all(&[4, 5, 6])?;
    m.map_put()?;
    m.load(6)?;
    m.ret(DECL)
}
fn defer(m: &mut Method) -> Result<()> {
    // Reading a cached bound again must not duplicate its diagnostic.
    m.empty_local(6, USE)?;
    m.get("deferred", LIST)?;
    m.for_each(7, |m| {
        m.next(7)?;
        m.cast(DEFERRED)?;
        m.read_from(DEFERRED, "use", USE)?;
        m.store(6, USE)?;
        for i in [6, 5] {
            m.load(i)?;
            m.read_from(USE, "symbolLocation", STR)?;
        }
        m.call(STR, "equals", &[OBJ], "Z")?;
        let other = m.branch(FALSE)?;
        m.load(6)?;
        m.ret(USE)?;
        m.join(&[other])
    })?;
    m.get("deferred", LIST)?;
    m.load(4)?;
    m.new_object(DEFERRED)?;
    m.load_all(&[1, 2, 3, 5])?;
    m.init(DEFERRED, &[NODE, ANNOTATED, STRINGS, USE])?;
    m.interface(LIST, "add", &["I", OBJ], "V")?;
    m.load(5)?;
    m.ret(USE)
}
fn resolve(m: &mut Method) -> Result<()> {
    m.create(HASH)?;
    m.store(1, MAP)?;
    m.get("deferred", LIST)?;
    m.interface(LIST, "size", &[], "I")?;
    m.store(2, "I")?;
    let start = m.loop_start()?;
    m.load(2)?;
    let done = m.branch(FALSE)?;
    m.step(2, -1)?;
    m.load_all(&[0, 2, 1])?;
    m.call(MODEL, "resolveOne", &["I", MAP], "V")?;
    m.repeat(start)?;
    m.join(&[done])?;
    m.load(1)?;
    m.interface(MAP, "isEmpty", &[], "Z")?;
    let changed = m.branch(FALSE)?;
    m.ret("V")?;
    m.join(&[changed])?;
    m.create(ARRAY_LIST)?;
    m.store(3, LIST)?;
    m.empty_local(4, NODE)?;
    m.get("pendingAnnotations", MAP)?;
    m.interface(MAP, "keySet", &[], SET)?;
    m.for_each(5, |m| {
        m.next(5)?;
        m.cast(NODE)?;
        m.store(4, NODE)?;
        m.load_all(&[0, 4, 1])?;
        m.call(MODEL, "restoreAnnotations", &[NODE, MAP], "Z")?;
        let pending = m.branch(FALSE)?;
        m.load_all(&[3, 4])?;
        m.change(LIST, "add")?;
        m.join(&[pending])
    })?;
    m.load(3)?;
    m.for_each(5, |m| {
        m.get("pendingAnnotations", MAP)?;
        m.next(5)?;
        m.interface(MAP, "remove", &[OBJ], OBJ)?;
        m.pop()
    })?;
    m.ret("V")
}
fn one(m: &mut Method) -> Result<()> {
    m.get("deferred", LIST)?;
    m.item(1, DEFERRED)?;
    m.store(3, DEFERRED)?;
    for (i, field, ty) in [
        (4, "node", NODE),
        (5, "parts", STRINGS),
        (6, "use", USE),
        (7, "target", ANNOTATED),
    ] {
        m.load(3)?;
        m.read_from(DEFERRED, field, ty)?;
        m.store(i, ty)?;
    }
    m.load_all(&[0, 0, 4])?;
    m.call(MODEL, "context", &[NODE], MOD)?;
    m.string_at(5, 0)?;
    m.call(MODEL, "getTypeElement", &[MODULE, SEQ], TYPE_ELEMENT)?;
    m.cast(DECL)?;
    m.store(8, DECL)?;
    m.load(8)?;
    let found = m.branch(NONNULL)?;
    m.ret("V")?;
    m.join(&[found])?;
    m.new_object(USE)?;
    m.load_all(&[8, 5])?;
    m.init(USE, &[DECL, STRINGS])?;
    m.store(9, USE)?;
    m.load(7)?;
    m.read_from(ANNOTATED, "annotations", LIST)?;
    m.store(10, LIST)?;
    m.int_local(11, -1)?;
    m.load_all(&[7, 4])?;
    let type_use = m.branch(DIFFERENT)?;
    m.load_all(&[2, 6, 9])?;
    m.map_put()?;
    let mapped = m.branch(0xa7)?;
    m.join(&[type_use])?;
    m.load_all(&[10, 6])?;
    m.interface(LIST, "indexOf", &[OBJ], "I")?;
    m.store(11, "I")?;
    m.load(11)?;
    let absent = m.branch(0x9b)?;
    m.load_all(&[10, 11, 9])?;
    m.interface(LIST, "set", &["I", OBJ], OBJ)?;
    m.pop()?;
    m.join(&[mapped, absent])?;
    m.get("deferred", LIST)?;
    m.load(1)?;
    m.interface(LIST, "remove", &["I"], OBJ)?;
    m.pop()?;
    m.ret("V")
}
// Restore original order before filtering by @Target. Generated record
// members share source annotations, each with its own applicable targets.
fn restore(m: &mut Method) -> Result<()> {
    m.get("pendingAnnotations", MAP)?;
    m.map_get(1, LIST)?;
    m.store(3, LIST)?;
    for i in 4..=6 {
        m.int_local(i, 0)?;
    }
    m.empty_local(7, USE)?;
    m.empty_local(8, USE)?;
    let start = m.loop_start()?;
    m.load_all(&[6, 3])?;
    m.interface(LIST, "size", &[], "I")?;
    let done = m.branch(0xa2)?;
    m.load(3)?;
    m.item(6, USE)?;
    m.store(7, USE)?;
    m.load(2)?;
    m.map_get(7, USE)?;
    m.store(8, USE)?;
    m.load(8)?;
    let same = m.branch(NULL)?;
    m.load_all(&[3, 6, 8])?;
    m.interface(LIST, "set", &["I", OBJ], OBJ)?;
    m.pop()?;
    m.int_local(4, 1)?;
    let replaced = m.branch(0xa7)?;
    m.join(&[same])?;
    m.load(7)?;
    m.read_from(USE, "type", DECL)?;
    m.read_from(DECL, "unresolved", "Z")?;
    let known = m.branch(FALSE)?;
    m.int_local(5, 1)?;
    m.join(&[replaced, known])?;
    m.step(6, 1)?;
    m.repeat(start)?;
    m.join(&[done])?;
    m.load(4)?;
    let changed = m.branch(TRUE)?;
    m.bool_result(false)?;
    m.join(&[changed])?;
    m.load(1)?;
    m.read_from(ANNOTATED, "annotations", LIST)?;
    m.store(9, LIST)?;
    m.load(9)?;
    m.interface(LIST, "clear", &[], "V")?;
    m.load_all(&[9, 3])?;
    m.interface(LIST, "addAll", &["java/util/Collection"], "Z")?;
    m.pop()?;
    m.load(1)?;
    m.read_from(NODE, "typeUses", LIST)?;
    m.interface(LIST, "clear", &[], "V")?;
    for method in ["groupRepeated", "separateTypeUses"] {
        m.load_all(&[0, 1])?;
        m.call(MODEL, method, &[NODE], "V")?;
    }
    m.load(5)?;
    m.integer(1)?;
    m.op(0x82, 2, 1)?;
    m.ret("Z")
}
