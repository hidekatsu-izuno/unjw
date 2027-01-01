//! Deferred JSTL loop variables. Emit only the reference implementation
//! selected for the WAR, keeping the EL parser out of fixed expressions.
use super::{
    super::binding::{Binding, Method},
    iteration::DEFERRED as LOOP,
};
use crate::java::classfile::{FINAL, PRIVATE, PUBLIC, STATIC};
use anyhow::Result;

const REF: &str = "unjw/pages/DeferredReference";
const OBJ: &str = "java/lang/Object";
const STR: &str = "java/lang/String";
const CLASS: &str = "java/lang/Class";
const PAGE: &str = "jakarta/servlet/jsp/PageContext";
const CTX: &str = "jakarta/el/ELContext";
const FACTORY: &str = "jakarta/el/ExpressionFactory";
const EXPR: &str = "jakarta/el/ValueExpression";
const MAPPER: &str = "jakarta/el/VariableMapper";
const ITER: &str = "jakarta/servlet/jsp/jstl/core/IteratedExpression";
const ITER_VALUE: &str = "jakarta/servlet/jsp/jstl/core/IteratedValueExpression";
const INDEX_VALUE: &str = "jakarta/servlet/jsp/jstl/core/IndexedValueExpression";
const LIST: &str = "java/util/List";
const MAP: &str = "java/util/Map";
const COLLECTION: &str = "java/util/Collection";
const TOKENS: &str = "java/util/StringTokenizer";
const NULL: u8 = 0xc6;
const NONNULL: u8 = 0xc7;
const FALSE: u8 = 0x99;
const TRUE: u8 = 0x9a;
const GOTO: u8 = 0xa7;

pub(crate) fn generate(
    release: u16,
    resolver: bool,
    provider: bool,
) -> Result<Vec<(&'static str, Vec<u8>)>> {
    let mut b = Binding::new(LOOP, OBJ);
    for (name, ty) in [
        ("name", STR),
        ("variables", MAPPER),
        ("previous", EXPR),
        ("source", EXPR),
        ("iterated", ITER),
    ] {
        b.field(PRIVATE | FINAL, name, ty);
    }
    b.field(FINAL, "cursor", OBJ);
    b.method(0, "<init>", &[PAGE, STR, EXPR, STR], "V", init)?;
    b.method(STATIC, "dynamic", &[PAGE, STR], EXPR, |m| {
        if provider {
            const JSP: &str = "jakarta/servlet/jsp/JspFactory";
            const APP: &str = "jakarta/servlet/jsp/JspApplicationContext";
            const SERVLET: &str = "jakarta/servlet/ServletContext";
            m.static_call(JSP, "getDefaultFactory", &[], JSP)?;
            m.load(0)?;
            m.call(PAGE, "getServletContext", &[], SERVLET)?;
            m.call(JSP, "getJspApplicationContext", &[SERVLET], APP)?;
            m.interface(APP, "getExpressionFactory", &[], FACTORY)?;
        } else {
            m.static_call(FACTORY, "newInstance", &[], FACTORY)?;
        }
        context(m, 0)?;
        m.load(1)?;
        m.class(OBJ)?;
        m.call(FACTORY, "createValueExpression", &[CTX, STR, CLASS], EXPR)?;
        m.ret(EXPR)
    })?;
    b.method(STATIC, "evaluate", &[PAGE, STR], OBJ, |m| {
        m.load(0)?;
        m.load(1)?;
        m.static_call(LOOP, "dynamic", &[PAGE, STR], EXPR)?;
        context(m, 0)?;
        m.call(EXPR, "getValue", &[CTX], OBJ)?;
        m.ret(OBJ)
    })?;
    let params = [PAGE, STR, STR, STR, STR];
    for (name, count) in [("fixed", 4), ("computed", 5)] {
        b.method(STATIC, name, &params[..count], EXPR, |m| {
            m.load(0)?;
            m.load(1)?;
            if resolver {
                m.static_call(LOOP, "dynamic", &[PAGE, STR], EXPR)?;
            } else {
                m.load(2)?;
                if count == 5 {
                    for slot in [0, 1, 3, 4] {
                        m.load(slot)?;
                    }
                    m.static_call(REF, "source", &[PAGE, STR, STR, OBJ], EXPR)?;
                } else {
                    m.load(3)?;
                }
                m.static_call(REF, "source", &[PAGE, STR, STR, OBJ], EXPR)?;
            }
            m.ret(EXPR)
        })?;
    }
    for name in ["bind", "bindFixed"] {
        b.method(0, name, &["I"], "V", |m| {
            m.get("iterated", ITER)?;
            let iterated = m.branch(NONNULL)?;
            let fixed = name == "bindFixed" && !resolver;
            if !fixed {
                m.new_object(INDEX_VALUE)?;
            }
            m.get("source", EXPR)?;
            m.load(1)?;
            if fixed {
                m.static_call(REF, "indexed", &[EXPR, "I"], EXPR)?;
            } else {
                m.call(INDEX_VALUE, "<init>", &[EXPR, "I"], "V")?;
            }
            set_variable(m)?;
            m.join(&[iterated])?;
            m.new_object(ITER_VALUE)?;
            m.get("iterated", ITER)?;
            m.load(1)?;
            m.call(ITER_VALUE, "<init>", &[ITER, "I"], "V")?;
            set_variable(m)
        })?;
    }
    b.method(0, "restore", &[], "V", |m| {
        m.get("previous", EXPR)?;
        set_variable(m)
    })?;
    for (name, strict) in [("lookup", false), ("require", true)] {
        b.method(STATIC, name, &[PAGE, STR], OBJ, |m| access(m, false, strict))?;
    }
    b.method(STATIC, "assign", &[OBJ, PAGE, STR], "V", |m| {
        access(m, true, false)
    })?;
    let mut classes = vec![(LOOP, b.finish(release)?)];
    if !resolver {
        classes.push((REF, reference(release)?));
    }
    Ok(classes)
}

