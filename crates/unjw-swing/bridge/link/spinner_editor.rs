//! Spinner editors own a single formatted input. The containing spinner is
//! resolved at notification time, so a detached editor leaves its model alone.
use super::*;
use unjw_swing::api::{
    component::COMPONENT, formatter::FORMATTED, resources::FONT, spinner as s,
    spinner_editor as api,
};
mod access;
pub(super) use access::bind as accessible;
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const AWT: &str = "java/awt/Component";
const PARENT: &str = "java/awt/Container";
const GET: &str = "()Ljava/lang/Object;";
const SET: &str = "(Ljava/lang/Object;)V";
const EVENT: &str = "java/beans/PropertyChangeEvent";

fn string<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
fn try_value(c: &mut Vec<W<'static>>) {
    c.extend([
        Block(BlockType::Result(PAYLOAD)),
        TryTable(
            E,
            std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                tag: exceptions::TAG,
                label: 0,
            }]),
        ),
    ]);
}
fn on_rejection<R: Read + Seek>(l: &mut Linker<R>, ex: u32, c: &mut Vec<W<'static>>) -> Result<()> {
    c.extend([Return, End, Unreachable, End, LocalTee(ex)]);
    let arg = l.classes.load("java/lang/IllegalArgumentException")?;
    l.type_test(arg, c);
    c.extend([I32Eqz, If(E), LocalGet(ex), Throw(exceptions::TAG), End]);
    Ok(())
}

pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! child {
        () => {
            c.extend([
                LocalGet(0),
                I32Const(0),
                call!(PARENT, "getComponent", "(I)Ljava/awt/Component;"),
            ])
        };
    }
    match k {
        "addLayoutComponent" | "removeLayoutComponent" => {}
        "getBaselineResizeBehavior" => {
            child!();
            c.push(call!(AWT, k, d));
        }
        "getBaseline" | "preferredLayoutSize" | "minimumLayoutSize" | "layoutContainer" => {
            let baseline = k == "getBaseline";
            let layout = k == "layoutContainer";
            let ins = if baseline { 3 } else { 2 };
            let inset = "java/awt/Insets";
            let it = l.classes.load(inset)?;
            macro_rules! edge {
                ($key:expr) => {
                    field(it, read_slot(l, class, m, inset, $key, "I")?, ins, &mut c)
                };
            }
            locals.push(PAYLOAD);
            if baseline {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    Call(l.special_call(class, &method(COMPONENT, k, d), false)?.0),
                    W::Drop,
                ]);
            }
            c.extend([
                LocalGet(if baseline { 0 } else { 1 }),
                call!(PARENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(ins),
            ]);
            if layout || baseline {
                if layout {
                    c.extend([
                        LocalGet(1),
                        call!(PARENT, "getComponentCount", "()I"),
                        If(E),
                    ]);
                }
                child!();
                if layout {
                    edge!("left");
                    edge!("top");
                }
                for (arg, key, a, b) in [
                    (1, "getWidth", "left", "right"),
                    (2, "getHeight", "top", "bottom"),
                ] {
                    if layout {
                        c.extend([LocalGet(1), call!(AWT, key, "()I")]);
                    } else {
                        c.push(LocalGet(arg));
                    }
                    edge!(a);
                    c.push(I32Sub);
                    edge!(b);
                    c.push(I32Sub);
                }
                if layout {
                    c.extend([call!(AWT, "setBounds", "(IIII)V"), End]);
                } else {
                    locals.push(I);
                    c.extend([
                        call!(AWT, k, d),
                        LocalTee(4),
                        I32Const(0),
                        I32GeS,
                        If(BlockType::Result(I)),
                        LocalGet(4),
                    ]);
                    edge!("top");
                    c.extend([I32Add, Else, I32Const(-1), End]);
                }
            } else {
                let dim = "java/awt/Dimension";
                let dt = l.allocate(class, dim)?;
                let ctor = l
                    .construct(class, &method(dim, "<init>", "(II)V"), dt, dt)?
                    .context("editor dimension")?;
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(1),
                    call!(PARENT, "getComponentCount", "()I"),
                    If(E),
                ]);
                child!();
                c.extend([
                    call!(
                        AWT,
                        if k == "minimumLayoutSize" {
                            "getMinimumSize"
                        } else {
                            "getPreferredSize"
                        },
                        "()Ljava/awt/Dimension;"
                    ),
                    LocalSet(3),
                    End,
                    l.new_object(dt),
                    LocalTee(4),
                ]);
                for (key, a, b) in [("width", "left", "right"), ("height", "top", "bottom")] {
                    edge!(a);
                    edge!(b);
                    c.extend([
                        I32Add,
                        LocalGet(3),
                        RefIsNull,
                        If(BlockType::Result(I)),
                        I32Const(0),
                        Else,
                    ]);
                    field(dt, read_slot(l, class, m, dim, key, "I")?, 3, &mut c);
                    c.extend([End, I32Add]);
                }
                c.extend([Call(ctor), LocalGet(4)]);
            }
        }
        "setComponentOrientation" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(s::DEFAULT_EDITOR, k, d), false)?
                        .0,
                ),
                LocalGet(0),
                call!(s::DEFAULT_EDITOR, "getTextField", s::GET_INPUT),
                I32Const(4),
                I32Const(2),
                LocalGet(1),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                Select,
                call!("javax/swing/JTextField", "setHorizontalAlignment", "(I)V"),
            ]);
        }
        "propertyChange" => {
            locals.extend([PAYLOAD; 5]);
            c.extend([
                LocalGet(0),
                call!(s::DEFAULT_EDITOR, "getSpinner", s::READ_WIDGET),
                LocalTee(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(1),
                call!("java/util/EventObject", "getSource", GET),
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(FORMATTED)?)),
                If(E),
                LocalGet(1),
                call!(EVENT, "getPropertyName", "()Ljava/lang/String;"),
                LocalSet(4),
                string(l, "value"),
                LocalGet(4),
                call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                If(E),
                LocalGet(2),
                call!(s::WIDGET, "getValue", GET),
                LocalSet(5),
            ]);
            try_value(&mut c);
            c.extend([
                LocalGet(2),
                LocalGet(0),
                call!(s::DEFAULT_EDITOR, "getTextField", s::GET_INPUT),
                call!(FORMATTED, "getValue", GET),
                call!(s::WIDGET, "setValue", SET),
            ]);
            on_rejection(l, 6, &mut c)?;
            try_value(&mut c);
            c.extend([LocalGet(3), LocalGet(5), call!(FORMATTED, "setValue", SET)]);
            on_rejection(l, 6, &mut c)?;
            c.extend([
                Else,
                string(l, "font"),
                LocalGet(4),
                call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                If(E),
                LocalGet(1),
                call!(EVENT, "getNewValue", GET),
                LocalTee(4),
            ]);
            let ui = l.classes.load("javax/swing/plaf/UIResource")?;
            l.type_test(ui, &mut c);
            let font = l.allocate(class, FONT)?;
            let init = l
                .construct(
                    class,
                    &method(FONT, "<init>", "(Ljava/awt/Font;)V"),
                    font,
                    font,
                )?
                .context("spinner font")?;
            c.extend([
                If(E),
                LocalGet(4),
                LocalGet(2),
                call!(AWT, "getFont", "()Ljava/awt/Font;"),
                LocalTee(5),
                call!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                I32Eqz,
                If(E),
                LocalGet(0),
                call!(s::DEFAULT_EDITOR, "getTextField", s::GET_INPUT),
                LocalGet(5),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                l.new_object(font),
                LocalTee(6),
                LocalGet(5),
                Call(init),
                LocalGet(6),
                End,
                call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
                End,
                End,
                End,
                End,
                End,
            ]);
        }
        _ => bail!("unknown spinner editor {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) fn install<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    let shared = l
        .field(
            class,
            m,
            &FieldRef {
                class: s::DEFAULT_EDITOR.into(),
                name: "disabledAction".into(),
                descriptor: "Ljavax/swing/Action;".into(),
            },
            true,
            true,
        )?
        .index;
    let ty = l.allocate(class, api::DISABLED)?;
    let ctor = l
        .construct(class, &method(api::DISABLED, "<init>", "()V"), ty, ty)?
        .context("disabled spinner action")?;
    c.extend([
        LocalGet(2),
        LocalGet(0),
        call!(
            AWT,
            "addPropertyChangeListener",
            "(Ljava/beans/PropertyChangeListener;)V"
        ),
        LocalGet(1),
        call!(COMPONENT, "getToolTipText", "()Ljava/lang/String;"),
        LocalTee(3),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(2),
        LocalGet(3),
        call!(COMPONENT, "setToolTipText", "(Ljava/lang/String;)V"),
        End,
        LocalGet(0),
        LocalGet(0),
        call!(PARENT, "setLayout", "(Ljava/awt/LayoutManager;)V"),
        GlobalGet(shared),
        RefIsNull,
        If(E),
        l.new_object(ty),
        LocalTee(3),
        Call(ctor),
        LocalGet(3),
        GlobalSet(shared),
        End,
        LocalGet(2),
        call!(COMPONENT, "getActionMap", "()Ljavax/swing/ActionMap;"),
        LocalTee(3),
        RefIsNull,
        I32Eqz,
        If(E),
    ]);
    for key in ["increment", "decrement"] {
        c.extend([
            LocalGet(3),
            string(l, key),
            GlobalGet(shared),
            call!(
                "javax/swing/ActionMap",
                "put",
                "(Ljava/lang/Object;Ljavax/swing/Action;)V"
            ),
        ]);
    }
    c.push(End);
    Ok(())
}
