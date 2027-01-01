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
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! sp {
        () => {
            field(
                class,
                read_slot(l, class, m, UI, "spinner", s::SPINNER_TYPE)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! standard {
        () => {
            RefTestNonNull(HeapType::Concrete(l.classes.load(s::DEFAULT_EDITOR)?))
        };
    }
    let res = l.classes.load(RESOURCE)?;
    match k {
        "createEditor" | "replaceEditor" => {
            let create = k == "createEditor";
            let idx = if create { 1 } else { 2 };
            if create {
                locals.push(PAYLOAD);
                sp!();
                c.extend([call!(SP, "getEditor", s::READ_EDITOR), LocalSet(1)]);
            } else {
                sp!();
                c.extend([LocalGet(1), call!(CON, "remove", u::NAME_ARG)]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(idx),
                I32Const(1),
                call!(UI, "updateEditor", EDITOR),
                LocalGet(idx),
                I32Const(1),
                call!(JC, "setInheritsPopupMenu", "(Z)V"),
            ]);
            if create {
                c.extend([
                    LocalGet(1),
                    standard!(),
                    If(E),
                    LocalGet(1),
                    call!(s::DEFAULT_EDITOR, "getTextField", s::GET_INPUT),
                    lit(l, "Spinner.editorAlignment"),
                    stat!(MANAGER, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    RefIsNull,
                    If(BlockType::Result(I)),
                    I32Const(11),
                    Else,
                    lit(l, "Spinner.editorAlignment"),
                    stat!(MANAGER, "getInt", "(Ljava/lang/Object;)I"),
                    End,
                    call!("javax/swing/JTextField", "setHorizontalAlignment", "(I)V"),
                    End,
                    LocalGet(1),
                ]);
            } else {
                sp!();
                c.extend([LocalGet(2), lit(l, "Editor"), call!(CON, "add", u::ADD)]);
            }
        }
        "editorFocus" => {
            locals.extend([PAYLOAD; 3]);
            c.extend([
                LocalGet(1),
                standard!(),
                If(E),
                LocalGet(1),
                call!(s::DEFAULT_EDITOR, "getTextField", s::GET_INPUT),
                LocalSet(3),
                LocalGet(2),
                If(E),
                LocalGet(3),
                call!(AWT, "getFont", "()Ljava/awt/Font;"),
            ]);
            l.type_test(res, &mut c);
            c.push(If(E));
            sp!();
            let font = "javax/swing/plaf/FontUIResource";
            let id = l.allocate(class, font)?;
            let init = l
                .construct(class, &method(font, "<init>", "(Ljava/awt/Font;)V"), id, id)?
                .context("spinner editor font")?;
            c.extend([
                call!(AWT, "getFont", "()Ljava/awt/Font;"),
                LocalSet(4),
                LocalGet(3),
                LocalGet(4),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                l.new_object(id),
                LocalTee(5),
                LocalGet(4),
                Call(init),
                LocalGet(5),
                End,
                call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
                End,
                End,
            ]);
            for next in [true, false] {
                let a = action_index(l, class, m, next)?;
                c.extend([
                    LocalGet(2),
                    If(E),
                    LocalGet(3),
                    GlobalGet(a),
                    call!(AWT, "addFocusListener", "(Ljava/awt/event/FocusListener;)V"),
                    Else,
                    LocalGet(3),
                    GlobalGet(a),
                    call!(
                        AWT,
                        "removeFocusListener",
                        "(Ljava/awt/event/FocusListener;)V"
                    ),
                    End,
                ]);
            }
            c.push(End);
        }
        "updateEditor" => {
            c.extend([
                lit(l, "Spinner.editorBorderPainted"),
                stat!(MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                If(E),
                Return,
                End,
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(PANEL)?)),
                LocalGet(1),
                call!(JC, "getBorder", GET_BORDER),
                RefIsNull,
                I32And,
                LocalGet(1),
                call!(CON, "getComponentCount", "()I"),
                I32Const(0),
                I32GtS,
                I32And,
                If(E),
                LocalGet(1),
                I32Const(0),
                call!(CON, "getComponent", "(I)Ljava/awt/Component;"),
                LocalSet(1),
                End,
                LocalGet(2),
                If(E),
                LocalGet(1),
                call!(JC, "getBorder", GET_BORDER),
            ]);
            l.type_test(res, &mut c);
            c.extend([
                If(E),
                LocalGet(1),
                RefNull(NULL_REF),
                call!(JC, "setBorder", SET_BORDER),
                End,
                LocalGet(1),
                call!(JC, "getBorder", GET_BORDER),
                RefIsNull,
                If(E),
                LocalGet(1),
                LocalGet(0),
                call!(UI, "getHandler", HANDLER),
                call!(AWT, "addPropertyChangeListener", PCL),
                End,
                Else,
                LocalGet(1),
                LocalGet(0),
                call!(UI, "getHandler", HANDLER),
                call!(AWT, "removePropertyChangeListener", PCL),
                End,
            ]);
        }
        "updateEnabledState" => {
            c.push(LocalGet(0));
            sp!();
            sp!();
            c.extend([
                call!(AWT, "isEnabled", "()Z"),
                lit(l, "Spinner.disableOnBoundaryValues"),
                stat!(MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                call!(UI, "updateChildren", CHILDREN),
            ]);
        }
        "updateChildren" => {
            locals.extend([I, PAYLOAD, I]);
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(4),
                LocalGet(1),
                call!(CON, "getComponentCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet(1),
                LocalGet(4),
                call!(CON, "getComponent", "(I)Ljava/awt/Component;"),
                LocalSet(5),
                LocalGet(2),
                LocalSet(6),
                LocalGet(3),
                If(E),
            ]);
            for (name, key) in [
                ("Spinner.nextButton", "getNextValue"),
                ("Spinner.previousButton", "getPreviousValue"),
            ] {
                c.extend([
                    lit(l, name),
                    LocalGet(5),
                    call!(AWT, "getName", READ),
                    call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                    If(E),
                ]);
                sp!();
                c.extend([
                    call!(SP, key, GET),
                    RefIsNull,
                    If(E),
                    I32Const(0),
                    LocalSet(6),
                    End,
                    End,
                ]);
            }
            c.extend([
                End,
                LocalGet(5),
                LocalGet(6),
                call!(AWT, "setEnabled", "(Z)V"),
                LocalGet(5),
            ]);
            sp!();
            c.extend([
                call!(SP, "getEditor", s::READ_EDITOR),
                RefEq,
                If(E),
                LocalGet(5),
                standard!(),
                If(E),
                LocalGet(5),
                call!(s::DEFAULT_EDITOR, "getTextField", s::GET_INPUT),
                LocalGet(2),
                call!(AWT, "setEnabled", "(Z)V"),
                End,
                Else,
                LocalGet(5),
                RefTestNonNull(HeapType::Concrete(l.classes.load(CON)?)),
                If(E),
                LocalGet(0),
                LocalGet(5),
                LocalGet(2),
                LocalGet(3),
                call!(UI, k, CHILDREN),
                End,
                End,
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
            ]);
        }
        _ => bail!("unknown spinner delegate {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
