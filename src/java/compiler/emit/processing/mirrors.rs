//! TypeMirror implementations and double dispatch to TypeVisitor.
use super::*;
const PARAM: &str = "UnjwParameter";
const VISITOR: &str = "javax/lang/model/type/TypeVisitor";
pub(super) const NIL: &str = "UnjwNullType";
pub(super) const PRIMITIVE: &str = "UnjwPrimitiveType";
pub(super) const ARRAY: &str = "UnjwArrayType";
pub(super) const WILD: &str = "UnjwWildcardType";
pub(super) const GENERIC: &str = "UnjwTypeVariable";
pub(super) const BOUNDS: &str = "UnjwIntersectionType";
pub(super) const MISSING: &str = "UnjwErrorType";

pub(super) fn emit(classes: &mut Vec<(&'static str, Vec<u8>)>) -> Result<()> {
    for (class, visit) in [
        (NIL, "Null"),
        (PRIMITIVE, "Primitive"),
        (ARRAY, "Array"),
        (WILD, "Wildcard"),
        (GENERIC, "TypeVariable"),
        (BOUNDS, "Intersection"),
        (MISSING, "Error"),
    ] {
        let interface = format!("javax/lang/model/type/{}", &class[4..]);
        let mut b = Binding::new(class, if class == MISSING { REF } else { MIRROR });
        b.implement(&interface);
        b.method(PUBLIC, "accept", &[VISITOR, OBJ], OBJ, |m| {
            m.load(1)?;
            m.load(0)?;
            m.load(2)?;
            m.interface(VISITOR, &format!("visit{visit}"), &[&interface, OBJ], OBJ)?;
            m.ret(OBJ)
        })?;
        match class {
            NIL => b.method(PUBLIC, "<init>", &[], "V", |m| {
                m.load(0)?;
                m.constant(KIND, "NULL")?;
                m.literal("<nulltype>")?;
                m.init(MIRROR, &[KIND, STR])?;
                m.ret("V")
            })?,
            PRIMITIVE => b.method(PUBLIC, "<init>", &[KIND], "V", |m| {
                const LOCALE: &str = "java/util/Locale";
                m.load(0)?;
                m.load(1)?;
                m.load(1)?;
                m.call(KIND, "name", &[], STR)?;
                m.constant(LOCALE, "ROOT")?;
                m.call(STR, "toLowerCase", &[LOCALE], STR)?;
                m.init(MIRROR, &[KIND, STR])?;
                m.ret("V")
            })?,
            ARRAY => array(&mut b)?,
            GENERIC => variable(&mut b)?,
            BOUNDS => intersection(&mut b)?,
            WILD => wildcard(&mut b)?,
            MISSING => {
                b.method(PUBLIC, "<init>", &[DECL, LIST], "V", |m| {
                    m.load(0)?;
                    m.load(1)?;
                    m.load(2)?;
                    m.init(REF, &[DECL, LIST])?;
                    m.ret("V")
                })?;
                b.method(PUBLIC, "getKind", &[], KIND, |m| {
                    m.constant(KIND, "ERROR")?;
                    m.ret(KIND)
                })?;
            }
            _ => unreachable!(),
        }
        classes.push((class, b.finish(25)?));
    }
    Ok(())
}

fn array(b: &mut Binding) -> Result<()> {
    b.field(0, "component", TYPE);
    b.method(PUBLIC, "<init>", &[TYPE], "V", |m| {
        m.load(0)?;
        m.constant(KIND, "ARRAY")?;
        m.load(1)?;
        m.text()?;
        m.append("[]")?;
        m.init(MIRROR, &[KIND, STR])?;
        m.load(0)?;
        m.load(1)?;
        m.put("component", TYPE)?;
        m.ret("V")
    })?;
    b.method(PUBLIC, "getComponentType", &[], TYPE, |m| {
        m.get("component", TYPE)?;
        m.ret(TYPE)
    })?;
    b.method(PUBLIC, "toString", &[], STR, |m| {
        // Annotations precede the brackets for the dimension they apply to.
        m.load(0)?;
        m.store(1, TYPE)?;
        m.literal("")?;
        m.store(2, STR)?;
        let start = m.loop_start()?;
        m.load(1)?;
        m.instance(ARRAY)?;
        let leaf = m.branch(FALSE)?;
        m.load(1)?;
        m.cast(ARRAY)?;
        m.read_from(ANNOTATED, "annotations", LIST)?;
        m.interface(LIST, "isEmpty", &[], "Z")?;
        let bare = m.branch(TRUE)?;
        m.load(2)?;
        m.append(" ")?;
        m.load(1)?;
        m.cast(ARRAY)?;
        m.call(MIRROR, "annotationPrefix", &[], STR)?;
        m.concat()?;
        m.store(2, STR)?;
        m.join(&[bare])?;
        m.load(2)?;
        m.append("[]")?;
        m.store(2, STR)?;
        m.load(1)?;
        m.cast(ARRAY)?;
        m.read("component", TYPE)?;
        m.store(1, TYPE)?;
        m.repeat(start)?;
        m.join(&[leaf])?;
        m.load(1)?;
        m.text()?;
        m.load(2)?;
        m.concat()?;
        m.ret(STR)
    })
}

fn variable(b: &mut Binding) -> Result<()> {
    b.field(0, "param", PARAM);
    b.list_field("bounds", TYPE);
    b.method(PUBLIC, "<init>", &[PARAM], "V", |m| {
        m.load(0)?;
        m.load(1)?;
        m.load(1)?;
        m.read_from(PARAM, "bounds", LIST)?;
        m.init(GENERIC, &[PARAM, LIST])?;
        m.ret("V")
    })?;
    b.method(PUBLIC, "<init>", &[PARAM, LIST], "V", |m| {
        m.load(0)?;
        m.constant(KIND, "TYPEVAR")?;
        m.load(1)?;
        m.read_from(NODE, "name", STR)?;
        m.init(MIRROR, &[KIND, STR])?;
        m.load(0)?;
        m.load(1)?;
        m.put("param", PARAM)?;
        m.load(0)?;
        m.load(2)?;
        m.put("bounds", LIST)?;
        m.ret("V")
    })?;
    b.method(PUBLIC, "asElement", &[], ELEMENT, |m| {
        m.get("param", PARAM)?;
        m.ret(ELEMENT)
    })?;
    b.method(PUBLIC, "getLowerBound", &[], TYPE, |m| {
        m.get("param", PARAM)?;
        m.read_from(PARAM, "lower", TYPE)?;
        m.ret(TYPE)
    })?;
    b.method(PUBLIC, "getUpperBound", &[], TYPE, |m| {
        m.get("bounds", LIST)?;
        m.interface(LIST, "size", &[], "I")?;
        m.integer(1)?;
        let multiple = m.branch(0xa0)?;
        m.get("bounds", LIST)?;
        m.integer(0)?;
        m.interface(LIST, "get", &["I"], OBJ)?;
        m.cast(TYPE)?;
        m.ret(TYPE)?;
        m.join(&[multiple])?;
        m.new_object(BOUNDS)?;
        m.get("bounds", LIST)?;
        m.init(BOUNDS, &[LIST])?;
        m.ret(TYPE)
    })
}
fn intersection(b: &mut Binding) -> Result<()> {
    b.list_field("bounds", TYPE);
    b.method(PUBLIC, "<init>", &[LIST], "V", |m| {
        m.load(0)?;
        m.constant(KIND, "INTERSECTION")?;
        m.load(1)?;
        m.static_call(MODEL, "join", &[LIST], STR)?;
        m.literal(",")?;
        m.literal("&")?;
        m.call(STR, "replace", &[SEQ, SEQ], STR)?;
        m.init(MIRROR, &[KIND, STR])?;
        m.load(0)?;
        m.load(1)?;
        m.put("bounds", LIST)?;
        m.ret("V")
    })?;
    b.method(PUBLIC, "getBounds", &[], LIST, |m| {
        m.get("bounds", LIST)?;
        m.static_call(COLLECTIONS, "unmodifiableList", &[LIST], LIST)?;
        m.ret(LIST)
    })
}
fn wildcard(b: &mut Binding) -> Result<()> {
    for (field, getter) in [("upper", "getExtendsBound"), ("lower", "getSuperBound")] {
        b.field(0, field, TYPE);
        b.method(PUBLIC, getter, &[], TYPE, |m| {
            m.get(field, TYPE)?;
            m.ret(TYPE)
        })?;
    }
    b.method(STATIC, "label", &[TYPE, TYPE], STR, |m| {
        for (i, prefix) in [(0, "? extends "), (1, "? super ")] {
            m.load(i)?;
            let missing = m.branch(NULL)?;
            m.literal(prefix)?;
            m.load(i)?;
            m.text()?;
            m.concat()?;
            m.ret(STR)?;
            m.join(&[missing])?;
        }
        m.literal("?")?;
        m.ret(STR)
    })?;
    b.method(PUBLIC, "<init>", &[TYPE, TYPE], "V", |m| {
        m.load(0)?;
        m.constant(KIND, "WILDCARD")?;
        m.load(1)?;
        m.load(2)?;
        m.static_call(WILD, "label", &[TYPE, TYPE], STR)?;
        m.init(MIRROR, &[KIND, STR])?;
        m.load(0)?;
        m.load(1)?;
        m.put("upper", TYPE)?;
        m.load(0)?;
        m.load(2)?;
        m.put("lower", TYPE)?;
        m.ret("V")
    })
}
