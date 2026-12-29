//! Two-pass declaration entry. Resolve signatures only after registering all
//! declarations, including forward references in the same processing round.
use super::model::SOURCE;
use super::round_input::{decoded, fields, list_in_map, split};
use super::*;
const MOD: &str = "UnjwModule";
const PKG: &str = "UnjwPackage";
const METHOD: &str = "UnjwExecutable";
const PARAM: &str = "UnjwParameter";
const COMPONENT: &str = "UnjwRecordComponent";
const VAR: &str = "UnjwVariable";
const EK: &str = "javax/lang/model/element/ElementKind";
const MODIFIER: &str = "javax/lang/model/element/Modifier";
const OWNER_ARGS: &[&str] = &[MOD, LIST, "I", EK, STRINGS];
const NODE_ARGS: &[&str] = &[MOD, NODE, EK, STRINGS];

pub(super) fn emit(b: &mut Binding) -> Result<()> {
    b.method(0, "enter", &[LIST, "Z"], "V", enter)?;
    b.method(STATIC, "sourceFile", &[STRINGS], SOURCE, source)?;
    b.method(0, "modulePrefix", &[MOD], STR, prefix)?;
    b.method(0, "unresolvedSignature", &[MOD, STRINGS], "V", unresolved)?;
    b.method(0, "parent", &OWNER_ARGS, NODE, parent)?;
    b.method(0, "declaration", NODE_ARGS, NODE, declaration)?;
    b.method(0, "typeDeclaration", NODE_ARGS, DECL, declare_type)?;
    b.method(0, "registerRoot", &[MOD, NODE, SOURCE], "V", root)?;
    b.method(
        STATIC,
        "attributes",
        &[NODE, NODE, EK, STRINGS],
        "V",
        attributes,
    )?;
    b.method(STATIC, "modifier", &[NODE, STR], "V", modifier)?;
    b.method(STATIC, "metadata", &[NODE, STRINGS], "V", metadata)?;
    b.method(0, "signature", &[NODE, STRINGS, "Z", MAP], "V", signature)?;
    b.method(0, "bound", &[NODE, STR], "V", bound)?;
    b.method(0, "completeDeclarations", &[LIST, MAP], "V", complete)?;
    b.method(0, "prepare", &[NODE], "V", prepare)
}
fn enter(m: &mut Method) -> Result<()> {
    // Keep each declaration paired with its decoded fields. Control lines
    // never become nodes or participate in the signature pass.
    for i in 3..=5 {
        m.create(ARRAY_LIST)?;
        m.store(i, LIST)?;
    }
    m.get("current", MOD)?;
    m.store(6, MOD)?;
    for (i, ty) in [
        (7, SOURCE),
        (8, STRINGS),
        (9, STR),
        (10, EK),
        (11, NODE),
        (12, NODE),
    ] {
        m.empty_local(i, ty)?;
    }
    m.int_local(13, 0)?;
    m.load(1)?;
    m.for_each(14, |m| {
        m.next(14)?;
        m.cast(STR)?;
        fields(m)?;
        m.store(8, STRINGS)?;
        m.string_at(8, 0)?;
        m.store(9, STR)?;
        m.load(9)?;
        m.equals("MULTI")?;
        let mut next = vec![m.branch(TRUE)?];
        for key in ["S", "M", "U"] {
            m.load(9)?;
            m.equals(key)?;
            let other = m.branch(FALSE)?;
            match key {
                "S" => {
                    m.load(8)?;
                    m.static_call(MODEL, "sourceFile", &[STRINGS], SOURCE)?;
                    m.store(7, SOURCE)?;
                }
                "M" => {
                    m.load(0)?;
                    m.string_at(8, 1)?;
                    m.call(MODEL, "module", &[STR], MOD)?;
                    m.store(6, MOD)?;
                }
                _ => {
                    m.load_all(&[0, 6, 8])?;
                    m.call(MODEL, "unresolvedSignature", &[MOD, STRINGS], "V")?;
                }
            }
            next.push(m.branch(0xa7)?);
            m.join(&[other])?;
        }
        m.int_local(13, 0)?;
        m.load(9)?;
        m.equals("B")?;
        let header = m.branch(TRUE)?;
        m.load(9)?;
        m.static_call("java/lang/Integer", "parseInt", &[STR], "I")?;
        m.store(13, "I")?;
        m.join(&[header])?;
        m.string_at(8, 1)?;
        m.static_call(EK, "valueOf", &[STR], EK)?;
        m.store(10, EK)?;
        m.load(2)?;
        let source = m.branch(FALSE)?;
        m.load(13)?;
        let nested = m.branch(TRUE)?;
        m.load(0)?;
        m.string_at(8, 10)?;
        m.call(MODEL, "module", &[STR], MOD)?;
        m.store(6, MOD)?;
        m.join(&[source, nested])?;
        m.load_all(&[0, 6, 4, 13, 10, 8])?;
        m.call(MODEL, "parent", OWNER_ARGS, NODE)?;
        m.store(11, NODE)?;
        m.load_all(&[0, 6, 11, 10, 8])?;
        m.call(MODEL, "declaration", NODE_ARGS, NODE)?;
        m.store(12, NODE)?;
        m.load_all(&[12, 7])?;
        m.put_on(NODE, "source", files::JAVA)?;
        m.load(2)?;
        let binary = m.branch(TRUE)?;
        m.load(13)?;
        let child = m.branch(TRUE)?;
        m.load_all(&[0, 6, 12, 7])?;
        m.call(MODEL, "registerRoot", &[MOD, NODE, SOURCE], "V")?;
        m.join(&[binary, child])?;
        m.load_all(&[12, 11, 10, 8])?;
        m.static_call(MODEL, "attributes", &[NODE, NODE, EK, STRINGS], "V")?;
        m.load(4)?;
        m.interface(LIST, "size", &[], "I")?;
        m.load(13)?;
        let replace = m.branch(0xa0)?;
        m.load_all(&[4, 12])?;
        m.change(LIST, "add")?;
        let added = m.branch(0xa7)?;
        m.join(&[replace])?;
        m.load_all(&[4, 13, 12])?;
        m.interface(LIST, "set", &["I", OBJ], OBJ)?;
        m.pop()?;
        m.join(&[added])?;
        for (list, item) in [(3, 12), (5, 8)] {
            m.load_all(&[list, item])?;
            m.change(LIST, "add")?;
        }
        m.join(&next)
    })?;
    m.end_scope(6);
    m.create("java/util/LinkedHashMap")?;
    m.store(6, MAP)?;
    m.int_local(7, 0)?;
    let start = m.loop_start()?;
    m.load_all(&[7, 3])?;
    m.interface(LIST, "size", &[], "I")?;
    let done = m.branch(0xa2)?;
    m.load_all(&[0, 3])?;
    m.item(7, NODE)?;
    m.load(5)?;
    m.item(7, STRINGS)?;
    m.load_all(&[2, 6])?;
    m.call(MODEL, "signature", &[NODE, STRINGS, "Z", MAP], "V")?;
    m.step(7, 1)?;
    m.repeat(start)?;
    m.join(&[done])?;
    m.load(2)?;
    let binary = m.branch(TRUE)?;
    m.load_all(&[0, 3, 6])?;
    m.call(MODEL, "completeDeclarations", &[LIST, MAP], "V")?;
    m.join(&[binary])?;
    m.ret("V")
}
fn under(m: &mut Method, array: u16, index: i32) -> Result<usize> {
    m.load(array)?;
    m.op(0xbe, 1, 1)?;
    m.integer(index)?;
    m.branch(0xa4)
}
fn empty(m: &mut Method, array: u16, index: i32) -> Result<usize> {
    m.string_at(array, index)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    m.branch(TRUE)
}
fn source(m: &mut Method) -> Result<()> {
    m.int_local(1, 0)?;
    let short = under(m, 0, 3)?;
    m.string_at(0, 3)?;
    m.equals("IMPLICIT")?;
    m.store(1, "Z")?;
    m.join(&[short])?;
    m.new_object(SOURCE)?;
    decoded(m, 0, 1)?;
    decoded(m, 0, 2)?;
    m.load(1)?;
    m.init(SOURCE, &[STR, STR, "Z"])?;
    m.ret(SOURCE)
}
fn prefix(m: &mut Method) -> Result<()> {
    m.get("multiModule", "Z")?;
    let single = m.branch(FALSE)?;
    m.load(1)?;
    m.read_from(NODE, "name", STR)?;
    m.append("/")?;
    m.ret(STR)?;
    m.join(&[single])?;
    m.literal("")?;
    m.ret(STR)
}
fn unresolved(m: &mut Method) -> Result<()> {
    m.load_all(&[0, 1])?;
    m.call(MODEL, "modulePrefix", &[MOD], STR)?;
    m.string_at(2, 1)?;
    m.concat()?;
    m.store(3, STR)?;
    m.get("unresolvedSignatures", MAP)?;
    m.store(4, MAP)?;
    list_in_map(m, 4, 3, 5)?;
    m.load(5)?;
    decoded(m, 2, 3)?;
    m.append(": ERROR: cannot find symbol\n  symbol:   class ")?;
    m.string_at(2, 1)?;
    m.string_at(2, 1)?;
    m.integer('.' as i32)?;
    m.call(STR, "lastIndexOf", &["I"], "I")?;
    m.integer(1)?;
    m.op(0x60, 2, 1)?;
    m.call(STR, "substring", &["I"], STR)?;
    m.concat()?;
    m.append("\n  location: class ")?;
    m.string_at(2, 2)?;
    m.concat()?;
    m.change(LIST, "add")?;
    m.ret("V")
}
fn class_kind(m: &mut Method, kind: u16) -> Result<()> {
    for method in ["isClass", "isInterface"] {
        m.load(kind)?;
        m.call(EK, method, &[], "Z")?;
    }
    m.op(0x80, 2, 1)
}
fn parent(m: &mut Method) -> Result<()> {
    m.load(3)?;
    let root = m.branch(FALSE)?;
    m.load_all(&[2, 3])?;
    m.integer(1)?;
    m.op(0x64, 2, 1)?;
    m.interface(LIST, "get", &["I"], OBJ)?;
    m.cast(NODE)?;
    m.ret(NODE)?;
    m.join(&[root])?;
    class_kind(m, 4)?;
    let ty = m.branch(TRUE)?;
    m.load(1)?;
    m.ret(NODE)?;
    m.join(&[ty])?;
    let short = under(m, 5, 11)?;
    let top = empty(m, 5, 11)?;
    m.load_all(&[0, 1])?;
    m.string_at(5, 11)?;
    m.constant(EK, "CLASS")?;
    m.call(MODEL, "external", &[MOD, STR, EK], DECL)?;
    m.ret(NODE)?;
    m.join(&[short, top])?;
    m.load_all(&[0, 1])?;
    m.string_at(5, 2)?;
    m.static_call(MODEL, "prefix", &[STR], STR)?;
    m.call(MODEL, "pkg", &[MOD, STR], PKG)?;
    m.ret(NODE)
}
fn is(m: &mut Method, local: u16, kind: &str, yes: bool) -> Result<usize> {
    m.load(local)?;
    m.constant(EK, kind)?;
    m.branch(if yes { EQUAL } else { DIFFERENT })
}
fn add_to(m: &mut Method, owner: u16, ty: &str, field: &str, value: u16) -> Result<()> {
    m.load(owner)?;
    m.cast(ty)?;
    m.read_from(ty, field, LIST)?;
    m.load(value)?;
    m.change(LIST, "add")
}
fn declaration(m: &mut Method) -> Result<()> {
    m.string_at(4, 2)?;
    m.store(5, STR)?;
    m.empty_local(6, NODE)?;
    let other = is(m, 3, "MODULE", false)?;
    m.load_all(&[0, 5])?;
    m.call(MODEL, "module", &[STR], MOD)?;
    m.op(0x59, 1, 2)?;
    m.string_at(4, 3)?;
    m.equals("open")?;
    m.put_on(MOD, "open", "Z")?;
    m.ret(NODE)?;
    m.join(&[other])?;
    let other = is(m, 3, "PACKAGE", false)?;
    m.load_all(&[0, 1, 5])?;
    m.call(MODEL, "pkg", &[MOD, STR], PKG)?;
    m.ret(NODE)?;
    m.join(&[other])?;
    class_kind(m, 3)?;
    let member = m.branch(FALSE)?;
    m.load_all(&[0, 1, 2, 3, 4])?;
    m.call(MODEL, "typeDeclaration", NODE_ARGS, DECL)?;
    m.ret(NODE)?;
    m.join(&[member])?;
    let method = is(m, 3, "METHOD", true)?;
    let other = is(m, 3, "CONSTRUCTOR", false)?;
    m.join(&[method])?;
    m.new_object(METHOD)?;
    m.load_all(&[2, 3, 5])?;
    m.string_at(4, 3)?;
    m.init(METHOD, &[NODE, EK, STR, STR])?;
    m.ret(NODE)?;
    m.join(&[other])?;
    let other = is(m, 3, "TYPE_PARAMETER", false)?;
    m.new_object(PARAM)?;
    m.load_all(&[2, 5])?;
    m.init(PARAM, &[NODE, STR])?;
    m.store(6, NODE)?;
    add_to(m, 2, NODE, "params", 6)?;
    m.load(6)?;
    m.ret(NODE)?;
    m.join(&[other])?;
    let other = is(m, 3, "RECORD_COMPONENT", false)?;
    m.new_object(COMPONENT)?;
    m.load_all(&[2, 5])?;
    m.string_at(4, 3)?;
    m.init(COMPONENT, &[NODE, STR, STR])?;
    m.store(6, NODE)?;
    add_to(m, 2, DECL, "components", 6)?;
    m.load(6)?;
    m.ret(NODE)?;
    m.join(&[other])?;
    m.new_object(VAR)?;
    m.load_all(&[2, 3, 5])?;
    m.string_at(4, 3)?;
    m.init(VAR, &[NODE, EK, STR, STR])?;
    m.store(6, NODE)?;
    let field = is(m, 3, "PARAMETER", false)?;
    add_to(m, 2, METHOD, "arguments", 6)?;
    m.join(&[field])?;
    m.load(6)?;
    m.ret(NODE)
}
fn flag(m: &mut Method, node: u16, name: &str) -> Result<()> {
    m.load(node)?;
    m.read_from(NODE, "flags", SET)?;
    m.constant(MODIFIER, name)?;
    m.change(SET, "add")
}
fn declare_type(m: &mut Method) -> Result<()> {
    m.string_at(4, 2)?;
    m.store(5, STR)?;
    m.load(2)?;
    m.read_from(NODE, "kind", EK)?;
    m.constant(EK, "ENUM_CONSTANT")?;
    let ordinary = m.branch(DIFFERENT)?;
    m.load(2)?;
    m.read_from(NODE, "owner", NODE)?;
    m.cast(DECL)?;
    m.store(6, DECL)?;
    m.new_object(DECL)?;
    m.load(0)?;
    m.load_all(&[2, 3, 5, 6])?;
    m.read_from(NODE, "name", STR)?;
    m.init(DECL, &[MODEL, NODE, EK, STR, STR])?;
    m.store(7, DECL)?;
    m.load(7)?;
    m.integer(1)?;
    m.put_on(DECL, "anonymous", "Z")?;
    flag(m, 7, "FINAL")?;
    m.load(2)?;
    m.cast(VAR)?;
    m.load(7)?;
    m.put_on(VAR, "body", DECL)?;
    m.load(6)?;
    m.read_from(DECL, "permitted", LIST)?;
    m.load(7)?;
    m.call(DECL, "asType", &[], TYPE)?;
    m.change(LIST, "add")?;
    m.load(7)?;
    m.ret(DECL)?;
    m.end_scope(6);
    m.join(&[ordinary])?;
    m.new_object(DECL)?;
    m.load(0)?;
    m.load_all(&[2, 3, 5])?;
    m.string_at(4, 3)?;
    m.init(DECL, &[MODEL, NODE, EK, STR, STR])?;
    m.store(6, DECL)?;
    m.load(1)?;
    m.read_from(MOD, "declarations", MAP)?;
    m.load_all(&[5, 6])?;
    m.map_put()?;
    m.load_all(&[0, 1, 5])?;
    m.call(MODEL, "index", &[MOD, STR], "V")?;
    m.load(6)?;
    m.ret(DECL)
}
fn root(m: &mut Method) -> Result<()> {
    m.load(3)?;
    let file = m.branch(NONNULL)?;
    m.load(2)?;
    m.instance(DECL)?;
    let other = m.branch(FALSE)?;
    m.load(2)?;
    m.new_object(files::OUTPUT)?;
    m.literal("/classes/")?;
    m.load_all(&[0, 1])?;
    m.call(MODEL, "modulePrefix", &[MOD], STR)?;
    m.concat()?;
    m.load(0)?;
    m.load(2)?;
    m.cast(DECL)?;
    m.call(
        MODEL,
        "getBinaryName",
        &["javax/lang/model/element/TypeElement"],
        NAME,
    )?;
    m.text()?;
    m.literal(".")?;
    m.literal("/")?;
    m.call(STR, "replace", &[SEQ, SEQ], STR)?;
    m.concat()?;
    m.append(".class")?;
    m.constant(files::FILE_KIND, "CLASS")?;
    m.integer(0)?;
    m.init(files::OUTPUT, &[STR, files::FILE_KIND, "Z"])?;
    m.put_on(NODE, "source", files::JAVA)?;
    let generated = m.branch(0xa7)?;
    m.join(&[file])?;
    m.load(3)?;
    m.read_from(SOURCE, "implicit", "Z")?;
    let implicit = m.branch(TRUE)?;
    m.join(&[other, generated])?;
    m.get("round", ROUND_ENV)?;
    m.read_from(ROUND_ENV, "roots", SET)?;
    m.load(2)?;
    m.change(SET, "add")?;
    m.join(&[implicit])?;
    m.ret("V")
}
fn attributes(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.read_from(NODE, "kind", EK)?;
    m.store(4, EK)?;
    let mut skip = vec![is(m, 4, "ENUM_CONSTANT", true)?];
    for kind in ["PARAMETER", "TYPE_PARAMETER", "PACKAGE", "MODULE"] {
        skip.push(is(m, 2, kind, true)?);
    }
    add_to(m, 1, NODE, "members", 0)?;
    m.join(&skip)?;
    m.empty_local(5, "java/util/Iterator")?;
    let none = empty(m, 3, 4)?;
    m.string_at(3, 4)?;
    split(m, ",")?;
    m.for_each(5, |m| {
        m.load(0)?;
        m.next(5)?;
        m.cast(STR)?;
        m.static_call(MODEL, "modifier", &[NODE, STR], "V")
    })?;
    m.join(&[none])?;
    m.load(2)?;
    m.call(EK, "isInterface", &[], "Z")?;
    let concrete = m.branch(FALSE)?;
    flag(m, 0, "ABSTRACT")?;
    m.join(&[concrete])?;
    m.load(1)?;
    m.instance(DECL)?;
    let top = m.branch(FALSE)?;
    m.load(2)?;
    m.call(EK, "isInterface", &[], "Z")?;
    let interface = m.branch(TRUE)?;
    let enumeration = is(m, 2, "ENUM", true)?;
    let record = is(m, 2, "RECORD", true)?;
    m.load(2)?;
    m.call(EK, "isClass", &[], "Z")?;
    let member = m.branch(FALSE)?;
    m.load(4)?;
    m.call(EK, "isInterface", &[], "Z")?;
    let inner = m.branch(FALSE)?;
    m.join(&[interface, enumeration, record])?;
    flag(m, 0, "STATIC")?;
    m.join(&[top, member, inner])?;
    let other = is(m, 2, "RECORD", false)?;
    flag(m, 0, "FINAL")?;
    m.join(&[other])?;
    m.load_all(&[0, 3])?;
    m.static_call(MODEL, "metadata", &[NODE, STRINGS], "V")?;
    m.ret("V")
}
fn modifier(m: &mut Method) -> Result<()> {
    for (name, field) in [("MANDATED", "mandated"), ("DEPRECATED", "deprecated")] {
        m.load(1)?;
        m.equals(name)?;
        let next = m.branch(FALSE)?;
        m.load(0)?;
        m.integer(1)?;
        m.put_on(NODE, field, "Z")?;
        m.ret("V")?;
        m.join(&[next])?;
    }
    m.load(1)?;
    m.call(STR, "isEmpty", &[], "Z")?;
    let none = m.branch(TRUE)?;
    m.load(0)?;
    m.read_from(NODE, "flags", SET)?;
    m.load(1)?;
    m.static_call(MODIFIER, "valueOf", &[STR], MODIFIER)?;
    m.change(SET, "add")?;
    m.join(&[none])?;
    m.ret("V")
}
fn metadata(m: &mut Method) -> Result<()> {
    m.empty_local(2, VALUE)?;
    let short = under(m, 1, 7)?;
    let none = empty(m, 1, 7)?;
    m.new_object(VALUE)?;
    m.load(0)?;
    decoded(m, 1, 7)?;
    m.init(VALUE, &[NODE, STR])?;
    m.store(2, VALUE)?;
    for (ty, field) in [(METHOD, "defaultValue"), (VAR, "constant")] {
        m.load(0)?;
        m.instance(ty)?;
        let skip = m.branch(FALSE)?;
        m.load(0)?;
        m.cast(ty)?;
        m.load(2)?;
        m.put_on(ty, field, VALUE)?;
        m.join(&[skip])?;
    }
    m.join(&[short, none])?;
    m.load(0)?;
    m.instance(METHOD)?;
    let other = m.branch(FALSE)?;
    for (i, field, ty) in [
        (8, "varargs", "Z"),
        (10, "receiver", STR),
        (14, "compact", "Z"),
    ] {
        let absent = under(m, 1, i)?;
        m.load(0)?;
        m.cast(METHOD)?;
        m.string_at(1, i)?;
        if i == 8 {
            m.call(STR, "isEmpty", &[], "Z")?;
            m.integer(1)?;
            m.op(0x82, 2, 1)?;
        }
        if i == 14 {
            m.equals("COMPACT")?;
        }
        m.put_on(METHOD, field, ty)?;
        m.join(&[absent])?;
    }
    m.join(&[other])?;
    let short = under(m, 1, 9)?;
    let absent = empty(m, 1, 9)?;
    m.load(0)?;
    m.string_at(1, 9)?;
    m.literal("!")?;
    m.call(STR, "startsWith", &[STR], "Z")?;
    m.put_on(NODE, "markdown", "Z")?;
    m.load(0)?;
    m.string_at(1, 9)?;
    m.substring(1)?;
    m.static_call(MODEL, "decode", &[STR], STR)?;
    m.put_on(NODE, "doc", STR)?;
    m.join(&[short, absent])?;
    let missing = under(m, 1, 13)?;
    m.load(0)?;
    decoded(m, 1, 13)?;
    m.put_on(NODE, "location", STR)?;
    m.join(&[missing])?;
    m.ret("V")
}
fn signature(m: &mut Method) -> Result<()> {
    m.empty_local(5, "java/util/Iterator")?;
    let none = empty(m, 2, 6)?;
    m.string_at(2, 6)?;
    split(m, ";")?;
    m.for_each(5, |m| {
        m.load_all(&[0, 1])?;
        m.next(5)?;
        m.cast(STR)?;
        m.call(MODEL, "bound", &[NODE, STR], "V")
    })?;
    m.join(&[none])?;
    m.load(1)?;
    m.instance(PARAM)?;
    let other = m.branch(FALSE)?;
    m.load(1)?;
    m.cast(PARAM)?;
    m.read_from(PARAM, "bounds", LIST)?;
    m.interface(LIST, "isEmpty", &[], "Z")?;
    let explicit = m.branch(FALSE)?;
    m.load(1)?;
    m.cast(PARAM)?;
    m.read_from(PARAM, "bounds", LIST)?;
    m.load(0)?;
    m.literal("java.lang.Object")?;
    m.call(MODEL, "mirror", &[STR], TYPE)?;
    m.change(LIST, "add")?;
    m.join(&[other, explicit])?;
    m.load(1)?;
    m.instance(DECL)?;
    let other = m.branch(FALSE)?;
    let short = under(m, 2, 12)?;
    let none = empty(m, 2, 12)?;
    flag(m, 1, "SEALED")?;
    m.string_at(2, 12)?;
    split(m, ";")?;
    m.for_each(5, |m| {
        m.load(1)?;
        m.cast(DECL)?;
        m.read_from(DECL, "permitted", LIST)?;
        m.load(0)?;
        m.next(5)?;
        m.cast(STR)?;
        m.load(1)?;
        m.call(MODEL, "mirror", &[STR, NODE], TYPE)?;
        m.change(LIST, "add")
    })?;
    m.join(&[other, short, none])?;
    // Resolve missing type annotations even when no processor queries them.
    for (ty, field) in [(NODE, "signature"), (METHOD, "receiver")] {
        if ty == NODE {
            m.load(3)?;
        } else {
            m.load(1)?;
            m.instance(ty)?;
        }
        let skip = m.branch(if ty == NODE { TRUE } else { FALSE })?;
        m.load(1)?;
        m.cast(ty)?;
        m.read_from(ty, field, STR)?;
        m.literal("@written=")?;
        m.call(STR, "contains", &[SEQ], "Z")?;
        let ordinary = m.branch(FALSE)?;
        m.load(0)?;
        m.load(1)?;
        m.cast(ty)?;
        m.read_from(ty, field, STR)?;
        m.load(1)?;
        m.call(MODEL, "mirror", &[STR, NODE], TYPE)?;
        m.pop()?;
        m.join(&[skip, ordinary])?;
    }
    let empty = empty(m, 2, 5)?;
    m.load(3)?;
    let mut immediate = vec![m.branch(TRUE)?];
    for ty in [DECL, MOD, PKG] {
        m.load(1)?;
        m.instance(ty)?;
        immediate.push(m.branch(TRUE)?);
    }
    m.load_all(&[4, 1])?;
    m.string_at(2, 5)?;
    m.map_put()?;
    m.ret("V")?;
    m.join(&immediate)?;
    m.load_all(&[0, 1])?;
    m.string_at(2, 5)?;
    m.call(MODEL, "enterAnnotations", &[NODE, STR], "V")?;
    m.join(&[empty])?;
    m.ret("V")
}
fn bound(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.instance(MOD)?;
    let other = m.branch(FALSE)?;
    m.load(1)?;
    m.cast(MOD)?;
    m.load(2)?;
    m.call(MOD, "add", &[STR], "V")?;
    m.ret("V")?;
    m.join(&[other])?;
    for (ty, field) in [(DECL, "interfaces"), (PARAM, "bounds"), (METHOD, "thrown")] {
        m.load(1)?;
        m.instance(ty)?;
        let next = m.branch(FALSE)?;
        m.load(1)?;
        m.cast(ty)?;
        m.read_from(ty, field, LIST)?;
        m.load(0)?;
        m.load_all(&[2, 1])?;
        m.call(MODEL, "mirror", &[STR, NODE], TYPE)?;
        m.change(LIST, "add")?;
        m.ret("V")?;
        m.join(&[next])?;
    }
    m.ret("V")
}
fn complete(m: &mut Method) -> Result<()> {
    m.empty_local(3, NODE)?;
    // Member annotations follow all member signatures in diagnostic order.
    m.load(2)?;
    m.interface(MAP, "keySet", &[], SET)?;
    m.for_each(4, |m| {
        m.next(4)?;
        m.cast(NODE)?;
        m.store(3, NODE)?;
        m.load_all(&[0, 3, 2])?;
        m.map_get(3, STR)?;
        m.call(MODEL, "enterAnnotations", &[NODE, STR], "V")
    })?;
    m.create(ARRAY_LIST)?;
    m.store(5, LIST)?;
    m.load(1)?;
    m.for_each(4, |m| {
        m.next(4)?;
        m.cast(NODE)?;
        m.store(3, NODE)?;
        m.load(3)?;
        m.read_from(NODE, "source", files::JAVA)?;
        m.instance(SOURCE)?;
        let binary = m.branch(FALSE)?;
        for kind in ["RECORD", "ENUM"] {
            m.load(3)?;
            m.read_from(NODE, "kind", EK)?;
            m.constant(EK, kind)?;
            let other = m.branch(DIFFERENT)?;
            m.load(0)?;
            m.load(3)?;
            m.cast(DECL)?;
            if kind == "RECORD" {
                m.load(5)?;
                m.call(MODEL, "completeRecord", &[DECL, LIST], "V")?;
            } else {
                m.call(MODEL, "completeEnum", &[DECL], "V")?;
            }
            m.join(&[other])?;
        }
        m.join(&[binary])
    })?;
    m.load_all(&[1, 5])?;
    m.interface(LIST, "addAll", &["java/util/Collection"], "Z")?;
    m.pop()?;
    for method in ["prepare", "indexAnnotations"] {
        if method == "prepare" {
            m.load(1)?;
        } else {
            m.get("round", ROUND_ENV)?;
            m.read_from(ROUND_ENV, "roots", SET)?;
        }
        m.for_each(4, |m| {
            m.load(0)?;
            m.next(4)?;
            m.cast(NODE)?;
            m.call(MODEL, method, &[NODE], "V")
        })?;
    }
    m.ret("V")
}
fn prepare(m: &mut Method) -> Result<()> {
    m.load(1)?;
    m.read_from(ANNOTATED, "annotations", LIST)?;
    m.store(2, LIST)?;
    m.load(2)?;
    m.interface(LIST, "iterator", &[], "java/util/Iterator")?;
    m.store(3, "java/util/Iterator")?;
    let start = m.loop_start()?;
    m.load(3)?;
    m.interface("java/util/Iterator", "hasNext", &[], "Z")?;
    let done = m.branch(FALSE)?;
    m.next(3)?;
    m.cast(USE)?;
    m.read_from(USE, "type", DECL)?;
    m.read_from(DECL, "unresolved", "Z")?;
    let unresolved = m.branch(TRUE)?;
    m.repeat(start)?;
    m.join(&[unresolved])?;
    m.get("pendingAnnotations", MAP)?;
    m.load(1)?;
    m.new_object(ARRAY_LIST)?;
    m.load(2)?;
    m.init(ARRAY_LIST, &["java/util/Collection"])?;
    m.map_put()?;
    m.join(&[done])?;
    for method in ["groupRepeated", "separateTypeUses"] {
        m.load_all(&[0, 1])?;
        m.call(MODEL, method, &[NODE], "V")?;
    }
    m.ret("V")
}