fn context(m: &mut Method, page: u16) -> Result<()> {
    m.load(page)?;
    m.call(PAGE, "getELContext", &[], CTX)
}

fn set_variable(m: &mut Method) -> Result<()> {
    // The expression is already on the stack.
    m.get("variables", MAPPER)?;
    m.op(0x5f, 2, 2)?;
    m.get("name", STR)?;
    m.op(0x5f, 2, 2)?;
    m.call(MAPPER, "setVariable", &[STR, EXPR], EXPR)?;
    m.op(0x57, 1, 0)?;
    m.ret("V")
}

fn init(m: &mut Method) -> Result<()> {
    m.load(0)?;
    m.call(OBJ, "<init>", &[], "V")?;
    m.load(0)?;
    m.load(2)?;
    m.put("name", STR)?;
    context(m, 1)?;
    m.store(5, CTX)?;
    m.load(0)?;
    m.load(5)?;
    m.call(CTX, "getVariableMapper", &[], MAPPER)?;
    m.put("variables", MAPPER)?;
    m.load(0)?;
    m.get("variables", MAPPER)?;
    m.load(2)?;
    m.call(MAPPER, "resolveVariable", &[STR], EXPR)?;
    m.put("previous", EXPR)?;
    m.load(0)?;
    m.load(3)?;
    m.put("source", EXPR)?;
    m.load(3)?;
    m.load(5)?;
    m.call(EXPR, "getValue", &[CTX], OBJ)?;
    m.store(6, OBJ)?;
    m.load(4)?;
    let tokens = m.branch(NONNULL)?;
    m.literal(",")?;
    m.store(4, STR)?;
    let ready = m.branch(GOTO)?;
    m.join(&[tokens])?;
    m.load(6)?;
    let absent = m.branch(NULL)?;
    m.load(6)?;
    m.call(OBJ, "toString", &[], STR)?;
    m.store(6, OBJ)?;
    m.join(&[ready, absent])?;
    // Lists and arrays bind by index. Other sources need one shared iterator.
    m.load(6)?;
    let empty = m.branch(NULL)?;
    m.load(6)?;
    m.call(OBJ, "getClass", &[], CLASS)?;
    m.call(CLASS, "isArray", &[], "Z")?;
    let array = m.branch(TRUE)?;
    m.load(6)?;
    m.instance(LIST)?;
    let list = m.branch(TRUE)?;
    m.join(&[empty])?;
    m.load(0)?;
    m.new_object(ITER)?;
    m.load(3)?;
    m.load(4)?;
    m.call(ITER, "<init>", &[EXPR, STR], "V")?;
    m.put("iterated", ITER)?;
    m.join(&[array, list])?;
    for ty in [STR, MAP, COLLECTION] {
        m.load(6)?;
        m.instance(ty)?;
        let next = m.branch(FALSE)?;
        m.load(0)?;
        if ty == STR {
            m.new_object(TOKENS)?;
        }
        m.load(6)?;
        m.cast(ty)?;
        if ty == STR {
            m.load(4)?;
            m.call(TOKENS, "<init>", &[STR, STR], "V")?;
        } else {
            if ty == MAP {
                m.interface(MAP, "entrySet", &[], "java/util/Set")?;
            }
            m.interface(COLLECTION, "iterator", &[], "java/util/Iterator")?;
        }
        m.put("cursor", OBJ)?;
        m.ret("V")?;
        m.join(&[next])?;
    }
    m.load(0)?;
    m.load(6)?;
    m.put("cursor", OBJ)?;
    m.ret("V")
}

