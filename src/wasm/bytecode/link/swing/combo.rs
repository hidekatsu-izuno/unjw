//! Bridge the component to guest models, UI delegates and event listeners.
use super::*;
use crate::java::classfile::swing::{
    combo::*,
    component::{COMPONENT, POPUP_MENU},
    laf,
    list::COMBO,
    text::INPUT,
};
const EMPTY: BlockType = BlockType::Empty;
const STR: &str = "java/lang/String";
const READ_TEXT: &str = "()Ljava/lang/String;";
const WRITE_TEXT: &str = "(Ljava/lang/String;)V";
const CHANGE: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
const LISTEN: &str = "(Ljavax/swing/event/ListDataListener;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let d = m.descriptor.as_str();
    let next = l.signature(d)?.params.len() as u32 + 1;
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!(
                    $t,
                    EDITOR | MODEL | MUTABLE | MANAGER | "java/awt/event/ActionListener"
                ),
            )?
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
        ($k:expr,$d:expr) => {
            field(class, slot(l, class, m, owner, $k, $d)?, 0, &mut c)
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
    macro_rules! init{($t:expr,$d:expr,$n:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("combo dependency")?;
 c.extend([l.new_object(ty),LocalTee($n),$($v,)*Call(ctor)]);
 }};}
    macro_rules! parent {
        ($t:expr) => {{
            let id = l.classes.load($t)?;
            let ctor = l
                .construct(class, &method($t, "<init>", "()V"), id, class)?
                .context("combo base")?;
            c.extend([LocalGet(0), Call(ctor)]);
        }};
    }
    if matches!(owner, BASIC | METAL) {
        match key {
            "createEditor" | "createRenderer" => {
                let ty = if key == "createRenderer" {
                    RENDER_RESOURCE
                } else if owner == METAL {
                    METAL_RESOURCE
                } else {
                    BASIC_RESOURCE
                };
                locals.push(PAYLOAD);
                init!(ty, "()V", 1);
                c.push(LocalGet(1));
            }
            "installUI" | "uninstallUI" => {
                let resource = l.classes.load("javax/swing/plaf/UIResource")?;
                locals.push(PAYLOAD);
                for prop in ["Renderer", "Editor"] {
                    let ty = if prop == "Renderer" {
                        "Ljavax/swing/ListCellRenderer;"
                    } else {
                        ED
                    };
                    let read = format!("(){ty}");
                    c.extend([
                        LocalGet(1),
                        call!(BOX, &format!("get{prop}"), &read),
                        LocalTee(2),
                        RefIsNull,
                        Call(l.class_mirror(resource).1),
                        LocalGet(2),
                        call!("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                        I32Or,
                        If(EMPTY),
                        LocalGet(1),
                    ]);
                    if key == "installUI" {
                        c.extend([LocalGet(0), call!(BASIC, &format!("create{prop}"), &read)]);
                    } else {
                        c.push(RefNull(NULL_REF));
                    }
                    c.extend([call!(BOX, &format!("set{prop}"), &format!("({ty})V")), End]);
                }
            }
            "isFocusTraversable" => {
                c.extend([LocalGet(1), call!(BOX, "isEditable", "()Z"), I32Eqz])
            }
            "isPopupVisible" | "setPopupVisible" => {
                let id = l.classes.load(BOX)?;
                let visible = slot(l, class, m, BOX, "popupVisible", "Z")?;
                field(id, visible, 1, &mut c);
                if key == "setPopupVisible" {
                    c.extend([
                        LocalGet(2),
                        I32Ne,
                        If(EMPTY),
                        LocalGet(1),
                        cast(id),
                        LocalGet(2),
                        store(id, visible),
                        LocalGet(2),
                        If(EMPTY),
                        LocalGet(1),
                        call!(BOX, "firePopupMenuWillBecomeVisible", "()V"),
                        Else,
                        LocalGet(1),
                        call!(BOX, "firePopupMenuWillBecomeInvisible", "()V"),
                        End,
                        End,
                    ]);
                }
            }
            _ => unreachable!(),
        }
    } else if owner == RENDERER {
        return super::list_ui::renderer(l, class, m, c);
    } else if owner == DEFAULT_MANAGER {
        if key == "selectionForKey" {
            c.extend([
                LocalGet(2),
                LocalGet(1),
                LocalGet(2),
                call!(MODEL, "getSelectedItem", GET),
                LocalGet(2),
                call!(MODEL, "getSize", "()I"),
                RefFunc(vf!(MODEL, "getElementAt", AT)),
                RefFunc(vf!("java/lang/Object", "toString", READ_TEXT)),
                RefFunc(vf!(STR, "length", "()I")),
                RefFunc(vf!(STR, "charAt", "(I)C")),
                Call(l.import(Import::SwingComboKey)),
            ]);
        }
    } else if owner != BOX {
        match key {
            "<init>" if owner == BASIC_EDITOR => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(
                        BASIC_EDITOR,
                        "createEditorComponent",
                        "()Ljavax/swing/JTextField;"
                    ),
                    LocalSet(1),
                ]);
                put!("editor", "Ljavax/swing/JTextField;", LocalGet(1));
            }
            "<init>" => parent!(match owner {
                RENDER_RESOURCE => RENDERER,
                METAL_RESOURCE => METAL_EDITOR,
                _ => BASIC_EDITOR,
            }),
            "createEditorComponent" => {
                locals.push(PAYLOAD);
                init!(INPUT, "(I)V", 1, I32Const(9));
                c.push(LocalGet(1));
            }
            "focusGained" | "focusLost" => {}
            _ => {
                get!("editor", "Ljavax/swing/JTextField;");
                match key {
                    "getEditorComponent" => {}
                    "setItem" => {
                        c.extend([
                            LocalGet(1),
                            RefIsNull,
                            If(BlockType::Result(PAYLOAD)),
                            lit!(""),
                            Else,
                        ]);
                        put!("oldValue", OBJ, LocalGet(1));
                        c.extend([
                            LocalGet(1),
                            call!("java/lang/Object", "toString", READ_TEXT),
                            End,
                            call!(INPUT, "setText", WRITE_TEXT),
                        ]);
                    }
                    "getItem" => {
                        locals.push(PAYLOAD);
                        c.extend([call!(INPUT, "getText", READ_TEXT), LocalSet(1)]);
                        get!("oldValue", OBJ);
                        c.extend([RefIsNull, I32Eqz, If(EMPTY), LocalGet(1)]);
                        get!("oldValue", OBJ);
                        c.extend([
                            call!("java/lang/Object", "toString", READ_TEXT),
                            call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                            If(EMPTY),
                        ]);
                        get!("oldValue", OBJ);
                        c.extend([Return, End, End, LocalGet(1)]);
                    }
                    "selectAll" => c.push(call!(INPUT, key, d)),
                    _ => c.extend([LocalGet(1), call!(INPUT, key, d)]),
                }
            }
        }
    } else if let Some(&(prop, name, ty)) = PROPS.iter().find(|(p, _, _)| {
        key.strip_prefix("get")
            .or_else(|| key.strip_prefix("is"))
            .or_else(|| key.strip_prefix("set"))
            == Some(*p)
    }) {
        get!(name, ty);
        if key.starts_with("set") {
            let primitive = matches!(ty, "Z" | "I");
            locals.push(if primitive { ValType::I32 } else { PAYLOAD });
            c.push(LocalSet(2));
            if matches!(prop, "Editor" | "Model") {
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(0),
                    if prop == "Model" {
                        call!(MODEL, "removeListDataListener", LISTEN)
                    } else {
                        call!(EDITOR, "removeActionListener", ACT)
                    },
                    End,
                ]);
            }
            put!(name, ty, LocalGet(1));
            if prop == "Editor" {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(0),
                    call!(EDITOR, "addActionListener", ACT),
                    End,
                ]);
            }
            if prop == "Model" {
                locals.extend([PAYLOAD, PAYLOAD]);
                nonnull(1, l, &mut c);
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    call!(MODEL, "addListDataListener", LISTEN),
                ]);
                get!("selectedItemReminder", OBJ);
                c.extend([
                    LocalSet(3),
                    LocalGet(1),
                    call!(MODEL, "getSelectedItem", GET),
                    LocalSet(4),
                ]);
                put!("selectedItemReminder", OBJ, LocalGet(4));
            }
            if !matches!(prop, "KeySelectionManager" | "ActionCommand") {
                let change = if primitive {
                    format!("(Ljava/lang/String;{ty}{ty})V")
                } else {
                    CHANGE.into()
                };
                let property = format!("{}{}", prop[..1].to_ascii_lowercase(), &prop[1..]);
                c.extend([
                    LocalGet(0),
                    lit!(property),
                    LocalGet(2),
                    LocalGet(1),
                    call!(COMPONENT, "firePropertyChange", &change),
                ]);
            }
            if prop == "Model" {
                c.extend([LocalGet(2), RefIsNull, If(EMPTY), Return, End]);
                for (n, state) in [(3, 2), (4, 1)] {
                    get!("dataModel", MD);
                    c.extend([LocalGet(1), RefEq, I32Eqz, If(EMPTY), Return, End]);
                    get!("selectedItemReminder", OBJ);
                    c.extend([LocalGet(4), RefEq, I32Eqz, If(EMPTY), Return, End]);
                    if n == 3 {
                        c.extend([
                            LocalGet(3),
                            LocalGet(4),
                            RefEq,
                            If(EMPTY),
                            Return,
                            End,
                            LocalGet(3),
                            RefIsNull,
                            I32Eqz,
                            If(EMPTY),
                            LocalGet(3),
                            LocalGet(4),
                            call!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                            If(EMPTY),
                            Return,
                            End,
                            End,
                        ]);
                    }
                    c.extend([
                        LocalGet(n),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(0),
                        LocalGet(n),
                        I32Const(state),
                        call!(BOX, "dispatchItem", "(Ljava/lang/Object;I)V"),
                        End,
                    ]);
                }
            }
            if prop == "Renderer" {
                c.extend([
                    LocalGet(0),
                    call!("java/awt/Component", "invalidate", "()V"),
                ]);
            }
        }
    } else {
        match key {
            "<init>" => {
                parent!(COMPONENT);
                put!("maximumRowCount", "I", I32Const(8));
                put!(
                    "actionCommand",
                    "Ljava/lang/String;",
                    lit!("comboBoxChanged")
                );
                let light = l.call(
                    class,
                    &method(POPUP_MENU, "getDefaultLightWeightPopupEnabled", "()Z"),
                    false,
                )?;
                put!("lightWeightPopupEnabled", "Z", Call(light));
                if d == "()V" || d == "([Ljava/lang/Object;)V" || d == "(Ljava/util/Vector;)V" {
                    locals.push(PAYLOAD);
                    if d == "()V" {
                        init!(COMBO, d, next);
                    } else {
                        init!(COMBO, d, next, LocalGet(1));
                    }
                    c.extend([LocalGet(0), LocalGet(next)]);
                } else {
                    c.extend([LocalGet(0), LocalGet(1)]);
                }
                c.extend([
                    call!(BOX, "setModel", "(Ljavax/swing/ComboBoxModel;)V"),
                    LocalGet(0),
                    call!(BOX, "updateUI", "()V"),
                ]);
            }
            "getUIClassID" => c.push(lit!("ComboBoxUI")),
            "getUI" if d == UI_GET => field(
                class,
                slot(
                    l,
                    class,
                    m,
                    COMPONENT,
                    "ui",
                    "Ljavax/swing/plaf/ComponentUI;",
                )?,
                0,
                &mut c,
            ),
            "getUI" => c.extend([LocalGet(0), call!(BOX, key, UI_GET)]),
            "setUI" => c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(
                        class,
                        &method(COMPONENT, "setUI", "(Ljavax/swing/plaf/ComponentUI;)V"),
                        false,
                    )?
                    .0,
                ),
            ]),
            "updateUI" => c.extend([
                LocalGet(0),
                LocalGet(0),
                Call(l.call(class, &method(laf::MANAGER, "getUI", laf::GET_UI), false)?),
                call!(BOX, "setUI", UI_SET),
            ]),
            "setEnabled" => c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(l.special_call(class, &method(COMPONENT, key, d), false)?.0),
            ]),
            "showPopup" | "hidePopup" => c.extend([
                LocalGet(0),
                I32Const(i32::from(key == "showPopup")),
                call!(BOX, "setPopupVisible", "(Z)V"),
            ]),
            "setPopupVisible" | "isPopupVisible" => {
                c.extend([LocalGet(0), call!(BOX, "getUI", UI_GET), LocalGet(0)]);
                if key == "setPopupVisible" {
                    c.extend([LocalGet(1), call!(UI, key, "(Ljavax/swing/JComboBox;Z)V")]);
                } else {
                    c.push(call!(UI, key, "(Ljavax/swing/JComboBox;)Z"));
                }
            }
            "createDefaultKeySelectionManager" => {
                locals.push(PAYLOAD);
                init!(DEFAULT_MANAGER, "()V", 1);
                c.push(LocalGet(1));
            }
            "selectWithKeyChar" => {
                locals.extend([PAYLOAD, ValType::I32]);
                get!("keySelectionManager", KEY);
                c.extend([
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    call!(
                        BOX,
                        "createDefaultKeySelectionManager",
                        "()Ljavax/swing/JComboBox$KeySelectionManager;"
                    ),
                    LocalSet(2),
                ]);
                put!("keySelectionManager", KEY, LocalGet(2));
                c.push(End);
                get!("keySelectionManager", KEY);
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    call!(BOX, "getModel", "()Ljavax/swing/ComboBoxModel;"),
                    call!(MANAGER, "selectionForKey", SELECT),
                    LocalTee(3),
                    I32Const(-1),
                    I32Ne,
                    If(BlockType::Result(ValType::I32)),
                    LocalGet(0),
                    LocalGet(3),
                    call!(BOX, "setSelectedIndex", "(I)V"),
                    I32Const(1),
                    Else,
                    I32Const(0),
                    End,
                ]);
            }
            "setEditorItem" => c.extend([
                LocalGet(0),
                call!(BOX, "getEditor", "()Ljavax/swing/ComboBoxEditor;"),
                LocalGet(1),
                call!(EDITOR, "setItem", PUT),
            ]),
            "configureEditor" => {
                c.extend([LocalGet(1), LocalGet(2), call!(EDITOR, "setItem", PUT)])
            }
            "getSelectedIndex"
            | "setSelectedItem"
            | "selectedItemChanged"
            | "intervalAdded"
            | "intervalRemoved"
            | "contentsChanged" => {
                let op = match key {
                    "getSelectedIndex" => 0,
                    "setSelectedItem" => 1,
                    "selectedItemChanged" => 2,
                    "intervalAdded" => 3,
                    _ => 4,
                };
                c.extend([
                    I32Const(op),
                    LocalGet(0),
                    if op == 1 {
                        LocalGet(1)
                    } else {
                        RefNull(NULL_REF)
                    },
                ]);
                for (name, ty) in [
                    ("dataModel", MD),
                    ("selectedItemReminder", OBJ),
                    ("selectingItem", "Z"),
                ] {
                    c.push(I32Const(slot(l, class, m, BOX, name, ty)? as i32));
                }
                for (ty, k, desc) in [
                    (MODEL, "getSize", "()I"),
                    (MODEL, "getElementAt", AT),
                    ("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                    (BOX, "isEditable", "()Z"),
                    (BOX, "setEditorItem", PUT),
                    (MODEL, "getSelectedItem", GET),
                    (MODEL, "setSelectedItem", PUT),
                    (BOX, "selectedItemChanged", "()V"),
                    (BOX, "dispatchItem", "(Ljava/lang/Object;I)V"),
                    (BOX, "fireActionEvent", "()V"),
                ] {
                    c.push(RefFunc(vf!(ty, k, desc)));
                }
                c.push(Call(l.import(Import::SwingComboSelection)));
                if op != 0 {
                    c.push(Drop);
                }
            }
            "getSelectedItem" | "getItemCount" | "getItemAt" => {
                get!("dataModel", MD);
                match key {
                    "getItemCount" => c.push(call!(MODEL, "getSize", "()I")),
                    "getItemAt" => c.extend([LocalGet(1), call!(MODEL, "getElementAt", AT)]),
                    _ => c.push(call!(MODEL, key, d)),
                }
            }
            "getSelectedObjects" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                let array = l.classes.load("[Ljava/lang/Object;")?;
                c.extend([
                    LocalGet(0),
                    call!(BOX, "getSelectedItem", GET),
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    l.new_array(array),
                    LocalSet(2),
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    cast(array),
                    I32Const(0),
                    LocalGet(1),
                    ArraySet(array),
                    End,
                    LocalGet(2),
                ]);
            }
            "setSelectedIndex" => {
                locals.push(ValType::I32);
                get!("dataModel", MD);
                c.extend([
                    call!(MODEL, "getSize", "()I"),
                    LocalSet(2),
                    LocalGet(1),
                    I32Const(-1),
                    I32LtS,
                    LocalGet(1),
                    LocalGet(2),
                    I32GeS,
                    I32Or,
                    If(EMPTY),
                ]);
                let msg = lit!("setSelectedIndex: index out of bounds");
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    msg,
                    &mut c,
                );
                c.extend([
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    I32Const(-1),
                    I32Eq,
                    If(BlockType::Result(PAYLOAD)),
                    RefNull(NULL_REF),
                    Else,
                ]);
                get!("dataModel", MD);
                c.extend([
                    LocalGet(1),
                    call!(MODEL, "getElementAt", AT),
                    End,
                    call!(BOX, "setSelectedItem", PUT),
                ]);
            }
            "addItem" | "removeItem" | "insertItemAt" | "removeItemAt" | "removeAllItems" => {
                let id = l.classes.load(MUTABLE)?;
                c.push(Call(l.class_mirror(id).1));
                get!("dataModel", MD);
                c.extend([
                    call!("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                    I32Eqz,
                    If(EMPTY),
                ]);
                let msg = lit!("Cannot use this method with a non-Mutable data model.");
                exceptions::throw_new_with_message(
                    l.exception(Builtin::RuntimeException),
                    msg,
                    &mut c,
                );
                c.push(End);
                get!("dataModel", MD);
                if key == "removeAllItems" {
                    locals.extend([PAYLOAD, ValType::I32]);
                    c.extend([
                        LocalTee(1),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(COMBO)?)),
                        If(EMPTY),
                        LocalGet(1),
                        call!(COMBO, "removeAllElements", "()V"),
                        Else,
                        LocalGet(1),
                        call!(MODEL, "getSize", "()I"),
                        LocalSet(2),
                        Block(EMPTY),
                        Loop(EMPTY),
                        LocalGet(2),
                        I32Eqz,
                        BrIf(1),
                        LocalGet(1),
                        LocalGet(1),
                        I32Const(0),
                        call!(MODEL, "getElementAt", AT),
                        call!(MUTABLE, "removeElement", PUT),
                        LocalGet(2),
                        I32Const(1),
                        I32Sub,
                        LocalSet(2),
                        Br(0),
                        End,
                        End,
                        End,
                    ]);
                    put!("selectedItemReminder", OBJ, RefNull(NULL_REF));
                    c.extend([
                        LocalGet(0),
                        call!(BOX, "isEditable", "()Z"),
                        If(EMPTY),
                        LocalGet(0),
                        RefNull(NULL_REF),
                        call!(BOX, "setEditorItem", PUT),
                        End,
                    ]);
                } else {
                    c.push(LocalGet(1));
                    if key == "insertItemAt" {
                        c.push(LocalGet(2));
                    }
                    c.push(call!(MUTABLE, &key.replace("Item", "Element"), d));
                }
            }
            "dispatchItem" => {
                locals.push(PAYLOAD);
                init!(
                    "java/awt/event/ItemEvent",
                    "(Ljava/awt/ItemSelectable;ILjava/lang/Object;I)V",
                    3,
                    LocalGet(0),
                    I32Const(701),
                    LocalGet(1),
                    LocalGet(2)
                );
                c.extend([
                    LocalGet(0),
                    LocalGet(3),
                    call!(BOX, "fireItemStateChanged", "(Ljava/awt/event/ItemEvent;)V"),
                ]);
            }
            "actionPerformed" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    I32Const(0),
                    call!(BOX, "setPopupVisible", "(Z)V"),
                    LocalGet(0),
                    call!(BOX, "getModel", "()Ljavax/swing/ComboBoxModel;"),
                    LocalGet(0),
                    call!(BOX, "getEditor", "()Ljavax/swing/ComboBoxEditor;"),
                    call!(EDITOR, "getItem", GET),
                    call!(MODEL, "setSelectedItem", PUT),
                    LocalGet(0),
                    call!(BOX, "getActionCommand", READ_TEXT),
                    LocalSet(2),
                    LocalGet(0),
                    lit!("comboBoxEdited"),
                    call!(BOX, "setActionCommand", WRITE_TEXT),
                    LocalGet(0),
                    call!(BOX, "fireActionEvent", "()V"),
                    LocalGet(0),
                    LocalGet(2),
                    call!(BOX, "setActionCommand", WRITE_TEXT),
                ]);
            }
            "fireActionEvent" => {
                get!("firingActionEvent", "Z");
                c.extend([If(EMPTY), Return, End]);
                put!("firingActionEvent", "Z", I32Const(1));
                locals.push(PAYLOAD);
                init!(
                    "java/awt/event/ActionEvent",
                    "(Ljava/lang/Object;ILjava/lang/String;)V",
                    1,
                    LocalGet(0),
                    I32Const(1001),
                    LocalGet(0),
                    call!(BOX, "getActionCommand", READ_TEXT)
                );
                let reflect = "java/lang/reflect/Array";
                c.extend([
                    LocalGet(0),
                    call!(
                        BOX,
                        "getActionListeners",
                        "()[Ljava/awt/event/ActionListener;"
                    ),
                    LocalGet(1),
                    RefFunc(l.call(
                        class,
                        &method(reflect, "getLength", "(Ljava/lang/Object;)I"),
                        false,
                    )?),
                    RefFunc(l.call(
                        class,
                        &method(reflect, "get", "(Ljava/lang/Object;I)Ljava/lang/Object;"),
                        false,
                    )?),
                    RefFunc(vf!(
                        "java/awt/event/ActionListener",
                        "actionPerformed",
                        "(Ljava/awt/event/ActionEvent;)V"
                    )),
                    Call(l.import(Import::SwingMenuDispatch)),
                ]);
                put!("firingActionEvent", "Z", I32Const(0));
            }
            _ => {
                let (listener, event, create) = if key.contains("Action") {
                    (
                        "java/awt/event/ActionListener",
                        "java/awt/event/ActionEvent",
                        false,
                    )
                } else if key.contains("PopupMenu") {
                    (
                        "javax/swing/event/PopupMenuListener",
                        "javax/swing/event/PopupMenuEvent",
                        true,
                    )
                } else {
                    (
                        "java/awt/event/ItemListener",
                        "java/awt/event/ItemEvent",
                        false,
                    )
                };
                return super::event_dispatch::bind(
                    l, class, m, c, COMPONENT, listener, event, create, None,
                );
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
