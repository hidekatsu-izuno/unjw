//! Declaration identity, member discovery and ElementVisitor dispatch.
use super::*;
const VISITOR: &str = "javax/lang/model/element/ElementVisitor";
const ELEMENT_KIND: &str = "javax/lang/model/element/ElementKind";
const MODIFIER: &str = "javax/lang/model/element/Modifier";
const PARAMETER: &str = "javax/lang/model/element/TypeParameterElement";
const COMPONENT: &str = "javax/lang/model/element/RecordComponentElement";
const VARIABLE: &str = "javax/lang/model/element/VariableElement";
const EXECUTABLE: &str = "javax/lang/model/element/ExecutableElement";
const MOD: &str = "UnjwModule";
const PKG: &str = "UnjwPackage";
const VAR: &str = "UnjwVariable";
const RECORD: &str = "UnjwRecordComponent";
const PARAM: &str = "UnjwParameter";
const METHOD: &str = "UnjwExecutable";
const NODE_ARGS: &[&str] = &[MODEL, NODE, ELEMENT_KIND, STR, STR];
const MEMBER_ARGS: &[&str] = &[NODE, ELEMENT_KIND, STR, STR];

pub(super) fn emit(classes: &mut Vec<(&'static str, Vec<u8>)>) -> Result<()> {
    classes.push((NODE, node()?));
    for (name, interface, visit, implementation) in [
        (
            DECL,
            "javax/lang/model/element/TypeElement",
            "visitType",
            declaration as fn(&mut Binding) -> Result<()>,
        ),
        (
            PKG,
            "javax/lang/model/element/PackageElement",
            "visitPackage",
            package,
        ),
        (
            MOD,
            "javax/lang/model/element/ModuleElement",
            "visitModule",
            directives::module,
        ),
        (VAR, VARIABLE, "visitVariable", variable),
        (RECORD, COMPONENT, "visitRecordComponent", component),
        (PARAM, PARAMETER, "visitTypeParameter", parameter),
        (METHOD, EXECUTABLE, "visitExecutable", executable),
    ] {
        let mut b = Binding::new(name, NODE);
        b.implement(interface);
        b.visitor(VISITOR, visit, interface)?;
        implementation(&mut b)?;
        if matches!(name, PKG | MOD) {
            symbol(&mut b, if name == MOD { "MODULE" } else { "PACKAGE" })?;
        }
        classes.push((
            name,
            if name == DECL {
                b.finish_open(25)?
            } else {
                b.finish(25)?
            },
        ));
    }
    Ok(())
}
fn node() -> Result<Vec<u8>> {
    let mut b = Binding::new(NODE, ANNOTATED);
    b.implement(ELEMENT);
    let fields = ["model", "owner", "kind", "name", "signature"];
    for (name, &ty) in fields.into_iter().zip(NODE_ARGS) {
        b.field(crate::java::classfile::FINAL, name, ty);
    }
    for name in ["doc", "location"] {
        b.field(0, name, STR);
    }
    for name in ["markdown", "mandated", "componentMember", "deprecated"] {
        b.field(0, name, "Z");
    }
    b.field(0, "source", files::JAVA);
    b.generic_field("flags", SET, &format!("L{MODIFIER};"));
    b.list_field("typeUses", ANNOTATION_MIRROR);
    b.list_field("members", ELEMENT);
    b.list_field("params", PARAMETER);
    b.method(0, "<init>", NODE_ARGS, "V", |m| {
        m.load(0)?;
        m.init(ANNOTATED, &[])?;
        for (i, (name, &ty)) in fields.into_iter().zip(NODE_ARGS).enumerate() {
            m.load(0)?;
            m.load(1 + i as u16)?;
            m.put(name, ty)?;
        }
        m.initialize("flags", SET, "java/util/LinkedHashSet")?;
        for name in ["typeUses", "members", "params"] {
            m.initialize(name, LIST, ARRAY_LIST)?;
        }
        m.ret("V")
    })?;
    b.accessor("getKind", "kind", ELEMENT_KIND, ELEMENT_KIND)?;
    b.accessor("getEnclosingElement", "owner", NODE, ELEMENT)?;
    b.list_view("getTypeParameters", "params", PARAMETER)?;
    b.method(PUBLIC, "getModifiers", &[], SET, |m| {
        m.get("flags", SET)?;
        m.static_call(COLLECTIONS, "unmodifiableSet", &[SET], SET)?;
        m.ret(SET)
    })?;
    b.return_signature(SET, &format!("L{MODIFIER};"));
    b.method(PUBLIC, "getSimpleName", &[], NAME, simple_name)?;
    b.method(PUBLIC, "toString", &[], STR, |m| {
        m.load(0)?;
        m.get("name", STR)?;
        m.static_call(MODEL, "elementText", &[ELEMENT, STR], STR)?;
        m.ret(STR)
    })?;
    b.method(0, "completeMembers", &[], "V", |m| {
        m.get("model", MODEL)?;
        m.load(0)?;
        m.call(MODEL, "context", &[NODE], MOD)?;
        m.store(1, MOD)?;
        // Remove before resolving so recursive lookups cannot enter the same binary twice.
        m.load(1)?;
        m.read_from(MOD, "binaryMembers", MAP)?;
        m.get("name", STR)?;
        m.interface(MAP, "remove", &[OBJ], OBJ)?;
        m.cast(LIST)?;
        m.store(2, LIST)?;
        m.load(2)?;
        let pending = m.branch(NONNULL)?;
        m.ret("V")?;
        m.join(&[pending])?;
        m.load(2)?;
        m.for_each(3, |m| {
            m.get("model", MODEL)?;
            m.load(1)?;
            m.next(3)?;
            m.cast(STR)?;
            m.constant(ELEMENT_KIND, "CLASS")?;
            m.call(MODEL, "external", &[MOD, STR, ELEMENT_KIND], DECL)?;
            m.pop()
        })?;
        m.ret("V")
    })?;
    b.method(PUBLIC, "getEnclosedElements", &[], LIST, |m| {
        m.load(0)?;
        m.instance(PKG)?;
        let package = m.branch(TRUE)?;
        m.load(0)?;
        m.instance(DECL)?;
        let skip = m.branch(FALSE)?;
        m.join(&[package])?;
        m.load(0)?;
        m.call(NODE, "completeMembers", &[], "V")?;
        m.join(&[skip])?;
        m.get("members", LIST)?;
        m.static_call(COLLECTIONS, "unmodifiableList", &[LIST], LIST)?;
        m.ret(LIST)
    })?;
    b.return_signature(LIST, &format!("+L{ELEMENT};"));
    b.method(0, "declaredType", &[], TYPE, |m| {
        m.get("model", MODEL)?;
        m.get("signature", STR)?;
        m.load(0)?;
        m.call(MODEL, "mirror", &[STR, NODE], TYPE)?;
        m.cast(MIRROR)?;
        m.store(1, MIRROR)?;
        m.load(1)?;
        m.store(2, MIRROR)?;
        let start = m.loop_start()?;
        m.load(2)?;
        m.instance(mirrors::ARRAY)?;
        let leaf = m.branch(FALSE)?;
        m.load(2)?;
        m.cast(mirrors::ARRAY)?;
        m.read_from(mirrors::ARRAY, "component", TYPE)?;
        m.cast(MIRROR)?;
        m.store(2, MIRROR)?;
        m.repeat(start)?;
        m.join(&[leaf])?;
        m.load(2)?;
        m.read_from(ANNOTATED, "annotations", LIST)?;
        m.get("typeUses", LIST)?;
        m.interface(LIST, "addAll", &["java/util/Collection"], "Z")?;
        m.pop()?;
        m.load(1)?;
        m.ret(TYPE)
    })?;
    b.method(PUBLIC, "asType", &[], TYPE, declared_type)?;
    b.finish_base(25)
}
fn declared_type(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.call(NODE, "declaredType", &[], TYPE)?;
    m.ret(TYPE)
}
fn simple_name(m: &mut Method) -> Result<()> {
    m.new_object(model::TEXT)?;
    m.get("name", STR)?;
    m.get("name", STR)?;
    m.integer('.' as i32)?;
    m.call(STR, "lastIndexOf", &["I"], "I")?;
    m.integer(1)?;
    m.op(0x60, 2, 1)?;
    m.call(STR, "substring", &["I"], STR)?;
    m.init(model::TEXT, &[STR])?;
    m.ret(NAME)
}
fn qualified_name(m: &mut Method) -> Result<()> {
    m.new_object(model::TEXT)?;
    m.get("name", STR)?;
    m.init(model::TEXT, &[STR])?;
    m.ret(NAME)
}
fn package(b: &mut Binding) -> Result<()> {
    b.field(0, "module", MOD);
    b.method(PUBLIC, "<init>", &[MODEL, STR], "V", |m| {
        m.load(0)?;
        m.load(1)?;
        m.null()?;
        m.constant(ELEMENT_KIND, "PACKAGE")?;
        m.load(2)?;
        m.load(2)?;
        m.init(NODE, NODE_ARGS)?;
        m.ret("V")
    })?;
    b.method(0, "attach", &[MOD], "V", |m| {
        m.get("module", MOD)?;
        let attached = m.branch(NONNULL)?;
        m.load(0)?;
        m.load(1)?;
        m.put("module", MOD)?;
        m.load(1)?;
        m.read_from(NODE, "members", LIST)?;
        m.load(0)?;
        m.change(LIST, "add")?;
        m.join(&[attached])?;
        m.ret("V")
    })?;
    b.method(PUBLIC, "getEnclosingElement", &[], ELEMENT, |m| {
        m.get("model", MODEL)?;
        m.read_from(MODEL, "moduleAware", "Z")?;
        let legacy = m.branch(FALSE)?;
        m.get("module", MOD)?;
        m.ret(ELEMENT)?;
        m.join(&[legacy])?;
        m.null()?;
        m.ret(ELEMENT)
    })?;
    Ok(())
}
fn symbol(b: &mut Binding, kind: &str) -> Result<()> {
    b.method(PUBLIC, "getQualifiedName", &[], NAME, qualified_name)?;
    b.method(PUBLIC, "isUnnamed", &[], "Z", |m| {
        m.get("name", STR)?;
        m.call(STR, "isEmpty", &[], "Z")?;
        m.ret("Z")
    })?;
    b.method(PUBLIC, "asType", &[], TYPE, |m| {
        m.get("model", MODEL)?;
        m.constant(KIND, kind)?;
        m.get("name", STR)?;
        m.load(0)?;
        m.call(MODEL, "symbolType", &[KIND, STR, ELEMENT], TYPE)?;
        m.ret(TYPE)
    })
}

fn declaration(b: &mut Binding) -> Result<()> {
    const NEST: &str = "javax/lang/model/element/NestingKind";
    let lists = [
        ("interfaces", "getInterfaces", TYPE),
        ("permitted", "getPermittedSubclasses", TYPE),
        ("components", "getRecordComponents", COMPONENT),
    ];
    for (field, method, ty) in lists {
        b.list_field(field, ty);
        b.list_view(method, field, ty)?;
    }
    for flag in ["anonymous", "unresolved"] {
        b.field(0, flag, "Z");
    }
    b.method(PUBLIC, "<init>", NODE_ARGS, "V", |m| {
        for i in 0..=5 {
            m.load(i)?;
        }
        m.init(NODE, NODE_ARGS)?;
        for (field, _, _) in lists {
            m.initialize(field, LIST, ARRAY_LIST)?;
        }
        m.ret("V")
    })?;
    for method in ["getSimpleName", "getQualifiedName"] {
        b.method(PUBLIC, method, &[], NAME, |m| {
            m.get("anonymous", "Z")?;
            let named = m.branch(FALSE)?;
            m.new_object(model::TEXT)?;
            m.literal("")?;
            m.init(model::TEXT, &[STR])?;
            m.ret(NAME)?;
            m.join(&[named])?;
            if method == "getSimpleName" {
                simple_name(m)
            } else {
                qualified_name(m)
            }
        })?;
    }
    b.method(PUBLIC, "getNestingKind", &[], NEST, |m| {
        m.get("anonymous", "Z")?;
        let named = m.branch(FALSE)?;
        m.constant(NEST, "ANONYMOUS")?;
        m.ret(NEST)?;
        m.join(&[named])?;
        m.get("owner", NODE)?;
        m.instance(PKG)?;
        let nested = m.branch(FALSE)?;
        m.constant(NEST, "TOP_LEVEL")?;
        m.ret(NEST)?;
        m.join(&[nested])?;
        m.constant(NEST, "MEMBER")?;
        m.ret(NEST)
    })?;
    b.method(PUBLIC, "getSuperclass", &[], TYPE, |m| {
        m.get("model", MODEL)?;
        m.get("signature", STR)?;
        m.load(0)?;
        m.call(MODEL, "mirror", &[STR, NODE], TYPE)?;
        m.ret(TYPE)
    })?;
    b.method(PUBLIC, "asType", &[], TYPE, |m| {
        m.create(ARRAY_LIST)?;
        m.store(1, LIST)?;
        m.get("params", LIST)?;
        m.for_each(2, |m| {
            m.load(1)?;
            m.next(2)?;
            m.cast(PARAMETER)?;
            m.interface(ELEMENT, "asType", &[], TYPE)?;
            m.change(LIST, "add")
        })?;
        m.get("unresolved", "Z")?;
        let resolved = m.branch(FALSE)?;
        for ty in [mirrors::MISSING, REF] {
            if ty == REF {
                m.join(&[resolved])?;
            }
            m.new_object(ty)?;
            m.load(0)?;
            m.load(1)?;
            m.init(ty, &[DECL, LIST])?;
            m.ret(TYPE)?;
        }
        Ok(())
    })
}

fn member(m: &mut Method, kind: Option<&str>) -> Result<()> {
    m.load(0)?;
    m.load(1)?;
    m.read_from(NODE, "model", MODEL)?;
    m.load(1)?;
    if let Some(kind) = kind {
        m.constant(ELEMENT_KIND, kind)?;
        m.load(2)?;
        m.load(if kind == "TYPE_PARAMETER" { 2 } else { 3 })?;
    } else {
        for i in 2..=4 {
            m.load(i)?;
        }
    }
    m.init(NODE, NODE_ARGS)
}
fn variable(b: &mut Binding) -> Result<()> {
    b.field(0, "body", DECL);
    b.field(0, "constant", VALUE);
    b.method(PUBLIC, "<init>", MEMBER_ARGS, "V", |m| {
        member(m, None)?;
        m.ret("V")
    })?;
    b.method(PUBLIC, "getConstantValue", &[], OBJ, |m| {
        m.get("constant", VALUE)?;
        let present = m.branch(NONNULL)?;
        m.null()?;
        m.ret(OBJ)?;
        m.join(&[present])?;
        m.get("constant", VALUE)?;
        m.call(VALUE, "getValue", &[], OBJ)?;
        m.ret(OBJ)
    })
}
fn component(b: &mut Binding) -> Result<()> {
    b.method(PUBLIC, "<init>", &[NODE, STR, STR], "V", |m| {
        member(m, Some("RECORD_COMPONENT"))?;
        m.ret("V")
    })?;
    b.method(PUBLIC, "getAccessor", &[], EXECUTABLE, |m| {
        m.null()?;
        m.store(1, ELEMENT)?;
        m.get("owner", NODE)?;
        m.read_from(NODE, "members", LIST)?;
        m.for_each(2, |m| {
            m.next(2)?;
            m.cast(ELEMENT)?;
            m.store(1, ELEMENT)?;
            m.load(1)?;
            m.instance(EXECUTABLE)?;
            let skip = m.branch(FALSE)?;
            m.load(1)?;
            m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
            m.get("name", STR)?;
            m.interface(NAME, "contentEquals", &[SEQ], "Z")?;
            let different = m.branch(FALSE)?;
            m.load(1)?;
            m.cast(EXECUTABLE)?;
            m.ret(EXECUTABLE)?;
            m.join(&[skip, different])
        })?;
        m.null()?;
        m.ret(EXECUTABLE)
    })
}
fn parameter(b: &mut Binding) -> Result<()> {
    b.field(0, "lower", TYPE);
    b.list_field("bounds", TYPE);
    b.method(PUBLIC, "<init>", &[NODE, STR], "V", |m| {
        member(m, Some("TYPE_PARAMETER"))?;
        m.initialize("lower", TYPE, mirrors::NIL)?;
        m.initialize("bounds", LIST, ARRAY_LIST)?;
        m.ret("V")
    })?;
    b.accessor("getGenericElement", "owner", NODE, ELEMENT)?;
    b.list_view("getBounds", "bounds", TYPE)?;
    b.method(PUBLIC, "asType", &[], TYPE, |m| {
        m.new_object(mirrors::GENERIC)?;
        m.load(0)?;
        m.init(mirrors::GENERIC, &[PARAM])?;
        m.ret(TYPE)
    })
}
fn executable(b: &mut Binding) -> Result<()> {
    const FUNCTION: &str = "UnjwExecutableType";
    const THROWN: &str = "UnjwMirrorList";
    b.list_field("arguments", VARIABLE);
    b.list_field("thrown", TYPE);
    for (field, ty) in [
        ("receiver", STR),
        ("varargs", "Z"),
        ("compact", "Z"),
        ("defaultValue", VALUE),
    ] {
        b.field(0, field, ty);
    }
    b.method(PUBLIC, "<init>", MEMBER_ARGS, "V", |m| {
        member(m, None)?;
        m.initialize("arguments", LIST, ARRAY_LIST)?;
        m.initialize("thrown", LIST, ARRAY_LIST)?;
        m.load(0)?;
        m.literal("")?;
        m.put("receiver", STR)?;
        m.ret("V")
    })?;
    b.list_view("getParameters", "arguments", VARIABLE)?;
    b.method(PUBLIC, "getReturnType", &[], TYPE, declared_type)?;
    b.method(PUBLIC, "toString", &[], STR, |m| {
        m.get("name", STR)?;
        m.store(1, STR)?;
        m.get("kind", ELEMENT_KIND)?;
        m.constant(ELEMENT_KIND, "CONSTRUCTOR")?;
        let ordinary = m.branch(DIFFERENT)?;
        m.get("owner", NODE)?;
        m.call(NODE, "getSimpleName", &[], NAME)?;
        m.text()?;
        m.store(1, STR)?;
        m.join(&[ordinary])?;
        m.load(0)?;
        m.integer(0)?;
        m.static_call(MODEL, "typeParameters", &[NODE, "Z"], STR)?;
        m.load(1)?;
        m.concat()?;
        m.load(0)?;
        m.null()?;
        m.static_call(MODEL, "parameters", &[METHOD, STR], STR)?;
        m.concat()?;
        m.ret(STR)
    })?;
    b.method(PUBLIC, "getReceiverType", &[], TYPE, |m| {
        m.get("model", MODEL)?;
        m.get("receiver", STR)?;
        m.load(0)?;
        m.call(MODEL, "mirror", &[STR, NODE], TYPE)?;
        m.ret(TYPE)
    })?;
    b.method(PUBLIC, "asType", &[], TYPE, |m| {
        m.new_object(FUNCTION)?;
        m.load(0)?;
        m.init(FUNCTION, &[METHOD])?;
        m.ret(TYPE)
    })?;
    b.accessor("isVarArgs", "varargs", "Z", "Z")?;
    b.accessor(
        "getDefaultValue",
        "defaultValue",
        VALUE,
        "javax/lang/model/element/AnnotationValue",
    )?;
    b.method(PUBLIC, "isDefault", &[], "Z", |m| {
        m.get("flags", SET)?;
        m.constant(MODIFIER, "DEFAULT")?;
        m.interface(SET, "contains", &[OBJ], "Z")?;
        m.ret("Z")
    })?;
    b.method(PUBLIC, "getThrownTypes", &[], LIST, |m| {
        m.new_object(THROWN)?;
        m.get("thrown", LIST)?;
        m.init(THROWN, &[LIST])?;
        m.ret(LIST)
    })?;
    b.return_signature(LIST, &format!("+L{TYPE};"));
    Ok(())
}