fn access(m: &mut Method, write: bool, strict: bool) -> Result<()> {
    let page = u16::from(write);
    let name = page + 1;
    let ctx = name + 1;
    let variable = ctx + 1;
    context(m, page)?;
    m.store(ctx, CTX)?;
    m.load(ctx)?;
    m.call(CTX, "getVariableMapper", &[], MAPPER)?;
    m.load(name)?;
    m.call(MAPPER, "resolveVariable", &[STR], EXPR)?;
    m.store(variable, EXPR)?;
    m.load(variable)?;
    let unmapped = m.branch(NULL)?;
    m.load(variable)?;
    m.load(ctx)?;
    if write {
        m.load(0)?;
        m.call(EXPR, "setValue", &[CTX, OBJ], "V")?;
        m.ret("V")?;
    } else {
        m.call(EXPR, "getValue", &[CTX], OBJ)?;
        m.ret(OBJ)?;
    }
    m.join(&[unmapped])?;
    m.load(page)?;
    m.load(name)?;
    if !write {
        m.call(PAGE, "findAttribute", &[STR], OBJ)?;
        if strict {
            // A mapped expression may itself evaluate to null. Only an
            // unmapped name that is also absent from the scopes is unknown.
            let value = variable + 1;
            m.store(value, OBJ)?;
            m.load(value)?;
            let missing = m.branch(NULL)?;
            m.load(value)?;
            m.ret(OBJ)?;
            m.join(&[missing])?;
            let err = super::property::NOT_FOUND;
            m.new_object(err)?;
            m.literal("Unknown identifier [")?;
            m.load(name)?;
            m.call(STR, "concat", &[STR], STR)?;
            m.literal("]")?;
            m.call(STR, "concat", &[STR], STR)?;
            m.call(err, "<init>", &[STR], "V")?;
            return m.op(0xbf, 1, 0);
        }
        return m.ret(OBJ);
    }
    m.call(PAGE, "getAttributesScope", &[STR], "I")?;
    let scope = variable + 1;
    m.store(scope, "I")?;
    m.load(scope)?;
    let scoped = m.branch(TRUE)?;
    m.op(0x04, 0, 1)?; // PageContext.PAGE_SCOPE
    m.store(scope, "I")?;
    m.join(&[scoped])?;
    m.load(page)?;
    m.load(name)?;
    m.load(0)?;
    m.load(scope)?;
    m.call(PAGE, "setAttribute", &[STR, OBJ, "I"], "V")?;
    m.ret("V")
}

const ARRAYS: &str = "jakarta/el/ArrayELResolver";
const LISTS: &str = "jakarta/el/ListELResolver";
const MAPS: &str = "jakarta/el/MapELResolver";
const SCOPES: &str = "jakarta/servlet/jsp/el/ScopedAttributeELResolver";
const IMPLICIT: &str = "jakarta/servlet/jsp/el/ImplicitObjectELResolver";
const RESOLVERS: [(&str, &str); 5] = [
    ("arrays", ARRAYS),
    ("lists", LISTS),
    ("maps", MAPS),
    ("scopes", SCOPES),
    ("implicit", IMPLICIT),
];
const ARGS: [&str; 4] = [STR, STR, OBJ, EXPR];

