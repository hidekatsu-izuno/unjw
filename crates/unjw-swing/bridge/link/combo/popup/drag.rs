//! The list receives direct mouse moves; a press on the combo keeps delivering
//! drags to the original component, so those event coordinates are converted.
use super::*;
const RECT: &str = "java/awt/Rectangle";
const AWT: &str = "java/awt/Component";
pub(in super::super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
) -> Result<Body> {
    let key = m.name.as_str();
    let mut c = vec![];
    nonnull(0, l, &mut c);
    // 2 popup, 3 box, 4 list, 5 source/editor, 6 converted event, 7 visible bounds, 8 y, 9 direction
    let mut locals = vec![PAYLOAD; 6];
    locals.extend([ValType::I32; 2]);
    let popup = l.classes.load(POPUP)?;
    let rect = l.classes.load(RECT)?;
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, EDITOR | jlist::MODEL_API),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(popup, read_slot(l, class, m, POPUP, $k, $d)?, 2, &mut c)
        };
    }
    macro_rules! entered {
        ($v:expr) => {
            c.extend([
                LocalGet(2),
                cast(popup),
                I32Const($v),
                store(popup, slot(l, class, m, POPUP, "hasEntered", "Z")?),
            ])
        };
    }
    macro_rules! side {
        ($k:expr) => {
            field(rect, read_slot(l, class, m, RECT, $k, "I")?, 7, &mut c)
        };
    }
    macro_rules! convert {
        () => {
            c.extend([
                LocalGet(2),
                LocalGet(1),
                call!(POPUP, "convertMouseEvent", spec::EVENT),
                LocalSet(6),
            ])
        };
    }
    macro_rules! visible {
        () => {
            c.extend([
                LocalGet(4),
                call!(COMPONENT, "getVisibleRect", "()Ljava/awt/Rectangle;"),
                LocalSet(7),
            ])
        };
    }
    macro_rules! contains {
        () => {
            c.extend([
                LocalGet(7),
                LocalGet(6),
                call!(MOUSE, "getX", "()I"),
                LocalGet(6),
                call!(MOUSE, "getY", "()I"),
                call!(RECT, "contains", "(II)Z"),
            ])
        };
    }
    macro_rules! finish {
        () => {
            c.extend([
                RefFunc(vf!(jlist::WIDGET, "getSelectedIndex", "()I")),
                RefFunc(vf!(jlist::WIDGET, "getSelectedValue", GET)),
                RefFunc(vf!(BOX, "setPopupVisible", "(Z)V")),
                RefFunc(vf!(BOX, "getItemCount", "()I")),
                RefFunc(vf!(BOX, "getItemAt", AT)),
                RefFunc(l.call(
                    class,
                    &method(
                        "java/util/Objects",
                        "equals",
                        "(Ljava/lang/Object;Ljava/lang/Object;)Z",
                    ),
                    false,
                )?),
                RefFunc(vf!(BOX, "getSelectedIndex", "()I")),
                RefFunc(vf!(BOX, "getEditor", "()Ljavax/swing/ComboBoxEditor;")),
                RefFunc(vf!(EDITOR, "setItem", PUT)),
                RefFunc(vf!(BOX, "setSelectedIndex", "(I)V")),
                Call(l.import(Import::SwingComboFinish)),
            ])
        };
    }
    field(
        class,
        read_slot(l, class, m, HANDLER, "popup", POPUP_OWNER)?,
        0,
        &mut c,
    );
    c.push(LocalSet(2));
    get!("comboBox", BOX_TYPE);
    c.push(LocalSet(3));
    get!("list", jlist::LTYPE);
    c.push(LocalSet(4));
    c.extend([
        LocalGet(1),
        call!("java/util/EventObject", "getSource", GET),
        LocalTee(5),
        LocalGet(4),
        RefEq,
    ]);
    if key == "mouseReleased" {
        c.extend([
            If(EMPTY),
            LocalGet(3),
            LocalGet(4),
            LocalGet(4),
            call!(jlist::WIDGET, "getModel", jlist::READ_MODEL),
            call!(jlist::MODEL_API, "getSize", "()I"),
            I32Const(0),
            I32GtS,
        ]);
        finish!();
        c.extend([
            LocalGet(3),
            call!(BOX, "isEditable", "()Z"),
            If(EMPTY),
            LocalGet(3),
            call!(BOX, "getEditor", "()Ljavax/swing/ComboBoxEditor;"),
            LocalTee(5),
            RefIsNull,
            I32Eqz,
            If(EMPTY),
            LocalGet(3),
            LocalGet(5),
            LocalGet(3),
            call!(BOX, "getSelectedItem", GET),
            call!(
                BOX,
                "configureEditor",
                "(Ljavax/swing/ComboBoxEditor;Ljava/lang/Object;)V"
            ),
            End,
            End,
            Return,
            End,
        ]);
        // An unsigned test excludes negative coordinates too.
        for (i, read, size) in [(0, "getX", "getWidth"), (1, "getY", "getHeight")] {
            c.extend([
                LocalGet(1),
                call!(MOUSE, read, "()I"),
                LocalGet(5),
                call!(AWT, size, "()I"),
                I32GeU,
            ]);
            if i == 1 {
                c.push(I32Or);
            }
        }
        c.push(If(EMPTY));
        convert!();
        visible!();
        c.extend([LocalGet(3), LocalGet(4)]);
        contains!();
        finish!();
        c.push(End);
        entered!(0);
        c.extend([LocalGet(2), call!(POPUP, "stopAutoScrolling", "()V")]);
    } else {
        if key == "mouseMoved" {
            c.extend([I32Eqz, If(EMPTY), Return, End, LocalGet(1), LocalSet(6)]);
            visible!();
        } else {
            c.extend([
                If(EMPTY),
                Return,
                End,
                LocalGet(2),
                call!(POPUP_MENU, "isVisible", "()Z"),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
            ]);
            convert!();
            visible!();
            c.extend([LocalGet(6), call!(MOUSE, "getY", "()I"), LocalTee(8)]);
            side!("y");
            c.extend([I32GeS, LocalTee(9), LocalGet(8)]);
            side!("y");
            side!("height");
            c.extend([I32Add, I32LtS, I32And, If(EMPTY)]);
            entered!(1);
            get!("isAutoScrolling", "Z");
            c.extend([
                If(EMPTY),
                LocalGet(2),
                call!(POPUP, "stopAutoScrolling", "()V"),
                End,
                Else,
            ]);
            get!("hasEntered", "Z");
            c.push(If(EMPTY));
            get!("isAutoScrolling", "Z");
            c.push(If(EMPTY));
            get!("scrollDirection", "I");
            c.extend([
                LocalGet(9),
                I32Eq,
                If(EMPTY),
                Return,
                End,
                LocalGet(2),
                call!(POPUP, "stopAutoScrolling", "()V"),
                End,
                LocalGet(2),
                LocalGet(9),
                call!(POPUP, "startAutoScrolling", "(I)V"),
                Else,
                LocalGet(1),
                call!(MOUSE, "getY", "()I"),
                I32Const(0),
                I32LtS,
                If(EMPTY),
            ]);
            entered!(1);
            c.extend([
                LocalGet(2),
                I32Const(0),
                call!(POPUP, "startAutoScrolling", "(I)V"),
                End,
                End,
                Return,
                End,
            ]);
        }
        contains!();
        c.extend([
            If(EMPTY),
            LocalGet(2),
            LocalGet(6),
            I32Const(0),
            call!(
                POPUP,
                "updateListBoxSelectionForEvent",
                "(Ljava/awt/event/MouseEvent;Z)V"
            ),
            End,
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
