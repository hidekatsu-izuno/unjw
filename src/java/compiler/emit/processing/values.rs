//! Decode source and binary annotation constants and adapt them to visitors
//! or reflection proxies without resolving application classes on the host.
use super::*;
const VALUE_IFACE: &str = "javax/lang/model/element/AnnotationValue";
const VISITOR: &str = "javax/lang/model/element/AnnotationValueVisitor";
const VARIABLE: &str = "javax/lang/model/element/VariableElement";
const TYPE_ELEMENT: &str = "javax/lang/model/element/TypeElement";
const ELEMENT_KIND: &str = "javax/lang/model/element/ElementKind";
const REFLECT_ARRAY: &str = "java/lang/reflect/Array";
const CLASS: &str = "java/lang/Class";
const INTEGER: &str = "java/lang/Integer";
const FLOAT: &str = "java/lang/Float";
const DOUBLE: &str = "java/lang/Double";

pub(super) fn value() -> Result<Vec<u8>> {
    let mut b = Binding::new(VALUE, OBJ);
    b.implement(VALUE_IFACE);
    for (name, ty) in [
        ("member", NODE),
        ("signature", STR),
        ("raw", STR),
        ("literal", OBJ),
        ("location", STR),
        ("owner", USE),
        ("path", STR),
    ] {
        b.field(0, name, ty);
    }
    b.method(PUBLIC, "<init>", &[NODE, OBJ], "V", |m| {
        m.load(0)?;
        m.load(1)?;
        m.load(1)?;
        m.read_from(NODE, "signature", STR)?;
        m.null()?;
        m.init(VALUE, &[NODE, STR, STR])?;
        m.load(0)?;
        m.load(2)?;
        m.put("literal", OBJ)?;
        m.ret("V")
    })?;
    b.method(PUBLIC, "<init>", &[NODE, STR], "V", |m| {
        m.load(0)?;
        m.load(1)?;
        m.load(1)?;
        m.read_from(NODE, "signature", STR)?;
        m.load(2)?;
        m.init(VALUE, &[NODE, STR, STR])?;
        m.ret("V")
    })?;
    b.method(0, "<init>", &[NODE, STR, STR], "V", |m| {
        m.load(0)?;
        m.init(OBJ, &[])?;
        for (i, field, ty) in [(1, "member", NODE), (2, "signature", STR), (3, "raw", STR)] {
            m.load(0)?;
            m.load(i)?;
            m.put(field, ty)?;
        }
        m.ret("V")
    })?;
    b.method(0, "at", &[USE, STR], VALUE, |m| {
        m.load(0)?;
        m.load(1)?;
        m.put("owner", USE)?;
        m.load(0)?;
        m.load(2)?;
        m.put("path", STR)?;
        m.load(1)?;
        let detached = m.branch(NULL)?;
        m.load(1)?;
        m.read_from(USE, "positions", MAP)?;
        let absent = m.branch(NULL)?;
        m.load(0)?;
        m.load(1)?;
        m.read_from(USE, "positions", MAP)?;
        m.load(2)?;
        m.interface(MAP, "get", &[OBJ], OBJ)?;
        m.cast(STR)?;
        m.put("location", STR)?;
        m.join(&[detached, absent])?;
        m.load(0)?;
        m.ret(VALUE)
    })?;
    b.method(PUBLIC, "getValue", &[], OBJ, get)?;
    b.method(0, "array", &[STR], LIST, array)?;
    b.method(0, "nested", &[], USE, nested)?;
    b.method(STATIC, "pair", &[STR], STR, pair)?;
    b.method(0, "scalar", &[], OBJ, scalar)?;
    b.method(0, "numeric", &[STR], OBJ, numeric)?;
    b.method(0, "enumConstant", &[], OBJ, enum_constant)?;
    b.method(0, "proxyValue", &[CLASS], OBJ, proxy)?;
    b.method(PUBLIC, "toString", &[], STR, render)?;
    b.method(PUBLIC, "accept", &[VISITOR, OBJ], OBJ, accept)?;
    b.finish(25)
}

