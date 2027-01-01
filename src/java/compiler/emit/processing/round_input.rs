//! Read the declaration stream from the in-process compiler. Register binary
//! names and module descriptors before entering any source declarations.
use super::*;
const MOD: &str = "UnjwModule";
const PKG: &str = "UnjwPackage";
const LINKED: &str = "java/util/LinkedHashMap";
const METHOD: &str = "UnjwExecutable";
const TYPE_ELEMENT: &str = "javax/lang/model/element/TypeElement";

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(0, "readRound", &[], "V", |m| {
        m.load(0)?;
        m.path("/generated/.unjw-round")?;
        m.static_call(files::FILES, "readAllLines", &[files::PATH], LIST)?;
        m.call(MODEL, "enterRound", &[LIST], "V")?;
        m.ret("V")
    })?;
    b.method(0, "enterRound", &[LIST], "V", read)?;
    // A compiler task owns its model. Unlike a processor launched by the
    // build tool it has no private /generated directory.
    b.method(PUBLIC | STATIC, "forTask", &[STR, "Z"], MODEL, |m| {
        m.create(MODEL)?;
        m.store(2, MODEL)?;
        m.load_all(&[2, 1])?;
        m.put_on(MODEL, "moduleAware", "Z")?;
        m.load_all(&[2, 0])?;
        split(m, "\n")?;
        m.call(MODEL, "enterRound", &[LIST], "V")?;
        m.load(2)?;
        m.ret(MODEL)
    })?;
    b.method(PUBLIC, "roots", &[], SET, |m| {
        m.get("round", ROUND_ENV)?;
        m.call(ROUND_ENV, "getRootElements", &[], SET)?;
        m.ret(SET)
    })?;
    b.method(0, "binaryHeader", &[STR, MAP], "V", binary)?;
    b.method(0, "moduleHeader", &[STRINGS], "V", module)?;
    b.method(0, "enterAnnotations", &[NODE, STR], "V", annotations)?;
    b.method(0, "indexAnnotations", &[NODE], "V", index)
}
pub(super) fn fields(m: &mut Method) -> Result<()> {
    m.literal("\t")?;
    m.integer(-1)?;
    m.call(STR, "split", &[STR, "I"], STRINGS)
}
pub(super) fn split(m: &mut Method, separator: &str) -> Result<()> {
    m.literal(separator)?;
    m.call(STR, "split", &[STR], STRINGS)?;
    m.static_call("java/util/Arrays", "asList", &["[Ljava/lang/Object;"], LIST)
}
pub(super) fn decoded(m: &mut Method, index: u16, field: i32) -> Result<()> {
    m.string_at(index, field)?;
    m.static_call(MODEL, "decode", &[STR], STR)
}
pub(super) fn list_in_map(m: &mut Method, map: u16, key: u16, local: u16) -> Result<()> {
    m.load(map)?;
    m.map_get(key, LIST)?;
    m.store(local, LIST)?;
    m.load(local)?;
    let known = m.branch(NONNULL)?;
    m.create(ARRAY_LIST)?;
    m.store(local, LIST)?;
    m.load_all(&[map, key, local])?;
    m.map_put()?;
    m.join(&[known])
}

