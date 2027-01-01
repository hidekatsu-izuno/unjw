//! Mutable Synth styles used by programmatic delegates. XML-backed styles
//! retain their existing parser, painter and resource-base dispatch.
use super::*;
use api::{ASSOC, INFO};
use s::{DEFAULT as STYLE, default_style as api};
const I: ValType = ValType::I32;
const E: BlockType = BlockType::Empty;
const PATTERN: &str = "java/util/regex/Pattern";
const MAP: &str = "java/util/Map";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const OBJECT: &str = "java/lang/Object";
const CLONE: &str = "()Ljava/lang/Object;";
const INSETS: &str = "java/awt/Insets";
mod copy;
mod format;
pub(super) mod values;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if k != "createStyleAssociation" {
        nonnull(0, l, &mut c);
    }
    ops!(l, class, m, n, c);
    let fields = match n {
        INFO => &api::INFO_FIELDS[..],
        STYLE => &api::FIELDS[..],
        _ => &[],
    };
    for &(key, name, ty) in fields {
        if k == format!("set{name}") {
            put!(key, ty, LocalGet(1));
            c.push(End);
            return Ok(Body::new(locals, c));
        }
        if k == format!("get{name}") && d.starts_with("()") {
            get!(key, ty);
            c.push(End);
            return Ok(Body::new(locals, c));
        }
    }
    match (n, k) {
        (ASSOC, "<init>") => {
            locals.push(PAYLOAD);
            put!("style", s::STYLE_REF, LocalGet(2));
            put!("id", "I", LocalGet(3));
            c.extend([
                LocalGet(1),
                static_call!(
                    PATTERN,
                    "compile",
                    "(Ljava/lang/String;)Ljava/util/regex/Pattern;"
                ),
                LocalSet(4),
            ]);
            put!("pattern", api::PATTERN, LocalGet(4));
        }
        (ASSOC, "createStyleAssociation") => {
            let arg = l.signature(d)?.params.len() as u32;
            locals.push(PAYLOAD);
            let ty = l.allocate(class, ASSOC)?;
            let init = l
                .construct(class, &method(ASSOC, "<init>", api::ASSOC_CTOR), ty, ty)?
                .context("Synth style association")?;
            c.extend([
                l.new_object(ty),
                LocalTee(arg),
                LocalGet(0),
                LocalGet(1),
                if arg == 3 { LocalGet(2) } else { I32Const(0) },
                Call(init),
                LocalGet(arg),
            ]);
        }
        (ASSOC, "getStyle") => get!("style", s::STYLE_REF),
        (ASSOC, "getID") => get!("id", "I"),
        (ASSOC, "getText") => {
            get!("pattern", api::PATTERN);
            c.push(call!(PATTERN, "pattern", laf::GET_TEXT));
        }
        (ASSOC, "matches") => {
            get!("pattern", api::PATTERN);
            c.extend([
                LocalGet(1),
                call!(
                    PATTERN,
                    "matcher",
                    "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;"
                ),
                call!("java/util/regex/Matcher", "matches", "()Z"),
            ]);
        }
        (INFO, "<init>") if d == "()V" => {}
        (INFO, "<init>") if d == api::CTOR_INFO => {
            put!("state", "I", LocalGet(1));
            put!("font", api::FONT, LocalGet(2));
            put!("colors", api::COLORS_REF, LocalGet(3));
        }
        (STYLE, "<init>") if d == api::CTOR_STYLE => {
            put!("insets", api::INSETS, LocalGet(1));
            put!("opaque", "Z", LocalGet(2));
            put!("states", api::STATES, LocalGet(3));
            put!("data", api::DATA, LocalGet(4));
        }
        (INFO, "getColor") => {
            locals.extend([PAYLOAD, I]);
            let arr = l.classes.load(api::COLORS_REF)?;
            get!("colors", api::COLORS_REF);
            c.extend([
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                call!(s::COLOR, "getID", "()I"),
                LocalTee(3),
                LocalGet(2),
                cast(arr),
                ArrayLen,
                I32LtS,
                If(E),
                LocalGet(2),
                cast(arr),
                LocalGet(3),
                ArrayGet(arr),
                Return,
                End,
                End,
                RefNull(NULL_REF),
            ]);
        }
        (STYLE, "getStateInfo") => {
            // Iterate in declaration order and replace equal-scoring candidates, so
            // later declarations win. A zero mask is the fallback for every state.
            let arr = l.classes.load(api::STATES)?;
            let (states, current, best, i, mask, score, best_score) = (2, 3, 4, 5, 6, 7, 8);
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I, I, I]);
            get!("states", api::STATES);
            c.extend([
                LocalTee(states),
                RefIsNull,
                I32Eqz,
                If(E),
                Block(E),
                Loop(E),
                LocalGet(i),
                LocalGet(states),
                cast(arr),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(states),
                cast(arr),
                LocalGet(i),
                ArrayGet(arr),
                LocalTee(current),
                call!(INFO, "getComponentState", "()I"),
                LocalTee(mask),
                LocalGet(1),
                I32And,
                LocalGet(mask),
                I32Eq,
                If(E),
                LocalGet(mask),
                I32Popcnt,
                LocalTee(score),
                LocalGet(best_score),
                I32GeU,
                If(E),
                LocalGet(score),
                LocalSet(best_score),
                LocalGet(current),
                LocalSet(best),
                End,
                End,
                LocalGet(i),
                I32Const(1),
                I32Add,
                LocalSet(i),
                Br(0),
                End,
                End,
                End,
                LocalGet(best),
            ]);
        }
        (_, "clone" | "addTo" | "<init>") => return copy::bind(l, class, m, c),
        (_, "toString") => return format::bind(l, class, m, c),
        _ => return values::bind(l, class, m, c, locals),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
