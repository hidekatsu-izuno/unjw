//! JComboBox and the editor/renderer installed by the local delegates.
use super::*;
pub mod popup;
pub mod synth;
pub mod ui;
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicComboPopup$Handler";
pub const HANDLER_TYPE: &str = "Ljavax/swing/plaf/basic/BasicComboPopup$Handler;";
pub const POPUP_OWNER: &str = "Ljavax/swing/plaf/basic/BasicComboPopup;";
pub const HANDLER_CTOR: &str = "(Ljavax/swing/plaf/basic/BasicComboPopup;)V";
pub const POPUP: &str = "javax/swing/plaf/basic/BasicComboPopup";
pub const POPUP_API: &str = "javax/swing/plaf/basic/ComboPopup";
pub const POPUP_TYPE: &str = "Ljavax/swing/plaf/basic/ComboPopup;";
pub const READ_POPUP: &str = "()Ljavax/swing/plaf/basic/ComboPopup;";
pub const BOX_TYPE: &str = "Ljavax/swing/JComboBox;";
pub const POPUP_INIT: &str = "(Ljavax/swing/JComboBox;)V";
pub const POPUP_METHODS: &[(&str, &str)] = &[
    ("show", "()V"),
    ("hide", "()V"),
    ("isVisible", "()Z"),
    ("getList", "()Ljavax/swing/JList;"),
    ("getMouseListener", "()Ljava/awt/event/MouseListener;"),
    (
        "getMouseMotionListener",
        "()Ljava/awt/event/MouseMotionListener;",
    ),
    ("getKeyListener", "()Ljava/awt/event/KeyListener;"),
    ("uninstallingUI", "()V"),
];
pub const ANCESTOR_HANDLER: &str = "javax/swing/JComboBox$1";
pub const ANCESTOR_CTOR: &str = "(Ljavax/swing/JComboBox;)V";
pub const BOX: &str = "javax/swing/JComboBox";
pub const RELAY: &str = "javax/swing/JComboBox$ComboBoxActionPropertyChangeListener";
pub const MODEL: &str = "javax/swing/ComboBoxModel";
pub const MUTABLE: &str = "javax/swing/MutableComboBoxModel";
pub const EDITOR: &str = "javax/swing/ComboBoxEditor";
pub const MANAGER: &str = "javax/swing/JComboBox$KeySelectionManager";
pub const DEFAULT_MANAGER: &str = "javax/swing/JComboBox$DefaultKeySelectionManager";
pub const UI: &str = "javax/swing/plaf/ComboBoxUI";
pub const BASIC: &str = "javax/swing/plaf/basic/BasicComboBoxUI";
pub const METAL: &str = "javax/swing/plaf/metal/MetalComboBoxUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthComboBoxUI";
pub const RENDERER: &str = "javax/swing/plaf/basic/BasicComboBoxRenderer";
pub const RENDER_RESOURCE: &str = "javax/swing/plaf/basic/BasicComboBoxRenderer$UIResource";
pub const BASIC_EDITOR: &str = "javax/swing/plaf/basic/BasicComboBoxEditor";
pub const BASIC_RESOURCE: &str = "javax/swing/plaf/basic/BasicComboBoxEditor$UIResource";
pub const METAL_INPUT: &str = "javax/swing/plaf/metal/MetalComboBoxEditor$1";
pub const METAL_BORDER: &str = "javax/swing/plaf/metal/MetalComboBoxEditor$EditorBorder";
pub const METAL_EDITOR: &str = "javax/swing/plaf/metal/MetalComboBoxEditor";
pub const METAL_RESOURCE: &str = "javax/swing/plaf/metal/MetalComboBoxEditor$UIResource";
pub const MD: &str = "Ljavax/swing/ComboBoxModel;";
pub const ED: &str = "Ljavax/swing/ComboBoxEditor;";
pub const OBJ: &str = "Ljava/lang/Object;";
pub const KEY: &str = "Ljavax/swing/JComboBox$KeySelectionManager;";
pub const PUT: &str = "(Ljava/lang/Object;)V";
pub const GET: &str = "()Ljava/lang/Object;";
pub const AT: &str = "(I)Ljava/lang/Object;";
pub const ACT: &str = "(Ljava/awt/event/ActionListener;)V";
pub const SELECT: &str = "(CLjavax/swing/ComboBoxModel;)I";
pub const UI_GET: &str = "()Ljavax/swing/plaf/ComboBoxUI;";
pub const UI_SET: &str = "(Ljavax/swing/plaf/ComboBoxUI;)V";
pub const PROPS: [(&str, &str, &str); 9] = [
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
pub fn binding(name: &str) -> bool {
    synth::binding(name)
        || ui::binding(name)
        || popup::binding(name)
        || matches!(
            name,
            BOX | ANCESTOR_HANDLER
                | POPUP
                | HANDLER
                | RELAY
                | DEFAULT_MANAGER
                | RENDERER
                | RENDER_RESOURCE
                | BASIC_EDITOR
                | BASIC_RESOURCE
                | METAL_INPUT
                | METAL_BORDER
                | METAL_EDITOR
                | METAL_RESOURCE
        )
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    if synth::binding(name) {
        return synth::declare(f, name);
    }
    if ui::binding(name) {
        return ui::declare(f, name);
    }
    if popup::binding(name) {
        return popup::declare(f, name);
    }
    if name == POPUP {
        popup::declare(f, name);
    }
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if name == ANCESTOR_HANDLER {
        f.interfaces.push(component_events::ANCESTOR.into());
        f.declare_field(FINAL, "comboBox", BOX_TYPE);
        f.declare_method(NATIVE, "<init>", ANCESTOR_CTOR);
        for k in ["ancestorAdded", "ancestorMoved", "ancestorRemoved"] {
            f.declare_method(a, k, "(Ljavax/swing/event/AncestorEvent;)V");
        }
        return;
    }
    if name == HANDLER {
        f.interfaces.extend(
            [
                "java/beans/PropertyChangeListener",
                "java/awt/event/ItemListener",
                "java/awt/event/MouseListener",
                "java/awt/event/MouseMotionListener",
                "java/io/Serializable",
            ]
            .map(String::from),
        );
        f.declare_field(FINAL, "popup", POPUP_OWNER);
        f.declare_method(NATIVE, "<init>", HANDLER_CTOR);
        f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
        f.declare_method(a, "itemStateChanged", "(Ljava/awt/event/ItemEvent;)V");
        for key in [
            "mouseEntered",
            "mouseExited",
            "mouseClicked",
            "mousePressed",
            "mouseReleased",
            "mouseDragged",
            "mouseMoved",
        ] {
            f.declare_method(a, key, "(Ljava/awt/event/MouseEvent;)V");
        }
        return;
    }
    if name == POPUP {
        f.declare_field(PRIVATE, "handler", HANDLER_TYPE);
        for &(k, d) in &POPUP_METHODS[4..7] {
            f.declare_field(
                PROTECTED,
                &format!("{}{}", k[3..4].to_lowercase(), &k[4..]),
                &d[2..],
            );
            f.declare_method(p, &k.replace("get", "create"), d);
        }
        f.super_class = Some(component::POPUP_MENU.into());
        f.interfaces.push(POPUP_API.into());
        f.declare_field(PROTECTED, "comboBox", BOX_TYPE);
        f.declare_field(PROTECTED, "list", jlist::LTYPE);
        f.declare_field(PROTECTED, "scroller", scroll::PANE_TYPE);
        f.declare_method(a, "<init>", POPUP_INIT);
        for &(k, d) in POPUP_METHODS {
            if k != "isVisible" {
                f.declare_method(a, k, d);
            }
        }
        for (k, d) in [
            ("createList", "()Ljavax/swing/JList;"),
            ("configureList", "()V"),
            ("createScroller", "()Ljavax/swing/JScrollPane;"),
            ("configureScroller", "()V"),
            ("configurePopup", "()V"),
        ] {
            f.declare_method(p, k, d);
        }
        f.declare_method(a, "isFocusTraversable", "()Z");
        return;
    }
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
                f.declare_field(
                    PROTECTED | STATIC,
                    "noFocusBorder",
                    "Ljavax/swing/border/Border;",
                );
                f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
                f.declare_method(a, "getPreferredSize", "()Ljava/awt/Dimension;");
                f.interfaces.extend([
                    "javax/swing/ListCellRenderer".into(),
                    "java/io/Serializable".into(),
                ]);
                f.declare_method(a, "getListCellRendererComponent", jlist::RENDER);
            }
            RENDER_RESOURCE => f.super_class = Some(RENDERER.into()),
            BASIC_RESOURCE => f.super_class = Some(BASIC_EDITOR.into()),
            METAL_INPUT => {
                f.super_class = Some(text::INPUT.into());
                f.declare_method(a, "setText", "(Ljava/lang/String;)V");
                for key in ["getPreferredSize", "getMinimumSize"] {
                    f.declare_method(a, key, "()Ljava/awt/Dimension;");
                }
            }
            METAL_BORDER => {
                f.super_class = Some(resources::ABSTRACT_BORDER.into());
                f.declare_method(a, "paintBorder", resources::PAINT_EDGE);
                f.declare_method(a, "getBorderInsets", resources::FILL_INSETS);
            }
            METAL_EDITOR => {
                f.super_class = Some(BASIC_EDITOR.into());
                f.declare_field(
                    PROTECTED | STATIC,
                    "editorBorderInsets",
                    "Ljava/awt/Insets;",
                );
                f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            }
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
    f.declare_method(p, "installAncestorListener", "()V");
    f.declare_method(PUBLIC | NATIVE, "processKeyEvent", keyboard::KEY_EVENT);
    f.declare_method(PROTECTED | NATIVE, "processKeyBinding", keyboard::BINDING);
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
    f.declare_field(0, "preparingPopup", "Z");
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
