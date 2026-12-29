//! Implement the five ModuleElement directives, including visitors and
//! the distinction between unqualified exports and an explicit target list.
use super::*;
const MODULE: &str = "javax/lang/model/element/ModuleElement";
const PACKAGE: &str = "javax/lang/model/element/PackageElement";
const SERVICE: &str = "javax/lang/model/element/TypeElement";
const DIRECTIVE_KIND: &str = "javax/lang/model/element/ModuleElement$DirectiveKind";
const VISITOR: &str = "javax/lang/model/element/ModuleElement$DirectiveVisitor";
const DEP: &str = "UnjwModule";
const PKG: &str = "UnjwPackage";

pub(super) fn emit(classes: &mut Vec<(&'static str, Vec<u8>)>) -> Result<()> {
    for name in [
        "UnjwRequires",
        "UnjwExports",
        "UnjwOpens",
        "UnjwUses",
        "UnjwProvides",
    ] {
        let suffix = &name["Unjw".len()..];
        let iface = format!("{MODULE}${suffix}Directive");
        let mut b = Binding::new(name, OBJ);
        b.implement(&iface);
        let fields: &[(&str, &str, &str, &str)] = match suffix {
            "Requires" => &[
                ("dependency", DEP, "getDependency", MODULE),
                ("phase", "Z", "isStatic", "Z"),
                ("transitive", "Z", "isTransitive", "Z"),
                ("mandated", "Z", "", "Z"),
            ],
            "Exports" | "Opens" => &[
                ("pkg", PKG, "getPackage", PACKAGE),
                ("targets", LIST, "getTargetModules", LIST),
            ],
            "Uses" => &[("service", SERVICE, "getService", SERVICE)],
            "Provides" => &[
                ("service", SERVICE, "getService", SERVICE),
                ("impl", LIST, "getImplementations", LIST),
            ],
            _ => unreachable!(),
        };
        let args = fields.iter().map(|f| f.1).collect::<Vec<_>>();
        b.method(PUBLIC, "<init>", &args, "V", |m| {
            m.load(0)?;
            m.init(OBJ, &[])?;
            for (i, &(field, ty, _, _)) in fields.iter().enumerate() {
                m.load(0)?;
                m.load(1 + i as u16)?;
                m.put(field, ty)?;
            }
            m.ret("V")
        })?;
        for &(field, ty, getter, result) in fields {
            b.field(crate::java::classfile::FINAL, field, ty);
            if getter.is_empty() {
                continue;
            }
            b.method(PUBLIC, getter, &[], result, |m| {
                if field == "targets" {
                    m.get(field, ty)?;
                    let qualified = m.branch(NONNULL)?;
                    m.null()?;
                    m.ret(LIST)?;
                    m.join(&[qualified])?;
                }
                m.get(field, ty)?;
                if ty == LIST {
                    m.static_call(COLLECTIONS, "unmodifiableList", &[LIST], LIST)?;
                }
                m.ret(result)
            })?;
        }
        b.method(PUBLIC, "getKind", &[], DIRECTIVE_KIND, |m| {
            m.constant(DIRECTIVE_KIND, &suffix.to_ascii_uppercase())?;
            m.ret(DIRECTIVE_KIND)
        })?;
        b.method(PUBLIC, "accept", &[VISITOR, OBJ], OBJ, |m| {
            m.load(1)?;
            m.load(0)?;
            m.load(2)?;
            m.interface(VISITOR, &format!("visit{suffix}"), &[&iface, OBJ], OBJ)?;
            m.ret(OBJ)
        })?;
        classes.push((name, b.finish(25)?));
    }
    Ok(())
}

const DIRECTIVE: &str = "javax/lang/model/element/ModuleElement$Directive";
const ELEMENT_KIND: &str = "javax/lang/model/element/ElementKind";
const HASH: &str = "java/util/HashMap";
const ORDERED: &str = "java/util/LinkedHashMap";

pub(super) fn module(b: &mut Binding) -> Result<()> {
    let tables = [
        ("declarations", DECL, ORDERED),
        ("binaries", STR, HASH),
        ("binaryMembers", "java/util/List<Ljava/lang/String;>", HASH),
        ("packages", PKG, ORDERED),
        ("enclosingPackages", PKG, HASH),
    ];
    for (field, value, _) in tables {
        b.generic_field(field, MAP, &format!("L{STR};L{value};"));
    }
    b.field(0, "open", "Z");
    b.field(0, "automatic", "Z");
    b.field(0, "descriptor", STR);
    b.list_field("directives", DIRECTIVE);
    b.method(PUBLIC, "<init>", &[MODEL, STR], "V", |m| {
        m.load(0)?;
        m.load(1)?;
        m.null()?;
        m.constant(ELEMENT_KIND, "MODULE")?;
        m.load(2)?;
        m.load(2)?;
        m.init(NODE, &[MODEL, NODE, ELEMENT_KIND, STR, STR])?;
        for (field, _, class) in tables {
            m.initialize(field, MAP, class)?;
        }
        m.initialize("directives", LIST, ARRAY_LIST)?;
        m.ret("V")
    })?;
    b.method(0, "has", &[STR], "Z", |m| {
        m.get("declarations", MAP)?;
        m.load(1)?;
        m.interface(MAP, "containsKey", &[OBJ], "Z")?;
        let source = m.branch(TRUE)?;
        m.get("binaries", MAP)?;
        m.load(1)?;
        m.interface(MAP, "containsKey", &[OBJ], "Z")?;
        m.ret("Z")?;
        m.join(&[source])?;
        m.integer(1)?;
        m.ret("Z")
    })?;
    b.accessor("isOpen", "open", "Z", "Z")?;
    b.method(0, "readDescriptor", &[], "V", |m| {
        m.get("descriptor", STR)?;
        m.store(1, STR)?;
        m.load(0)?;
        m.null()?;
        m.put("descriptor", STR)?;
        m.load(1)?;
        m.call(STR, "isEmpty", &[], "Z")?;
        let present = m.branch(FALSE)?;
        m.ret("V")?;
        m.join(&[present])?;
        m.load(1)?;
        split_list(m, ";")?;
        m.for_each(2, |m| {
            m.load(0)?;
            m.next(2)?;
            m.cast(STR)?;
            m.call(DEP, "add", &[STR], "V")
        })?;
        m.ret("V")
    })?;
    b.method(PUBLIC, "getDirectives", &[], LIST, |m| {
        m.get("descriptor", STR)?;
        let entered = m.branch(NULL)?;
        m.load(0)?;
        m.call(DEP, "readDescriptor", &[], "V")?;
        m.join(&[entered])?;
        m.get("directives", LIST)?;
        m.static_call(COLLECTIONS, "unmodifiableList", &[LIST], LIST)?;
        m.ret(LIST)
    })?;
    b.return_signature(LIST, &format!("+L{DIRECTIVE};"));
    for (name, modules) in [("targets", true), ("providers", false)] {
        b.method(0, name, &[STR], LIST, |m| {
            if modules {
                m.load(1)?;
                m.call(STR, "isEmpty", &[], "Z")?;
                let explicit = m.branch(FALSE)?;
                m.null()?;
                m.ret(LIST)?;
                m.join(&[explicit])?;
            }
            m.create(ARRAY_LIST)?;
            m.store(2, LIST)?;
            m.load(1)?;
            split_list(m, ",")?;
            m.for_each(3, |m| {
                m.load(2)?;
                m.get("model", MODEL)?;
                if !modules {
                    m.load(0)?;
                }
                m.next(3)?;
                m.cast(STR)?;
                if modules {
                    m.call(MODEL, "module", &[STR], DEP)?;
                } else {
                    m.constant(ELEMENT_KIND, "CLASS")?;
                    m.call(MODEL, "external", &[DEP, STR, ELEMENT_KIND], DECL)?;
                }
                m.change(LIST, "add")
            })?;
            m.load(2)?;
            m.ret(LIST)
        })?;
    }
    b.method(0, "add", &[STR], "V", add)
}

fn split_list(m: &mut Method, sep: &str) -> Result<()> {
    m.literal(sep)?;
    m.call(STR, "split", &[STR], STRINGS)?;
    m.static_call("java/util/Arrays", "asList", &["[Ljava/lang/Object;"], LIST)
}
fn part(m: &mut Method, i: i32) -> Result<()> {
    m.load(2)?;
    m.integer(i)?;
    m.op(0x32, 2, 1)
}
fn add(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.literal(":")?;
    m.integer(-1)?;
    m.call(STR, "split", &[STR, "I"], STRINGS)?;
    m.store(2, STRINGS)?;
    part(m, 0)?;
    m.store(3, STR)?;
    for kind in ["Requires", "Exports", "Opens", "Uses", "Provides"] {
        let class = format!("Unjw{kind}");
        m.load(3)?;
        m.equals(&kind.to_ascii_uppercase())?;
        let next = m.branch(FALSE)?;
        if kind == "Requires" {
            m.integer(0)?;
            m.store(4, "Z")?;
            m.load(2)?;
            m.op(0xbe, 1, 1)?;
            m.integer(4)?;
            let explicit = m.branch(0xa4)?;
            m.integer(1)?;
            m.store(4, "Z")?;
            m.join(&[explicit])?;
        }
        m.get("directives", LIST)?;
        m.new_object(&class)?;
        m.get("model", MODEL)?;
        match kind {
            "Requires" => {
                part(m, 1)?;
                m.call(MODEL, "module", &[STR], DEP)?;
                for i in [2, 3] {
                    part(m, i)?;
                    m.static_call("java/lang/Boolean", "parseBoolean", &[STR], "Z")?;
                }
                m.load(4)?;
                m.init(&class, &[DEP, "Z", "Z", "Z"])?;
            }
            "Exports" | "Opens" => {
                m.load(0)?;
                part(m, 1)?;
                m.call(MODEL, "pkg", &[DEP, STR], PKG)?;
                m.load(0)?;
                part(m, 2)?;
                m.call(DEP, "targets", &[STR], LIST)?;
                m.init(&class, &[PKG, LIST])?;
            }
            _ => {
                m.load(0)?;
                part(m, 1)?;
                m.constant(ELEMENT_KIND, "INTERFACE")?;
                m.call(MODEL, "external", &[DEP, STR, ELEMENT_KIND], DECL)?;
                if kind == "Provides" {
                    m.load(0)?;
                    part(m, 2)?;
                    m.call(DEP, "providers", &[STR], LIST)?;
                    m.init(&class, &[SERVICE, LIST])?;
                } else {
                    m.init(&class, &[SERVICE])?;
                }
            }
        }
        m.change(LIST, "add")?;
        m.ret("V")?;
        m.end_scope(4);
        m.join(&[next])?;
    }
    m.ret("V")
}
