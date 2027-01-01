//! Ancestor key bindings, popup navigation and type-ahead selection.
use super::*;
use unjw_swing::api::{
    UTILITIES,
    action::{ACTION, STROKE},
    maps::{ACTION_MAP, INPUT, UI_METHODS},
};
const BINDINGS: &[(&str, &[&str])] = &[
    ("hidePopup", &["ESCAPE"]),
    ("selectNext", &["DOWN", "KP_DOWN"]),
    ("selectNext2", &[]),
    (
        "togglePopup",
        &["alt UP", "alt DOWN", "alt KP_UP", "alt KP_DOWN"],
    ),
    ("spacePopup", &["SPACE"]),
    ("selectPrevious", &["UP", "KP_UP"]),
    ("selectPrevious2", &[]),
    ("enterPressed", &["ENTER"]),
    ("pageDownPassThrough", &["PAGE_DOWN"]),
    ("pageUpPassThrough", &["PAGE_UP"]),
    ("homePassThrough", &["HOME"]),
    ("endPassThrough", &["END"]),
];
const INT: ValType = ValType::I32;
const I: BlockType = BlockType::Result(INT);
const KEY_EVENT: &str = "java/awt/event/KeyEvent";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let basic = l.classes.load(BASIC)?;
    let mut locals = vec![];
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
    macro_rules! get {
        ($i:expr,$k:expr,$t:expr) => {
            field(basic, read_slot(l, class, m, BASIC, $k, $t)?, $i, &mut c)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("combo action dependency")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }};}
    macro_rules! flag {
        ($k:expr) => {
            c.extend([
                lit!($k),
                stat!(laf::MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
            ])
        };
    }
    macro_rules! command {
        () => {
            field(
                class,
                read_slot(l, class, m, spec::ACTIONS, "command", "I")?,
                0,
                &mut c,
            )
        };
    }
    match key {
        "<init>" => {
            let base = l.classes.load(ACTION)?;
            let ctor = l
                .construct(class, &method(ACTION, "<init>", WRITE_TEXT), base, class)?
                .context("combo action")?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(ctor),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, slot(l, class, m, spec::ACTIONS, "command", "I")?),
            ]);
        }
        "installKeyboardActions" | "uninstallKeyboardActions" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, INT]);
            if key == "installKeyboardActions" {
                new!("javax/swing/plaf/ActionMapUIResource", "()V", 1);
                c.extend([
                    lit!("ComboBox.ancestorInputMap"),
                    stat!(
                        laf::MANAGER,
                        "get",
                        "(Ljava/lang/Object;)Ljava/lang/Object;"
                    ),
                    LocalTee(2),
                    RefIsNull,
                    LocalTee(4),
                    If(EMPTY),
                ]);
                new!("javax/swing/plaf/InputMapUIResource", "()V", 2);
                c.push(End);
                for (i, &(name, keys)) in BINDINGS.iter().enumerate() {
                    new!(
                        spec::ACTIONS,
                        spec::ACTION_INIT,
                        3,
                        lit!(name),
                        I32Const(i as i32)
                    );
                    c.extend([
                        LocalGet(1),
                        lit!(name),
                        LocalGet(3),
                        call!(
                            ACTION_MAP,
                            "put",
                            "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                        ),
                        LocalGet(4),
                        If(EMPTY),
                    ]);
                    for k in keys {
                        c.extend([
                            LocalGet(2),
                            lit!(k),
                            stat!(
                                STROKE,
                                "getKeyStroke",
                                "(Ljava/lang/String;)Ljavax/swing/KeyStroke;"
                            ),
                            lit!(name),
                            call!(INPUT, "put", "(Ljavax/swing/KeyStroke;Ljava/lang/Object;)V"),
                        ]);
                    }
                    c.push(End);
                }
            }
            get!(0, "comboBox", BOX_TYPE);
            c.extend([
                I32Const(1),
                LocalGet(2),
                stat!(UTILITIES, UI_METHODS[2].0, UI_METHODS[2].1),
            ]);
            get!(0, "comboBox", BOX_TYPE);
            c.extend([
                LocalGet(1),
                stat!(UTILITIES, UI_METHODS[3].0, UI_METHODS[3].1),
            ]);
        }
        "isNavigationKey" => {
            c.push(I32Const(0));
            for key in [38, 40, 224, 225] {
                c.extend([LocalGet(1), I32Const(key), I32Eq, I32Or]);
            }
        }
        "toggleOpenClose" => {
            c.push(LocalGet(0));
            get!(0, "comboBox", BOX_TYPE);
            c.push(LocalGet(0));
            get!(0, "comboBox", BOX_TYPE);
            c.extend([
                call!(BASIC, "isPopupVisible", "(Ljavax/swing/JComboBox;)Z"),
                I32Eqz,
                call!(BASIC, "setPopupVisible", "(Ljavax/swing/JComboBox;Z)V"),
            ]);
        }
        "selectNextPossibleValue" | "selectPreviousPossibleValue" => {
            let next = key == "selectNextPossibleValue";
            locals.extend([PAYLOAD, PAYLOAD, INT]);
            get!(0, "comboBox", BOX_TYPE);
            c.push(LocalSet(1));
            get!(0, "listBox", jlist::LTYPE);
            c.push(LocalSet(2));
            c.extend([
                LocalGet(1),
                call!(BOX, "isPopupVisible", "()Z"),
                If(I),
                LocalGet(2),
                call!(jlist::WIDGET, "getSelectedIndex", "()I"),
                Else,
                LocalGet(1),
                call!(BOX, "getSelectedIndex", "()I"),
                End,
                I32Const(if next { 1 } else { -1 }),
                I32Add,
                LocalTee(3),
                I32Const(0),
                I32GeS,
                LocalGet(3),
                LocalGet(1),
                call!(BOX, "getItemCount", "()I"),
                I32LtS,
                I32And,
                If(EMPTY),
            ]);
            for k in ["setSelectedIndex", "ensureIndexIsVisible"] {
                c.extend([LocalGet(2), LocalGet(3), call!(jlist::WIDGET, k, "(I)V")]);
            }
            flag!("ComboBox.noActionOnKeyNavigation");
            c.extend([
                LocalGet(1),
                call!(BOX, "isPopupVisible", "()Z"),
                I32And,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                LocalGet(3),
                call!(BOX, "setSelectedIndex", "(I)V"),
                End,
                LocalGet(1),
                call!(BOX, "repaint", "()V"),
                End,
            ]);
        }
        "keyPressed" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            field(
                class,
                read_slot(l, class, m, spec::KEYS, "this$0", spec::BASIC_TYPE)?,
                0,
                &mut c,
            );
            c.push(LocalSet(2));
            get!(2, "comboBox", BOX_TYPE);
            c.extend([
                LocalTee(3),
                call!(BOX, "isEnabled", "()Z"),
                LocalGet(3),
                call!(BOX, "getItemCount", "()I"),
                I32Const(0),
                I32GtS,
                I32And,
                LocalGet(1),
                call!(KEY_EVENT, "getKeyChar", "()C"),
                I32Const(65535),
                I32Ne,
                I32And,
            ]);
            for k in ["isAltDown", "isControlDown"] {
                c.extend([LocalGet(1), call!(KEY_EVENT, k, "()Z"), I32Eqz, I32And]);
            }
            c.extend([
                If(EMPTY),
                LocalGet(3),
                LocalGet(1),
                call!(KEY_EVENT, "getKeyChar", "()C"),
                call!(BOX, "selectWithKeyChar", "(C)Z"),
                If(EMPTY),
                LocalGet(1),
                call!(KEY_EVENT, "consume", "()V"),
                End,
                End,
            ]);
        }
        "keyTyped" | "keyReleased" => {}
        "accept" => {
            command!();
            c.extend([
                I32Eqz,
                If(I),
                LocalGet(1),
                call!(BOX, "isPopupVisible", "()Z"),
                Else,
                I32Const(1),
                End,
            ]);
        }
        "actionPerformed" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, INT, INT]);
            c.extend([
                LocalGet(1),
                call!("java/awt/event/ActionEvent", "getSource", GET),
                LocalTee(2),
                call!(BOX, "getUI", UI_GET),
                LocalTee(3),
            ]);
            l.type_test(basic, &mut c);
            c.extend([I32Eqz, If(EMPTY), Return, End]);
            get!(3, "listBox", jlist::LTYPE);
            c.push(LocalSet(4));
            command!();
            c.push(LocalSet(5));
            for (i, &(name, _)) in BINDINGS.iter().enumerate() {
                c.extend([LocalGet(5), I32Const(i as i32), I32Eq, If(EMPTY)]);
                match name {
                    "hidePopup" => c.extend([
                        LocalGet(2),
                        call!(BOX, "firePopupMenuCanceled", "()V"),
                        LocalGet(2),
                        call!(BOX, "hidePopup", "()V"),
                    ]),
                    "togglePopup" | "spacePopup" => {
                        if name == "spacePopup" {
                            c.extend([
                                LocalGet(2),
                                call!(BOX, "isEditable", "()Z"),
                                If(EMPTY),
                                Return,
                                End,
                            ]);
                        }
                        c.extend([LocalGet(3), call!(BASIC, "toggleOpenClose", "()V")]);
                    }
                    "enterPressed" => {
                        c.extend([
                            LocalGet(2),
                            call!(BOX, "isPopupVisible", "()Z"),
                            If(EMPTY),
                            LocalGet(4),
                            call!(jlist::WIDGET, "getSelectedIndex", "()I"),
                            LocalTee(6),
                            I32Const(0),
                            I32GeS,
                            If(EMPTY),
                            LocalGet(2),
                            LocalGet(6),
                            call!(BOX, "setSelectedIndex", "(I)V"),
                            End,
                            LocalGet(2),
                            call!(BOX, "hidePopup", "()V"),
                            End,
                        ]);
                    }
                    s if s.starts_with("select") => {
                        if name != "selectPrevious" {
                            c.extend([
                                LocalGet(2),
                                call!(BOX, "isShowing", "()Z"),
                                I32Eqz,
                                If(EMPTY),
                                Return,
                                End,
                            ]);
                        }
                        c.extend([LocalGet(2), call!(BOX, "isPopupVisible", "()Z"), I32Eqz]);
                        if name.ends_with('2') {
                            c.extend([LocalGet(2), call!(BOX, "isEditable", "()Z"), I32And]);
                        }
                        c.push(If(EMPTY));
                        if name == "selectPrevious" {
                            flag!("ComboBox.showPopupOnNavigation");
                            c.extend([I32Eqz, If(EMPTY), Return, End]);
                        }
                        c.extend([
                            LocalGet(2),
                            call!(BOX, "showPopup", "()V"),
                            Else,
                            LocalGet(3),
                            call!(
                                BASIC,
                                if s.starts_with("selectNext") {
                                    "selectNextPossibleValue"
                                } else {
                                    "selectPreviousPossibleValue"
                                },
                                "()V"
                            ),
                            End,
                        ]);
                    }
                    _ => {
                        match name {
                            "homePassThrough" => c.push(I32Const(0)),
                            "endPassThrough" => c.extend([
                                LocalGet(2),
                                call!(BOX, "getItemCount", "()I"),
                                I32Const(1),
                                I32Sub,
                            ]),
                            _ => c.extend([
                                LocalGet(2),
                                call!(BOX, "getSelectedIndex", "()I"),
                                LocalGet(2),
                                call!(BOX, "getMaximumRowCount", "()I"),
                                if name == "pageDownPassThrough" {
                                    I32Add
                                } else {
                                    I32Sub
                                },
                            ]),
                        }
                        c.extend([
                            LocalTee(6),
                            I32Const(0),
                            I32LtS,
                            If(EMPTY),
                            I32Const(0),
                            LocalSet(6),
                            End,
                            LocalGet(6),
                            LocalGet(2),
                            call!(BOX, "getItemCount", "()I"),
                            I32GeS,
                            If(EMPTY),
                            LocalGet(2),
                            call!(BOX, "getItemCount", "()I"),
                            I32Const(1),
                            I32Sub,
                            LocalSet(6),
                            End,
                            LocalGet(6),
                            I32Const(0),
                            I32GeS,
                            If(EMPTY),
                        ]);
                        flag!("ComboBox.noActionOnKeyNavigation");
                        c.extend([
                            LocalGet(2),
                            call!(BOX, "isPopupVisible", "()Z"),
                            I32And,
                            If(EMPTY),
                            LocalGet(4),
                            LocalGet(6),
                            call!(jlist::WIDGET, "setSelectedIndex", "(I)V"),
                            LocalGet(4),
                            LocalGet(6),
                            call!(jlist::WIDGET, "ensureIndexIsVisible", "(I)V"),
                            Else,
                            LocalGet(2),
                            LocalGet(6),
                            call!(BOX, "setSelectedIndex", "(I)V"),
                            End,
                            End,
                        ]);
                    }
                }
                c.extend([Return, End]);
            }
        }
        _ => unreachable!(),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
