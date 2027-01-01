//! HTML actions operate on the guest document's elements. Editor methods
//! and insertion hooks remain virtual for application-defined actions.
use super::*;
use unjw_swing::api::{
    attributes::{ATTR, GET, PARENT, STR, STYLE, VALUE},
    editor_kit::{self, PANE},
    element_cursor::{ITER, NODE},
    html as h, html_actions as action,
    html_kit::{DOC, KIT},
    styled_actions as styled,
    text::{self, ELEMENT, GET_LINE, GET_ROOT, TEXT_COMPONENT},
    text_actions as commands,
};
mod defaults;
mod insert;
mod links;
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const STRING: &str = "java/lang/String";
const COMPONENT: &str = "java/awt/Component";
fn global<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    o: &str,
    key: &str,
    d: &str,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let id = l.classes.load(o)?;
    let idx = l
        .field(
            class,
            m,
            &FieldRef {
                class: o.into(),
                name: key.into(),
                descriptor: d.into(),
            },
            true,
            false,
        )?
        .index;
    c.extend([Call(l.initialize(id)), GlobalGet(idx)]);
    Ok(())
}
fn descend<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    elem: u32,
    offset: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    c.extend([
        LocalGet(elem),
        LocalGet(elem),
        LocalGet(offset),
        Call(
            l.virtual_call(class, &method(ELEMENT, "getElementIndex", "(I)I"), true)?
                .0,
        ),
        Call(
            l.virtual_call(class, &method(ELEMENT, "getElement", GET_LINE), true)?
                .0,
        ),
        LocalSet(elem),
    ]);
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, ELEMENT | ATTR))?
                    .0,
            )
        };
    }
    match (n, k) {
        (action::INSERT, _) => return insert::bind(l, class, m, c),
        (action::LINK | TEXT_COMPONENT, _) => return links::bind(l, class, m, c),
        (KIT | action::NAV | action::ACTIVATE | action::BEGIN, _) => {
            return defaults::bind(l, class, m, c);
        }
        (action::BASE, "<init>") => {
            let base = l.classes.load(styled::BASE)?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.construct(class, &method(styled::BASE, k, commands::INIT), base, class)?
                        .context("styled action")?,
                ),
            ]);
        }
        (action::BASE, "getHTMLDocument" | "getHTMLEditorKit") => {
            locals.push(PAYLOAD);
            let (ty, owner, key, d, msg) = if k == "getHTMLDocument" {
                (
                    DOC,
                    TEXT_COMPONENT,
                    "getDocument",
                    text::GET_DOC,
                    "document must be HTMLDocument",
                )
            } else {
                (
                    KIT,
                    PANE,
                    "getEditorKit",
                    editor_kit::GET_KIT,
                    "EditorKit must be HTMLEditorKit",
                )
            };
            c.extend([
                LocalGet(1),
                call!(owner, key, d),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(ty)?)),
                If(E),
                LocalGet(2),
                Return,
                End,
            ]);
            let message = Call(l.string_literal(&msg.encode_utf16().collect::<Vec<_>>()).1);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                message,
                &mut c,
            );
        }
        (action::BASE, "getElementsAt") => {
            let array = l.classes.load(text::ELEMENT_ARRAY)?;
            locals.extend([PAYLOAD, I, PAYLOAD]);
            c.extend([
                LocalGet(1),
                call!(DOC, "getDefaultRootElement", GET_ROOT),
                LocalSet(3),
                Block(E),
                Loop(E),
                LocalGet(3),
                call!(ELEMENT, "isLeaf", "()Z"),
                BrIf(1),
            ]);
            descend(l, class, 3, 2, &mut c)?;
            c.extend([
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
                LocalGet(4),
                I32Const(1),
                I32Add,
                l.new_array(array),
                LocalSet(5),
                Block(E),
                Loop(E),
                LocalGet(5),
                cast(array),
                LocalGet(4),
                LocalGet(3),
                ArraySet(array),
                LocalGet(4),
                I32Eqz,
                BrIf(1),
                LocalGet(4),
                I32Const(1),
                I32Sub,
                LocalSet(4),
                LocalGet(3),
                call!(ELEMENT, "getParentElement", GET_ROOT),
                LocalSet(3),
                Br(0),
                End,
                End,
                LocalGet(5),
            ]);
        }
        (action::BASE, "elementCountToTag" | "findElementMatchingTag") => {
            let count = k == "elementCountToTag";
            locals.extend([PAYLOAD, if count { I } else { PAYLOAD }]);
            if count {
                c.extend([
                    I32Const(-1),
                    LocalSet(5),
                    LocalGet(1),
                    LocalGet(2),
                    call!(DOC, "getCharacterElement", GET_LINE),
                ]);
            } else {
                c.extend([LocalGet(1), call!(DOC, "getDefaultRootElement", GET_ROOT)]);
            }
            c.extend([
                LocalSet(4),
                Block(E),
                Loop(E),
                LocalGet(4),
                RefIsNull,
                BrIf(1),
                LocalGet(4),
                call!(ELEMENT, "getAttributes", PARENT),
            ]);
            global(l, class, m, STYLE, "NameAttribute", VALUE, &mut c)?;
            c.extend([call!(ATTR, "getAttribute", GET), LocalGet(3), RefEq, If(E)]);
            if count {
                c.extend([
                    LocalGet(5),
                    Return,
                    End,
                    LocalGet(4),
                    call!(ELEMENT, "getParentElement", GET_ROOT),
                    LocalSet(4),
                    LocalGet(5),
                    I32Const(1),
                    I32Add,
                    LocalSet(5),
                ]);
            } else {
                c.extend([
                    LocalGet(4),
                    LocalSet(5),
                    End,
                    LocalGet(4),
                    call!(ELEMENT, "isLeaf", "()Z"),
                    BrIf(1),
                ]);
                descend(l, class, 4, 2, &mut c)?;
            }
            c.extend([
                Br(0),
                End,
                End,
                if count { I32Const(-1) } else { LocalGet(5) },
            ]);
        }
        _ => bail!("unexpected HTML action {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
