//! JOptionPane's headless internal dialogs have no top-level AWT window.
//! Retain their desktop association, layer, listener lifecycle and bounds.
use super::*;
use spec::events::{FRAME_HANDLER, FRAME_INIT};
use unjw_swing::api::UTILITIES;

pub(super) fn create<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    const POINT: &str = "java/awt/Point";
    const RECT: &str = "java/awt/Rectangle";
    const DIM: &str = "java/awt/Dimension";
    const PROP: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
    const ADD: &str = "(Ljava/awt/Component;Ljava/lang/Object;)V";
    let mut c = vec![];
    // Parent, frame, listener, size, visible area, coordinates, x, y, width, height.
    let locals = vec![
        PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT, INT, INT, INT,
    ];
    nonnull(0, l, &mut c);
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! read {
        ($t:expr,$i:expr,$k:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $k, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! desktop {
        () => {
            c.extend([
                LocalGet(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(DESKTOP)?)),
            ])
        };
    }
    macro_rules! init{($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("option dialog dependency")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }}}
    c.extend([
        LocalGet(1),
        stat!(PANE, "getDesktopPaneForComponent", spec::DESKTOP_GET),
        LocalTee(3),
        RefIsNull,
        If(E),
        LocalGet(1),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(1),
        call!(AWT, "getParent", "()Ljava/awt/Container;"),
        LocalSet(3),
        End,
        LocalGet(3),
        RefIsNull,
        If(E),
    ]);
    exceptions::throw_new_with_message(
        l.exception(Builtin::RuntimeException),
        lit!("JOptionPane: parentComponent does not have a valid parent"),
        &mut c,
    );
    c.extend([End, End]);
    init!(
        INTERNAL,
        "(Ljava/lang/String;ZZZZ)V",
        4,
        LocalGet(2),
        I32Const(0),
        I32Const(1),
        I32Const(0),
        I32Const(0)
    );
    c.extend([
        LocalGet(4),
        I32Const(0),
        call!(AWT, "setVisible", "(Z)V"),
        LocalGet(4),
        lit!("JInternalFrame.frameType"),
        lit!("optionDialog"),
        call!(COMPONENT, "putClientProperty", PROP),
        LocalGet(4),
        lit!("JInternalFrame.messageType"),
        LocalGet(0),
        call!(PANE, "getMessageType", "()I"),
        stat!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
        call!(COMPONENT, "putClientProperty", PROP),
        // MetalInternalFrameTitlePane disables closing when messageType is set.
        stat!(laf::MANAGER, "getLookAndFeel", laf::GET_LAF),
        RefTestNonNull(HeapType::Concrete(l.classes.load(laf::METAL)?)),
        If(E),
        LocalGet(4),
        I32Const(0),
        call!(INTERNAL, "setClosable", "(Z)V"),
        End,
    ]);
    init!(FRAME_HANDLER, FRAME_INIT, 5, LocalGet(0), LocalGet(4));
    c.extend([
        LocalGet(4),
        LocalGet(5),
        call!(
            INTERNAL,
            "addInternalFrameListener",
            "(Ljavax/swing/event/InternalFrameListener;)V"
        ),
        LocalGet(0),
        LocalGet(5),
        call!(
            AWT,
            "addPropertyChangeListener",
            "(Ljava/beans/PropertyChangeListener;)V"
        ),
        LocalGet(4),
        LocalGet(0),
        lit!("Center"),
        call!(CONT, "add", ADD),
        LocalGet(3),
        LocalGet(4),
    ]);
    desktop!();
    c.extend([
        If(BlockType::Result(PAYLOAD)),
        I32Const(200),
        stat!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
        Else,
        lit!("Center"),
        End,
        call!(CONT, "add", ADD),
        LocalGet(0),
        call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
        LocalSet(6),
        LocalGet(1),
        I32Const(0),
        I32Const(0),
        LocalGet(3),
        stat!(
            UTILITIES,
            "convertPoint",
            "(Ljava/awt/Component;IILjava/awt/Component;)Ljava/awt/Point;"
        ),
        LocalSet(8),
    ]);
    desktop!();
    c.extend([
        If(E),
        LocalGet(3),
        call!(COMPONENT, "getVisibleRect", "()Ljava/awt/Rectangle;"),
        LocalTee(7),
        call!(RECT, "isEmpty", "()Z"),
        If(E),
        RefNull(NULL_REF),
        LocalSet(7),
        End,
        End,
        LocalGet(7),
        RefIsNull,
        If(E),
    ]);
    init!(
        RECT,
        "(IIII)V",
        7,
        I32Const(0),
        I32Const(0),
        LocalGet(3),
        call!(AWT, "getWidth", "()I"),
        LocalGet(3),
        call!(AWT, "getHeight", "()I")
    );
    c.push(End);
    for (k, size, read_size, index) in [
        ("x", "width", "getWidth", 9),
        ("y", "height", "getHeight", 10),
    ] {
        read!(DIM, 6, size);
        c.push(LocalSet(index + 2));
        // Clamp the centered location to the portion exposed by a scrolling desktop.
        read!(RECT, 7, k);
        c.extend([LocalGet(1), LocalGet(3), RefEq, If(BlockType::Result(INT))]);
        read!(RECT, 7, k);
        read!(RECT, 7, size);
        c.extend([
            LocalGet(index + 2),
            I32Sub,
            I32Const(2),
            I32DivS,
            I32Add,
            Else,
        ]);
        read!(POINT, 8, k);
        c.extend([
            LocalGet(1),
            call!(AWT, read_size, "()I"),
            LocalGet(index + 2),
            I32Sub,
            I32Const(2),
            I32DivS,
            I32Add,
            End,
        ]);
        read!(RECT, 7, k);
        read!(RECT, 7, size);
        c.extend([
            I32Add,
            LocalGet(index + 2),
            I32Sub,
            stat!("java/lang/Math", "min", "(II)I"),
            stat!("java/lang/Math", "max", "(II)I"),
            LocalSet(index),
        ]);
    }
    c.extend([
        LocalGet(4),
        LocalGet(9),
        LocalGet(10),
        LocalGet(11),
        LocalGet(12),
        call!(AWT, "setBounds", "(IIII)V"),
        LocalGet(0),
        I32Const(0),
        I32Const(0),
        LocalGet(11),
        LocalGet(12),
        call!(AWT, "setBounds", "(IIII)V"),
        LocalGet(3),
        call!(AWT, "validate", "()V"),
        LocalGet(4),
        I32Const(1),
        call!(INTERNAL, "setSelected", "(Z)V"),
        LocalGet(4),
        End,
    ]);
    Ok(Body::new(locals, c))
}