fn reference(release: u16) -> Result<Vec<u8>> {
    let mut b = Binding::new(REF, EXPR);
    b.long_constant(PRIVATE | STATIC | FINAL, "serialVersionUID", 1)?;
    for (name, ty) in RESOLVERS {
        b.field(PRIVATE | STATIC | FINAL, name, ty);
    }
    b.method(STATIC, "<clinit>", &[], "V", |m| {
        for (name, ty) in RESOLVERS {
            m.new_object(ty)?;
            m.call(ty, "<init>", &[], "V")?;
            m.static_field(name, ty, true)?;
        }
        m.ret("V")
    })?;
    let fields = [
        ("expression", STR),
        ("root", STR),
        ("key", OBJ),
        ("mapped", EXPR),
    ];
    for (name, ty) in fields {
        b.field(PRIVATE | FINAL, name, ty);
    }
    b.method(PRIVATE, "<init>", &ARGS, "V", |m| {
        m.load(0)?;
        m.call(EXPR, "<init>", &[], "V")?;
        for (i, (name, ty)) in fields.iter().enumerate() {
            m.load(0)?;
            m.load(i as u16 + 1)?;
            m.put(name, ty)?;
        }
        m.ret("V")
    })?;
    // Resolve before installing a variable that might shadow the source.
    b.method(STATIC, "source", &[PAGE, STR, STR, OBJ], EXPR, |m| {
        m.new_object(REF)?;
        for i in 1..=3 {
            m.load(i)?;
        }
        context(m, 0)?;
        m.call(CTX, "getVariableMapper", &[], MAPPER)?;
        m.load(2)?;
        m.call(MAPPER, "resolveVariable", &[STR], EXPR)?;
        m.call(REF, "<init>", &ARGS, "V")?;
        m.ret(EXPR)
    })?;
    b.method(STATIC, "indexed", &[EXPR, "I"], EXPR, |m| {
        m.new_object(REF)?;
        m.load(0)?;
        m.call(EXPR, "getExpressionString", &[], STR)?;
        m.op(0x01, 0, 1)?;
        m.load(1)?;
        m.static_call("java/lang/Integer", "valueOf", &["I"], "java/lang/Integer")?;
        m.load(0)?;
        m.call(REF, "<init>", &ARGS, "V")?;
        m.ret(EXPR)
    })?;
    b.method(0, "property", &[CTX], OBJ, |m| {
        m.get("key", OBJ)?;
        m.instance(REF)?;
        let literal = m.branch(FALSE)?;
        m.get("key", OBJ)?;
        m.cast(REF)?;
        m.load(1)?;
        m.call(REF, "getValue", &[CTX], OBJ)?;
        m.ret(OBJ)?;
        m.join(&[literal])?;
        m.get("key", OBJ)?;
        m.ret(OBJ)
    })?;
    b.method(0, "base", &[CTX], OBJ, |m| {
        m.get("mapped", EXPR)?;
        let implicit = m.branch(NULL)?;
        m.get("mapped", EXPR)?;
        m.load(1)?;
        m.call(EXPR, "getValue", &[CTX], OBJ)?;
        m.ret(OBJ)?;
        m.join(&[implicit])?;
        m.static_field("implicit", IMPLICIT, false)?;
        m.load(1)?;
        m.op(0x01, 0, 1)?;
        m.get("root", STR)?;
        m.call(IMPLICIT, "getValue", &[CTX, OBJ, OBJ], OBJ)?;
        m.ret(OBJ)
    })?;
    for (name, result) in [
        ("getValue", OBJ),
        ("setValue", "V"),
        ("isReadOnly", "Z"),
        ("getType", CLASS),
    ] {
        let args: &[&str] = if result == "V" { &[CTX, OBJ] } else { &[CTX] };
        b.method(PUBLIC, name, args, result, |m| {
            resolve(m, name, result, args)
        })?;
    }
    b.method(PUBLIC, "getExpectedType", &[], CLASS, |m| {
        m.class(OBJ)?;
        m.ret(CLASS)
    })?;
    b.method(PUBLIC, "getExpressionString", &[], STR, |m| {
        m.get("expression", STR)?;
        m.ret(STR)
    })?;
    b.method(PUBLIC, "isLiteralText", &[], "Z", |m| {
        m.op(0x03, 0, 1)?;
        m.ret("Z")
    })?;
    b.method(PUBLIC, "hashCode", &[], "I", |m| {
        m.get("expression", STR)?;
        m.call(STR, "hashCode", &[], "I")?;
        m.ret("I")
    })?;
    b.method(PUBLIC, "equals", &[OBJ], "Z", |m| {
        m.load(1)?;
        m.instance(REF)?;
        let mut fail = vec![m.branch(FALSE)?];
        for (name, ty) in [("expression", STR), ("key", OBJ), ("mapped", EXPR)] {
            m.get(name, ty)?;
            m.load(1)?;
            m.cast(REF)?;
            m.read(name, ty)?;
            m.static_call("java/util/Objects", "equals", &[OBJ, OBJ], "Z")?;
            fail.push(m.branch(FALSE)?);
        }
        m.op(0x04, 0, 1)?;
        m.ret("Z")?;
        m.join(&fail)?;
        m.op(0x03, 0, 1)?;
        m.ret("Z")
    })?;
    b.finish(release)
}