fn check(m: &mut Method, field: &str, method: &str, text: &str) -> Result<()> {
    m.get(field, STR)?;
    m.literal(text)?;
    m.call(STR, method, &[STR], "Z")
}
fn slice(m: &mut Method, field: &str, start: i32, trim: i32) -> Result<()> {
    m.get(field, STR)?;
    m.integer(start)?;
    m.get(field, STR)?;
    m.call(STR, "length", &[], "I")?;
    m.integer(trim)?;
    m.op(0x64, 2, 1)?;
    m.call(STR, "substring", &["I", "I"], STR)
}
fn get(m: &mut Method) -> Result<()> {
    m.get("literal", OBJ)?;
    let encoded = m.branch(NULL)?;
    m.get("literal", OBJ)?;
    m.ret(OBJ)?;
    m.join(&[encoded])?;
    // Source components are wrapped in brackets to preserve type annotations.
    check(m, "signature", "startsWith", "[")?;
    let binary = m.branch(FALSE)?;
    check(m, "signature", "endsWith", "]")?;
    let ordinary = m.branch(FALSE)?;
    m.load(0)?;
    slice(m, "signature", 1, 1)?;
    m.call(VALUE, "array", &[STR], LIST)?;
    m.ret(OBJ)?;
    m.join(&[binary, ordinary])?;
    check(m, "signature", "endsWith", "[]")?;
    let scalar = m.branch(FALSE)?;
    m.load(0)?;
    slice(m, "signature", 0, 2)?;
    m.call(VALUE, "array", &[STR], LIST)?;
    m.ret(OBJ)?;
    m.join(&[scalar])?;
    check(m, "raw", "startsWith", "\"")?;
    let other = m.branch(FALSE)?;
    m.get("raw", STR)?;
    m.static_call(MODEL, "unquote", &[STR], STR)?;
    m.ret(OBJ)?;
    m.join(&[other])?;
    check(m, "raw", "endsWith", ".class")?;
    let other = m.branch(FALSE)?;
    m.get("member", NODE)?;
    m.read_from(NODE, "model", MODEL)?;
    slice(m, "raw", 0, 6)?;
    m.call(MODEL, "mirror", &[STR], TYPE)?;
    m.ret(OBJ)?;
    m.join(&[other])?;
    check(m, "raw", "startsWith", "@")?;
    let other = m.branch(FALSE)?;
    m.load(0)?;
    m.call(VALUE, "nested", &[], USE)?;
    m.ret(OBJ)?;
    m.join(&[other])?;
    m.load(0)?;
    m.call(VALUE, "scalar", &[], OBJ)?;
    m.ret(OBJ)
}
fn array(m: &mut Method) -> Result<()> {
    m.create(ARRAY_LIST)?;
    m.store(2, LIST)?;
    m.get("raw", STR)?;
    m.store(3, STR)?;
    check(m, "raw", "startsWith", "{")?;
    m.store(4, "Z")?;
    m.load(4)?;
    let single = m.branch(FALSE)?;
    slice(m, "raw", 1, 1)?;
    m.store(3, STR)?;
    m.join(&[single])?;
    m.get("path", STR)?;
    m.store(5, STR)?;
    m.load(3)?;
    m.static_call(MODEL, "parts", &[STR], LIST)?;
    m.for_each(6, |m| {
        m.load(4)?;
        let implicit = m.branch(FALSE)?;
        m.get("path", STR)?;
        m.static_call(STR, "valueOf", &[OBJ], STR)?;
        m.append(".")?;
        m.load(2)?;
        m.interface(LIST, "size", &[], "I")?;
        m.static_call(STR, "valueOf", &["I"], STR)?;
        m.concat()?;
        m.store(5, STR)?;
        m.join(&[implicit])?;
        m.load(2)?;
        m.new_object(VALUE)?;
        m.get("member", NODE)?;
        m.load(1)?;
        m.next(6)?;
        m.cast(STR)?;
        m.init(VALUE, &[NODE, STR, STR])?;
        m.get("owner", USE)?;
        m.load(5)?;
        m.call(VALUE, "at", &[USE, STR], VALUE)?;
        m.change(LIST, "add")
    })?;
    m.load(2)?;
    m.static_call(COLLECTIONS, "unmodifiableList", &[LIST], LIST)?;
    m.ret(LIST)
}
fn pair(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.integer('=' as i32)?;
    m.call(STR, "indexOf", &["I"], "I")?;
    m.store(1, "I")?;
    m.load(1)?;
    let named = m.branch(0x9c)?;
    m.literal("value=")?;
    m.load(0)?;
    m.concat()?;
    m.ret(STR)?;
    m.join(&[named])?;
    m.load(0)?;
    m.integer(0)?;
    m.load(1)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.call(STR, "trim", &[], STR)?;
    m.append("=")?;
    m.load(0)?;
    m.load(1)?;
    m.integer(1)?;
    m.op(0x60, 2, 1)?;
    m.call(STR, "substring", &["I"], STR)?;
    m.call(STR, "trim", &[], STR)?;
    m.concat()?;
    m.ret(STR)
}
fn nested(m: &mut Method) -> Result<()> {
    m.create(ARRAY_LIST)?;
    m.store(1, LIST)?;
    m.load(1)?;
    m.get("signature", STR)?;
    m.change(LIST, "add")?;
    m.get("raw", STR)?;
    m.integer('(' as i32)?;
    m.call(STR, "indexOf", &["I"], "I")?;
    m.store(2, "I")?;
    m.null()?;
    m.store(3, "java/util/Iterator")?;
    m.load(2)?;
    let empty = m.branch(0x9b)?;
    m.get("raw", STR)?;
    m.load(2)?;
    m.integer(1)?;
    m.op(0x60, 2, 1)?;
    m.get("raw", STR)?;
    m.call(STR, "length", &[], "I")?;
    m.integer(1)?;
    m.op(0x64, 2, 1)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.static_call(MODEL, "parts", &[STR], LIST)?;
    m.for_each(3, |m| {
        m.load(1)?;
        m.next(3)?;
        m.cast(STR)?;
        m.static_call(VALUE, "pair", &[STR], STR)?;
        m.change(LIST, "add")
    })?;
    m.join(&[empty])?;
    m.new_object(USE)?;
    m.get("member", NODE)?;
    m.read_from(NODE, "model", MODEL)?;
    m.get("signature", STR)?;
    m.constant(ELEMENT_KIND, "ANNOTATION_TYPE")?;
    m.call(MODEL, "external", &[STR, ELEMENT_KIND], DECL)?;
    m.load(1)?;
    m.integer(0)?;
    m.new_array(STR)?;
    m.interface(
        LIST,
        "toArray",
        &["[Ljava/lang/Object;"],
        "[Ljava/lang/Object;",
    )?;
    m.cast(STRINGS)?;
    m.load(0)?;
    m.init(USE, &[DECL, STRINGS, VALUE])?;
    m.ret(USE)
}
fn scalar(m: &mut Method) -> Result<()> {
    m.get("signature", STR)?;
    m.equals("boolean")?;
    let other = m.branch(FALSE)?;
    m.get("raw", STR)?;
    m.static_call("java/lang/Boolean", "valueOf", &[STR], "java/lang/Boolean")?;
    m.ret(OBJ)?;
    m.join(&[other])?;
    m.get("raw", STR)?;
    m.store(1, STR)?;
    check(m, "raw", "startsWith", "'")?;
    let plain = m.branch(FALSE)?;
    m.get("raw", STR)?;
    m.static_call(MODEL, "unquote", &[STR], STR)?;
    m.integer(0)?;
    m.call(STR, "charAt", &["I"], "C")?;
    m.static_call(INTEGER, "toString", &["I"], STR)?;
    m.store(1, STR)?;
    m.join(&[plain])?;
    for (name, class) in [
        ("byte", "java/lang/Byte"),
        ("short", "java/lang/Short"),
        ("char", INTEGER),
        ("int", INTEGER),
    ] {
        m.get("signature", STR)?;
        m.equals(name)?;
        let next = m.branch(FALSE)?;
        m.load(1)?;
        m.static_call(class, "decode", &[STR], class)?;
        if name == "char" {
            m.call(INTEGER, "intValue", &[], "I")?;
            m.op(0x92, 1, 1)?;
            m.static_call(
                "java/lang/Character",
                "valueOf",
                &["C"],
                "java/lang/Character",
            )?;
        }
        m.ret(OBJ)?;
        m.join(&[next])?;
    }
    for name in ["long", "float", "double"] {
        m.get("signature", STR)?;
        m.equals(name)?;
        let next = m.branch(FALSE)?;
        m.load(0)?;
        m.load(1)?;
        m.call(VALUE, "numeric", &[STR], OBJ)?;
        m.ret(OBJ)?;
        m.join(&[next])?;
    }
    m.load(0)?;
    m.call(VALUE, "enumConstant", &[], OBJ)?;
    m.ret(OBJ)
}
fn suffix(m: &mut Method, a: &str, b: &str) -> Result<usize> {
    for s in [a, b] {
        m.load(1)?;
        m.literal(s)?;
        m.call(STR, "endsWith", &[STR], "Z")?;
    }
    m.op(0x80, 2, 1)?;
    let absent = m.branch(FALSE)?;
    m.load(1)?;
    m.integer(0)?;
    m.load(1)?;
    m.call(STR, "length", &[], "I")?;
    m.integer(1)?;
    m.op(0x64, 2, 1)?;
    m.call(STR, "substring", &["I", "I"], STR)?;
    m.store(1, STR)?;
    Ok(absent)
}
fn numeric(m: &mut Method) -> Result<()> {
    let plain = suffix(m, "L", "l")?;
    m.join(&[plain])?;
    m.get("signature", STR)?;
    m.equals("long")?;
    let floating = m.branch(FALSE)?;
    m.load(1)?;
    m.static_call("java/lang/Long", "decode", &[STR], "java/lang/Long")?;
    m.ret(OBJ)?;
    m.join(&[floating])?;
    let no_float = suffix(m, "F", "f")?;
    m.get("signature", STR)?;
    m.equals("double")?;
    let single = m.branch(FALSE)?;
    // Respect the original float rounding before assignment conversion.
    m.load(1)?;
    m.static_call(FLOAT, "parseFloat", &[STR], "F")?;
    m.op(0x8d, 1, 2)?;
    m.static_call(DOUBLE, "valueOf", &["D"], DOUBLE)?;
    m.ret(OBJ)?;
    m.join(&[no_float])?;
    m.get("signature", STR)?;
    m.equals("float")?;
    let double = m.branch(FALSE)?;
    m.join(&[single])?;
    m.load(1)?;
    m.static_call(FLOAT, "valueOf", &[STR], FLOAT)?;
    m.ret(OBJ)?;
    m.join(&[double])?;
    m.load(1)?;
    m.static_call(DOUBLE, "valueOf", &[STR], DOUBLE)?;
    m.ret(OBJ)
}
fn enum_constant(m: &mut Method) -> Result<()> {
    m.get("member", NODE)?;
    m.read_from(NODE, "model", MODEL)?;
    m.get("signature", STR)?;
    m.call(MODEL, "getTypeElement", &[SEQ], TYPE_ELEMENT)?;
    m.store(1, TYPE_ELEMENT)?;
    m.load(1)?;
    let absent = m.branch(NULL)?;
    m.load(1)?;
    m.interface(ELEMENT, "getKind", &[], ELEMENT_KIND)?;
    m.constant(ELEMENT_KIND, "ENUM")?;
    let other = m.branch(DIFFERENT)?;
    m.get("raw", STR)?;
    m.get("raw", STR)?;
    m.integer('.' as i32)?;
    m.call(STR, "lastIndexOf", &["I"], "I")?;
    m.integer(1)?;
    m.op(0x60, 2, 1)?;
    m.call(STR, "substring", &["I"], STR)?;
    m.store(2, STR)?;
    m.null()?;
    m.store(3, ELEMENT)?;
    m.load(1)?;
    m.interface(ELEMENT, "getEnclosedElements", &[], LIST)?;
    m.for_each(4, |m| {
        m.next(4)?;
        m.cast(ELEMENT)?;
        m.store(3, ELEMENT)?;
        m.load(3)?;
        m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
        m.load(2)?;
        m.interface(NAME, "contentEquals", &[SEQ], "Z")?;
        let next = m.branch(FALSE)?;
        m.load(3)?;
        m.ret(OBJ)?;
        m.join(&[next])
    })?;
    m.get("raw", STR)?;
    m.ret(OBJ)?;
    m.end_scope(2);
    m.join(&[absent, other])?;
    m.get("raw", STR)?;
    m.ret(OBJ)
}
fn proxy(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.call(VALUE, "getValue", &[], OBJ)?;
    m.store(2, OBJ)?;
    for (ty, exception) in [
        (TYPE, "javax/lang/model/type/MirroredTypeException"),
        (USE, ""),
        (VARIABLE, ""),
    ] {
        m.load(2)?;
        m.instance(ty)?;
        let next = m.branch(FALSE)?;
        match ty {
            TYPE => {
                m.new_object(exception)?;
                m.load(2)?;
                m.cast(TYPE)?;
                m.init(exception, &[TYPE])?;
                m.op(0xbf, 1, 0)?;
            }
            USE => {
                m.load(2)?;
                m.cast(USE)?;
                m.load(1)?;
                m.call(USE, "instance", &[CLASS], OBJ)?;
                m.ret(OBJ)?;
            }
            _ => {
                m.load(1)?;
                m.load(2)?;
                m.cast(VARIABLE)?;
                m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
                m.text()?;
                m.static_call("java/lang/Enum", "valueOf", &[CLASS, STR], "java/lang/Enum")?;
                m.ret(OBJ)?;
            }
        }
        m.join(&[next])?;
    }
    m.load(2)?;
    m.instance(LIST)?;
    let array = m.branch(TRUE)?;
    m.load(2)?;
    m.ret(OBJ)?;
    m.join(&[array])?;
    m.load(2)?;
    m.cast(LIST)?;
    m.store(3, LIST)?;
    m.load(1)?;
    m.call(CLASS, "getComponentType", &[], CLASS)?;
    m.store(4, CLASS)?;
    m.load(4)?;
    m.class(CLASS)?;
    let regular = m.branch(DIFFERENT)?;
    m.create(ARRAY_LIST)?;
    m.store(5, LIST)?;
    m.load(3)?;
    m.for_each(6, |m| {
        m.load(5)?;
        m.next(6)?;
        m.cast(VALUE)?;
        m.call(VALUE, "getValue", &[], OBJ)?;
        m.cast(TYPE)?;
        m.change(LIST, "add")
    })?;
    let exception = "javax/lang/model/type/MirroredTypesException";
    m.new_object(exception)?;
    m.load(5)?;
    m.init(exception, &[LIST])?;
    m.op(0xbf, 1, 0)?;
    m.end_scope(5);
    m.join(&[regular])?;
    m.load(4)?;
    m.load(3)?;
    m.interface(LIST, "size", &[], "I")?;
    m.static_call(REFLECT_ARRAY, "newInstance", &[CLASS, "I"], OBJ)?;
    m.store(5, OBJ)?;
    m.integer(0)?;
    m.store(6, "I")?;
    m.load(3)?;
    m.for_each(7, |m| {
        m.load(5)?;
        m.load(6)?;
        m.next(7)?;
        m.cast(VALUE)?;
        m.load(4)?;
        m.call(VALUE, "proxyValue", &[CLASS], OBJ)?;
        m.static_call(REFLECT_ARRAY, "set", &[OBJ, "I", OBJ], "V")?;
        m.load(6)?;
        m.integer(1)?;
        m.op(0x60, 2, 1)?;
        m.store(6, "I")
    })?;
    m.load(5)?;
    m.ret(OBJ)
}
fn render(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.call(VALUE, "getValue", &[], OBJ)?;
    m.store(1, OBJ)?;
    m.load(1)?;
    m.instance(LIST)?;
    let scalar = m.branch(FALSE)?;
    m.new_object("java/util/StringJoiner")?;
    m.literal(", ")?;
    m.literal("{")?;
    m.literal("}")?;
    m.init("java/util/StringJoiner", &[SEQ, SEQ, SEQ])?;
    m.store(2, "java/util/StringJoiner")?;
    m.load(1)?;
    m.cast(LIST)?;
    m.for_each(3, |m| {
        m.load(2)?;
        m.next(3)?;
        m.text()?;
        m.call(
            "java/util/StringJoiner",
            "add",
            &[SEQ],
            "java/util/StringJoiner",
        )?;
        m.pop()
    })?;
    m.load(2)?;
    m.text()?;
    m.ret(STR)?;
    m.end_scope(2);
    m.join(&[scalar])?;
    for ty in [TYPE, VARIABLE, ANNOTATION_MIRROR, "java/lang/Short", STR] {
        m.load(1)?;
        m.instance(ty)?;
        let next = m.branch(FALSE)?;
        let mut skip = vec![next];
        match ty {
            TYPE => {
                m.load(1)?;
                m.text()?;
                m.append(".class")?;
            }
            VARIABLE => {
                m.load(1)?;
                m.cast(VARIABLE)?;
                m.interface(ELEMENT, "getSimpleName", &[], NAME)?;
                m.text()?;
            }
            STR => {
                m.get("raw", STR)?;
                skip.push(m.branch(NULL)?);
                check(m, "raw", "startsWith", "\"")?;
                skip.push(m.branch(TRUE)?);
                m.get("raw", STR)?;
            }
            _ => {
                m.load(1)?;
                m.text()?;
            }
        }
        m.ret(STR)?;
        m.join(&skip)?;
    }
    m.get("member", NODE)?;
    m.read_from(NODE, "model", MODEL)?;
    m.load(1)?;
    m.call(MODEL, "getConstantExpression", &[OBJ], STR)?;
    m.ret(STR)
}
fn accept(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.call(VALUE, "getValue", &[], OBJ)?;
    m.store(3, OBJ)?;
    for (ty, method, arg, unbox) in [
        (STR, "String", STR, ""),
        (INTEGER, "Int", "I", "intValue"),
        ("java/lang/Boolean", "Boolean", "Z", "booleanValue"),
        ("java/lang/Character", "Char", "C", "charValue"),
        ("java/lang/Byte", "Byte", "B", "byteValue"),
        ("java/lang/Short", "Short", "S", "shortValue"),
        ("java/lang/Long", "Long", "J", "longValue"),
        (FLOAT, "Float", "F", "floatValue"),
        (DOUBLE, "Double", "D", "doubleValue"),
        (TYPE, "Type", TYPE, ""),
        (ANNOTATION_MIRROR, "Annotation", ANNOTATION_MIRROR, ""),
        (VARIABLE, "EnumConstant", VARIABLE, ""),
        (LIST, "Array", LIST, ""),
    ] {
        m.load(3)?;
        m.instance(ty)?;
        let next = m.branch(FALSE)?;
        m.load(1)?;
        m.load(3)?;
        m.cast(ty)?;
        if !unbox.is_empty() {
            m.call(ty, unbox, &[], arg)?;
        }
        m.load(2)?;
        m.interface(VISITOR, &format!("visit{method}"), &[arg, OBJ], OBJ)?;
        m.ret(OBJ)?;
        m.join(&[next])?;
    }
    m.load(1)?;
    m.load(0)?;
    m.load(2)?;
    m.interface(VISITOR, "visitUnknown", &[VALUE_IFACE, OBJ], OBJ)?;
    m.ret(OBJ)
}
