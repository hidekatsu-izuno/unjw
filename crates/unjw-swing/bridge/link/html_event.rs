//! Frame events preserve the full HyperlinkEvent payload, including the
//! optional description, source element and input event.
use super::*;
use unjw_swing::api::{
    attributes as attr,
    element_cursor::ITER,
    events::HYPER,
    html,
    html_event::*,
    text::{self, ELEMENT, GET_ROOT},
    undo,
};
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let n = m.class.as_str();
    let d = m.descriptor.as_str();
    nonnull(0, l, &mut c);
    macro_rules! put {
        ($key:expr,$ty:expr,$id:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($id),
                store(class, slot(l, class, m, n, $key, $ty)?),
            ])
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $key, $ty)?, 0, &mut c)
        };
    }
    match m.name.as_str() {
        "<init>" => {
            let (parent, sig) = if n == FRAME {
                (HYPER, HYPER_INIT)
            } else {
                (FRAME, FRAME_INIT)
            };
            let ty = l.classes.load(parent)?;
            let init = l
                .construct(class, &method(parent, "<init>", sig), ty, class)?
                .context("frame event parent")?;
            let count = l.signature(d)?.params.len() as u32;
            c.extend((0..=3).map(LocalGet));
            if n == FRAME {
                c.push(if count == 4 || d == FRAME_INIT {
                    RefNull(NULL_REF)
                } else {
                    LocalGet(4)
                });
                c.push(if d == FRAME_INIT {
                    LocalGet(4)
                } else if count >= 6 {
                    LocalGet(5)
                } else {
                    RefNull(NULL_REF)
                });
                c.push(if count == 7 {
                    LocalGet(6)
                } else {
                    RefNull(NULL_REF)
                });
                c.push(Call(init));
                put!("targetFrame", STRING, count);
            } else {
                c.extend([LocalGet(4), LocalGet(5), Call(init)]);
                put!("method", METHOD, 6);
                put!("data", STRING, 7);
            }
        }
        "getTarget" => get!("targetFrame", STRING),
        "getMethod" => get!("method", METHOD),
        "getData" => get!("data", STRING),
        "processHTMLFrameHyperlinkEvent" => {
            // 2 target, 3 element, 4 URL, 5 iterator, 6 attributes, 7 change, 8 undo.
            locals.extend([PAYLOAD; 7]);
            macro_rules! call {
                ($t:expr,$key:expr,$d:expr) => {
                    Call(
                        l.virtual_call(
                            class,
                            &method($t, $key, $d),
                            matches!($t, attr::MUT | attr::ATTR | ELEMENT),
                        )?
                        .0,
                    )
                };
            }
            macro_rules! constant {
                ($t:expr,$key:expr,$d:expr) => {{
                    let ty = l.classes.load($t)?;
                    let idx = l
                        .field(
                            class,
                            m,
                            &FieldRef {
                                class: $t.into(),
                                name: $key.into(),
                                descriptor: $d.into(),
                            },
                            true,
                            false,
                        )?
                        .index;
                    c.extend([Call(l.initialize(ty)), GlobalGet(idx)]);
                }};
            }
            macro_rules! target {
                ($s:expr) => {
                    c.extend([
                        LocalGet(2),
                        Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1),
                        call!("java/lang/String", "equals", attr::BOOL),
                    ])
                };
            }
            macro_rules! attrs {
                () => {
                    c.extend([
                        LocalGet(3),
                        call!(
                            ELEMENT,
                            "getAttributes",
                            "()Ljavax/swing/text/AttributeSet;"
                        ),
                        LocalSet(6),
                    ])
                };
            }
            let it = l.allocate(class, ITER)?;
            let init = l
                .construct(
                    class,
                    &method(ITER, "<init>", "(Ljavax/swing/text/Document;)V"),
                    it,
                    it,
                )?
                .context("frame search")?;
            c.extend([
                LocalGet(1),
                call!(FRAME, "getTarget", "()Ljava/lang/String;"),
                LocalSet(2),
                LocalGet(1),
                call!(HYPER, "getSourceElement", GET_ROOT),
                LocalSet(3),
                LocalGet(1),
                call!(HYPER, "getURL", "()Ljava/net/URL;"),
                call!("java/net/URL", "toString", "()Ljava/lang/String;"),
                LocalSet(4),
            ]);
            // Replace the frameset in its parent at the same document range.
            // This preserves the offsets of sibling frames and the parent.
            use unjw_swing::api::{
                html_kit::DOC,
                html_structure::{BLOCK, CREATE},
            };
            let block = l.classes.load(BLOCK)?;
            let tag = html::keys(true)
                .position(|n| n == "FRAME")
                .context("FRAME tag")?;
            target!("_parent");
            c.extend([
                If(E),
                LocalGet(3),
                call!(ELEMENT, "getParentElement", GET_ROOT),
                LocalTee(3),
                call!(ELEMENT, "getParentElement", GET_ROOT),
                LocalTee(5),
                RefTestNonNull(HeapType::Concrete(block)),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(0),
                LocalGet(5),
                RefNull(NULL_REF),
                I32Const(tag as i32),
                LocalGet(3),
                call!(ELEMENT, "getStartOffset", "()I"),
                LocalGet(3),
                call!(ELEMENT, "getEndOffset", "()I"),
                LocalGet(5),
                LocalGet(3),
                call!(ELEMENT, "getStartOffset", "()I"),
                call!(ELEMENT, "getElementIndex", "(I)I"),
                I32Const(0),
                I32Const(0),
                call!(DOC, "createHtmlElement", CREATE),
                LocalSet(3),
                Else,
            ]);
            target!("_self");
            c.extend([
                I32Eqz,
                If(E),
                l.new_object(it),
                LocalTee(5),
                LocalGet(0),
                Call(init),
                Loop(E),
                LocalGet(5),
                call!(ITER, "next", GET_ROOT),
                LocalTee(3),
                RefIsNull,
                If(E),
                Return,
                End,
            ]);
            attrs!();
            c.push(LocalGet(6));
            constant!(attr::STYLE, "NameAttribute", attr::VALUE);
            c.push(call!(attr::ATTR, "getAttribute", attr::GET));
            constant!(html::TAG, "FRAME", html::TAG_TYPE);
            c.extend([RefEq, I32Eqz, BrIf(0), LocalGet(2), LocalGet(6)]);
            constant!(html::ATTRIBUTE, "NAME", html::ATTRIBUTE_TYPE);
            c.extend([
                call!(attr::ATTR, "getAttribute", attr::GET),
                call!("java/lang/String", "equals", attr::BOOL),
                I32Eqz,
                BrIf(0),
                End,
                End,
                End,
            ]);
            // AbstractElement only permits mutation by the current writer.
            c.extend([
                LocalGet(0),
                call!(text::BASE_DOC, "writeLock", "()V"),
                Block(E),
            ]);
            exceptions::open_catch(&mut c);
            attrs!();
            c.push(LocalGet(6));
            constant!(html::ATTRIBUTE, "SRC", html::ATTRIBUTE_TYPE);
            c.extend([
                call!(attr::MUT, "removeAttribute", "(Ljava/lang/Object;)V"),
                LocalGet(6),
            ]);
            constant!(html::ATTRIBUTE, "SRC", html::ATTRIBUTE_TYPE);
            c.extend([LocalGet(4), call!(attr::MUT, "addAttribute", attr::ADD)]);
            let kind = l.classes.load(text::EVENT_KIND)?;
            let idx = super::text::event_type(l, class, m, "CHANGE")?;
            let event = l.allocate(class, text::EVENT_IMPL)?;
            let init = l
                .construct(
                    class,
                    &method(text::EVENT_IMPL, "<init>", text::EVENT_INIT),
                    event,
                    event,
                )?
                .context("frame change")?;
            let ue = l.allocate(class, undo::UNDO_EVENT)?;
            let notify = l
                .construct(
                    class,
                    &method(undo::UNDO_EVENT, "<init>", undo::UNDO_INIT),
                    ue,
                    ue,
                )?
                .context("frame change notification")?;
            c.extend([
                Call(l.initialize(kind)),
                l.new_object(event),
                LocalTee(7),
                LocalGet(0),
                LocalGet(3),
                call!(ELEMENT, "getStartOffset", "()I"),
                I32Const(1),
                GlobalGet(idx),
                Call(init),
                LocalGet(7),
                call!(unjw_swing::api::undo::COMPOUND, "end", "()V"),
                LocalGet(0),
                LocalGet(7),
                call!(text::BASE_DOC, "fireChangedUpdate", text::CALLBACK),
                l.new_object(ue),
                LocalTee(8),
                LocalGet(0),
                LocalGet(7),
                Call(notify),
                LocalGet(0),
                LocalGet(8),
                call!(
                    text::BASE_DOC,
                    "fireUndoableEditUpdate",
                    undo::UNDO_CALLBACK
                ),
                Br(2),
            ]);
            exceptions::close_catch(&mut c);
            let unlock = call!(text::BASE_DOC, "writeUnlock", "()V");
            c.extend([
                LocalGet(0),
                unlock.clone(),
                Throw(exceptions::TAG),
                End,
                LocalGet(0),
                unlock,
            ]);
        }
        _ => bail!("unknown HTML event {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