fn resolve(m: &mut Method, name: &str, result: &str, args: &[&str]) -> Result<()> {
    let write = result == "V";
    let base = args.len() as u16 + 1;
    m.get("key", OBJ)?;
    let keyed = m.branch(NONNULL)?;
    m.get("mapped", EXPR)?;
    let scoped = m.branch(NULL)?;
    m.get("mapped", EXPR)?;
    m.load(1)?;
    if write {
        m.load(2)?;
    }
    m.call(EXPR, name, args, result)?;
    m.ret(result)?;
    m.join(&[scoped])?;
    let resolver_args: &[&str] = if write {
        &[CTX, OBJ, OBJ, OBJ]
    } else {
        &[CTX, OBJ, OBJ]
    };
    m.static_field("scopes", SCOPES, false)?;
    m.load(1)?;
    m.op(0x01, 0, 1)?;
    m.get("root", STR)?;
    if write {
        m.load(2)?;
    }
    m.call(SCOPES, name, resolver_args, result)?;
    if name == "getValue" {
        // The fixed-reference path bypasses the composite resolver. Run
        // its last step only for a missing, unmapped top-level name.
        m.store(base, OBJ)?;
        m.load(base)?;
        let missing = m.branch(NULL)?;
        m.load(base)?;
        m.ret(OBJ)?;
        m.join(&[missing])?;
        const LAST: &str = "jakarta/servlet/jsp/el/NotFoundELResolver";
        m.new_object(LAST)?;
        m.call(LAST, "<init>", &[], "V")?;
        m.load(1)?;
        m.op(0x01, 0, 1)?;
        m.get("root", STR)?;
        m.call(LAST, name, resolver_args, result)?;
        m.end_scope(base as usize);
    }
    m.ret(result)?;
    m.join(&[keyed])?;
    m.load(0)?;
    m.load(1)?;
    m.call(REF, "base", &[CTX], OBJ)?;
    m.store(base, OBJ)?;
    m.load(1)?;
    m.op(0x03, 0, 1)?;
    m.call(CTX, "setPropertyResolved", &["Z"], "V")?;
    m.load(base)?;
    let present = m.branch(NONNULL)?;
    if !write {
        m.op(if result == "Z" { 0x04 } else { 0x01 }, 0, 1)?;
    }
    m.ret(result)?;
    m.join(&[present])?;
    for (field, ty) in [("maps", MAPS), ("lists", LISTS), ("arrays", ARRAYS)] {
        let next = match ty {
            MAPS => {
                m.get("root", STR)?;
                Some(m.branch(NULL)?)
            }
            LISTS => {
                m.load(base)?;
                m.instance(LIST)?;
                Some(m.branch(FALSE)?)
            }
            _ => None,
        };
        m.static_field(field, ty, false)?;
        m.load(1)?;
        m.load(base)?;
        if ty == MAPS {
            m.load(0)?;
            m.load(1)?;
            m.call(REF, "property", &[CTX], OBJ)?;
        } else {
            m.get("key", OBJ)?;
        }
        if write {
            m.load(2)?;
        }
        m.call(ty, name, resolver_args, result)?;
        m.ret(result)?;
        if let Some(next) = next {
            m.join(&[next])?;
        }
    }
    Ok(())
}

#[test]
fn deferred_bindings_verify_with_and_without_resolver() -> Result<()> {
    for (resolver, provider) in [(false, false), (true, false), (true, true)] {
        super::super::binding::verify_bindings(&generate(17, resolver, provider)?)?;
    }
    Ok(())
}