fn read(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.integer(0)?;
    m.integer(0)?;
    m.call(MODEL, "beginRound", &["Z", "Z"], "V")?;
    m.create(LINKED)?;
    m.store(2, MAP)?;
    m.int_local(3, 0)?;
    m.empty_local(4, STR)?;
    for (prefix, method) in [("B\t", "binaryHeader"), ("D\t", "moduleHeader")] {
        let start = m.loop_start()?;
        m.load_all(&[3, 1])?;
        m.interface(LIST, "size", &[], "I")?;
        let end = m.branch(0xa2)?;
        m.load(1)?;
        m.item(3, STR)?;
        m.store(4, STR)?;
        m.load(4)?;
        m.literal(prefix)?;
        m.call(STR, "startsWith", &[STR], "Z")?;
        let done = m.branch(FALSE)?;
        m.load_all(&[0, 4])?;
        if method == "binaryHeader" {
            m.load(2)?;
            m.call(MODEL, method, &[STR, MAP], "V")?;
        } else {
            fields(m)?;
            m.call(MODEL, method, &[STRINGS], "V")?;
        }
        m.step(3, 1)?;
        m.repeat(start)?;
        m.join(&[end, done])?;
    }
    m.load(0)?;
    m.literal("")?;
    m.call(MODEL, "module", &[STR], MOD)?;
    m.store(5, MOD)?;
    m.get("current", MOD)?;
    let known = m.branch(NONNULL)?;
    m.load_all(&[0, 5])?;
    m.put("current", MOD)?;
    m.join(&[known])?;
    m.get("resolvedModules", SET)?;
    m.load(5)?;
    m.change(SET, "add")?;
    m.load_all(&[1, 3, 1])?;
    m.interface(LIST, "size", &[], "I")?;
    m.interface(LIST, "subList", &["I", "I"], LIST)?;
    m.store(1, LIST)?;
    m.load(1)?;
    m.for_each(6, |m| {
        m.next(6)?;
        m.cast(STR)?;
        m.store(4, STR)?;
        m.load(4)?;
        m.literal("M\t")?;
        m.call(STR, "startsWith", &[STR], "Z")?;
        let other = m.branch(FALSE)?;
        m.get("sourceModules", SET)?;
        m.load_all(&[0, 4])?;
        m.substring(2)?;
        m.call(MODEL, "module", &[STR], MOD)?;
        m.change(SET, "add")?;
        m.join(&[other])?;
        m.load(4)?;
        m.equals("MULTI")?;
        let single = m.branch(FALSE)?;
        m.flag("multiModule")?;
        m.join(&[single])
    })?;
    m.get("resolvedModules", SET)?;
    m.get("sourceModules", SET)?;
    m.interface(SET, "addAll", &["java/util/Collection"], "Z")?;
    m.pop()?;
    m.get("sourceModules", SET)?;
    m.interface(SET, "size", &[], "I")?;
    m.integer(1)?;
    let multiple = m.branch(0xa0)?;
    m.load(0)?;
    m.get("sourceModules", SET)?;
    m.interface(SET, "iterator", &[], "java/util/Iterator")?;
    m.interface("java/util/Iterator", "next", &[], OBJ)?;
    m.cast(MOD)?;
    m.put("current", MOD)?;
    m.join(&[multiple])?;
    m.load_all(&[0, 1])?;
    m.integer(0)?;
    m.call(MODEL, "enter", &[LIST, "Z"], "V")?;
    m.empty_local(7, PKG)?;
    m.load(2)?;
    m.interface(MAP, "keySet", &[], SET)?;
    m.for_each(6, |m| {
        m.next(6)?;
        m.cast(PKG)?;
        m.store(7, PKG)?;
        m.load(7)?;
        m.read_from(NODE, "source", files::JAVA)?;
        let source = m.branch(NONNULL)?;
        m.load_all(&[0, 7, 2])?;
        m.map_get(7, STR)?;
        m.call(MODEL, "enterAnnotations", &[NODE, STR], "V")?;
        m.join(&[source])
    })?;
    m.load(0)?;
    m.call(MODEL, "resolveDeferred", &[], "V")?;
    m.ret("V")
}
fn binary(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.store(3, STR)?;
    m.load(1)?;
    m.integer(12)?;
    m.call(STR, "indexOf", &["I"], "I")?;
    m.store(4, "I")?;
    m.load(4)?;
    let single = m.branch(0x9b)?;
    m.load(1)?;
    m.integer(0)?;
    m.load(4)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.store(3, STR)?;
    m.join(&[single])?;
    m.load(3)?;
    fields(m)?;
    m.store(5, STRINGS)?;
    m.load(0)?;
    m.string_at(5, 10)?;
    m.call(MODEL, "module", &[STR], MOD)?;
    m.store(6, MOD)?;
    for (index, local) in [(2, 7), (11, 8)] {
        m.string_at(5, index)?;
        m.store(local, STR)?;
    }
    m.empty_local(9, PKG)?;
    m.load(8)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let nested = m.branch(FALSE)?;
    m.load(7)?;
    m.static_call(MODEL, "prefix", &[STR], STR)?;
    m.store(8, STR)?;
    m.load_all(&[0, 6, 8])?;
    m.call(MODEL, "pkg", &[MOD, STR], PKG)?;
    m.store(9, PKG)?;
    m.load(7)?;
    m.literal(".package-info")?;
    m.call(STR, "endsWith", &[STR], "Z")?;
    let normal = m.branch(FALSE)?;
    m.string_at(5, 5)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let empty = m.branch(TRUE)?;
    m.load_all(&[2, 9])?;
    m.interface(MAP, "containsKey", &[OBJ], "Z")?;
    let duplicate = m.branch(TRUE)?;
    m.load_all(&[2, 9])?;
    m.string_at(5, 5)?;
    m.map_put()?;
    m.join(&[empty, duplicate])?;
    m.ret("V")?;
    m.join(&[nested, normal])?;
    m.load(6)?;
    m.read_from(MOD, "binaries", MAP)?;
    m.store(10, MAP)?;
    m.load_all(&[10, 7])?;
    m.interface(MAP, "containsKey", &[OBJ], "Z")?;
    let fresh = m.branch(FALSE)?;
    m.ret("V")?;
    m.join(&[fresh])?;
    m.load_all(&[10, 7, 1])?;
    m.map_put()?;
    m.load_all(&[0, 6, 7])?;
    m.call(MODEL, "index", &[MOD, STR], "V")?;
    m.load(6)?;
    m.read_from(MOD, "binaryMembers", MAP)?;
    m.store(10, MAP)?;
    list_in_map(m, 10, 8, 11)?;
    m.load_all(&[11, 7])?;
    m.change(LIST, "add")?;
    m.ret("V")
}
fn module(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.string_at(1, 1)?;
    m.call(MODEL, "module", &[STR], MOD)?;
    m.store(2, MOD)?;
    for (i, field) in [(2, "open"), (3, "automatic")] {
        m.load(2)?;
        m.string_at(1, i)?;
        m.static_call("java/lang/Boolean", "parseBoolean", &[STR], "Z")?;
        m.put_on(MOD, field, "Z")?;
    }
    // Defer service type resolution until getDirectives is queried.
    m.load(2)?;
    m.string_at(1, 4)?;
    m.put_on(MOD, "descriptor", STR)?;
    m.string_at(1, 5)?;
    m.static_call("java/lang/Boolean", "parseBoolean", &[STR], "Z")?;
    let hidden = m.branch(FALSE)?;
    m.get("resolvedModules", SET)?;
    m.load(2)?;
    m.change(SET, "add")?;
    m.join(&[hidden])?;
    m.ret("V")
}
fn annotations(m: &mut Method) -> Result<()> {
    m.empty_local(3, USE)?;
    m.load(2)?;
    split(m, ";")?;
    m.for_each(4, |m| {
        m.load_all(&[0, 1, 1])?;
        m.next(4)?;
        m.cast(STR)?;
        m.literal("[|]")?;
        m.call(STR, "split", &[STR], STRINGS)?;
        m.get("deferred", LIST)?;
        m.interface(LIST, "size", &[], "I")?;
        m.call(MODEL, "annotation", &[NODE, ANNOTATED, STRINGS, "I"], USE)?;
        m.store(3, USE)?;
        m.load(1)?;
        m.read_from(ANNOTATED, "annotations", LIST)?;
        m.load(3)?;
        m.change(LIST, "add")?;
        m.load(1)?;
        m.instance(DECL)?;
        let other = m.branch(FALSE)?;
        m.load(3)?;
        m.read_from(USE, "type", DECL)?;
        m.read_from(NODE, "name", STR)?;
        m.equals("java.lang.annotation.Inherited")?;
        let direct = m.branch(FALSE)?;
        m.get("inherited", SET)?;
        m.load(1)?;
        m.change(SET, "add")?;
        m.join(&[other, direct])
    })?;
    m.ret("V")
}
fn index(m: &mut Method) -> Result<()> {
    m.empty_local(2, TYPE_ELEMENT)?;
    m.empty_local(3, SET)?;
    m.load(0)?;
    m.load(1)?;
    m.call(MODEL, "getAllAnnotationMirrors", &[ELEMENT], LIST)?;
    m.for_each(4, |m| {
        let declared = "javax/lang/model/type/DeclaredType";
        m.next(4)?;
        m.cast(ANNOTATION_MIRROR)?;
        m.interface(ANNOTATION_MIRROR, "getAnnotationType", &[], declared)?;
        m.interface(declared, "asElement", &[], ELEMENT)?;
        m.cast(TYPE_ELEMENT)?;
        m.store(2, TYPE_ELEMENT)?;
        m.get("round", ROUND_ENV)?;
        m.read_from(ROUND_ENV, "annotated", MAP)?;
        m.map_get(2, SET)?;
        m.store(3, SET)?;
        m.load(3)?;
        let known = m.branch(NONNULL)?;
        m.create("java/util/LinkedHashSet")?;
        m.store(3, SET)?;
        m.get("round", ROUND_ENV)?;
        m.read_from(ROUND_ENV, "annotated", MAP)?;
        m.load_all(&[2, 3])?;
        m.map_put()?;
        m.join(&[known])?;
        m.load_all(&[3, 1])?;
        m.change(SET, "add")?;
        m.get("round", ROUND_ENV)?;
        m.read_from(ROUND_ENV, "annotatedElements", SET)?;
        m.load(1)?;
        m.change(SET, "add")?;
        Ok(())
    })?;
    // Scan in declaration order after record fields and accessors exist.
    for (ty, field) in [(NODE, "params"), (DECL, "members"), (METHOD, "arguments")] {
        m.load(1)?;
        m.instance(ty)?;
        let skip = m.branch(FALSE)?;
        m.load(1)?;
        m.cast(ty)?;
        m.read_from(ty, field, LIST)?;
        m.for_each(4, |m| {
            m.load(0)?;
            m.next(4)?;
            m.cast(NODE)?;
            m.call(MODEL, "indexAnnotations", &[NODE], "V")
        })?;
        m.join(&[skip])?;
    }
    m.ret("V")
}
