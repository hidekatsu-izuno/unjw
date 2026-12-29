//! Module visibility and package/type lookup in the compilation model.
use super::*;
const MOD: &str = "UnjwModule";
const PKG: &str = "UnjwPackage";
const MODULE: &str = "javax/lang/model/element/ModuleElement";
const PACKAGE: &str = "javax/lang/model/element/PackageElement";
const TYPE_ELEMENT: &str = "javax/lang/model/element/TypeElement";
const ELEMENT_KIND: &str = "javax/lang/model/element/ElementKind";
const REQUIRES: &str = "UnjwRequires";
const EXPORTS: &str = "UnjwExports";
const ORDERED: &str = "java/util/LinkedHashSet";

fn table(m: &mut Method, index: u16, field: &str, key: u16, ty: &str) -> Result<()> {
    m.load(index)?;
    m.read_from(MOD, field, MAP)?;
    m.load(key)?;
    m.interface(MAP, "get", &[OBJ], OBJ)?;
    m.cast(ty)
}
fn has(m: &mut Method, index: u16, key: u16) -> Result<()> {
    m.load(index)?;
    m.read_from(MOD, "packages", MAP)?;
    m.load(key)?;
    m.interface(MAP, "containsKey", &[OBJ], "Z")
}
fn put(m: &mut Method) -> Result<()> {
    m.interface(MAP, "put", &[OBJ, OBJ], OBJ)?;
    m.pop()
}
fn none(m: &mut Method) -> Result<()> {
    m.null()?;
    m.ret(OBJ)
}
fn external(m: &mut Method, owner: u16, name: u16) -> Result<()> {
    m.load(0)?;
    m.load(owner)?;
    m.load(name)?;
    m.constant(ELEMENT_KIND, "CLASS")?;
    m.call(MODEL, "external", &[MOD, STR, ELEMENT_KIND], DECL)
}

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(0, "index", &[MOD, STR], "V", |m| {
        m.get("owners", MAP)?;
        m.load(2)?;
        m.interface(MAP, "get", &[OBJ], OBJ)?;
        m.store(3, OBJ)?;
        m.load(3)?;
        let known = m.branch(NONNULL)?;
        m.get("owners", MAP)?;
        m.load(2)?;
        m.load(1)?;
        put(m)?;
        m.ret("V")?;
        m.join(&[known])?;
        m.load(3)?;
        m.load(1)?;
        let same = m.branch(EQUAL)?;
        m.get("ambiguous", SET)?;
        m.load(2)?;
        m.change(SET, "add")?;
        m.join(&[same])?;
        m.ret("V")
    })?;
    b.method(0, "module", &[STR], MOD, |m| {
        m.get("modules", MAP)?;
        m.load(1)?;
        m.interface(MAP, "get", &[OBJ], OBJ)?;
        m.cast(MOD)?;
        m.store(2, MOD)?;
        m.load(2)?;
        let known = m.branch(NONNULL)?;
        m.new_object(MOD)?;
        m.load(0)?;
        m.load(1)?;
        m.init(MOD, &[MODEL, STR])?;
        m.store(2, MOD)?;
        m.get("modules", MAP)?;
        m.load(1)?;
        m.load(2)?;
        put(m)?;
        m.join(&[known])?;
        m.load(2)?;
        m.ret(MOD)
    })?;
    b.method(PUBLIC, "isAutomaticModule", &[MODULE], "Z", |m| {
        m.load(1)?;
        m.cast(MOD)?;
        m.read_from(MOD, "automatic", "Z")?;
        m.ret("Z")
    })?;
    b.method(PUBLIC, "getModuleElement", &[SEQ], MODULE, |m| {
        m.get("modules", MAP)?;
        m.load(1)?;
        m.text()?;
        m.interface(MAP, "get", &[OBJ], OBJ)?;
        m.cast(MOD)?;
        m.store(2, MOD)?;
        m.get("moduleAware", "Z")?;
        let legacy = m.branch(FALSE)?;
        m.get("resolvedModules", SET)?;
        m.load(2)?;
        m.interface(SET, "contains", &[OBJ], "Z")?;
        let resolved = m.branch(TRUE)?;
        m.join(&[legacy])?;
        none(m)?;
        m.join(&[resolved])?;
        m.load(2)?;
        m.ret(MODULE)
    })?;
    b.method(PUBLIC, "getModuleOf", &[ELEMENT], MODULE, |m| {
        m.get("moduleAware", "Z")?;
        let legacy = m.branch(FALSE)?;
        let start = m.loop_start()?;
        m.load(1)?;
        let absent = m.branch(NULL)?;
        m.load(1)?;
        m.instance(MOD)?;
        let found = m.branch(TRUE)?;
        m.load(1)?;
        m.interface(ELEMENT, "getEnclosingElement", &[], ELEMENT)?;
        m.store(1, ELEMENT)?;
        m.repeat(start)?;
        m.join(&[legacy, absent])?;
        none(m)?;
        m.join(&[found])?;
        m.load(1)?;
        m.cast(MODULE)?;
        m.ret(MODULE)
    })?;
    b.method(PUBLIC, "getAllModuleElements", &[], SET, |m| {
        m.get("moduleAware", "Z")?;
        let aware = m.branch(TRUE)?;
        m.static_call(COLLECTIONS, "emptySet", &[], SET)?;
        m.ret(SET)?;
        m.join(&[aware])?;
        m.get("resolvedModules", SET)?;
        m.static_call(COLLECTIONS, "unmodifiableSet", &[SET], SET)?;
        m.ret(SET)
    })?;
    b.return_signature(SET, &format!("+L{MODULE};"));
    b.method(0, "context", &[NODE], MOD, |m| {
        m.load(0)?;
        m.load(1)?;
        m.call(MODEL, "getModuleOf", &[ELEMENT], MODULE)?;
        m.store(2, MODULE)?;
        m.load(2)?;
        let present = m.branch(NONNULL)?;
        m.get("current", MOD)?;
        m.ret(MOD)?;
        m.join(&[present])?;
        m.load(2)?;
        m.cast(MOD)?;
        m.ret(MOD)
    })?;
    b.method(STATIC, "prefix", &[STR], STR, |m| {
        m.load(0)?;
        m.integer('.' as i32)?;
        m.call(STR, "lastIndexOf", &["I"], "I")?;
        m.store(1, "I")?;
        m.load(1)?;
        let dot = m.branch(0x9c)?;
        m.literal("")?;
        m.ret(STR)?;
        m.join(&[dot])?;
        m.load(0)?;
        m.integer(0)?;
        m.load(1)?;
        m.call(STR, "substring", &["I", "I"], STR)?;
        m.ret(STR)
    })?;
    b.method(0, "pkg", &[MOD, STR], PKG, |m| {
        table(m, 1, "packages", 2, PKG)?;
        m.store(3, PKG)?;
        m.load(3)?;
        let known = m.branch(NONNULL)?;
        new_package(m)?;
        m.load(1)?;
        m.read_from(MOD, "packages", MAP)?;
        m.load(2)?;
        m.load(3)?;
        put(m)?;
        m.load(3)?;
        m.load(1)?;
        m.call(PKG, "attach", &[MOD], "V")?;
        m.join(&[known])?;
        m.load(3)?;
        m.ret(PKG)
    })?;
    b.method(STATIC, "exports", &[MOD, MOD, STR, LIST], "Z", exports)?;
    b.method(0, "packageOwner", &[MOD, STR], MOD, owner)?;
    b.method(0, "hasSubpackage", &[MOD, STR], "Z", subpackage)?;
    b.method(0, "lookupPackage", &[MOD, STR], PKG, package)?;
    b.method(PUBLIC, "getPackageElement", &[MODULE, SEQ], PACKAGE, |m| {
        m.load(2)?;
        m.text()?;
        m.store(3, STR)?;
        m.load(0)?;
        m.load(1)?;
        m.cast(MOD)?;
        m.load(3)?;
        m.call(MODEL, "packageOwner", &[MOD, STR], MOD)?;
        m.store(4, MOD)?;
        m.load(4)?;
        let found = m.branch(NONNULL)?;
        m.load(1)?;
        m.cast(MOD)?;
        m.store(4, MOD)?;
        m.join(&[found])?;
        m.load(0)?;
        m.load(4)?;
        m.load(3)?;
        m.call(MODEL, "lookupPackage", &[MOD, STR], PKG)?;
        m.ret(PACKAGE)
    })?;
    b.method(PUBLIC, "getPackageElement", &[SEQ], PACKAGE, any_package)?;
    b.method(
        PUBLIC,
        "getTypeElement",
        &[MODULE, SEQ],
        TYPE_ELEMENT,
        in_module,
    )?;
    b.method(PUBLIC, "getTypeElement", &[SEQ], TYPE_ELEMENT, |m| {
        m.load(1)?;
        m.text()?;
        m.store(2, STR)?;
        m.get("owners", MAP)?;
        m.load(2)?;
        m.interface(MAP, "get", &[OBJ], OBJ)?;
        m.cast(MOD)?;
        m.store(3, MOD)?;
        m.load(3)?;
        let missing = m.branch(NULL)?;
        m.get("ambiguous", SET)?;
        m.load(2)?;
        m.interface(SET, "contains", &[OBJ], "Z")?;
        let unique = m.branch(FALSE)?;
        m.join(&[missing])?;
        none(m)?;
        m.join(&[unique])?;
        external(m, 3, 2)?;
        m.ret(TYPE_ELEMENT)
    })?;
    for (method, ty) in [
        ("getAllPackageElements", PACKAGE),
        ("getAllTypeElements", TYPE_ELEMENT),
    ] {
        b.method(PUBLIC, method, &[SEQ], SET, |m| {
            m.create(ORDERED)?;
            m.store(2, SET)?;
            m.load(1)?;
            m.text()?;
            m.store(3, STR)?;
            m.null()?;
            m.store(4, MOD)?;
            m.null()?;
            m.store(5, PKG)?;
            m.get("resolvedModules", SET)?;
            m.for_each(6, |m| {
                m.next(6)?;
                m.cast(MOD)?;
                m.store(4, MOD)?;
                let skip = if ty == PACKAGE {
                    m.load(0)?;
                    m.load(4)?;
                    m.load(3)?;
                    m.call(MODEL, "lookupPackage", &[MOD, STR], PKG)?;
                    m.store(5, PKG)?;
                    m.load(5)?;
                    let skip = m.branch(NULL)?;
                    m.load(2)?;
                    m.load(5)?;
                    skip
                } else {
                    m.load(4)?;
                    m.load(3)?;
                    m.call(MOD, "has", &[STR], "Z")?;
                    let skip = m.branch(FALSE)?;
                    m.load(2)?;
                    external(m, 4, 3)?;
                    skip
                };
                m.change(SET, "add")?;
                m.join(&[skip])
            })?;
            m.load(2)?;
            m.static_call(COLLECTIONS, "unmodifiableSet", &[SET], SET)?;
            m.ret(SET)
        })?;
        b.return_signature(SET, &format!("+L{ty};"));
    }
    Ok(())
}
fn new_package(m: &mut Method) -> Result<()> {
    m.new_object(PKG)?;
    m.load(0)?;
    m.load(2)?;
    m.init(PKG, &[MODEL, STR])?;
    m.store(3, PKG)
}

