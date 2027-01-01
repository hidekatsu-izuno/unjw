//! HTML-specific editing and input attributes. Keep tag identity and only
//! transfer attributes that can meaningfully be applied to typed characters.
use super::*;
use unjw_swing::api::{
    attributes as at, editor_kit as kit, html, html_actions as actions,
    html_kit::{DOC, GET_SS, KIT, SHEET},
    html_structure as tree, style_context, styled, text,
};
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$key:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $key, $d),
                matches!($t, at::ATTR | at::MUT | text::ELEMENT),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(vf!($t, $key, $d))
        };
    }
    macro_rules! key {
        ($t:expr,$name:expr,$ty:expr) => {{
            let owner = l.classes.load($t)?;
            let index = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $t.into(),
                        name: $name.into(),
                        descriptor: $ty.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(owner)), GlobalGet(index)]);
        }};
    }
    macro_rules! name {
        () => {
            key!(at::STYLE, "NameAttribute", at::VALUE)
        };
    }
    macro_rules! tag {
        ($key:expr) => {
            key!(html::TAG, $key, html::TAG_TYPE)
        };
    }
    macro_rules! remove {
        () => {
            c.push(call!(at::MUT, "removeAttribute", "(Ljava/lang/Object;)V"))
        };
    }
    macro_rules! content {
        ($idx:expr) => {{
            c.push(LocalGet($idx));
            name!();
            tag!("CONTENT");
            c.push(call!(at::MUT, "addAttribute", at::ADD));
        }};
    }
    macro_rules! store_field {
        ($i:expr,$key:expr,$ty:expr,$val:expr) => {
            c.extend([
                LocalGet($i),
                cast(class),
                $val,
                store(class, slot(l, class, m, n, $key, $ty)?),
            ])
        };
    }
    match (n, k) {
        (KIT, "getInputAttributes") => {
            locals.push(PAYLOAD);
            field(
                class,
                read_slot(l, class, m, KIT, "input", kit::INPUT_SET)?,
                0,
                &mut c,
            );
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(E),
                LocalGet(0),
                call!(KIT, "getStyleSheet", GET_SS),
                RefNull(NULL_REF),
                RefNull(NULL_REF),
                call!(SHEET, "addStyle", style_context::ADD_STYLE),
                LocalSet(1),
            ]);
            store_field!(0, "input", kit::INPUT_SET, LocalGet(1));
            c.extend([End, LocalGet(1)]);
        }
        (KIT, "clone") => {
            locals.extend([PAYLOAD; 2]);
            c.extend([
                LocalGet(0),
                Call(l.special_call(class, &method(kit::STYLED, k, d), false)?.0),
                LocalSet(1),
            ]);
            store_field!(1, "input", kit::INPUT_SET, RefNull(NULL_REF));
            let id = l.allocate(class, actions::LINK)?;
            c.extend([
                l.new_object(id),
                LocalTee(2),
                Call(
                    l.construct(class, &method(actions::LINK, "<init>", "()V"), id, id)?
                        .context("HTML link controller")?,
                ),
            ]);
            store_field!(1, "linkHandler", actions::LINK_TYPE, LocalGet(2));
            c.push(LocalGet(1));
        }
        (KIT, "createInputAttributes") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(2),
                LocalGet(2),
                call!(at::MUT, "removeAttributes", at::ALL),
                LocalGet(2),
                LocalGet(1),
                call!(
                    text::ELEMENT,
                    "getAttributes",
                    "()Ljavax/swing/text/AttributeSet;"
                ),
                call!(at::MUT, "addAttributes", at::ALL),
                LocalGet(2),
            ]);
            key!(at::STYLE, "ComposedTextAttribute", at::VALUE);
            remove!();
            c.push(LocalGet(2));
            name!();
            c.extend([call!(at::ATTR, "getAttribute", at::GET), LocalSet(3)]);
            for (kind, attrs) in [
                ("IMG", &["SRC", "HEIGHT", "WIDTH"][..]),
                ("BR", &[]),
                ("HR", &[]),
                ("COMMENT", &["COMMENT"][..]),
                ("INPUT", &[]),
                ("UNKNOWN", &["ENDTAG"][..]),
            ] {
                c.push(LocalGet(3));
                if kind == "UNKNOWN" {
                    c.push(RefTestNonNull(HeapType::Concrete(
                        l.classes.load(html::UNKNOWN)?,
                    )));
                } else {
                    tag!(kind);
                    c.push(RefEq);
                }
                c.push(If(E));
                for &key in attrs {
                    c.push(LocalGet(2));
                    key!(html::ATTRIBUTE, key, html::ATTRIBUTE_TYPE);
                    remove!();
                }
                if kind == "INPUT" {
                    c.push(LocalGet(2));
                    tag!("INPUT");
                    remove!();
                }
                content!(2);
                c.extend([Return, End]);
            }
        }
        // The run editor stores a flat SectionElement. Keep the HTML hierarchy
        // separate so nested blocks never pass through its paragraph casts.
        (DOC, "createRunRoot") => c.extend([
            LocalGet(0),
            Call(
                l.special_call(class, &method(styled::DOC, "createDefaultRoot", d), false)?
                    .0,
            ),
        ]),
        (DOC, "setParagraphAttributes") => {
            use unjw_swing::api::{
                element_spec::CHANGE,
                text::{BASE_DOC, CALLBACK, ELEMENT, EVENT_IMPL, EVENT_INIT, EVENT_KIND, GET_LINE},
                undo::{ADD_EDIT, COMPOUND, UNDO_CALLBACK, UNDO_EVENT, UNDO_INIT},
            };
            // end, event, attribute copy, position, paragraph, previous end,
            // mutable attributes, edit, undo event.
            locals.extend([
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
            ]);
            let event = l.allocate(class, EVENT_IMPL)?;
            let init = l
                .construct(
                    class,
                    &method(EVENT_IMPL, "<init>", EVENT_INIT),
                    event,
                    event,
                )?
                .context("HTML change event")?;
            let edit = l.allocate(class, CHANGE)?;
            let edit_init = l
                .construct(
                    class,
                    &method(
                        CHANGE,
                        "<init>",
                        "(Ljavax/swing/text/Element;Ljavax/swing/text/AttributeSet;Z)V",
                    ),
                    edit,
                    edit,
                )?
                .context("HTML attribute edit")?;
            let ue = l.allocate(class, UNDO_EVENT)?;
            let undo = l
                .construct(class, &method(UNDO_EVENT, "<init>", UNDO_INIT), ue, ue)?
                .context("HTML undo event")?;
            let kind = l.classes.load(EVENT_KIND)?;
            let idx = super::text::event_type(l, class, m, "CHANGE")?;
            let unlock = call!(BASE_DOC, "writeUnlock", "()V");
            c.extend([
                LocalGet(0),
                call!(BASE_DOC, "writeLock", "()V"),
                Block(E),
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    E,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                LocalGet(1),
                LocalGet(2),
                I32Add,
                LocalTee(5),
                LocalGet(0),
                call!(BASE_DOC, "getLength", "()I"),
                I32GtS,
                If(E),
                LocalGet(0),
                call!(BASE_DOC, "getLength", "()I"),
                LocalSet(5),
                End,
                LocalGet(0),
                LocalGet(1),
                call!(DOC, "getParagraphElement", GET_LINE),
                call!(ELEMENT, "getStartOffset", "()I"),
                LocalTee(1),
                LocalSet(8),
                LocalGet(0),
                LocalGet(5),
                call!(DOC, "getParagraphElement", GET_LINE),
                call!(ELEMENT, "getEndOffset", "()I"),
                LocalGet(1),
                I32Sub,
                LocalTee(2),
                I32Const(0),
                I32LtS,
                If(E),
                I32Const(0),
                LocalSet(2),
                End,
                Call(l.initialize(kind)),
                l.new_object(event),
                LocalTee(6),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                GlobalGet(idx),
                Call(init),
                LocalGet(3),
                call!(at::ATTR, "copyAttributes", at::PARENT),
                LocalSet(7),
                I32Const(i32::MAX),
                LocalSet(10),
                Block(E),
                Loop(E),
                LocalGet(8),
                LocalGet(5),
                I32GtS,
                BrIf(1),
                LocalGet(0),
                LocalGet(8),
                call!(DOC, "getParagraphElement", GET_LINE),
                LocalTee(9),
                call!(ELEMENT, "getEndOffset", "()I"),
                LocalTee(8),
                LocalGet(10),
                I32Eq,
                If(E),
                LocalGet(8),
                I32Const(1),
                I32Add,
                LocalSet(8),
                End,
                LocalGet(8),
                LocalSet(10),
                LocalGet(9),
                call!(ELEMENT, "getAttributes", at::PARENT),
                LocalSet(11),
                l.new_object(edit),
                LocalTee(12),
                LocalGet(9),
                LocalGet(7),
                LocalGet(4),
                Call(edit_init),
                LocalGet(6),
                LocalGet(12),
                call!(COMPOUND, "addEdit", ADD_EDIT),
                Drop,
                LocalGet(4),
                If(E),
                LocalGet(11),
                LocalGet(11),
                call!(at::MUT, "removeAttributes", at::ALL),
                End,
                LocalGet(11),
                LocalGet(3),
                call!(at::MUT, "addAttributes", at::ALL),
                Br(0),
                End,
                End,
                LocalGet(6),
                call!(COMPOUND, "end", "()V"),
                LocalGet(0),
                LocalGet(6),
                call!(BASE_DOC, "fireChangedUpdate", CALLBACK),
                l.new_object(ue),
                LocalTee(13),
                LocalGet(0),
                LocalGet(6),
                Call(undo),
                LocalGet(0),
                LocalGet(13),
                call!(BASE_DOC, "fireUndoableEditUpdate", UNDO_CALLBACK),
                Br(2),
                End,
                Unreachable,
                End,
                LocalGet(0),
                unlock.clone(),
                Throw(exceptions::TAG),
                End,
                LocalGet(0),
                unlock,
            ]);
        }
        (DOC, "createDefaultRoot") => {
            c.extend([
                LocalGet(0),
                RefNull(NULL_REF),
                I32Const(0),
                I32Const(0),
                RefFunc(vf!("java/util/ArrayList", "get", "(I)Ljava/lang/Object;")),
                RefFunc(vf!("java/lang/Integer", "intValue", "()I")),
                RefFunc(vf!(html::TAG, "toString", "()Ljava/lang/String;")),
                RefFunc(vf!("java/lang/String", "toCharArray", "()[C")),
                RefFunc(vf!(DOC, "createHtmlElement", tree::CREATE)),
                RefFunc(vf!(DOC, "applyInline", tree::INLINE)),
                Call(l.import(Import::SwingHtmlTree)),
            ]);
        }
        (DOC, "createLeafElement" | "createBranchElement") => {
            let (ty, init, tmp) = if k == "createLeafElement" {
                (tree::RUN, tree::INIT_RUN, 5)
            } else {
                (tree::BLOCK, tree::INIT_BLOCK, 3)
            };
            let id = l.allocate(class, ty)?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(id), LocalTee(tmp)]);
            c.extend((0..tmp).map(LocalGet));
            c.extend([
                Call(
                    l.construct(class, &method(ty, "<init>", init), id, id)?
                        .context("HTML element factory")?,
                ),
                LocalGet(tmp),
            ]);
        }
        (DOC, "insertUpdate") => {
            let id = l.allocate(class, at::SIMPLE)?;
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(E),
                l.new_object(id),
                LocalTee(2),
                Call(
                    l.construct(class, &method(at::SIMPLE, "<init>", "()V"), id, id)?
                        .context("HTML content")?,
                ),
            ]);
            content!(2);
            c.extend([Else, LocalGet(2)]);
            key!(at::STYLE, "ComposedTextAttribute", at::VALUE);
            c.extend([call!(at::ATTR, "isDefined", "(Ljava/lang/Object;)Z"), If(E)]);
            content!(2);
            c.extend([End, End, LocalGet(2)]);
            let cr = l.string_literal(&"CR".encode_utf16().collect::<Vec<_>>()).1;
            c.extend([
                Call(cr),
                call!(at::ATTR, "isDefined", "(Ljava/lang/Object;)Z"),
                If(E),
                LocalGet(2),
                Call(cr),
            ]);
            remove!();
            c.extend([
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                Call(l.special_call(class, &method(styled::DOC, k, d), false)?.0),
            ]);
        }
        (DOC, _) => {
            let params = l.signature(d)?.params.len() as u32;
            c.extend((0..=params).map(LocalGet));
            c.push(Call(
                l.special_call(class, &method(styled::DOC, k, d), false)?.0,
            ));
        }
        _ => bail!("unknown HTML hook {n}.{k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
