//! Application editor subclasses can replace their protected delegate.
//! Resolve all listener and component calls on the live guest objects.
use super::*;
use unjw_swing::api::{
    button,
    column::RENDERER,
    combo::BOX,
    component::{CHECK, COMPONENT},
    editor::*,
    text::INPUT,
    views,
};
use unjw_swing::cells::editor::Kind;
const EMPTY: BlockType = BlockType::Empty;
const OBJECT: &str = "java/lang/Object";
const BOOL: &str = "java/lang/Boolean";
const MOUSE: &str = "java/awt/event/MouseEvent";
const TEXT: &str = "()Ljava/lang/String;";
const BOOLEAN: &str = "(Z)Ljava/lang/Boolean;";
const AWT: &str = "java/awt/Component";
const ACTION_LISTEN: &str = "(Ljava/awt/event/ActionListener;)V";

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $k, $d), $t == RENDERER)?
                .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($t:expr,$k:expr,$d:expr,$n:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $k, $d)?,
                $n,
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
                store(class, slot(l, class, m, owner, $k, $d)?),
            ])
        };
    }
    macro_rules! parent{($t:expr,$d:expr $(,$v:expr)*)=>{{
        let ty=l.classes.load($t)?;
        let init=l.construct(class,&method($t,"<init>",$d),ty,class)?.context("editor parent")?;
        c.extend([LocalGet(0),$($v,)*Call(init)]);
    }}}
    macro_rules! init{($t:expr,$d:expr,$n:expr $(,$v:expr)*)=>{{
        let ty=l.allocate(class,$t)?;
        let init=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("editor dependency")?;
        c.extend([l.new_object(ty),LocalTee($n),$($v,)*Call(init)]);
    }}}
    macro_rules! delegate {
        () => {
            get!(DEFAULT, "delegate", DELEGATE_TYPE, 0)
        };
    }
    macro_rules! component {
        () => {
            get!(DEFAULT, "editorComponent", COMPONENT_TYPE, 0)
        };
    }
    if owner == DEFAULT {
        match key {
            "<init>" => {
                let &(_, widget, delegate) = CTORS
                    .iter()
                    .find(|(d, _, _)| *d == desc)
                    .context("cell editor widget")?;
                let kind = match widget {
                    INPUT => Kind::Text,
                    CHECK => Kind::Check,
                    _ => Kind::Combo,
                };
                locals.push(PAYLOAD);
                parent!(EDITOR_BASE, "()V");
                put!("editorComponent", COMPONENT_TYPE, LocalGet(1));
                put!("clickCountToStart", "I", I32Const(kind.clicks()));
                if kind == Kind::Combo {
                    c.extend([
                        LocalGet(1),
                        lit!("JComboBox.isTableCellEditor"),
                        I32Const(1),
                        Call(l.call(class, &method(BOOL, "valueOf", BOOLEAN), false)?),
                        call!(
                            COMPONENT,
                            "putClientProperty",
                            "(Ljava/lang/Object;Ljava/lang/Object;)V"
                        ),
                    ]);
                }
                init!(delegate, DELEGATE_CTOR, 2, LocalGet(0));
                put!("delegate", DELEGATE_TYPE, LocalGet(2));
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    call!(widget, "addActionListener", ACTION_LISTEN),
                ]);
                if kind == Kind::Check {
                    c.extend([
                        LocalGet(1),
                        I32Const(0),
                        call!(COMPONENT, "setRequestFocusEnabled", "(Z)V"),
                    ]);
                }
            }
            "getComponent" => component!(),
            "getClickCountToStart" => get!(DEFAULT, "clickCountToStart", "I", 0),
            "setClickCountToStart" => put!("clickCountToStart", "I", LocalGet(1)),
            "getTreeCellEditorComponent" => {
                delegate!();
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    LocalGet(5),
                    LocalGet(6),
                    I32Const(0),
                    call!(views::TREE, "convertValueToText", views::CONVERT),
                    call!(DELEGATE, "setValue", SET_VALUE),
                ]);
                component!();
            }
            "getTableCellEditorComponent" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                delegate!();
                c.extend([LocalGet(2), call!(DELEGATE, "setValue", SET_VALUE)]);
                component!();
                c.extend([
                    LocalTee(6),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(CHECK)?)),
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(4),
                    LocalGet(5),
                    call!(views::TABLE, "getCellRenderer", views::RENDERER_AT),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    I32Const(1),
                    LocalGet(4),
                    LocalGet(5),
                    call!(RENDERER, "getTableCellRendererComponent", views::RENDER),
                    LocalTee(7),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(6),
                    I32Const(0),
                    call!(COMPONENT, "setOpaque", "(Z)V"),
                    Else,
                    LocalGet(6),
                    I32Const(1),
                    call!(COMPONENT, "setOpaque", "(Z)V"),
                    LocalGet(6),
                    LocalGet(7),
                    call!(AWT, "getBackground", "()Ljava/awt/Color;"),
                    call!(AWT, "setBackground", "(Ljava/awt/Color;)V"),
                    LocalGet(7),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(COMPONENT)?)),
                    If(EMPTY),
                    LocalGet(6),
                    LocalGet(7),
                    call!(COMPONENT, "getBorder", "()Ljavax/swing/border/Border;"),
                    call!(COMPONENT, "setBorder", "(Ljavax/swing/border/Border;)V"),
                    End,
                    End,
                    End,
                ]);
                component!();
            }
            _ => {
                delegate!();
                if desc == ON_EVENT {
                    c.push(LocalGet(1));
                }
                c.push(call!(DELEGATE, key, desc));
            }
        }
    } else {
        let kind = match owner {
            TEXT_DELEGATE => Kind::Text,
            CHECK_DELEGATE => Kind::Check,
            COMBO_DELEGATE => Kind::Combo,
            _ => Kind::Plain,
        };
        macro_rules! editor {
            () => {
                get!(DELEGATE, "editor", OWNER_TYPE, 0)
            };
        }
        macro_rules! widget {
            () => {
                get!(owner, "component", COMPONENT_TYPE, 0)
            };
        }
        match key {
            "<init>" if owner == DELEGATE => put!("editor", OWNER_TYPE, LocalGet(1)),
            "<init>" => {
                parent!(DELEGATE, DELEGATE_CTOR, LocalGet(1));
                locals.push(PAYLOAD);
                get!(DEFAULT, "editorComponent", COMPONENT_TYPE, 1);
                c.push(LocalSet(2));
                put!("component", COMPONENT_TYPE, LocalGet(2));
            }
            "setValue" => {
                c.push(I32Const(kind as i32));
                if kind == Kind::Plain {
                    c.push(RefNull(NULL_REF));
                } else {
                    widget!();
                }
                c.extend([
                    LocalGet(0),
                    I32Const(slot(l, class, m, DELEGATE, "value", "Ljava/lang/Object;")? as i32),
                    LocalGet(1),
                    lit!(""),
                    I32Const(1),
                    Call(l.call(class, &method(BOOL, "valueOf", BOOLEAN), false)?),
                    I32Const(0),
                    Call(l.call(class, &method(BOOL, "valueOf", BOOLEAN), false)?),
                    lit!("true"),
                    RefFunc(vf!(OBJECT, "toString", TEXT)),
                    RefFunc(vf!(OBJECT, "equals", "(Ljava/lang/Object;)Z")),
                    RefFunc(vf!(INPUT, "setText", "(Ljava/lang/String;)V")),
                    RefFunc(vf!(CHECK, "setSelected", "(Z)V")),
                    RefFunc(vf!(BOX, "setSelectedItem", SET_VALUE)),
                    RefFunc(vf!(BOX, "getSelectedItem", READ_VALUE)),
                    RefFunc(vf!(BOX, "isEditable", "()Z")),
                    Call(l.import(Import::SwingCellEditorValue)),
                ]);
            }
            "getCellEditorValue" if kind == Kind::Plain => {
                get!(DELEGATE, "value", "Ljava/lang/Object;", 0)
            }
            "getCellEditorValue" => {
                widget!();
                match kind {
                    Kind::Text => c.push(call!(INPUT, "getText", TEXT)),
                    Kind::Check => c.extend([
                        call!(CHECK, "isSelected", "()Z"),
                        Call(l.call(class, &method(BOOL, "valueOf", BOOLEAN), false)?),
                    ]),
                    _ => c.push(call!(BOX, "getSelectedItem", READ_VALUE)),
                }
            }
            "startCellEditing" => c.push(I32Const(1)),
            "shouldSelectCell" | "isCellEditable" => {
                let start = key == "isCellEditable";
                locals.extend([PAYLOAD, ValType::I32]);
                editor!();
                c.push(LocalSet(2));
                c.extend([I32Const(kind as i32), I32Const(i32::from(!start))]);
                get!(DEFAULT, "clickCountToStart", "I", 2);
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(MOUSE)?)),
                    LocalTee(3),
                    LocalGet(3),
                    If(BlockType::Result(ValType::I32)),
                    LocalGet(1),
                    call!(MOUSE, if start { "getClickCount" } else { "getID" }, "()I"),
                    Else,
                    I32Const(0),
                    End,
                    Call(l.import(Import::SwingCellEditorEvent)),
                ]);
            }
            "stopCellEditing" | "cancelCellEditing" => {
                let stop = key == "stopCellEditing";
                if kind == Kind::Combo {
                    locals.extend([PAYLOAD, PAYLOAD]);
                    widget!();
                    c.extend([LocalTee(1), call!(BOX, "isEditable", "()Z"), If(EMPTY)]);
                    editor!();
                    c.push(LocalSet(2));
                    init!(
                        "java/awt/event/ActionEvent",
                        "(Ljava/lang/Object;ILjava/lang/String;)V",
                        1,
                        LocalGet(2),
                        I32Const(0),
                        lit!("")
                    );
                    widget!();
                    c.extend([
                        LocalGet(1),
                        call!(BOX, "actionPerformed", button::ACTION_DESC),
                        End,
                    ]);
                }
                editor!();
                c.push(call!(
                    EDITOR_BASE,
                    if stop {
                        "fireEditingStopped"
                    } else {
                        "fireEditingCanceled"
                    },
                    "()V"
                ));
                if stop {
                    c.push(I32Const(1));
                }
            }
            "itemStateChanged" | "actionPerformed" => {
                if kind == Kind::Combo {
                    locals.push(PAYLOAD);
                    widget!();
                    c.extend([
                        LocalSet(2),
                        I32Const(kind as i32),
                        I32Const(2),
                        I32Const(0),
                        I32Const(0),
                    ]);
                    get!(BOX, "preparingPopup", "Z", 2);
                    c.extend([
                        Call(l.import(Import::SwingCellEditorEvent)),
                        I32Eqz,
                        If(EMPTY),
                        Return,
                        End,
                    ]);
                }
                editor!();
                c.extend([call!(DEFAULT, "stopCellEditing", "()Z"), Drop]);
            }
            _ => bail!("unknown cell delegate {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
