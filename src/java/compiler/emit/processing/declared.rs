//! Declared and executable types. An enclosing instance participates in
//! substitution only for non-static members.
use super::*;
const DECLARED: &str = "javax/lang/model/type/DeclaredType";
const EXECUTABLE: &str = "javax/lang/model/type/ExecutableType";
const VARIABLE: &str = "javax/lang/model/type/TypeVariable";
const VISITOR: &str = "javax/lang/model/type/TypeVisitor";
const MODIFIER: &str = "javax/lang/model/element/Modifier";
const METHOD: &str = "UnjwExecutable";
const BUILDER: &str = "java/lang/StringBuilder";
const FUNCTION: &str = "UnjwExecutableType";
const THROWN: &str = "UnjwMirrorList";

pub(super) fn emit(classes: &mut Vec<(&'static str, Vec<u8>)>) -> Result<()> {
    classes.extend([
        (MIRROR, mirror()?),
        (REF, reference()?),
        (FUNCTION, function()?),
        (THROWN, thrown()?),
    ]);
    Ok(())
}

pub(super) fn join(m: &mut Method) -> Result<()> {
    m.create(BUILDER)?;
    m.store(1, BUILDER)?;
    m.load(0)?;
    m.for_each(2, |m| {
        m.load(1)?;
        m.call(BUILDER, "length", &[], "I")?;
        let first = m.branch(FALSE)?;
        m.load(1)?;
        m.literal(",")?;
        m.call(BUILDER, "append", &[STR], BUILDER)?;
        m.pop()?;
        m.join(&[first])?;
        m.load(1)?;
        m.next(2)?;
        m.call(BUILDER, "append", &[OBJ], BUILDER)?;
        m.pop()
    })?;
    m.load(1)?;
    m.text()?;
    m.ret(STR)
}
fn mirror() -> Result<Vec<u8>> {
    let mut b = Binding::new(MIRROR, ANNOTATED);
    b.implement(TYPE);
    b.field(0, "kind", KIND);
    b.field(0, "name", STR);
    b.method(0, "<init>", &[KIND, STR], "V", |m| {
        m.load(0)?;
        m.init(ANNOTATED, &[])?;
        m.load(0)?;
        m.load(1)?;
        m.put("kind", KIND)?;
        m.load(0)?;
        m.load(2)?;
        m.put("name", STR)?;
        m.ret("V")
    })?;
    b.accessor("getKind", "kind", KIND, KIND)?;
    b.method(0, "annotationPrefix", &[], STR, |m| {
        m.create(BUILDER)?;
        m.store(1, BUILDER)?;
        m.get("annotations", LIST)?;
        m.for_each(2, |m| {
            m.load(1)?;
            m.next(2)?;
            m.call(BUILDER, "append", &[OBJ], BUILDER)?;
            m.literal(" ")?;
            m.call(BUILDER, "append", &[STR], BUILDER)?;
            m.pop()
        })?;
        m.load(1)?;
        m.text()?;
        m.ret(STR)
    })?;
    b.method(PUBLIC, "toString", &[], STR, |m| {
        bare_name(m)?;
        m.load(0)?;
        m.call(MIRROR, "annotationPrefix", &[], STR)?;
        m.get("name", STR)?;
        m.concat()?;
        m.ret(STR)
    })?;
    b.finish_base(25)
}
fn bare_name(m: &mut Method) -> Result<()> {
    m.get("annotations", LIST)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let annotated = m.branch(FALSE)?;
    m.get("name", STR)?;
    m.ret(STR)?;
    m.join(&[annotated])
}
fn reference() -> Result<Vec<u8>> {
    let mut b = Binding::new(REF, MIRROR);
    b.implement(DECLARED);
    b.visitor(VISITOR, "visitDeclared", DECLARED)?;
    b.field(0, "decl", DECL);
    b.list_field("args", TYPE);
    b.field(0, "outer", REF);
    b.method(STATIC, "enclosing", &[DECL], REF, |m| {
        m.load(0)?;
        m.read_from(NODE, "owner", NODE)?;
        m.instance(DECL)?;
        let top = m.branch(FALSE)?;
        m.load(0)?;
        m.read_from(NODE, "flags", SET)?;
        m.constant(MODIFIER, "STATIC")?;
        m.interface(SET, "contains", &[OBJ], "Z")?;
        let member = m.branch(FALSE)?;
        m.join(&[top])?;
        m.null()?;
        m.ret(REF)?;
        m.join(&[member])?;
        m.load(0)?;
        m.read_from(NODE, "owner", NODE)?;
        m.call(NODE, "asType", &[], TYPE)?;
        m.cast(REF)?;
        m.ret(REF)
    })?;
    b.method(PUBLIC, "<init>", &[DECL, LIST], "V", |m| {
        m.load(0)?;
        m.load(1)?;
        m.load(2)?;
        m.load(1)?;
        m.static_call(REF, "enclosing", &[DECL], REF)?;
        m.init(REF, &[DECL, LIST, REF])?;
        m.ret("V")
    })?;
    b.method(
        STATIC,
        "label",
        &[DECL, LIST, REF, STR],
        STR,
        reference_label,
    )?;
    b.method(PUBLIC, "<init>", &[DECL, LIST, REF], "V", |m| {
        m.load(0)?;
        m.constant(KIND, "DECLARED")?;
        m.load(1)?;
        m.load(2)?;
        m.load(3)?;
        m.null()?;
        m.static_call(REF, "label", &[DECL, LIST, REF, STR], STR)?;
        m.init(MIRROR, &[KIND, STR])?;
        for (i, field, ty) in [(1, "decl", DECL), (2, "args", LIST), (3, "outer", REF)] {
            m.load(0)?;
            m.load(i)?;
            m.put(field, ty)?;
        }
        m.ret("V")
    })?;
    b.method(PUBLIC, "toString", &[], STR, |m| {
        bare_name(m)?;
        m.get("decl", DECL)?;
        m.get("args", LIST)?;
        m.get("outer", REF)?;
        m.load(0)?;
        m.call(MIRROR, "annotationPrefix", &[], STR)?;
        m.static_call(REF, "label", &[DECL, LIST, REF, STR], STR)?;
        m.ret(STR)
    })?;
    b.accessor("asElement", "decl", DECL, ELEMENT)?;
    b.list_view("getTypeArguments", "args", TYPE)?;
    b.method(PUBLIC, "getEnclosingType", &[], TYPE, |m| {
        m.get("outer", REF)?;
        let top = m.branch(NULL)?;
        m.get("outer", REF)?;
        m.ret(TYPE)?;
        m.join(&[top])?;
        m.get("decl", DECL)?;
        m.read_from(NODE, "model", MODEL)?;
        m.literal("")?;
        m.call(MODEL, "mirror", &[STR], TYPE)?;
        m.ret(TYPE)
    })?;
    b.finish_open(25)
}

fn reference_label(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.read_from(NODE, "name", STR)?;
    m.store(4, STR)?;
    m.load(2)?;
    let nested = m.branch(NONNULL)?;
    m.load(3)?;
    let ordinary = m.branch(NULL)?;
    // A type-use annotation follows the package or enclosing name.
    m.load(4)?;
    m.integer(0)?;
    m.load(4)?;
    m.integer('.' as i32)?;
    m.call(STR, "lastIndexOf", &["I"], "I")?;
    m.integer(1)?;
    m.op(0x60, 2, 1)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.store(4, STR)?;
    let package = m.branch(0xa7)?;
    m.join(&[nested])?;
    m.load(2)?;
    m.text()?;
    m.append(".")?;
    m.store(4, STR)?;
    m.join(&[package])?;
    m.load(3)?;
    let plain = m.branch(NULL)?;
    m.load(4)?;
    m.load(3)?;
    m.concat()?;
    m.store(4, STR)?;
    m.join(&[plain])?;
    m.load(4)?;
    m.load(0)?;
    m.call(DECL, "getSimpleName", &[], NAME)?;
    m.text()?;
    m.concat()?;
    m.store(4, STR)?;
    m.join(&[ordinary])?;
    m.load(1)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let raw = m.branch(TRUE)?;
    m.load(4)?;
    m.append("<")?;
    m.load(1)?;
    m.static_call(MODEL, "join", &[LIST], STR)?;
    m.concat()?;
    m.append(">")?;
    m.ret(STR)?;
    m.join(&[raw])?;
    m.load(4)?;
    m.ret(STR)
}
fn thrown() -> Result<Vec<u8>> {
    const BASE: &str = "java/util/AbstractList";
    let mut b = Binding::new(THROWN, BASE);
    b.list_field("values", TYPE);
    b.method(0, "<init>", &[LIST], "V", |m| {
        m.load(0)?;
        m.init(BASE, &[])?;
        m.load(0)?;
        m.load(1)?;
        m.put("values", LIST)?;
        m.ret("V")
    })?;
    b.method(PUBLIC, "size", &[], "I", |m| {
        m.get("values", LIST)?;
        m.interface(LIST, "size", &[], "I")?;
        m.ret("I")
    })?;
    b.method(PUBLIC, "get", &["I"], OBJ, |m| {
        m.get("values", LIST)?;
        m.load(1)?;
        m.interface(LIST, "get", &["I"], OBJ)?;
        m.ret(OBJ)
    })?;
    b.method(PUBLIC, "toString", &[], STR, |m| {
        m.get("values", LIST)?;
        m.static_call(MODEL, "join", &[LIST], STR)?;
        m.ret(STR)
    })?;
    b.finish(25)
}

fn function() -> Result<Vec<u8>> {
    const ARGS: &[&str] = &[METHOD, LIST, TYPE, LIST, "Z"];
    let mut b = Binding::new(FUNCTION, MIRROR);
    b.implement(EXECUTABLE);
    b.visitor(VISITOR, "visitExecutable", EXECUTABLE)?;
    b.field(0, "method", METHOD);
    b.field(0, "result", TYPE);
    b.field(0, "original", "Z");
    for field in ["args", "thrown"] {
        b.list_field(field, TYPE);
    }
    b.list_field("vars", VARIABLE);
    b.method(STATIC, "parameters", &[METHOD], LIST, |m| {
        m.create(ARRAY_LIST)?;
        m.store(1, LIST)?;
        m.load(0)?;
        m.read_from(METHOD, "arguments", LIST)?;
        m.for_each(2, |m| {
            m.load(1)?;
            m.next(2)?;
            m.cast(ELEMENT)?;
            m.interface(ELEMENT, "asType", &[], TYPE)?;
            m.change(LIST, "add")
        })?;
        m.load(1)?;
        m.ret(LIST)
    })?;
    b.method(STATIC, "label", ARGS, STR, |m| {
        m.literal("")?;
        m.store(5, STR)?;
        m.load(4)?;
        let erased = m.branch(TRUE)?;
        m.load(0)?;
        m.integer(0)?;
        m.static_call(MODEL, "typeParameters", &[NODE, "Z"], STR)?;
        m.store(5, STR)?;
        m.join(&[erased])?;
        m.load(5)?;
        m.append("(")?;
        m.load(1)?;
        m.static_call(MODEL, "join", &[LIST], STR)?;
        m.concat()?;
        m.append(")")?;
        m.load(2)?;
        m.text()?;
        m.concat()?;
        m.ret(STR)
    })?;
    b.method(PUBLIC, "<init>", &[METHOD], "V", |m| {
        m.load(0)?;
        m.load(1)?;
        m.load(1)?;
        m.static_call(FUNCTION, "parameters", &[METHOD], LIST)?;
        m.load(1)?;
        m.call(METHOD, "getReturnType", &[], TYPE)?;
        m.load(1)?;
        m.read_from(METHOD, "thrown", LIST)?;
        m.integer(0)?;
        m.init(FUNCTION, ARGS)?;
        m.flag("original")?;
        m.ret("V")
    })?;
    b.method(PUBLIC, "<init>", ARGS, "V", |m| {
        m.load(0)?;
        m.constant(KIND, "EXECUTABLE")?;
        for i in 1..=5 {
            m.load(i)?;
        }
        m.static_call(FUNCTION, "label", ARGS, STR)?;
        m.init(MIRROR, &[KIND, STR])?;
        for (i, field) in ["method", "args", "result", "thrown"]
            .into_iter()
            .enumerate()
        {
            m.load(0)?;
            m.load(1 + i as u16)?;
            m.put(field, ARGS[i])?;
        }
        m.initialize("vars", LIST, ARRAY_LIST)?;
        m.load(5)?;
        let generic = m.branch(FALSE)?;
        m.ret("V")?;
        m.join(&[generic])?;
        m.load(1)?;
        m.read_from(NODE, "params", LIST)?;
        m.for_each(6, |m| {
            m.get("vars", LIST)?;
            m.next(6)?;
            m.cast(ELEMENT)?;
            m.interface(ELEMENT, "asType", &[], TYPE)?;
            m.cast(VARIABLE)?;
            m.change(LIST, "add")
        })?;
        m.ret("V")
    })?;
    b.list_view("getParameterTypes", "args", TYPE)?;
    b.list_view("getTypeVariables", "vars", VARIABLE)?;
    b.accessor("getReturnType", "result", TYPE, TYPE)?;
    b.method(PUBLIC, "getReceiverType", &[], TYPE, |m| {
        m.get("original", "Z")?;
        let transformed = m.branch(FALSE)?;
        m.get("method", METHOD)?;
        m.call(METHOD, "getReceiverType", &[], TYPE)?;
        m.ret(TYPE)?;
        m.join(&[transformed])?;
        m.get("method", METHOD)?;
        m.read_from(NODE, "model", MODEL)?;
        m.constant(KIND, "NONE")?;
        m.call(MODEL, "getNoType", &[KIND], NO_TYPE)?;
        m.ret(TYPE)
    })?;
    b.method(PUBLIC, "getThrownTypes", &[], LIST, |m| {
        m.new_object(THROWN)?;
        m.get("thrown", LIST)?;
        m.init(THROWN, &[LIST])?;
        m.ret(LIST)
    })?;
    b.return_signature(LIST, &format!("+L{TYPE};"));
    b.finish(25)
}
