//! Elements.getConstantExpression and printElements. The same parameter
//! formatting is also used in executable element and type display names.
use super::round_input::split;
use super::*;
const WRITER: &str = "java/io/Writer";
const METHOD: &str = "UnjwExecutable";
const VAR: &str = "UnjwVariable";
const MOD: &str = "UnjwModule";
const PKG: &str = "UnjwPackage";
const EK: &str = "javax/lang/model/element/ElementKind";
const MODIFIER: &str = "javax/lang/model/element/Modifier";
const BUILDER: &str = "java/lang/StringBuilder";
const PARAM: &str = "javax/lang/model/element/TypeParameterElement";
const ARRAY: &str = "javax/lang/model/type/ArrayType";
const LOCALE: &str = "java/util/Locale";

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(STATIC, "hex", &["I", "I"], STR, |m| {
        m.load(0)?;
        m.static_call("java/lang/Integer", "toHexString", &["I"], STR)?;
        m.store(2, STR)?;
        m.literal("0000")?;
        m.length(2)?;
        m.load(1)?;
        m.call(STR, "substring", &["I", "I"], STR)?;
        m.load(2)?;
        m.concat()?;
        m.ret(STR)
    })?;
    b.method(STATIC, "quotedConstant", &[STR, "C"], STR, quote)?;
    b.method(PUBLIC, "getConstantExpression", &[OBJ], STR, constant)?;
    b.method(STATIC, "typeParameters", &[NODE, "Z"], STR, type_parameters)?;
    b.method(STATIC, "parameters", &[METHOD, STR], STR, parameters)?;
    b.method(STATIC, "printList", &[WRITER, STR, LIST], "V", print_list)?;
    b.method(STATIC, "printModule", &[WRITER, MOD], "V", module)?;
    b.method(STATIC, "printDirective", &[WRITER, OBJ], "V", directive)?;
    b.method(STATIC, "printModifiers", &[WRITER, NODE], "V", modifiers)?;
    b.method(
        0,
        "printDeclaration",
        &[WRITER, NODE, STR],
        "V",
        declaration,
    )?;
    b.method(0, "printType", &[WRITER, DECL, STR], "V", print_type)?;
    b.method(0, "printMethod", &[WRITER, METHOD, STR], "V", method)?;
    b.method(
        PUBLIC | crate::java::classfile::VARARGS,
        "printElements",
        &[WRITER, "[Ljavax/lang/model/element/Element;"],
        "V",
        print,
    )
}
fn append(m: &mut Method, ty: &str) -> Result<()> {
    m.call(BUILDER, "append", &[ty], BUILDER)?;
    m.pop()
}
fn quote(m: &mut Method) -> Result<()> {
    m.create(BUILDER)?;
    m.store(2, BUILDER)?;
    m.load_all(&[2, 1])?;
    append(m, "C")?;
    for i in 3..=5 {
        m.int_local(i, 0)?;
    }
    let start = m.loop_start()?;
    m.load(3)?;
    m.length(0)?;
    let end = m.branch(0xa2)?;
    m.char_at(0, 3)?;
    m.store(4, "I")?;
    m.literal("\u{8}\t\n\u{c}\r\"'\\")?;
    m.load(4)?;
    m.call(STR, "indexOf", &["I"], "I")?;
    m.store(5, "I")?;
    m.load(5)?;
    m.integer(5)?;
    let double = m.branch(0x9f)?;
    m.load(5)?;
    m.integer(6)?;
    let other = m.branch(0xa0)?;
    m.join(&[double])?;
    m.load_all(&[4, 1])?;
    let plain_quote = m.branch(0xa0)?;
    m.load(2)?;
    m.integer(92)?;
    append(m, "C")?;
    let quoted = m.branch(0xa7)?;
    m.join(&[other])?;
    m.load(5)?;
    let normal = m.branch(0x9b)?;
    m.load(2)?;
    m.integer(92)?;
    append(m, "C")?;
    m.literal("btnfr\"'\\")?;
    m.load(5)?;
    m.call(STR, "charAt", &["I"], "C")?;
    m.store(4, "I")?;
    let escaped = m.branch(0xa7)?;
    m.join(&[normal])?;
    m.load(4)?;
    m.integer(32)?;
    let control = m.branch(0xa1)?;
    m.load(4)?;
    m.integer(126)?;
    let printable = m.branch(0xa4)?;
    m.join(&[control])?;
    m.load(2)?;
    m.literal("\\u")?;
    m.load(4)?;
    m.integer(4)?;
    m.static_call(MODEL, "hex", &["I", "I"], STR)?;
    m.concat()?;
    append(m, STR)?;
    let unicode = m.branch(0xa7)?;
    m.join(&[plain_quote, quoted, escaped, printable])?;
    m.load_all(&[2, 4])?;
    append(m, "C")?;
    m.join(&[unicode])?;
    m.step(3, 1)?;
    m.repeat(start)?;
    m.join(&[end])?;
    m.load_all(&[2, 1])?;
    append(m, "C")?;
    m.load(2)?;
    m.text()?;
    m.ret(STR)
}
fn constant(m: &mut Method) -> Result<()> {
    for (class, quote) in [(STR, 34), ("java/lang/Character", 39)] {
        m.load(1)?;
        m.instance(class)?;
        let other = m.branch(FALSE)?;
        m.load(1)?;
        m.text()?;
        m.integer(quote)?;
        m.static_call(MODEL, "quotedConstant", &[STR, "C"], STR)?;
        m.ret(STR)?;
        m.join(&[other])?;
    }
    m.load(1)?;
    m.instance("java/lang/Byte")?;
    let other = m.branch(FALSE)?;
    m.literal("(byte)0x")?;
    m.load(1)?;
    m.cast("java/lang/Byte")?;
    m.call("java/lang/Byte", "intValue", &[], "I")?;
    m.integer(255)?;
    m.op(0x7e, 2, 1)?;
    m.integer(2)?;
    m.static_call(MODEL, "hex", &["I", "I"], STR)?;
    m.concat()?;
    m.ret(STR)?;
    m.join(&[other])?;
    for class in ["Short", "Integer", "Boolean", "Long", "Float", "Double"] {
        m.load(1)?;
        m.instance(&format!("java/lang/{class}"))?;
        let next = m.branch(FALSE)?;
        if class == "Short" {
            m.literal("(short)")?;
        }
        if matches!(class, "Float" | "Double") {
            let f = if class == "Float" { "f" } else { "" };
            for (text, result) in [("NaN", "0.0"), ("Infinity", "1.0"), ("-Infinity", "-1.0")] {
                m.load(1)?;
                m.text()?;
                m.equals(text)?;
                let finite = m.branch(FALSE)?;
                m.literal(&format!("{result}{f}/0.0{f}"))?;
                m.ret(STR)?;
                m.join(&[finite])?;
            }
        }
        m.load(1)?;
        m.text()?;
        match class {
            "Short" => m.concat()?,
            "Long" => m.append("L")?,
            "Float" => m.append("f")?,
            _ => {}
        }
        m.ret(STR)?;
        m.join(&[next])?;
    }
    m.raise(INVALID)
}
fn type_parameters(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.read_from(NODE, "params", LIST)?;
    m.store(2, LIST)?;
    m.load(2)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let present = m.branch(FALSE)?;
    m.literal("")?;
    m.ret(STR)?;
    m.join(&[present])?;
    m.literal("<")?;
    m.store(3, STR)?;
    m.empty_local(4, PARAM)?;
    m.empty_local(5, STR)?;
    m.empty_local(6, STR)?;
    m.empty_local(7, "java/util/Iterator")?;
    m.literal(",")?;
    m.store(8, STR)?;
    m.load(1)?;
    let compact = m.branch(FALSE)?;
    m.literal(", ")?;
    m.store(8, STR)?;
    m.join(&[compact])?;
    m.load(2)?;
    m.for_each(9, |m| {
        m.next(9)?;
        m.cast(PARAM)?;
        m.store(4, PARAM)?;
        m.length(3)?;
        m.integer(1)?;
        let first = m.branch(0x9f)?;
        m.load_all(&[3, 8])?;
        m.concat()?;
        m.store(3, STR)?;
        m.join(&[first])?;
        m.load_all(&[3, 4])?;
        m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
        m.text()?;
        m.concat()?;
        m.store(3, STR)?;
        m.load(1)?;
        let skip = m.branch(FALSE)?;
        m.literal(" extends ")?;
        m.store(5, STR)?;
        m.load(4)?;
        m.interface(PARAM, "getBounds", &[], LIST)?;
        m.for_each(7, |m| {
            m.next(7)?;
            m.text()?;
            m.store(6, STR)?;
            m.load(6)?;
            m.equals("java.lang.Object")?;
            let implicit = m.branch(TRUE)?;
            m.load_all(&[3, 5, 6])?;
            m.concat()?;
            m.concat()?;
            m.store(3, STR)?;
            m.literal(" & ")?;
            m.store(5, STR)?;
            m.join(&[implicit])
        })?;
        m.join(&[skip])
    })?;
    m.load(3)?;
    m.append(">")?;
    m.ret(STR)
}
fn parameters(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.read_from(METHOD, "arguments", LIST)?;
    m.store(2, LIST)?;
    m.literal("(")?;
    m.store(3, STR)?;
    m.int_local(4, 0)?;
    m.empty_local(5, ELEMENT)?;
    m.empty_local(6, TYPE)?;
    m.load(2)?;
    m.interface(LIST, "size", &[], "I")?;
    m.store(7, "I")?;
    let start = m.loop_start()?;
    m.load_all(&[4, 7])?;
    let done = m.branch(0xa2)?;
    m.load(4)?;
    let first = m.branch(FALSE)?;
    m.load(3)?;
    m.append(",")?;
    m.store(3, STR)?;
    m.load(1)?;
    let short = m.branch(NULL)?;
    m.load(3)?;
    m.append("\n")?;
    m.load(1)?;
    m.concat()?;
    m.append("  ")?;
    m.store(3, STR)?;
    m.join(&[first, short])?;
    m.load(2)?;
    m.item(4, ELEMENT)?;
    m.store(5, ELEMENT)?;
    m.step(4, 1)?;
    m.load(5)?;
    m.interface(ELEMENT, "asType", &[], TYPE)?;
    m.store(6, TYPE)?;
    m.load(0)?;
    m.read_from(METHOD, "varargs", "Z")?;
    let regular = m.branch(FALSE)?;
    m.load_all(&[4, 7])?;
    let earlier = m.branch(0xa0)?;
    m.load(6)?;
    m.instance(ARRAY)?;
    let scalar = m.branch(FALSE)?;
    m.load_all(&[3, 6])?;
    m.cast(ARRAY)?;
    m.interface(ARRAY, "getComponentType", &[], TYPE)?;
    m.text()?;
    m.concat()?;
    m.append("...")?;
    m.store(3, STR)?;
    let written = m.branch(0xa7)?;
    m.join(&[regular, earlier, scalar])?;
    m.load_all(&[3, 6])?;
    m.text()?;
    m.concat()?;
    m.store(3, STR)?;
    m.join(&[written])?;
    m.load(1)?;
    let unnamed = m.branch(NULL)?;
    m.load(3)?;
    m.append(" ")?;
    m.load(5)?;
    m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
    m.text()?;
    m.concat()?;
    m.store(3, STR)?;
    m.join(&[unnamed])?;
    m.repeat(start)?;
    m.join(&[done])?;
    m.load(3)?;
    m.append(")")?;
    m.ret(STR)
}
fn write(m: &mut Method) -> Result<()> {
    m.call(WRITER, "write", &[STR], "V")
}
fn literal(m: &mut Method, w: u16, s: &str) -> Result<()> {
    m.load(w)?;
    m.literal(s)?;
    write(m)
}
fn lower(m: &mut Method, kind: &str) -> Result<()> {
    m.call(kind, "name", &[], STR)?;
    m.constant(LOCALE, "ROOT")?;
    m.call(STR, "toLowerCase", &[LOCALE], STR)
}
fn print_list(m: &mut Method) -> Result<()> {
    m.load(2)?;
    let present = m.branch(NONNULL)?;
    m.ret("V")?;
    m.join(&[present])?;
    m.load(2)?;
    m.for_each(3, |m| {
        m.load_all(&[0, 1])?;
        m.next(3)?;
        m.text()?;
        m.concat()?;
        write(m)?;
        m.literal(", ")?;
        m.store(1, STR)
    })?;
    m.ret("V")
}
fn module(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.read_from(MOD, "open", "Z")?;
    let closed = m.branch(FALSE)?;
    literal(m, 0, "open ")?;
    m.join(&[closed])?;
    m.load(0)?;
    m.literal("module ")?;
    m.load(1)?;
    m.read_from(NODE, "name", STR)?;
    m.concat()?;
    m.append(" {\n")?;
    write(m)?;
    m.load(1)?;
    m.call(MOD, "getDirectives", &[], LIST)?;
    m.for_each(2, |m| {
        m.load(0)?;
        m.next(2)?;
        m.static_call(MODEL, "printDirective", &[WRITER, OBJ], "V")?;
        literal(m, 0, ";\n")
    })?;
    literal(m, 0, "}\n")?;
    m.ret("V")
}
fn directive(m: &mut Method) -> Result<()> {
    let iface = "javax/lang/model/element/ModuleElement$Directive";
    let kind = "javax/lang/model/element/ModuleElement$DirectiveKind";
    m.load(0)?;
    m.literal("  ")?;
    m.load(1)?;
    m.cast(iface)?;
    m.interface(iface, "getKind", &[], kind)?;
    lower(m, kind)?;
    m.concat()?;
    m.append(" ")?;
    write(m)?;
    for ty in [
        "UnjwRequires",
        "UnjwExports",
        "UnjwOpens",
        "UnjwUses",
        "UnjwProvides",
    ] {
        m.load(1)?;
        m.instance(ty)?;
        let next = m.branch(FALSE)?;
        let field = |m: &mut Method, name: &str, t: &str| -> Result<()> {
            m.load(1)?;
            m.cast(ty)?;
            m.read_from(ty, name, t)
        };
        if ty == "UnjwRequires" {
            for (name, label) in [("phase", "static "), ("transitive", "transitive ")] {
                field(m, name, "Z")?;
                let skip = m.branch(FALSE)?;
                literal(m, 0, label)?;
                m.join(&[skip])?;
            }
            m.load(0)?;
            field(m, "dependency", MOD)?;
            m.read_from(NODE, "name", STR)?;
            write(m)?;
        } else {
            let package = matches!(ty, "UnjwExports" | "UnjwOpens");
            m.load(0)?;
            if package {
                field(m, "pkg", PKG)?;
                m.read_from(NODE, "name", STR)?;
            } else {
                field(m, "service", "javax/lang/model/element/TypeElement")?;
                m.text()?;
            }
            write(m)?;
            if ty != "UnjwUses" {
                m.load(0)?;
                m.literal(if package { " to " } else { " with " })?;
                field(m, if package { "targets" } else { "impl" }, LIST)?;
                m.static_call(MODEL, "printList", &[WRITER, STR, LIST], "V")?;
            }
        }
        m.ret("V")?;
        m.join(&[next])?;
    }
    m.ret("V")
}
fn kind(m: &mut Method, i: u16, name: &str, yes: bool) -> Result<usize> {
    m.load(i)?;
    m.read_from(NODE, "kind", EK)?;
    m.constant(EK, name)?;
    m.branch(if yes { EQUAL } else { DIFFERENT })
}
fn modifiers(m: &mut Method) -> Result<()> {
    m.empty_local(2, MODIFIER)?;
    m.static_call(
        MODIFIER,
        "values",
        &[],
        "[Ljavax/lang/model/element/Modifier;",
    )?;
    m.static_call("java/util/Arrays", "asList", &["[Ljava/lang/Object;"], LIST)?;
    m.for_each(3, |m| {
        m.next(3)?;
        m.cast(MODIFIER)?;
        m.store(2, MODIFIER)?;
        m.load(1)?;
        m.read_from(NODE, "flags", SET)?;
        m.load(2)?;
        m.interface(SET, "contains", &[OBJ], "Z")?;
        let mut skip = vec![m.branch(FALSE)?];
        for flag in ["ABSTRACT", "PUBLIC", "SEALED", "FINAL"] {
            m.load(2)?;
            m.constant(MODIFIER, flag)?;
            let next = m.branch(DIFFERENT)?;
            if matches!(flag, "ABSTRACT" | "PUBLIC") {
                if flag == "ABSTRACT" {
                    m.load(1)?;
                    m.read_from(NODE, "kind", EK)?;
                    m.call(EK, "isInterface", &[], "Z")?;
                    skip.push(m.branch(TRUE)?);
                }
                m.load(1)?;
                m.read_from(NODE, "owner", NODE)?;
                let root = m.branch(NULL)?;
                m.load(1)?;
                m.read_from(NODE, "owner", NODE)?;
                m.read_from(NODE, "kind", EK)?;
                m.call(EK, "isInterface", &[], "Z")?;
                skip.push(m.branch(TRUE)?);
                m.join(&[root])?;
            } else {
                skip.push(kind(m, 1, "ENUM", true)?);
                if flag == "FINAL" {
                    skip.push(kind(m, 1, "RECORD", true)?);
                }
            }
            m.join(&[next])?;
        }
        m.load_all(&[0, 2])?;
        m.text()?;
        m.append(" ")?;
        write(m)?;
        m.join(&skip)
    })?;
    m.ret("V")
}
fn declaration(m: &mut Method) -> Result<()> {
    m.load(2)?;
    m.read_from(NODE, "owner", NODE)?;
    m.store(4, NODE)?;
    m.load(2)?;
    m.instance(DECL)?;
    let other = m.branch(FALSE)?;
    m.load(4)?;
    m.instance(PKG)?;
    let nested = m.branch(FALSE)?;
    m.load(4)?;
    m.read_from(NODE, "name", STR)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let unnamed = m.branch(TRUE)?;
    m.load(1)?;
    m.literal("package ")?;
    m.load(4)?;
    m.read_from(NODE, "name", STR)?;
    m.concat()?;
    m.append(";\n\n")?;
    write(m)?;
    m.join(&[other, nested, unnamed])?;
    m.load(2)?;
    m.instance(METHOD)?;
    let other = m.branch(FALSE)?;
    literal(m, 1, "\n")?;
    m.join(&[other])?;
    m.empty_local(5, "java/util/Iterator")?;
    m.load(2)?;
    m.read_from(NODE, "doc", STR)?;
    let no_doc = m.branch(NULL)?;
    m.load_all(&[1, 3])?;
    m.append("/**\n")?;
    write(m)?;
    m.load(2)?;
    m.read_from(NODE, "doc", STR)?;
    split(m, "\n")?;
    m.for_each(5, |m| {
        m.load_all(&[1, 3])?;
        m.append(" *")?;
        m.next(5)?;
        m.cast(STR)?;
        m.concat()?;
        m.append("\n")?;
        write(m)
    })?;
    m.load_all(&[1, 3])?;
    m.append(" */\n")?;
    write(m)?;
    m.join(&[no_doc])?;
    m.load(2)?;
    m.instance(MOD)?;
    let ordinary = m.branch(FALSE)?;
    m.load_all(&[1, 2])?;
    m.cast(MOD)?;
    m.static_call(MODEL, "printModule", &[WRITER, MOD], "V")?;
    m.ret("V")?;
    m.join(&[ordinary])?;
    m.load(2)?;
    m.read_from(ANNOTATED, "annotations", LIST)?;
    m.for_each(5, |m| {
        m.load_all(&[1, 3])?;
        m.next(5)?;
        m.text()?;
        m.concat()?;
        m.append("\n")?;
        write(m)
    })?;
    m.load_all(&[1, 3])?;
    write(m)?;
    m.load_all(&[1, 2])?;
    m.static_call(MODEL, "printModifiers", &[WRITER, NODE], "V")?;
    for (ty, name) in [(DECL, "printType"), (METHOD, "printMethod")] {
        m.load(2)?;
        m.instance(ty)?;
        let other = m.branch(FALSE)?;
        m.load_all(&[0, 1, 2])?;
        m.cast(ty)?;
        m.load(3)?;
        m.call(MODEL, name, &[WRITER, ty, STR], "V")?;
        m.ret("V")?;
        m.join(&[other])?;
    }
    m.empty_local(6, OBJ)?;
    m.load(2)?;
    m.instance(VAR)?;
    let other = m.branch(FALSE)?;
    m.load_all(&[1, 2])?;
    m.call(NODE, "asType", &[], TYPE)?;
    m.text()?;
    m.append(" ")?;
    m.load(2)?;
    m.read_from(NODE, "name", STR)?;
    m.concat()?;
    write(m)?;
    m.load(2)?;
    m.cast(VAR)?;
    m.call(VAR, "getConstantValue", &[], OBJ)?;
    m.store(6, OBJ)?;
    m.load(6)?;
    let no_value = m.branch(NULL)?;
    m.load(1)?;
    m.literal(" = ")?;
    m.load_all(&[0, 6])?;
    m.call(MODEL, "getConstantExpression", &[OBJ], STR)?;
    m.concat()?;
    write(m)?;
    let variable = m.branch(0xa7)?;
    m.join(&[other])?;
    m.load(2)?;
    m.instance(PKG)?;
    let fallback = m.branch(FALSE)?;
    m.load(1)?;
    m.literal("package ")?;
    m.load(2)?;
    m.read_from(NODE, "name", STR)?;
    m.concat()?;
    write(m)?;
    let package = m.branch(0xa7)?;
    m.join(&[fallback])?;
    m.load_all(&[1, 2])?;
    m.text()?;
    write(m)?;
    m.join(&[no_value, variable, package])?;
    literal(m, 1, ";\n")?;
    m.ret("V")
}
fn print_type(m: &mut Method) -> Result<()> {
    m.empty_local(4, STR)?;
    m.empty_local(5, "java/util/Iterator")?;
    m.empty_local(6, NODE)?;
    let normal = kind(m, 2, "ANNOTATION_TYPE", false)?;
    m.literal("@interface")?;
    m.store(4, STR)?;
    let keyword = m.branch(0xa7)?;
    m.join(&[normal])?;
    m.load(2)?;
    m.read_from(NODE, "kind", EK)?;
    lower(m, EK)?;
    m.store(4, STR)?;
    m.join(&[keyword])?;
    m.load_all(&[1, 4])?;
    m.append(" ")?;
    m.load(2)?;
    m.call(DECL, "getSimpleName", &[], NAME)?;
    m.text()?;
    m.concat()?;
    m.load(2)?;
    m.integer(1)?;
    m.static_call(MODEL, "typeParameters", &[NODE, "Z"], STR)?;
    m.concat()?;
    write(m)?;
    let other = kind(m, 2, "RECORD", false)?;
    literal(m, 1, "(")?;
    m.literal("")?;
    m.store(4, STR)?;
    m.load(2)?;
    m.read_from(DECL, "components", LIST)?;
    m.for_each(5, |m| {
        m.next(5)?;
        m.cast(NODE)?;
        m.store(6, NODE)?;
        m.load_all(&[1, 4, 6])?;
        m.call(NODE, "asType", &[], TYPE)?;
        m.text()?;
        m.concat()?;
        m.append(" ")?;
        m.load(6)?;
        m.call(NODE, "getSimpleName", &[], NAME)?;
        m.text()?;
        m.concat()?;
        write(m)?;
        m.literal(", ")?;
        m.store(4, STR)
    })?;
    literal(m, 1, ")")?;
    m.join(&[other])?;
    let other = kind(m, 2, "CLASS", false)?;
    m.load(2)?;
    m.read_from(NODE, "signature", STR)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let empty = m.branch(TRUE)?;
    m.load(2)?;
    m.read_from(NODE, "signature", STR)?;
    m.equals("java.lang.Object")?;
    let object = m.branch(TRUE)?;
    m.load(1)?;
    m.literal(" extends ")?;
    m.load(2)?;
    m.call(DECL, "getSuperclass", &[], TYPE)?;
    m.text()?;
    m.concat()?;
    write(m)?;
    m.join(&[other, empty, object])?;
    let annotation = kind(m, 2, "ANNOTATION_TYPE", true)?;
    m.load(2)?;
    m.read_from(DECL, "interfaces", LIST)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let none = m.branch(TRUE)?;
    m.literal(" implements ")?;
    m.store(4, STR)?;
    m.load(2)?;
    m.read_from(NODE, "kind", EK)?;
    m.call(EK, "isInterface", &[], "Z")?;
    let class = m.branch(FALSE)?;
    m.literal(" extends ")?;
    m.store(4, STR)?;
    m.join(&[class])?;
    m.load_all(&[1, 4, 2])?;
    m.read_from(DECL, "interfaces", LIST)?;
    m.static_call(MODEL, "join", &[LIST], STR)?;
    m.concat()?;
    write(m)?;
    m.join(&[annotation, none])?;
    literal(m, 1, " {\n")?;
    let other = kind(m, 2, "ENUM", false)?;
    m.literal("\n")?;
    m.store(4, STR)?;
    m.load(2)?;
    m.read_from(NODE, "members", LIST)?;
    m.for_each(5, |m| {
        m.next(5)?;
        m.cast(NODE)?;
        m.store(6, NODE)?;
        let skip = kind(m, 6, "ENUM_CONSTANT", false)?;
        m.load_all(&[1, 4, 3])?;
        m.concat()?;
        m.append("  ")?;
        m.load(6)?;
        m.call(NODE, "getSimpleName", &[], NAME)?;
        m.text()?;
        m.concat()?;
        write(m)?;
        m.literal(",\n")?;
        m.store(4, STR)?;
        m.join(&[skip])
    })?;
    literal(m, 1, ";\n\n")?;
    m.join(&[other])?;
    m.load(2)?;
    m.read_from(NODE, "members", LIST)?;
    m.for_each(5, |m| {
        m.next(5)?;
        m.cast(NODE)?;
        m.store(6, NODE)?;
        let constant = kind(m, 6, "ENUM_CONSTANT", true)?;
        let component = kind(m, 6, "RECORD_COMPONENT", true)?;
        let ordinary = kind(m, 2, "RECORD", false)?;
        let member = kind(m, 6, "CONSTRUCTOR", false)?;
        m.load(6)?;
        m.read_from(NODE, "mandated", "Z")?;
        let implicit = m.branch(TRUE)?;
        m.join(&[ordinary, member])?;
        m.load_all(&[0, 1, 6, 3])?;
        m.append("  ")?;
        m.call(MODEL, "printDeclaration", &[WRITER, NODE, STR], "V")?;
        m.join(&[constant, component, implicit])
    })?;
    m.load_all(&[1, 3])?;
    m.append("}\n")?;
    write(m)?;
    m.ret("V")
}
fn method(m: &mut Method) -> Result<()> {
    m.load(2)?;
    m.read_from(NODE, "params", LIST)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let empty = m.branch(TRUE)?;
    m.load_all(&[1, 2])?;
    m.integer(1)?;
    m.static_call(MODEL, "typeParameters", &[NODE, "Z"], STR)?;
    m.append(" ")?;
    write(m)?;
    m.join(&[empty])?;
    let ordinary = kind(m, 2, "CONSTRUCTOR", false)?;
    m.load_all(&[1, 2])?;
    m.read_from(NODE, "owner", NODE)?;
    m.call(NODE, "getSimpleName", &[], NAME)?;
    m.text()?;
    write(m)?;
    let ready = m.branch(0xa7)?;
    m.join(&[ordinary])?;
    m.load_all(&[1, 2])?;
    m.call(METHOD, "getReturnType", &[], TYPE)?;
    m.text()?;
    m.append(" ")?;
    m.load(2)?;
    m.read_from(NODE, "name", STR)?;
    m.concat()?;
    write(m)?;
    m.join(&[ready])?;
    m.load(2)?;
    m.read_from(METHOD, "compact", "Z")?;
    let normal = m.branch(FALSE)?;
    literal(m, 1, " {} /* compact constructor */ ")?;
    let done = m.branch(0xa7)?;
    m.join(&[normal])?;
    m.load_all(&[1, 2, 3])?;
    m.static_call(MODEL, "parameters", &[METHOD, STR], STR)?;
    write(m)?;
    m.join(&[done])?;
    m.load(2)?;
    m.read_from(METHOD, "thrown", LIST)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let none = m.branch(TRUE)?;
    m.load(1)?;
    m.literal(" throws ")?;
    m.load(2)?;
    m.read_from(METHOD, "thrown", LIST)?;
    m.static_call(MODEL, "join", &[LIST], STR)?;
    m.concat()?;
    write(m)?;
    m.join(&[none])?;
    m.load(2)?;
    m.read_from(METHOD, "defaultValue", VALUE)?;
    let absent = m.branch(NULL)?;
    m.load(1)?;
    m.literal(" default ")?;
    m.load(2)?;
    m.read_from(METHOD, "defaultValue", VALUE)?;
    m.text()?;
    m.concat()?;
    write(m)?;
    m.join(&[absent])?;
    literal(m, 1, ";\n")?;
    m.ret("V")
}
fn print(m: &mut Method) -> Result<()> {
    let start = m.position();
    m.load(2)?;
    m.static_call("java/util/Arrays", "asList", &["[Ljava/lang/Object;"], LIST)?;
    m.for_each(3, |m| {
        m.load_all(&[0, 1])?;
        m.next(3)?;
        m.cast(NODE)?;
        m.literal("")?;
        m.call(MODEL, "printDeclaration", &[WRITER, NODE, STR], "V")
    })?;
    let end = m.position();
    m.ret("V")?;
    m.end_scope(3);
    let io = "java/io/IOException";
    let unchecked = "java/io/UncheckedIOException";
    m.catch(start, end, io)?;
    m.store(3, io)?;
    m.new_object(unchecked)?;
    m.load(3)?;
    m.init(unchecked, &[io])?;
    m.op(0xbf, 1, 0)
}
