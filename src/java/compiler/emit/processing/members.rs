//! Elements queries across inheritance, including substitution at a
//! parameterized site and inherited annotation shadowing.
use super::*;
const TE: &str = "javax/lang/model/element/TypeElement";
const EXEC: &str = "javax/lang/model/element/ExecutableElement";
const EK: &str = "javax/lang/model/element/ElementKind";
const MODIFIER: &str = "javax/lang/model/element/Modifier";
const PACKAGE: &str = "javax/lang/model/element/PackageElement";
const DT: &str = "javax/lang/model/type/DeclaredType";
const ET: &str = "javax/lang/model/type/ExecutableType";
const HASH: &str = "java/util/HashSet";
const COLLECT: &[&str] = &[TE, TE, LIST, SET];
const OVERRIDE: &[&str] = &[EXEC, EXEC, TE];

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(PUBLIC, "getAllMembers", &[TE], LIST, |m| {
        m.create(ARRAY_LIST)?;
        m.store(2, LIST)?;
        m.load_all(&[0, 1, 1, 2])?;
        m.create(HASH)?;
        m.call(MODEL, "collect", COLLECT, "V")?;
        m.load(2)?;
        m.static_call(COLLECTIONS, "unmodifiableList", &[LIST], LIST)?;
        m.ret(LIST)
    })?;
    b.return_signature(LIST, &format!("+L{ELEMENT};"));
    b.method(0, "collect", COLLECT, "V", collect)?;
    b.method(0, "includeMember", &[TE, TE, LIST, ELEMENT], "Z", include)?;
    b.method(0, "accessible", &[ELEMENT, TE], "Z", accessible)?;
    b.method(PUBLIC, "hides", &[ELEMENT, ELEMENT], "Z", hides)?;
    b.method(PUBLIC, "overrides", OVERRIDE, "Z", overrides)?;
    b.method(
        PUBLIC,
        "getAllAnnotationMirrors",
        &[ELEMENT],
        LIST,
        all_annotations,
    )?;
    b.return_signature(LIST, &format!("+L{ANNOTATION_MIRROR};"));
    b.method(PUBLIC, "isFunctionalInterface", &[TE], "Z", functional)?;
    b.method(0, "implementsAll", &[ET, LIST], "Z", implements_all)
}
fn kind(m: &mut Method, i: u16) -> Result<()> {
    m.load(i)?;
    m.interface(ELEMENT, "getKind", &[], EK)
}
fn has(m: &mut Method, i: u16, flag: &str) -> Result<()> {
    m.load(i)?;
    m.interface(ELEMENT, "getModifiers", &[], SET)?;
    m.constant(MODIFIER, flag)?;
    m.interface(SET, "contains", &[OBJ], "Z")
}
fn as_type(m: &mut Method, i: u16) -> Result<()> {
    m.load(i)?;
    m.interface(ELEMENT, "asType", &[], TYPE)
}
fn owner(m: &mut Method, i: u16, local: u16) -> Result<()> {
    m.load(i)?;
    m.interface(ELEMENT, "getEnclosingElement", &[], ELEMENT)?;
    m.store(local, ELEMENT)
}
fn same_name(m: &mut Method) -> Result<()> {
    for i in [1, 2] {
        m.load(i)?;
        m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
    }
    m.call(OBJ, "equals", &[OBJ], "Z")
}
fn subtype(m: &mut Method, a: u16, b: u16, site: bool) -> Result<()> {
    m.load(0)?;
    if site {
        m.load(a)?;
    } else {
        as_type(m, a)?;
    }
    m.load(0)?;
    as_type(m, b)?;
    m.call(MODEL, "erasure", &[TYPE], TYPE)?;
    m.call(MODEL, "isSubtype", &[TYPE, TYPE], "Z")
}
fn accessible(m: &mut Method) -> Result<()> {
    has(m, 1, "PRIVATE")?;
    let private = m.branch(TRUE)?;
    has(m, 1, "PUBLIC")?;
    let public = m.branch(TRUE)?;
    has(m, 1, "PROTECTED")?;
    let protected = m.branch(TRUE)?;
    for i in [1, 2] {
        m.load_all(&[0, i])?;
        m.call(MODEL, "getPackageOf", &[ELEMENT], PACKAGE)?;
    }
    let different = m.branch(DIFFERENT)?;
    m.join(&[public, protected])?;
    m.bool_result(true)?;
    m.join(&[private, different])?;
    m.bool_result(false)
}
fn collect(m: &mut Method) -> Result<()> {
    m.load_all(&[4, 2])?;
    m.interface(SET, "add", &[OBJ], "Z")?;
    let first = m.branch(TRUE)?;
    m.ret("V")?;
    m.join(&[first])?;
    m.empty_local(5, ELEMENT)?;
    m.load(2)?;
    m.interface(ELEMENT, "getEnclosedElements", &[], LIST)?;
    m.for_each(6, |m| {
        m.next(6)?;
        m.cast(ELEMENT)?;
        m.store(5, ELEMENT)?;
        m.load_all(&[1, 2])?;
        let direct = m.branch(EQUAL)?;
        m.load_all(&[0, 1, 2, 3, 5])?;
        m.call(MODEL, "includeMember", &[TE, TE, LIST, ELEMENT], "Z")?;
        let skip = m.branch(FALSE)?;
        m.join(&[direct])?;
        m.load_all(&[3, 5])?;
        m.change(LIST, "add")?;
        m.join(&[skip])
    })?;
    m.load(0)?;
    as_type(m, 2)?;
    m.call(MODEL, "directSupertypes", &[TYPE], LIST)?;
    m.for_each(6, |m| {
        m.load(0)?;
        m.next(6)?;
        m.cast(TYPE)?;
        m.call(MODEL, "asElement", &[TYPE], ELEMENT)?;
        m.store(5, ELEMENT)?;
        m.load(5)?;
        m.instance(TE)?;
        let skip = m.branch(FALSE)?;
        m.load_all(&[0, 1, 5])?;
        m.cast(TE)?;
        m.load_all(&[3, 4])?;
        m.call(MODEL, "collect", COLLECT, "V")?;
        m.join(&[skip])
    })?;
    m.ret("V")
}
fn include(m: &mut Method) -> Result<()> {
    kind(m, 4)?;
    m.constant(EK, "CONSTRUCTOR")?;
    let ctor = m.branch(EQUAL)?;
    m.load_all(&[0, 4, 1])?;
    m.call(MODEL, "accessible", &[ELEMENT, TE], "Z")?;
    let hidden = m.branch(FALSE)?;
    kind(m, 4)?;
    m.constant(EK, "METHOD")?;
    let member = m.branch(DIFFERENT)?;
    kind(m, 2)?;
    m.call(EK, "isInterface", &[], "Z")?;
    let class = m.branch(FALSE)?;
    has(m, 4, "STATIC")?;
    let instance = m.branch(FALSE)?;
    m.join(&[ctor, hidden])?;
    m.bool_result(false)?;
    m.join(&[member])?;
    m.bool_result(true)?;
    m.join(&[class, instance])?;
    m.empty_local(5, ELEMENT)?;
    m.load(3)?;
    m.for_each(6, |m| {
        m.next(6)?;
        m.cast(ELEMENT)?;
        m.store(5, ELEMENT)?;
        kind(m, 5)?;
        m.constant(EK, "METHOD")?;
        let other = m.branch(DIFFERENT)?;
        m.load_all(&[0, 5])?;
        m.cast(EXEC)?;
        m.load(4)?;
        m.cast(EXEC)?;
        m.load(1)?;
        m.call(MODEL, "overrides", OVERRIDE, "Z")?;
        let unrelated = m.branch(FALSE)?;
        m.bool_result(false)?;
        m.join(&[other, unrelated])
    })?;
    m.bool_result(true)
}
fn hides(m: &mut Method) -> Result<()> {
    owner(m, 1, 3)?;
    owner(m, 2, 4)?;
    m.load_all(&[1, 2])?;
    let mut no = vec![m.branch(EQUAL)?];
    same_name(m)?;
    no.push(m.branch(FALSE)?);
    // All member types share one namespace, including a class hiding an
    // interface. ElementKind distinguishes them more finely than javac does.
    m.load(1)?;
    m.instance(TE)?;
    let non_type = m.branch(FALSE)?;
    m.load(2)?;
    m.instance(TE)?;
    no.push(m.branch(FALSE)?);
    let both_types = m.branch(0xa7)?;
    m.join(&[non_type])?;
    kind(m, 1)?;
    kind(m, 2)?;
    no.push(m.branch(DIFFERENT)?);
    m.join(&[both_types])?;
    m.load_all(&[3, 4])?;
    no.push(m.branch(EQUAL)?);
    for i in [3, 4] {
        m.load(i)?;
        m.instance(DECL)?;
        no.push(m.branch(FALSE)?);
    }
    m.load_all(&[0, 2, 3])?;
    m.cast(DECL)?;
    m.call(MODEL, "accessible", &[ELEMENT, TE], "Z")?;
    no.push(m.branch(FALSE)?);
    subtype(m, 3, 4, false)?;
    no.push(m.branch(FALSE)?);
    kind(m, 1)?;
    m.constant(EK, "METHOD")?;
    let other = m.branch(DIFFERENT)?;
    for i in [1, 2] {
        has(m, i, "STATIC")?;
        no.push(m.branch(FALSE)?);
    }
    m.load(0)?;
    for i in [1, 2] {
        as_type(m, i)?;
        m.cast(ET)?;
    }
    m.call(MODEL, "isSubsignature", &[ET, ET], "Z")?;
    m.ret("Z")?;
    m.join(&[other])?;
    m.load(1)?;
    m.instance(DECL)?;
    let ty = m.branch(TRUE)?;
    kind(m, 1)?;
    m.constant(EK, "FIELD")?;
    no.push(m.branch(DIFFERENT)?);
    m.join(&[ty])?;
    m.bool_result(true)?;
    m.join(&no)?;
    m.bool_result(false)
}
fn overrides(m: &mut Method) -> Result<()> {
    owner(m, 1, 4)?;
    owner(m, 2, 5)?;
    m.empty_local(6, DT)?;
    m.load_all(&[1, 2])?;
    let mut no = vec![m.branch(EQUAL)?];
    for i in [1, 2] {
        kind(m, i)?;
        m.constant(EK, "METHOD")?;
        no.push(m.branch(DIFFERENT)?);
        has(m, i, "STATIC")?;
        no.push(m.branch(TRUE)?);
    }
    same_name(m)?;
    no.push(m.branch(FALSE)?);
    m.load_all(&[4, 5])?;
    no.push(m.branch(EQUAL)?);
    has(m, 1, "PRIVATE")?;
    no.push(m.branch(TRUE)?);
    m.load_all(&[0, 2, 3])?;
    m.call(MODEL, "accessible", &[ELEMENT, TE], "Z")?;
    no.push(m.branch(FALSE)?);
    as_type(m, 3)?;
    m.cast(DT)?;
    m.store(6, DT)?;
    for i in [4, 5] {
        subtype(m, 6, i, true)?;
        no.push(m.branch(FALSE)?);
    }
    subtype(m, 4, 5, false)?;
    let related = m.branch(TRUE)?;
    kind(m, 5)?;
    m.call(EK, "isInterface", &[], "Z")?;
    no.push(m.branch(FALSE)?);
    m.join(&[related])?;
    m.load(0)?;
    for i in [1, 2] {
        m.load(0)?;
        m.load_all(&[6, i])?;
        m.call(MODEL, "asMemberOf", &[DT, ELEMENT], TYPE)?;
        m.cast(ET)?;
    }
    m.call(MODEL, "isSubsignature", &[ET, ET], "Z")?;
    m.ret("Z")?;
    m.join(&no)?;
    m.bool_result(false)
}
fn all_annotations(m: &mut Method) -> Result<()> {
    m.new_object(ARRAY_LIST)?;
    m.load(1)?;
    m.interface(ELEMENT, "getAnnotationMirrors", &[], LIST)?;
    m.init(ARRAY_LIST, &["java/util/Collection"])?;
    m.store(2, LIST)?;
    for i in [3, 4] {
        m.create(HASH)?;
        m.store(i, SET)?;
    }
    m.empty_local(5, ANNOTATION_MIRROR)?;
    m.empty_local(6, DT)?;
    m.load(2)?;
    m.for_each(7, |m| {
        m.load(4)?;
        m.next(7)?;
        m.cast(ANNOTATION_MIRROR)?;
        m.interface(ANNOTATION_MIRROR, "getAnnotationType", &[], DT)?;
        m.text()?;
        m.change(SET, "add")
    })?;
    let start = m.loop_start()?;
    m.load(1)?;
    m.instance(TE)?;
    let end = m.branch(FALSE)?;
    m.load_all(&[3, 1])?;
    m.interface(SET, "add", &[OBJ], "Z")?;
    let seen = m.branch(FALSE)?;
    m.load_all(&[0, 1])?;
    m.cast(TE)?;
    m.interface(TE, "getSuperclass", &[], TYPE)?;
    m.call(MODEL, "asElement", &[TYPE], ELEMENT)?;
    m.store(1, ELEMENT)?;
    m.load(1)?;
    let root = m.branch(NULL)?;
    m.load(1)?;
    m.interface(ELEMENT, "getAnnotationMirrors", &[], LIST)?;
    m.for_each(7, |m| {
        m.next(7)?;
        m.cast(ANNOTATION_MIRROR)?;
        m.store(5, ANNOTATION_MIRROR)?;
        m.load(5)?;
        m.interface(ANNOTATION_MIRROR, "getAnnotationType", &[], DT)?;
        m.store(6, DT)?;
        m.get("inherited", SET)?;
        m.load(6)?;
        m.interface(DT, "asElement", &[], ELEMENT)?;
        m.interface(SET, "contains", &[OBJ], "Z")?;
        let direct = m.branch(FALSE)?;
        m.load_all(&[4, 6])?;
        m.text()?;
        m.interface(SET, "add", &[OBJ], "Z")?;
        let shadowed = m.branch(FALSE)?;
        m.load(2)?;
        m.integer(0)?;
        m.load(5)?;
        m.interface(LIST, "add", &["I", OBJ], "V")?;
        m.join(&[direct, shadowed])
    })?;
    m.repeat(start)?;
    m.join(&[end, seen, root])?;
    m.load(2)?;
    m.static_call(COLLECTIONS, "unmodifiableList", &[LIST], LIST)?;
    m.ret(LIST)
}
fn functional(m: &mut Method) -> Result<()> {
    kind(m, 1)?;
    m.constant(EK, "INTERFACE")?;
    let wrong = m.branch(DIFFERENT)?;
    has(m, 1, "SEALED")?;
    let eligible = m.branch(FALSE)?;
    m.join(&[wrong])?;
    m.bool_result(false)?;
    m.join(&[eligible])?;
    as_type(m, 1)?;
    m.cast(DT)?;
    m.store(2, DT)?;
    m.create(ARRAY_LIST)?;
    m.store(3, LIST)?;
    for (i, ty) in [(4, STR), (5, ELEMENT), (6, ET), (7, STR), (8, STR)] {
        m.empty_local(i, ty)?;
    }
    m.load_all(&[0, 1])?;
    m.call(MODEL, "getAllMembers", &[TE], LIST)?;
    m.for_each(9, |m| {
        m.next(9)?;
        m.cast(ELEMENT)?;
        m.store(5, ELEMENT)?;
        kind(m, 5)?;
        m.constant(EK, "METHOD")?;
        let mut skip = vec![m.branch(DIFFERENT)?];
        has(m, 5, "ABSTRACT")?;
        skip.push(m.branch(FALSE)?);
        m.load(0)?;
        m.load_all(&[2, 5])?;
        m.call(MODEL, "asMemberOf", &[DT, ELEMENT], TYPE)?;
        m.cast(ET)?;
        m.store(6, ET)?;
        m.load(5)?;
        m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
        m.text()?;
        m.store(7, STR)?;
        m.load(7)?;
        m.append("(")?;
        m.load(6)?;
        m.interface(ET, "getParameterTypes", &[], LIST)?;
        m.static_call(MODEL, "join", &[LIST], STR)?;
        m.concat()?;
        m.append(")")?;
        m.store(8, STR)?;
        for name in ["equals(java.lang.Object)", "hashCode()", "toString()"] {
            m.load(8)?;
            m.equals(name)?;
            skip.push(m.branch(TRUE)?);
        }
        m.load(4)?;
        let first = m.branch(NULL)?;
        m.load_all(&[4, 7])?;
        m.call(STR, "equals", &[OBJ], "Z")?;
        let same = m.branch(TRUE)?;
        m.bool_result(false)?;
        m.join(&[first, same])?;
        m.load(7)?;
        m.store(4, STR)?;
        m.load_all(&[3, 6])?;
        m.change(LIST, "add")?;
        m.join(&skip)
    })?;
    m.load(3)?;
    m.for_each(9, |m| {
        m.load(0)?;
        m.next(9)?;
        m.cast(ET)?;
        m.load(3)?;
        m.call(MODEL, "implementsAll", &[ET, LIST], "Z")?;
        let next = m.branch(FALSE)?;
        m.bool_result(true)?;
        m.join(&[next])
    })?;
    m.bool_result(false)
}
// A single candidate must satisfy all inherited declarations after
// substituting the type arguments of the functional interface.
fn implements_all(m: &mut Method) -> Result<()> {
    m.empty_local(3, ET)?;
    m.empty_local(4, TYPE)?;
    m.empty_local(5, TYPE)?;
    m.load(2)?;
    m.for_each(6, |m| {
        m.next(6)?;
        m.cast(ET)?;
        m.store(3, ET)?;
        m.load_all(&[1, 3])?;
        let same = m.branch(EQUAL)?;
        m.load(0)?;
        m.load_all(&[1, 3])?;
        m.call(MODEL, "isSubsignature", &[ET, ET], "Z")?;
        let different = m.branch(FALSE)?;
        for (method, result) in [(1, 4), (3, 5)] {
            m.load(method)?;
            m.interface(ET, "getReturnType", &[], TYPE)?;
            m.store(result, TYPE)?;
        }
        m.load(0)?;
        m.load_all(&[1, 4, 3, 5])?;
        m.call(MODEL, "sameInMethod", &[ET, TYPE, ET, TYPE], "Z")?;
        let exact = m.branch(TRUE)?;
        let mut failures = vec![different];
        for i in [4, 5] {
            m.load(i)?;
            m.static_call(MODEL, "reference", &[TYPE], "Z")?;
            failures.push(m.branch(FALSE)?);
        }
        m.load_all(&[0, 4, 5])?;
        m.call(MODEL, "isAssignable", &[TYPE, TYPE], "Z")?;
        let covariant = m.branch(TRUE)?;
        m.join(&failures)?;
        m.bool_result(false)?;
        m.join(&[same, exact, covariant])
    })?;
    m.bool_result(true)
}
