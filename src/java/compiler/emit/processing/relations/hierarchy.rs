//! Direct supertypes, erasure and checked construction of declared types.
use super::*;
const ARGS: &str = "[Ljavax/lang/model/type/TypeMirror;";
const DECLARE: &[&str] = &[TE, ARGS];
const VARARGS: u16 = PUBLIC | crate::java::classfile::VARARGS;
pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(0, "parents", &[TYPE], LIST, parents)?;
    b.method(0, "arrayParent", &[TYPE], TYPE, array_parent)?;
    b.method(0, "erased", &[TYPE], TYPE, erased)?;
    b.method(STATIC, "parameterized", &[REF], "Z", parameterized)?;
    b.method(STATIC, "typeArguments", DECLARE, LIST, arguments)?;
    b.method(VARARGS, "getDeclaredType", DECLARE, DT, declared)?;
    b.method(VARARGS, "getDeclaredType", &[DT, TE, ARGS], DT, member)
}
fn parents(m: &mut Method) -> Result<()> {
    m.create(ARRAY_LIST)?;
    m.store(2, LIST)?;
    let other = is(m, 1, DT, false)?;
    m.load_all(&[0, 1])?;
    m.call(MODEL, "asElement", &[TYPE], ELEMENT)?;
    m.cast(TE)?;
    m.store(3, TE)?;
    m.load(3)?;
    m.interface(TE, "getSuperclass", &[], TYPE)?;
    m.store(4, TYPE)?;
    kind(m, 4)?;
    m.constant(KIND, "NONE")?;
    let no_parent = m.branch(EQUAL)?;
    m.load_all(&[2, 0, 4, 1])?;
    m.cast(REF)?;
    m.call(MODEL, "adapt", &[TYPE, REF], TYPE)?;
    m.change(LIST, "add")?;
    let added = m.branch(0xa7)?;
    m.join(&[no_parent])?;
    m.load(3)?;
    m.interface(ELEMENT, "getKind", &[], EK)?;
    m.call(EK, "isInterface", &[], "Z")?;
    let root = m.branch(FALSE)?;
    m.load(2)?;
    object(m)?;
    m.change(LIST, "add")?;
    m.join(&[root, added])?;
    m.load(3)?;
    m.interface(TE, "getInterfaces", &[], LIST)?;
    m.for_each(5, |m| {
        m.load_all(&[2, 0])?;
        m.next(5)?;
        m.cast(TYPE)?;
        m.load(1)?;
        m.cast(REF)?;
        m.call(MODEL, "adapt", &[TYPE, REF], TYPE)?;
        m.change(LIST, "add")
    })?;
    m.load(2)?;
    m.ret(LIST)?;
    m.end_scope(3);
    m.join(&[other])?;
    let intersection = is(m, 1, INTERSECTION, true)?;
    let other = is(m, 1, TV, false)?;
    interface(m, 1, TV, "getUpperBound", TYPE)?;
    m.store(1, TYPE)?;
    let bounds = is(m, 1, INTERSECTION, true)?;
    m.load_all(&[2, 1])?;
    m.change(LIST, "add")?;
    m.load(2)?;
    m.ret(LIST)?;
    m.join(&[intersection, bounds])?;
    m.load(2)?;
    interface(m, 1, INTERSECTION, "getBounds", LIST)?;
    m.interface(LIST, "addAll", &["java/util/Collection"], "Z")?;
    m.pop()?;
    m.load(2)?;
    m.ret(LIST)?;
    m.join(&[other])?;
    let scalar = is(m, 1, AT, false)?;
    m.load_all(&[2, 0])?;
    interface(m, 1, AT, "getComponentType", TYPE)?;
    m.call(MODEL, "arrayParent", &[TYPE], TYPE)?;
    m.change(LIST, "add")?;
    m.join(&[scalar])?;
    m.load(2)?;
    m.ret(LIST)
}
fn array_parent(m: &mut Method) -> Result<()> {
    m.create(ARRAY_LIST)?;
    m.store(2, LIST)?;
    kind(m, 1)?;
    m.call(KIND, "isPrimitive", &[], "Z")?;
    let primitive = m.branch(TRUE)?;
    named(m, 1, "java.lang.Object")?;
    let other = m.branch(FALSE)?;
    m.join(&[primitive])?;
    for name in [
        "java.lang.Object",
        "java.io.Serializable",
        "java.lang.Cloneable",
    ] {
        m.load_all(&[2, 0])?;
        m.literal(name)?;
        m.call(MODEL, "mirror", &[STR], TYPE)?;
        m.change(LIST, "add")?;
    }
    m.new_object(BOUNDS)?;
    m.load(2)?;
    m.init(BOUNDS, &[LIST])?;
    m.ret(TYPE)?;
    m.join(&[other])?;
    let other = is(m, 1, DT, false)?;
    m.load_all(&[0, 1])?;
    m.call(MODEL, "asElement", &[TYPE], ELEMENT)?;
    m.interface(ELEMENT, "getKind", &[], EK)?;
    m.call(EK, "isInterface", &[], "Z")?;
    let interface = m.branch(TRUE)?;
    m.join(&[other])?;
    m.load_all(&[0, 1])?;
    m.call(MODEL, "directSupertypes", &[TYPE], LIST)?;
    m.store(2, LIST)?;
    m.load(2)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let present = m.branch(FALSE)?;
    m.join(&[interface])?;
    m.new_object(ARRAY)?;
    object(m)?;
    m.init(ARRAY, &[TYPE])?;
    m.ret(TYPE)?;
    m.join(&[present])?;
    m.new_object(ARRAY)?;
    m.load(2)?;
    m.integer(0)?;
    m.interface(LIST, "get", &["I"], OBJ)?;
    m.cast(TYPE)?;
    m.init(ARRAY, &[TYPE])?;
    m.ret(TYPE)
}
fn erased(m: &mut Method) -> Result<()> {
    let other = is(m, 1, PRIMITIVE, false)?;
    m.new_object(PRIMITIVE)?;
    kind(m, 1)?;
    m.init(PRIMITIVE, &[KIND])?;
    m.ret(TYPE)?;
    m.join(&[other])?;
    let other = is(m, 1, FUNCTION, false)?;
    m.load_all(&[0, 1])?;
    m.null()?;
    m.call(MODEL, "transform", &[TYPE, REF], TYPE)?;
    m.ret(TYPE)?;
    m.join(&[other])?;
    let other = is(m, 1, BOUNDS, false)?;
    m.load(0)?;
    field(m, 1, BOUNDS, "bounds", LIST)?;
    m.integer(0)?;
    m.interface(LIST, "get", &["I"], OBJ)?;
    m.cast(TYPE)?;
    m.call(MODEL, "erasure", &[TYPE], TYPE)?;
    m.ret(TYPE)?;
    m.join(&[other])?;
    let other = is(m, 1, REF, false)?;
    field(m, 1, REF, "outer", REF)?;
    m.store(2, REF)?;
    m.load(2)?;
    let top = m.branch(NULL)?;
    m.load_all(&[0, 2])?;
    m.call(MODEL, "erasure", &[TYPE], TYPE)?;
    m.cast(REF)?;
    m.store(2, REF)?;
    m.join(&[top])?;
    m.new_object(REF)?;
    field(m, 1, REF, "decl", DECL)?;
    m.static_call(COLLECTIONS, "emptyList", &[], LIST)?;
    m.load(2)?;
    m.init(REF, &[DECL, LIST, REF])?;
    m.ret(TYPE)?;
    m.end_scope(2);
    m.join(&[other])?;
    for (ty, method) in [(AT, "getComponentType"), (TV, "getUpperBound")] {
        let other = is(m, 1, ty, false)?;
        if ty == AT {
            m.new_object(ARRAY)?;
        }
        m.load(0)?;
        interface(m, 1, ty, method, TYPE)?;
        m.call(MODEL, "erasure", &[TYPE], TYPE)?;
        if ty == AT {
            m.init(ARRAY, &[TYPE])?;
        }
        m.ret(TYPE)?;
        m.join(&[other])?;
    }
    m.load(1)?;
    m.ret(TYPE)
}
// Outer<Integer>.Plain.Deep<String> has an unparameterized intermediate
// declaration, so consult all enclosing types.
fn parameterized(m: &mut Method) -> Result<()> {
    let start = m.loop_start()?;
    m.load(0)?;
    let end = m.branch(NULL)?;
    m.load(0)?;
    m.read_from(REF, "args", LIST)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let present = m.branch(FALSE)?;
    m.load(0)?;
    m.read_from(REF, "outer", REF)?;
    m.store(0, REF)?;
    m.repeat(start)?;
    m.join(&[end])?;
    m.bool_result(false)?;
    m.join(&[present])?;
    m.bool_result(true)
}
fn arguments(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.op(0xbe, 1, 1)?;
    m.load(0)?;
    m.interface(TE, "getTypeParameters", &[], LIST)?;
    m.interface(LIST, "size", &[], "I")?;
    let count = m.branch(0x9f)?;
    invalid(m, 0, "")?;
    m.join(&[count])?;
    m.create(ARRAY_LIST)?;
    m.store(2, LIST)?;
    m.empty_local(3, TYPE)?;
    m.load(1)?;
    m.static_call("java/util/Arrays", "asList", &["[Ljava/lang/Object;"], LIST)?;
    m.for_each(4, |m| {
        m.next(4)?;
        m.cast(TYPE)?;
        m.store(3, TYPE)?;
        m.load(3)?;
        m.static_call(MODEL, "reference", &[TYPE], "Z")?;
        let reference = m.branch(TRUE)?;
        let wildcard = is(m, 3, "javax/lang/model/type/WildcardType", true)?;
        invalid(m, 3, "")?;
        m.join(&[reference, wildcard])?;
        m.load_all(&[2, 3])?;
        m.change(LIST, "add")
    })?;
    m.load(2)?;
    m.ret(LIST)
}
fn declared(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.interface(ELEMENT, "asType", &[], TYPE)?;
    m.cast(REF)?;
    m.store(3, REF)?;
    m.load(2)?;
    m.op(0xbe, 1, 1)?;
    let args = m.branch(TRUE)?;
    m.load_all(&[0, 3])?;
    m.call(MODEL, "erasure", &[TYPE], TYPE)?;
    m.cast(DT)?;
    m.ret(DT)?;
    m.join(&[args])?;
    field(m, 3, REF, "outer", REF)?;
    m.static_call(MODEL, "parameterized", &[REF], "Z")?;
    let simple = m.branch(FALSE)?;
    invalid(m, 1, "")?;
    m.join(&[simple])?;
    m.new_object(REF)?;
    m.load(1)?;
    m.cast(DECL)?;
    m.load_all(&[1, 2])?;
    m.static_call(MODEL, "typeArguments", DECLARE, LIST)?;
    field(m, 3, REF, "outer", REF)?;
    m.init(REF, &[DECL, LIST, REF])?;
    m.ret(DT)
}
fn member(m: &mut Method) -> Result<()> {
    m.load(1)?;
    let top = m.branch(NULL)?;
    m.load(2)?;
    m.interface(ELEMENT, "getEnclosingElement", &[], ELEMENT)?;
    m.load(1)?;
    m.interface(DT, "asElement", &[], ELEMENT)?;
    let valid = m.branch(EQUAL)?;
    invalid(m, 2, "")?;
    m.join(&[valid])?;
    m.load(1)?;
    m.cast(REF)?;
    m.static_call(MODEL, "parameterized", &[REF], "Z")?;
    let generic = m.branch(TRUE)?;
    m.join(&[top])?;
    m.load_all(&[0, 2, 3])?;
    m.call(MODEL, "getDeclaredType", DECLARE, DT)?;
    m.ret(DT)?;
    m.join(&[generic])?;
    m.new_object(REF)?;
    m.load(2)?;
    m.cast(DECL)?;
    m.load_all(&[2, 3])?;
    m.static_call(MODEL, "typeArguments", DECLARE, LIST)?;
    m.load(1)?;
    m.cast(REF)?;
    m.init(REF, &[DECL, LIST, REF])?;
    m.ret(DT)
}
