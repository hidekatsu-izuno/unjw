use super::*;
const HANDLER: &str = "linkHandler";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, ELEMENT | ATTR | text::DOC),
                )?
                .0,
            )
        };
    }
    macro_rules! init{($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
        let id=l.allocate(class,$t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),id,id)?.context("HTML command")?;
        c.extend([l.new_object(id),LocalTee($i),$($v,)*Call(ctor)]);
    }}}
    macro_rules! put {
        ($owner:expr,$target:expr,$k:expr,$d:expr,$v:expr) => {{
            let id = l.classes.load($owner)?;
            c.extend([
                LocalGet($target),
                cast(id),
                $v,
                store(id, slot(l, class, m, $owner, $k, $d)?),
            ]);
        }};
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    match (n, k) {
        (KIT, "install" | "deinstall") => {
            let install = k == "install";
            locals.push(PAYLOAD);
            field(
                class,
                read_slot(l, class, m, KIT, HANDLER, action::LINK_TYPE)?,
                0,
                &mut c,
            );
            c.extend([LocalTee(2), RefIsNull, If(E)]);
            init!(action::LINK, "()V", 2);
            put!(KIT, 0, HANDLER, action::LINK_TYPE, LocalGet(2));
            c.push(End);
            for listener in ["MouseListener", "MouseMotionListener"] {
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    call!(
                        COMPONENT,
                        &format!("{}{listener}", if install { "add" } else { "remove" }),
                        &format!("(Ljava/awt/event/{listener};)V")
                    ),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(
                        class,
                        &method(editor_kit::STYLED, k, editor_kit::INSTALL),
                        false,
                    )?
                    .0,
                ),
            ]);
            put!(
                KIT,
                0,
                "theEditor",
                "Ljavax/swing/JEditorPane;",
                if install {
                    LocalGet(1)
                } else {
                    RefNull(NULL_REF)
                }
            );
            if !install {
                put!(
                    KIT,
                    0,
                    "accessibleContext",
                    "Ljavax/accessibility/AccessibleContext;",
                    RefNull(NULL_REF)
                );
            }
        }
        (KIT, "getActions") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let arr = l.classes.load(commands::ARRAY)?;
            let count = action::DEFAULTS.len();
            c.extend([I32Const(count as i32 + 5), l.new_array(arr), LocalSet(1)]);
            let action_id = l.allocate(class, action::INSERT)?;
            let ctor = l
                .construct(
                    class,
                    &method(action::INSERT, "<init>", action::ALT),
                    action_id,
                    action_id,
                )?
                .context("default insertion")?;
            for (i, &(key, markup, parent, tag, alt)) in action::DEFAULTS.iter().enumerate() {
                c.extend([
                    l.new_object(action_id),
                    LocalTee(2),
                    lit!(key),
                    lit!(markup),
                ]);
                for key in [parent, tag, if alt.is_empty() { "" } else { "BODY" }, alt] {
                    if key.is_empty() {
                        c.push(RefNull(NULL_REF));
                    } else {
                        global(l, class, m, h::TAG, key, h::TAG_TYPE, &mut c)?;
                    }
                }
                c.push(Call(ctor));
                if parent.is_empty() {
                    put!(action::INSERT, 2, "adjustSelection", "Z", I32Const(0));
                }
                c.extend([
                    LocalGet(1),
                    cast(arr),
                    I32Const(i as i32),
                    LocalGet(2),
                    ArraySet(arr),
                ]);
            }
            for (i, (ty, key)) in [
                (action::NAV, "next-link-action"),
                (action::NAV, "previous-link-action"),
                (action::ACTIVATE, "activate-link-action"),
                (action::BEGIN, "caret-begin"),
                (action::BEGIN, "selection-begin"),
            ]
            .into_iter()
            .enumerate()
            {
                init!(ty, commands::INIT, 2, lit!(key));
                c.extend([
                    LocalGet(1),
                    cast(arr),
                    I32Const((count + i) as i32),
                    LocalGet(2),
                    ArraySet(arr),
                ]);
            }
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(editor_kit::STYLED, k, editor_kit::ACTIONS),
                        false,
                    )?
                    .0,
                ),
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(commands::TEXT_ACTION, "augmentList", commands::AUGMENT),
                    false,
                )?),
            ]);
        }
        (_, "<init>") => {
            let ty = l.classes.load(commands::TEXT_ACTION)?;
            let ctor = l
                .construct(
                    class,
                    &method(commands::TEXT_ACTION, k, commands::INIT),
                    ty,
                    class,
                )?
                .context("HTML text command")?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(ctor),
                LocalGet(0),
                cast(class),
                LocalGet(1),
                lit!(if n == action::BEGIN {
                    "selection-begin"
                } else {
                    "previous-link-action"
                }),
                call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                store(class, slot(l, class, m, n, "back", "Z")?),
            ]);
        }
        (_, "actionPerformed") => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I, I, I]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(commands::TEXT_ACTION, "getTextComponent", commands::TARGET),
                LocalTee(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(2),
                call!(TEXT_COMPONENT, "getDocument", text::GET_DOC),
                LocalSet(3),
            ]);
            if n == action::BEGIN {
                c.extend([
                    LocalGet(3),
                    call!(text::DOC, "getDefaultRootElement", GET_ROOT),
                    LocalSet(4),
                    Block(E),
                    Loop(E),
                    LocalGet(7),
                    LocalGet(4),
                    call!(ELEMENT, "getElementCount", "()I"),
                    I32GeS,
                    BrIf(1),
                    LocalGet(4),
                    LocalGet(7),
                    call!(ELEMENT, "getElement", GET_LINE),
                    LocalTee(5),
                    call!(ELEMENT, "getName", "()Ljava/lang/String;"),
                    lit!("body"),
                    call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                    If(E),
                    LocalGet(5),
                    call!(ELEMENT, "getStartOffset", "()I"),
                    LocalSet(8),
                    Br(2),
                    End,
                    LocalGet(7),
                    I32Const(1),
                    I32Add,
                    LocalSet(7),
                    Br(0),
                    End,
                    End,
                ]);
                field(class, read_slot(l, class, m, n, "back", "Z")?, 0, &mut c);
                c.extend([
                    If(E),
                    LocalGet(2),
                    LocalGet(8),
                    call!(TEXT_COMPONENT, "moveCaretPosition", "(I)V"),
                    Else,
                    LocalGet(2),
                    LocalGet(8),
                    call!(TEXT_COMPONENT, "setCaretPosition", "(I)V"),
                    End,
                ]);
            } else {
                c.extend([
                    LocalGet(2),
                    call!(TEXT_COMPONENT, "isEditable", "()Z"),
                    If(E),
                    Return,
                    End,
                    LocalGet(2),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(PANE)?)),
                    I32Eqz,
                    If(E),
                    Return,
                    End,
                    LocalGet(3),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(DOC)?)),
                    I32Eqz,
                    If(E),
                    Return,
                    End,
                    LocalGet(2),
                    call!(TEXT_COMPONENT, "getCaretPosition", "()I"),
                    LocalSet(7),
                    I32Const(-1),
                    LocalSet(8),
                ]);
                init!(action::LINK, "()V", 4);
                init!(ITER, "(Ljavax/swing/text/Document;)V", 5, LocalGet(3));
                c.extend([
                    Block(E),
                    Loop(E),
                    LocalGet(5),
                    call!(ITER, "next", GET_ROOT),
                    LocalTee(6),
                    RefIsNull,
                    BrIf(1),
                    LocalGet(4),
                    LocalGet(6),
                    call!(action::LINK, "lookupHref", action::HREF),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(6),
                    call!(ELEMENT, "getStartOffset", "()I"),
                    LocalSet(9),
                ]);
                if n == action::ACTIVATE {
                    c.extend([
                        LocalGet(7),
                        LocalGet(9),
                        I32LtS,
                        BrIf(0),
                        LocalGet(7),
                        LocalGet(6),
                        call!(ELEMENT, "getEndOffset", "()I"),
                        I32GtS,
                        BrIf(0),
                        LocalGet(4),
                        LocalGet(9),
                        LocalGet(2),
                        call!(action::LINK, "activateLink", action::LINK_ACTION),
                        Return,
                        End,
                        End,
                    ]);
                } else {
                    field(class, read_slot(l, class, m, n, "back", "Z")?, 0, &mut c);
                    c.extend([
                        If(E),
                        LocalGet(9),
                        LocalGet(7),
                        I32GeS,
                        BrIf(2),
                        LocalGet(9),
                        LocalSet(8),
                        Br(1),
                        Else,
                        LocalGet(9),
                        LocalGet(7),
                        I32LeS,
                        BrIf(1),
                        LocalGet(9),
                        LocalSet(8),
                        Br(2),
                        End,
                        End,
                        End,
                        LocalGet(8),
                        I32Const(0),
                        I32GeS,
                        If(E),
                        LocalGet(2),
                        LocalGet(8),
                        call!(TEXT_COMPONENT, "setCaretPosition", "(I)V"),
                        End,
                    ]);
                }
            }
        }
        _ => bail!("unknown HTML command {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
