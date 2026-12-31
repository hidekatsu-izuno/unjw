use super::*;
pub const EDITOR_BASE: &str = "javax/swing/AbstractCellEditor";
pub const UNSUPPORTED: &str = "javax/swing/UnsupportedLookAndFeelException";
pub const CONTAINER_ANNOTATION: &str = "javax/swing/SwingContainer";

pub(super) fn declare(f: &mut Definition, name: &str) {
    if name == UNSUPPORTED {
        f.super_class = Some("java/lang/Exception".into());
        f.declare_method(PUBLIC | NATIVE, "<init>", "(Ljava/lang/String;)V");
        return;
    }
    if name == CONTAINER_ANNOTATION {
        return container_annotation::declare(f);
    }
    f.access |= ABSTRACT;
    f.interfaces
        .extend([column::CELL.into(), "java/io/Serializable".into()]);
    f.declare_field(PROTECTED, "listenerList", component_events::LISTENER_TYPE);
    f.declare_field(
        PROTECTED | TRANSIENT,
        "changeEvent",
        "Ljavax/swing/event/ChangeEvent;",
    );
    for k in ["<init>", "fireEditingStopped", "fireEditingCanceled"] {
        f.declare_method(PROTECTED | NATIVE, k, "()V");
    }
    for (k, d) in [
        ("stopCellEditing", "()Z"),
        ("cancelCellEditing", "()V"),
        ("isCellEditable", "(Ljava/util/EventObject;)Z"),
        ("shouldSelectCell", "(Ljava/util/EventObject;)Z"),
        (
            "addCellEditorListener",
            "(Ljavax/swing/event/CellEditorListener;)V",
        ),
        (
            "removeCellEditorListener",
            "(Ljavax/swing/event/CellEditorListener;)V",
        ),
        (
            "getCellEditorListeners",
            "()[Ljavax/swing/event/CellEditorListener;",
        ),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}

pub const DEFAULT: &str = "javax/swing/DefaultCellEditor";
pub const DELEGATE: &str = "javax/swing/DefaultCellEditor$EditorDelegate";
pub const TEXT_DELEGATE: &str = "javax/swing/DefaultCellEditor$1";
pub const CHECK_DELEGATE: &str = "javax/swing/DefaultCellEditor$2";
pub const COMBO_DELEGATE: &str = "javax/swing/DefaultCellEditor$3";
pub const DELEGATE_TYPE: &str = "Ljavax/swing/DefaultCellEditor$EditorDelegate;";
pub const OWNER_TYPE: &str = "Ljavax/swing/DefaultCellEditor;";
pub const DELEGATE_CTOR: &str = "(Ljavax/swing/DefaultCellEditor;)V";
pub const READ_VALUE: &str = "()Ljava/lang/Object;";
pub const SET_VALUE: &str = "(Ljava/lang/Object;)V";
pub const ON_EVENT: &str = "(Ljava/util/EventObject;)Z";
pub const FROM_TABLE: &str = "(Ljavax/swing/JTable;Ljava/lang/Object;ZII)Ljava/awt/Component;";
pub const FROM_TREE: &str = "(Ljavax/swing/JTree;Ljava/lang/Object;ZZZI)Ljava/awt/Component;";
pub const COMPONENT_TYPE: &str = "Ljavax/swing/JComponent;";
pub const CTORS: [(&str, &str, &str); 3] = [
    ("(Ljavax/swing/JTextField;)V", text::INPUT, TEXT_DELEGATE),
    (
        "(Ljavax/swing/JCheckBox;)V",
        component::CHECK,
        CHECK_DELEGATE,
    ),
    ("(Ljavax/swing/JComboBox;)V", combo::BOX, COMBO_DELEGATE),
];
pub fn binding(name: &str) -> bool {
    matches!(
        name,
        DEFAULT | DELEGATE | TEXT_DELEGATE | CHECK_DELEGATE | COMBO_DELEGATE
    )
}
pub(super) fn default_editor(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == DEFAULT {
        f.super_class = Some(EDITOR_BASE.into());
        f.interfaces.extend([
            column::EDITOR.into(),
            "javax/swing/tree/TreeCellEditor".into(),
        ]);
        f.declare_field(PROTECTED, "editorComponent", COMPONENT_TYPE);
        f.declare_field(PROTECTED, "delegate", DELEGATE_TYPE);
        f.declare_field(PROTECTED, "clickCountToStart", "I");
        for (desc, _, _) in CTORS {
            f.declare_method(a, "<init>", desc);
        }
        for (k, d) in [
            ("getComponent", "()Ljava/awt/Component;"),
            ("getClickCountToStart", "()I"),
            ("setClickCountToStart", "(I)V"),
            ("getTableCellEditorComponent", FROM_TABLE),
            ("getTreeCellEditorComponent", FROM_TREE),
        ] {
            f.declare_method(a, k, d);
        }
    } else {
        f.declare_method(
            if name == DELEGATE {
                PROTECTED | NATIVE
            } else {
                NATIVE
            },
            "<init>",
            DELEGATE_CTOR,
        );
        f.declare_method(a, "setValue", SET_VALUE);
        if name == DELEGATE {
            f.interfaces.extend(
                [
                    "java/awt/event/ActionListener",
                    "java/awt/event/ItemListener",
                    "java/io/Serializable",
                ]
                .map(String::from),
            );
            f.declare_field(PROTECTED, "value", "Ljava/lang/Object;");
            f.declare_field(FINAL, "editor", OWNER_TYPE);
            f.declare_method(a, "startCellEditing", ON_EVENT);
            f.declare_method(a, "itemStateChanged", "(Ljava/awt/event/ItemEvent;)V");
        } else {
            f.super_class = Some(DELEGATE.into());
            f.declare_field(FINAL, "component", COMPONENT_TYPE);
        }
        if name == DELEGATE || name == COMBO_DELEGATE {
            f.declare_method(a, "actionPerformed", button::ACTION_DESC);
        }
    }
    f.declare_method(a, "getCellEditorValue", READ_VALUE);
    if matches!(name, DELEGATE | DEFAULT | COMBO_DELEGATE) {
        f.declare_method(a, "shouldSelectCell", ON_EVENT);
        f.declare_method(a, "stopCellEditing", "()Z");
    }
    if matches!(name, DELEGATE | DEFAULT) {
        f.declare_method(a, "cancelCellEditing", "()V");
        f.declare_method(a, "isCellEditable", ON_EVENT);
    }
}
