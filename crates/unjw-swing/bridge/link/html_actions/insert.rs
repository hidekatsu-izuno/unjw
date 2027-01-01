use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, ELEMENT | ATTR))?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(
                class,
                read_slot(l, class, m, action::INSERT, $k, $d)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, action::INSERT, $k, $d)?),
            ])
        };
    }
    match k {
        "<init>" => {
            let base = l.classes.load(action::BASE)?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.construct(class, &method(action::BASE, k, commands::INIT), base, class)?
                        .context("HTML action")?,
                ),
            ]);
            put!("html", STR, LocalGet(2));
            let alt = m.descriptor == action::ALT;
            for (i, name) in action::TAG_FIELDS.iter().enumerate() {
                if i < 2 || alt {
                    put!(name, h::TAG_TYPE, LocalGet(i as u32 + 3));
                }
            }
            put!("adjustSelection", "Z", I32Const(1));
        }
        "insertHTML" => {
            locals.push(PAYLOAD);
            c.extend([
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    E,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                LocalGet(0),
                LocalGet(1),
                call!(action::BASE, "getHTMLEditorKit", action::GET_KIT),
            ]);
            c.extend((2..=7).map(LocalGet));
            c.extend([
                call!(KIT, k, action::KIT_INSERT),
                Return,
                End,
                Unreachable,
                End,
                LocalTee(8),
                RefTestNonNull(HeapType::Concrete(l.classes.load(text::BAD)?)),
                LocalGet(8),
                RefTestNonNull(HeapType::Concrete(l.classes.load("java/io/IOException")?)),
                I32Or,
                I32Eqz,
                If(E),
                LocalGet(8),
                Throw(exceptions::TAG),
                End,
                Call(
                    l.string_literal(&"Unable to insert: ".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                LocalGet(8),
                call!("java/lang/Object", "toString", "()Ljava/lang/String;"),
                call!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                LocalSet(8),
            ]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::RuntimeException),
                LocalGet(8),
                &mut c,
            );
        }
        "insertAtBoundary" => {
            c.extend((0..=7).map(LocalGet));
            c.push(call!(action::INSERT, "insertAtBoundry", action::BOUNDARY));
        }
        "insertAtBoundry" => {
            // 8: common parent, 9: current element, 10/11: pops/pushes,
            // 12: position immediately preceding the insertion boundary.
            locals.extend([PAYLOAD, PAYLOAD, I, I, I]);
            c.extend([
                LocalGet(3),
                I32Const(0),
                I32GtS,
                LocalGet(4),
                RefIsNull,
                I32Or,
                If(E),
                LocalGet(2),
                call!(DOC, "getDefaultRootElement", GET_ROOT),
                LocalSet(9),
                Block(E),
                Loop(E),
                LocalGet(9),
                RefIsNull,
                BrIf(1),
                LocalGet(9),
                call!(ELEMENT, "getStartOffset", "()I"),
                LocalGet(3),
                I32Eq,
                BrIf(1),
                LocalGet(9),
                call!(ELEMENT, "isLeaf", "()Z"),
                BrIf(1),
            ]);
            descend(l, class, 9, 3, &mut c)?;
            c.extend([
                Br(0),
                End,
                End,
                LocalGet(9),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(9),
                call!(ELEMENT, "getParentElement", GET_ROOT),
                LocalSet(8),
                Else,
                LocalGet(4),
                LocalSet(8),
                End,
                LocalGet(8),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(3),
                I32Const(1),
                I32Sub,
                I32Const(0),
                Call(l.call(class, &method("java/lang/Math", "max", "(II)I"), false)?),
                LocalSet(12),
            ]);
            for idx in [10, 11] {
                c.extend([
                    LocalGet(8),
                    LocalSet(9),
                    Block(E),
                    Loop(E),
                    LocalGet(9),
                    RefIsNull,
                    BrIf(1),
                ]);
                if idx == 10 {
                    c.extend([LocalGet(9), call!(ELEMENT, "isLeaf", "()Z"), BrIf(1)]);
                } else {
                    c.extend([LocalGet(9), LocalGet(4), RefEq, BrIf(1)]);
                }
                descend(l, class, 9, if idx == 10 { 12 } else { 3 }, &mut c)?;
                c.extend([
                    LocalGet(idx),
                    I32Const(1),
                    I32Add,
                    LocalSet(idx),
                    Br(0),
                    End,
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(5),
                LocalGet(10),
                I32Const(1),
                I32Sub,
                I32Const(0),
                Call(l.call(class, &method("java/lang/Math", "max", "(II)I"), false)?),
                LocalGet(11),
                LocalGet(7),
                call!(action::INSERT, "insertHTML", action::INSERT_HTML),
            ]);
        }
        "insertIntoTag" => {
            locals.extend([PAYLOAD, I]);
            c.extend([
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                call!(action::BASE, "findElementMatchingTag", action::FIND),
                LocalTee(6),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(6),
                call!(ELEMENT, "getStartOffset", "()I"),
                LocalGet(3),
                I32Eq,
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(6),
            ]);
            get!("html", STR);
            c.extend([
                LocalGet(4),
                LocalGet(5),
                call!(action::INSERT, "insertAtBoundary", action::BOUNDARY),
                I32Const(1),
                Return,
                End,
                End,
                LocalGet(3),
                I32Const(0),
                I32GtS,
                If(E),
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalGet(4),
                call!(action::BASE, "elementCountToTag", action::COUNT),
                LocalTee(7),
                I32Const(-1),
                I32Ne,
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
            ]);
            get!("html", STR);
            c.extend([
                LocalGet(7),
                I32Const(0),
                LocalGet(5),
                call!(action::INSERT, "insertHTML", action::INSERT_HTML),
                I32Const(1),
                Return,
                End,
                End,
                I32Const(0),
            ]);
        }
        "adjustSelection" => {
            locals.push(I);
            c.extend([
                LocalGet(2),
                call!(DOC, "getLength", "()I"),
                LocalTee(5),
                LocalGet(4),
                I32Eq,
                LocalGet(3),
                LocalGet(5),
                I32GeS,
                I32Or,
                If(E),
                Return,
                End,
                LocalGet(3),
                I32Const(0),
                I32GtS,
                If(E),
                LocalGet(2),
                LocalGet(3),
                I32Const(1),
                I32Sub,
                I32Const(1),
                call!(DOC, "getText", text::READ),
                I32Const(0),
                call!(STRING, "charAt", "(I)C"),
                I32Const(10),
                I32Ne,
                LocalGet(3),
                I32Add,
                LocalSet(3),
                Else,
                I32Const(1),
                LocalSet(3),
                End,
                LocalGet(1),
                LocalGet(3),
                LocalGet(3),
                call!(TEXT_COMPONENT, "select", "(II)V"),
            ]);
        }
        "actionPerformed" => {
            locals.extend([PAYLOAD, PAYLOAD, I, I, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(styled::BASE, "getEditor", styled::GET_EDITOR),
                LocalTee(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(0),
                LocalGet(2),
                call!(action::BASE, "getHTMLDocument", action::GET_DOC),
                LocalSet(3),
                LocalGet(2),
                call!(TEXT_COMPONENT, "getSelectionStart", "()I"),
                LocalSet(4),
                LocalGet(3),
                call!(DOC, "getLength", "()I"),
                LocalSet(5),
            ]);
            get!("adjustSelection", "Z");
            c.extend([
                I32Eqz,
                If(E),
                LocalGet(3),
                LocalGet(4),
                call!(DOC, "getParagraphElement", GET_LINE),
                call!(ELEMENT, "getParentElement", GET_ROOT),
                LocalTee(6),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(6),
                call!(ELEMENT, "getAttributes", PARENT),
            ]);
            global(l, class, m, STYLE, "NameAttribute", VALUE, &mut c)?;
            c.extend([call!(ATTR, "getAttribute", GET), LocalSet(6)]);
            put!("parentTag", h::TAG_TYPE, LocalGet(6));
            c.push(End);
            c.extend([LocalGet(0), LocalGet(2), LocalGet(3), LocalGet(4)]);
            get!("parentTag", h::TAG_TYPE);
            get!("addTag", h::TAG_TYPE);
            c.extend([
                call!(action::INSERT, "insertIntoTag", action::INTO),
                I32Eqz,
                If(E),
            ]);
            get!("alternateParentTag", h::TAG_TYPE);
            c.extend([
                LocalTee(6),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(6),
            ]);
            get!("alternateAddTag", h::TAG_TYPE);
            c.extend([
                call!(action::INSERT, "insertIntoTag", action::INTO),
                I32Eqz,
                If(E),
                Return,
                End,
                End,
                End,
            ]);
            get!("adjustSelection", "Z");
            c.extend([
                If(E),
                LocalGet(0),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                call!(action::INSERT, "adjustSelection", action::ADJUST),
                End,
            ]);
        }
        _ => bail!("unknown HTML insertion method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