// Expand direct requires at the starting module, then only transitive ones.
// Qualified exports always refer to the original caller.
fn exports(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.read_from(MOD, "automatic", "Z")?;
    m.store(4, "Z")?;
    m.null()?;
    m.store(5, OBJ)?;
    m.null()?;
    m.store(6, LIST)?;
    m.load(0)?;
    m.call(MOD, "getDirectives", &[], LIST)?;
    m.for_each(7, |m| {
        m.next(7)?;
        m.store(5, OBJ)?;
        m.load(5)?;
        m.instance(REQUIRES)?;
        let other = m.branch(FALSE)?;
        m.load(0)?;
        m.load(1)?;
        let direct = m.branch(EQUAL)?;
        m.load(5)?;
        m.cast(REQUIRES)?;
        m.read_from(REQUIRES, "transitive", "Z")?;
        let indirect = m.branch(FALSE)?;
        m.join(&[direct])?;
        m.load(3)?;
        m.load(5)?;
        m.cast(REQUIRES)?;
        m.read_from(REQUIRES, "dependency", MOD)?;
        m.change(LIST, "add")?;
        let added = m.branch(0xa7)?;
        m.join(&[other])?;
        m.load(5)?;
        m.instance(EXPORTS)?;
        let skip = m.branch(FALSE)?;
        m.load(5)?;
        m.cast(EXPORTS)?;
        m.read_from(EXPORTS, "pkg", PKG)?;
        m.read_from(NODE, "name", STR)?;
        m.load(2)?;
        m.call(STR, "equals", &[OBJ], "Z")?;
        let different = m.branch(FALSE)?;
        m.load(5)?;
        m.cast(EXPORTS)?;
        m.read_from(EXPORTS, "targets", LIST)?;
        m.store(6, LIST)?;
        m.load(6)?;
        let all = m.branch(NULL)?;
        m.load(6)?;
        m.load(1)?;
        m.interface(LIST, "contains", &[OBJ], "Z")?;
        let private = m.branch(FALSE)?;
        m.join(&[all])?;
        m.integer(1)?;
        m.store(4, "Z")?;
        m.join(&[indirect, added, skip, different, private])
    })?;
    m.load(4)?;
    m.ret("Z")
}

