//! JComboBox and the editor/renderer installed by the local delegates.
use super::*;
pub(crate) const BOX: &str = "javax/swing/JComboBox";
pub(crate) const RELAY: &str = "javax/swing/JComboBox$ComboBoxActionPropertyChangeListener";
pub(crate) const MODEL: &str = "javax/swing/ComboBoxModel";
pub(crate) const MUTABLE: &str = "javax/swing/MutableComboBoxModel";
pub(crate) const EDITOR: &str = "javax/swing/ComboBoxEditor";
pub(crate) const MANAGER: &str = "javax/swing/JComboBox$KeySelectionManager";
pub(crate) const DEFAULT_MANAGER: &str = "javax/swing/JComboBox$DefaultKeySelectionManager";
pub(crate) const UI: &str = "javax/swing/plaf/ComboBoxUI";
pub(crate) const BASIC: &str = "javax/swing/plaf/basic/BasicComboBoxUI";
pub(crate) const METAL: &str = "javax/swing/plaf/metal/MetalComboBoxUI";
pub(crate) const SYNTH: &str = "javax/swing/plaf/synth/SynthComboBoxUI";
pub(crate) const RENDERER: &str = "javax/swing/plaf/basic/BasicComboBoxRenderer";
pub(crate) const RENDER_RESOURCE: &str = "javax/swing/plaf/basic/BasicComboBoxRenderer$UIResource";
pub(crate) const BASIC_EDITOR: &str = "javax/swing/plaf/basic/BasicComboBoxEditor";
pub(crate) const BASIC_RESOURCE: &str = "javax/swing/plaf/basic/BasicComboBoxEditor$UIResource";
pub(crate) const METAL_EDITOR: &str = "javax/swing/plaf/metal/MetalComboBoxEditor";
pub(crate) const METAL_RESOURCE: &str = "javax/swing/plaf/metal/MetalComboBoxEditor$UIResource";
pub(crate) const MD: &str = "Ljavax/swing/ComboBoxModel;";
pub(crate) const ED: &str = "Ljavax/swing/ComboBoxEditor;";
pub(crate) const OBJ: &str = "Ljava/lang/Object;";
pub(crate) const KEY: &str = "Ljavax/swing/JComboBox$KeySelectionManager;";
pub(crate) const PUT: &str = "(Ljava/lang/Object;)V";
pub(crate) const GET: &str = "()Ljava/lang/Object;";
pub(crate) const AT: &str = "(I)Ljava/lang/Object;";
pub(crate) const ACT: &str = "(Ljava/awt/event/ActionListener;)V";
pub(crate) const SELECT: &str = "(CLjavax/swing/ComboBoxModel;)I";
pub(crate) const UI_GET: &str = "()Ljavax/swing/plaf/ComboBoxUI;";
pub(crate) const UI_SET: &str = "(Ljavax/swing/plaf/ComboBoxUI;)V";
pub(crate) const PROPS: [(&str, &str, &str); 9] = [
    ("Model", "dataModel", MD),
    ("Renderer", "renderer", "Ljavax/swing/ListCellRenderer;"),
    ("Editor", "editor", ED),
    ("Editable", "isEditable", "Z"),
    ("MaximumRowCount", "maximumRowCount", "I"),
    ("LightWeightPopupEnabled", "lightWeightPopupEnabled", "Z"),
    ("ActionCommand", "actionCommand", "Ljava/lang/String;"),
    ("KeySelectionManager", "keySelectionManager", KEY),
    ("PrototypeDisplayValue", "prototypeDisplayValue", OBJ),
];
pub(crate) fn binding(name: &str) -> bool {
    matches!(
        name,
        BOX | RELAY
            | DEFAULT_MANAGER
            | RENDERER
            | RENDER_RESOURCE
            | BASIC_EDITOR
            | BASIC_RESOURCE
            | METAL_EDITOR
            | METAL_RESOURCE
    )
}
pub(super) fn declare(f: &mut ClassFile, name: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if name == RELAY {
        f.interfaces
            .push("java/beans/PropertyChangeListener".into());
        f.declare_field(0, "button", "Ljavax/swing/JComboBox;");
        f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
        return;
    }
    f.declare_method(a, "<init>", "()V");
    if matches!(name, RENDER_RESOURCE | BASIC_RESOURCE | METAL_RESOURCE) {
        f.interfaces.push("javax/swing/plaf/UIResource".into());
    }
    if name != BOX {
        match name {
            DEFAULT_MANAGER => {
                f.interfaces
                    .extend([MANAGER.into(), "java/io/Serializable".into()]);
                f.declare_method(a, "selectionForKey", SELECT);
            }
            RENDERER => {
                f.super_class = Some(component::LABEL.into());
                f.interfaces.push("javax/swing/ListCellRenderer".into());
                f.declare_method(a, "getListCellRendererComponent", jlist::RENDER);
            }
            RENDER_RESOURCE => f.super_class = Some(RENDERER.into()),
            BASIC_RESOURCE | METAL_EDITOR => f.super_class = Some(BASIC_EDITOR.into()),
            METAL_RESOURCE => f.super_class = Some(METAL_EDITOR.into()),
            BASIC_EDITOR => {
                f.interfaces
                    .extend([EDITOR.into(), "java/awt/event/FocusListener".into()]);
                f.declare_field(PROTECTED, "editor", "Ljavax/swing/JTextField;");
                f.declare_field(PRIVATE, "oldValue", OBJ);
                f.declare_method(p, "createEditorComponent", "()Ljavax/swing/JTextField;");
                for (k, d) in [
                    ("getEditorComponent", "()Ljava/awt/Component;"),
                    ("setItem", PUT),
                    ("getItem", GET),
                    ("selectAll", "()V"),
                    ("addActionListener", ACT),
                    ("removeActionListener", ACT),
                    ("focusGained", "(Ljava/awt/event/FocusEvent;)V"),
                    ("focusLost", "(Ljava/awt/event/FocusEvent;)V"),
                ] {
                    f.declare_method(a, k, d);
                }
            }
            _ => unreachable!(),
        }
        return;
    }
    f.super_class = Some(component::COMPONENT.into());
    f.interfaces.extend([
        "java/awt/ItemSelectable".into(),
        list::DATA_LISTENER.into(),
        "java/awt/event/ActionListener".into(),
        "javax/accessibility/Accessible".into(),
    ]);
    component::declare_action(f);
    for (prop, field, desc) in PROPS {
        f.declare_field(
            if prop == "PrototypeDisplayValue" {
                PRIVATE
            } else {
                PROTECTED
            },
            field,
            desc,
        );
        let get = if desc == "Z" { "is" } else { "get" };
        f.declare_method(a, &format!("{get}{prop}"), &format!("(){desc}"));
        f.declare_method(a, &format!("set{prop}"), &format!("({desc})V"));
    }
    f.declare_field(PROTECTED, "selectedItemReminder", OBJ);
    for key in ["selectingItem", "firingActionEvent"] {
        f.declare_field(PRIVATE, key, "Z");
    }
    for d in [
        "(Ljavax/swing/ComboBoxModel;)V",
        "([Ljava/lang/Object;)V",
        "(Ljava/util/Vector;)V",
    ] {
        f.declare_method(a, "<init>", d);
    }
    for key in list::CALLBACKS {
        f.declare_method(a, key, "(Ljavax/swing/event/ListDataEvent;)V");
    }
    for (kind, dir) in [
        ("Action", "java/awt/event"),
        ("Item", "java/awt/event"),
        ("PopupMenu", "javax/swing/event"),
    ] {
        for k in ["add", "remove"] {
            f.declare_method(
                a,
                &format!("{k}{kind}Listener"),
                &format!("(L{dir}/{kind}Listener;)V"),
            );
        }
        f.declare_method(
            a,
            &format!("get{kind}Listeners"),
            &format!("()[L{dir}/{kind}Listener;"),
        );
    }
    for (key, d) in [
        ("getUI", UI_GET),
        ("setUI", UI_SET),
        ("getUIClassID", "()Ljava/lang/String;"),
        ("updateUI", "()V"),
        ("setSelectedItem", PUT),
        ("getSelectedItem", GET),
        ("setSelectedIndex", "(I)V"),
        ("getSelectedIndex", "()I"),
        ("getSelectedObjects", "()[Ljava/lang/Object;"),
        ("getItemCount", "()I"),
        ("getItemAt", AT),
        ("addItem", PUT),
        ("insertItemAt", "(Ljava/lang/Object;I)V"),
        ("removeItem", PUT),
        ("removeItemAt", "(I)V"),
        ("removeAllItems", "()V"),
        ("showPopup", "()V"),
        ("hidePopup", "()V"),
        ("setPopupVisible", "(Z)V"),
        ("isPopupVisible", "()Z"),
        ("firePopupMenuWillBecomeInvisible", "()V"),
        ("firePopupMenuWillBecomeVisible", "()V"),
        ("firePopupMenuCanceled", "()V"),
        ("selectWithKeyChar", "(C)Z"),
        ("actionPerformed", "(Ljava/awt/event/ActionEvent;)V"),
        (
            "configureEditor",
            "(Ljavax/swing/ComboBoxEditor;Ljava/lang/Object;)V",
        ),
        ("setEnabled", "(Z)V"),
    ] {
        f.declare_method(a, key, d);
    }
    f.declare_method(
        a | BRIDGE | SYNTHETIC,
        "getUI",
        "()Ljavax/swing/plaf/ComponentUI;",
    );
    for (key, d) in [
        (
            "createDefaultKeySelectionManager",
            "()Ljavax/swing/JComboBox$KeySelectionManager;",
        ),
        ("fireItemStateChanged", "(Ljava/awt/event/ItemEvent;)V"),
        ("fireActionEvent", "()V"),
        ("selectedItemChanged", "()V"),
    ] {
        f.declare_method(p, key, d);
    }
    f.declare_method(NATIVE, "setEditorItem", PUT);
    f.declare_method(NATIVE, "dispatchItem", "(Ljava/lang/Object;I)V");
}
