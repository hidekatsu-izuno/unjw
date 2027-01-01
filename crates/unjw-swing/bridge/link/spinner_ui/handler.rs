use super::*;
const EVENT: &str = "java/beans/PropertyChangeEvent";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    if !matches!(k, "propertyChange" | "stateChanged") {
        return super::layout::bind(l, class, m, c);
    }
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! named {
        ($v:expr) => {
            c.extend([
                lit(l, $v),
                LocalGet(4),
                call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
            ])
        };
    }
    let sp = l.classes.load(SP)?;
    c.extend([
        LocalGet(1),
        call!("java/util/EventObject", "getSource", GET),
        LocalTee(2),
        RefTestNonNull(HeapType::Concrete(sp)),
        I32Eqz,
        If(E),
    ]);
    if k == "propertyChange" {
        c.extend([
            lit(l, "border"),
            LocalGet(1),
            call!(EVENT, "getPropertyName", READ),
            call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
            If(E),
            LocalGet(1),
            call!(EVENT, "getNewValue", GET),
        ]);
        let resource = l.classes.load(RESOURCE)?;
        l.type_test(resource, &mut c);
        c.extend([
            If(E),
            LocalGet(2),
            RefNull(NULL_REF),
            call!(JC, "setBorder", SET_BORDER),
            End,
            End,
        ]);
    }
    c.extend([
        Return,
        End,
        LocalGet(2),
        call!(SP, "getUI", CUR_UI),
        LocalTee(3),
        RefTestNonNull(HeapType::Concrete(l.classes.load(UI)?)),
        I32Eqz,
        If(E),
        Return,
        End,
    ]);
    if k == "stateChanged" {
        c.extend([LocalGet(3), call!(UI, "updateEnabledState", "()V")]);
    } else {
        c.extend([
            LocalGet(1),
            call!(EVENT, "getPropertyName", READ),
            LocalSet(4),
        ]);
        named!("editor");
        c.extend([
            If(E),
            LocalGet(1),
            call!(EVENT, "getOldValue", GET),
            LocalSet(5),
            LocalGet(1),
            call!(EVENT, "getNewValue", GET),
            LocalSet(6),
            LocalGet(3),
            LocalGet(5),
            I32Const(0),
            call!(UI, "updateEditor", EDITOR),
            LocalGet(3),
            LocalGet(5),
            LocalGet(6),
            call!(UI, "replaceEditor", u::CHANGE),
            LocalGet(3),
            call!(UI, "updateEnabledState", "()V"),
            LocalGet(3),
            LocalGet(5),
            I32Const(0),
            call!(UI, "editorFocus", EDITOR),
            LocalGet(3),
            LocalGet(6),
            I32Const(1),
            call!(UI, "editorFocus", EDITOR),
            Return,
            End,
        ]);
        named!("enabled");
        named!("model");
        c.extend([
            I32Or,
            If(E),
            LocalGet(3),
            call!(UI, "updateEnabledState", "()V"),
            Return,
            End,
        ]);
        named!("font");
        c.push(If(E));
        for v in [0, 1] {
            c.extend([
                LocalGet(3),
                LocalGet(2),
                call!(SP, "getEditor", s::READ_EDITOR),
                I32Const(v),
                call!(UI, "editorFocus", EDITOR),
            ]);
        }
        c.extend([Return, End]);
        named!("componentOrientation");
        c.extend([
            If(E),
            LocalGet(2),
            call!(SP, "getEditor", s::READ_EDITOR),
            LocalGet(1),
            call!(EVENT, "getNewValue", GET),
            call!(
                CON,
                "applyComponentOrientation",
                "(Ljava/awt/ComponentOrientation;)V"
            ),
            LocalGet(2),
            call!(JC, "revalidate", "()V"),
            LocalGet(2),
            call!(AWT, "repaint", "()V"),
            Return,
            End,
        ]);
        named!("ToolTipText");
        c.extend([
            If(E),
            Block(E),
            Loop(E),
            LocalGet(7),
            LocalGet(2),
            call!(CON, "getComponentCount", "()I"),
            I32GeS,
            BrIf(1),
            LocalGet(2),
            LocalGet(7),
            call!(CON, "getComponent", "(I)Ljava/awt/Component;"),
            LocalTee(5),
            RefTestNonNull(HeapType::Concrete(l.classes.load(s::DEFAULT_EDITOR)?)),
            If(E),
            LocalGet(5),
            call!(s::DEFAULT_EDITOR, "getTextField", s::GET_INPUT),
            LocalSet(5),
            End,
            LocalGet(5),
            RefTestNonNull(HeapType::Concrete(l.classes.load(JC)?)),
            If(E),
            LocalGet(5),
            LocalGet(2),
            call!(JC, "getToolTipText", READ),
            call!(JC, "setToolTipText", WRITE),
            End,
            LocalGet(7),
            I32Const(1),
            I32Add,
            LocalSet(7),
            Br(0),
            End,
            End,
            End,
        ]);
    }
    c.push(End);
    Ok(Body::new(
        vec![PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I],
        c,
    ))
}