fn owner(m: &mut Method) -> Result<()> {
    has(m, 1, 2)?;
    let search = m.branch(FALSE)?;
    m.load(1)?;
    m.ret(MOD)?;
    m.join(&[search])?;
    m.create(ARRAY_LIST)?;
    m.store(3, LIST)?;
    m.create("java/util/HashSet")?;
    m.store(4, SET)?;
    m.load(3)?;
    m.load(1)?;
    m.change(LIST, "add")?;
    m.load(1)?;
    m.call(MOD, "isUnnamed", &[], "Z")?;
    let unnamed = m.branch(TRUE)?;
    m.load(1)?;
    m.read_from(MOD, "automatic", "Z")?;
    let restricted = m.branch(FALSE)?;
    m.join(&[unnamed])?;
    m.load(3)?;
    m.get("resolvedModules", SET)?;
    m.interface(LIST, "addAll", &["java/util/Collection"], "Z")?;
    m.pop()?;
    m.join(&[restricted])?;
    m.null()?;
    m.store(5, MOD)?;
    m.integer(0)?;
    m.store(6, "I")?;
    m.null()?;
    m.store(7, MOD)?;
    let start = m.loop_start()?;
    m.load(6)?;
    m.load(3)?;
    m.interface(LIST, "size", &[], "I")?;
    let done = m.branch(0xa2)?;
    m.load(3)?;
    m.load(6)?;
    m.interface(LIST, "get", &["I"], OBJ)?;
    m.cast(MOD)?;
    m.store(7, MOD)?;
    m.load(6)?;
    m.integer(1)?;
    m.op(0x60, 2, 1)?;
    m.store(6, "I")?;
    m.load(4)?;
    m.load(7)?;
    m.interface(SET, "add", &[OBJ], "Z")?;
    let seen = m.branch(FALSE)?;
    for i in [7, 1, 2, 3] {
        m.load(i)?;
    }
    m.static_call(MODEL, "exports", &[MOD, MOD, STR, LIST], "Z")?;
    let hidden = m.branch(FALSE)?;
    m.load(7)?;
    m.load(1)?;
    let site = m.branch(EQUAL)?;
    has(m, 7, 2)?;
    let absent = m.branch(FALSE)?;
    m.load(5)?;
    let first = m.branch(NULL)?;
    none(m)?;
    m.join(&[first])?;
    m.load(7)?;
    m.store(5, MOD)?;
    m.join(&[seen, hidden, site, absent])?;
    m.repeat(start)?;
    m.join(&[done])?;
    m.load(5)?;
    m.ret(MOD)
}
fn subpackage(m: &mut Method) -> Result<()> {
    m.load(2)?;
    m.append(".")?;
    m.store(2, STR)?;
    m.null()?;
    m.store(3, STR)?;
    m.load(1)?;
    m.read_from(MOD, "packages", MAP)?;
    m.interface(MAP, "keySet", &[], SET)?;
    m.for_each(4, |m| {
        m.next(4)?;
        m.cast(STR)?;
        m.store(3, STR)?;
        m.load(3)?;
        m.load(2)?;
        m.call(STR, "startsWith", &[STR], "Z")?;
        let skip = m.branch(FALSE)?;
        m.get("moduleAware", "Z")?;
        let legacy = m.branch(FALSE)?;
        table(m, 1, "packages", 3, PKG)?;
        m.read_from(NODE, "members", LIST)?;
        m.interface(LIST, "isEmpty", &[], "Z")?;
        let empty = m.branch(TRUE)?;
        m.join(&[legacy])?;
        m.integer(1)?;
        m.ret("Z")?;
        m.join(&[skip, empty])
    })?;
    m.integer(0)?;
    m.ret("Z")
}
fn package(m: &mut Method) -> Result<()> {
    for field in ["packages", "enclosingPackages"] {
        table(m, 1, field, 2, PKG)?;
        m.store(3, PKG)?;
        m.load(3)?;
        let missing = m.branch(NULL)?;
        m.load(3)?;
        m.ret(PKG)?;
        m.join(&[missing])?;
    }
    m.load(2)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let unnamed = m.branch(TRUE)?;
    m.load(0)?;
    m.load(1)?;
    m.load(2)?;
    m.call(MODEL, "hasSubpackage", &[MOD, STR], "Z")?;
    let parent = m.branch(TRUE)?;
    none(m)?;
    m.join(&[unnamed, parent])?;
    // Enclosing packages exist for queries without being module members.
    new_package(m)?;
    m.load(3)?;
    m.load(1)?;
    m.put_on(PKG, "module", MOD)?;
    m.load(1)?;
    m.read_from(MOD, "enclosingPackages", MAP)?;
    m.load(2)?;
    m.load(3)?;
    put(m)?;
    m.load(3)?;
    m.ret(PKG)
}
fn any_package(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.text()?;
    m.store(2, STR)?;
    m.get("moduleAware", "Z")?;
    let legacy = m.branch(FALSE)?;
    m.load(2)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let named = m.branch(FALSE)?;
    m.join(&[legacy])?;
    m.load(0)?;
    m.get("current", MOD)?;
    m.load(2)?;
    m.call(MODEL, "lookupPackage", &[MOD, STR], PKG)?;
    m.ret(PACKAGE)?;
    m.join(&[named])?;
    m.null()?;
    m.store(3, PKG)?;
    m.null()?;
    m.store(4, PKG)?;
    m.get("resolvedModules", SET)?;
    m.for_each(5, |m| {
        m.next(5)?;
        m.cast(MOD)?;
        m.read_from(MOD, "packages", MAP)?;
        m.load(2)?;
        m.interface(MAP, "get", &[OBJ], OBJ)?;
        m.cast(PKG)?;
        m.store(4, PKG)?;
        m.load(4)?;
        let missing = m.branch(NULL)?;
        m.load(3)?;
        let first = m.branch(NULL)?;
        none(m)?;
        m.join(&[first])?;
        m.load(4)?;
        m.store(3, PKG)?;
        m.join(&[missing])
    })?;
    m.load(3)?;
    m.ret(PACKAGE)
}
fn in_module(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.cast(MOD)?;
    m.store(3, MOD)?;
    m.load(2)?;
    m.text()?;
    m.store(4, STR)?;
    m.load(3)?;
    m.load(4)?;
    m.call(MOD, "has", &[STR], "Z")?;
    let search = m.branch(FALSE)?;
    external(m, 3, 4)?;
    m.ret(TYPE_ELEMENT)?;
    m.join(&[search])?;
    m.get("owners", MAP)?;
    m.load(4)?;
    m.interface(MAP, "containsKey", &[OBJ], "Z")?;
    let known = m.branch(TRUE)?;
    none(m)?;
    m.join(&[known])?;
    m.load(4)?;
    m.store(5, STR)?;
    m.null()?;
    m.store(6, MOD)?;
    let start = m.loop_start()?;
    m.load(5)?;
    m.static_call(MODEL, "prefix", &[STR], STR)?;
    m.store(5, STR)?;
    m.load(5)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let end = m.branch(TRUE)?;
    m.load(0)?;
    m.load(3)?;
    m.load(5)?;
    m.call(MODEL, "packageOwner", &[MOD, STR], MOD)?;
    m.store(6, MOD)?;
    m.load(6)?;
    let found = m.branch(NONNULL)?;
    m.repeat(start)?;
    m.join(&[found])?;
    m.load(6)?;
    m.load(4)?;
    m.call(MOD, "has", &[STR], "Z")?;
    let absent = m.branch(FALSE)?;
    external(m, 6, 4)?;
    m.ret(TYPE_ELEMENT)?;
    m.join(&[end, absent])?;
    none(m)
}
