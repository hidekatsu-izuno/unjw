//! A second ElementIterator probes consecutive matching runs, preserving
//! the first leaf for the range's attributes and starting offset.
use super::*;
use unjw_swing::api::{
    attributes as a,
    element_cursor::ITER,
    html as h, html_iterator as hi,
    html_kit::DOC,
    text::{ELEMENT, GET_ROOT},
};
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($key:expr,$sig:expr) => {
            field(class, read_slot(l, class, m, n, $key, $sig)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$sig:expr,$val:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $val,
                store(class, slot(l, class, m, n, $key, $sig)?),
            ])
        };
    }
    macro_rules! call {
        ($owner:expr,$key:expr,$sig:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($owner, $key, $sig),
                    matches!($owner, ELEMENT | a::ATTR),
                )?
                .0,
            )
        };
    }
    macro_rules! current {
        () => {{
            get!("pos", hi::POSITION);
            c.push(call!(ITER, "current", GET_ROOT));
        }};
    }
    macro_rules! set_end {
        ($elem:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($elem),
                call!(ELEMENT, "getEndOffset", "()I"),
                store(class, slot(l, class, m, n, "endOffset", "I")?),
            ])
        };
    }
    match (n, m.name.as_str()) {
        (DOC, "getIterator") => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, hi::LEAF)?;
            let ctor = l
                .construct(class, &method(hi::LEAF, "<init>", hi::INIT), ty, ty)?
                .context("HTML leaf iterator")?;
            c.extend([
                LocalGet(1),
                call!(h::TAG, "isBlock", "()Z"),
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                l.new_object(ty),
                LocalTee(2),
                LocalGet(1),
                LocalGet(0),
                Call(ctor),
                LocalGet(2),
            ]);
        }
        (hi::ITERATOR, "<init>") => {}
        (hi::LEAF, "<init>") => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, ITER)?;
            let ctor = l
                .construct(
                    class,
                    &method(ITER, "<init>", "(Ljavax/swing/text/Document;)V"),
                    ty,
                    ty,
                )?
                .context("HTML element iterator")?;
            put!("tag", h::TAG_TYPE, LocalGet(1));
            c.extend([l.new_object(ty), LocalTee(3), LocalGet(2), Call(ctor)]);
            put!("pos", hi::POSITION, LocalGet(3));
            c.extend([LocalGet(0), call!(n, "next", "()V")]);
        }
        (_, "getTag") => get!("tag", h::TAG_TYPE),
        (_, "getEndOffset") => get!("endOffset", "I"),
        (_, "getStartOffset") => {
            locals.push(PAYLOAD);
            current!();
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(E),
                I32Const(-1),
                Return,
                End,
                LocalGet(1),
                call!(ELEMENT, "getStartOffset", "()I"),
            ]);
        }
        (_, "getAttributes") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            current!();
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                call!(ELEMENT, "getAttributes", hi::ATTRS),
                LocalTee(1),
            ]);
            get!("tag", h::TAG_TYPE);
            c.extend([
                call!(a::ATTR, "getAttribute", a::GET),
                LocalTee(2),
                RefIsNull,
                If(E),
                LocalGet(1),
                Return,
                End,
                LocalGet(2),
            ]);
        }
        (_, "isValid") => {
            current!();
            c.extend([RefIsNull, I32Eqz]);
        }
        (_, "nextLeaf") => {
            locals.push(PAYLOAD);
            c.extend([
                Loop(E),
                LocalGet(1),
                call!(ITER, "next", GET_ROOT),
                LocalTee(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(2),
                call!(ELEMENT, "isLeaf", "()Z"),
                I32Eqz,
                BrIf(0),
                End,
            ]);
        }
        (_, "next") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let style = l.classes.load(a::STYLE)?;
            let name = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: a::STYLE.into(),
                        name: "NameAttribute".into(),
                        descriptor: a::VALUE.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Loop(E), LocalGet(0)]);
            get!("pos", hi::POSITION);
            c.push(call!(n, "nextLeaf", hi::STEP));
            current!();
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(1),
                call!(ELEMENT, "getStartOffset", "()I"),
            ]);
            get!("endOffset", "I");
            c.extend([
                I32LtS,
                BrIf(0),
                LocalGet(1),
                call!(ELEMENT, "getAttributes", hi::ATTRS),
                LocalTee(2),
            ]);
            get!("tag", h::TAG_TYPE);
            c.extend([
                call!(a::ATTR, "isDefined", a::BOOL),
                I32Eqz,
                If(E),
                LocalGet(2),
                Call(l.initialize(style)),
                GlobalGet(name),
                call!(a::ATTR, "getAttribute", a::GET),
            ]);
            get!("tag", h::TAG_TYPE);
            c.extend([
                RefEq,
                I32Eqz,
                BrIf(1),
                End,
                LocalGet(0),
                call!(n, "setEndOffset", "()V"),
                End,
            ]);
        }
        (_, "setEndOffset") => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(n, "getAttributes", hi::ATTRS),
                LocalSet(1),
            ]);
            current!();
            c.push(LocalSet(2));
            set_end!(2);
            get!("pos", hi::POSITION);
            c.extend([
                call!(ITER, "clone", "()Ljava/lang/Object;"),
                LocalSet(3),
                Loop(E),
                LocalGet(0),
                LocalGet(3),
                call!(n, "nextLeaf", hi::STEP),
                LocalGet(3),
                call!(ITER, "current", GET_ROOT),
                LocalTee(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(2),
                call!(ELEMENT, "getAttributes", hi::ATTRS),
            ]);
            get!("tag", h::TAG_TYPE);
            c.extend([
                call!(a::ATTR, "getAttribute", a::GET),
                LocalTee(4),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(4),
                LocalGet(1),
                call!("java/lang/Object", "equals", a::BOOL),
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
            set_end!(2);
            c.extend([Br(0), End]);
        }
        _ => bail!("unknown HTMLDocument iterator method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
