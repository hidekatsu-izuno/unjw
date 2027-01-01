use super::*;
pub mod delegate;
pub mod input;
pub const WIDGET: &str = "javax/swing/JList";
pub const LTYPE: &str = "Ljavax/swing/JList;";
pub const READ_MODEL: &str = "()Ljavax/swing/ListModel;";
pub const MODEL_API: &str = "javax/swing/ListModel";
pub const SEL: &str = "javax/swing/ListSelectionModel";
pub const READ_SEL: &str = "()Ljavax/swing/ListSelectionModel;";
pub const RELAY: &str = "javax/swing/JList$ListSelectionHandler";
pub const SUBSCRIBE: &str = "(Ljavax/swing/event/ListSelectionListener;)V";
pub const LISTENER: &str = "Ljavax/swing/event/ListSelectionListener;";
pub const BACKINGS: [&str; 3] = [
    "javax/swing/JList$1",
    "javax/swing/JList$2",
    "javax/swing/JList$3",
];
pub const OBJECTS: &str = "[Ljava/lang/Object;";
pub const VECTOR: &str = "Ljava/util/Vector;";
pub const TYPE_UI: &str = "javax/swing/plaf/ListUI";
pub const READ_UI: &str = "()Ljavax/swing/plaf/ListUI;";
pub const WRITE_UI: &str = "(Ljavax/swing/plaf/ListUI;)V";
pub const BASIC: &str = "javax/swing/plaf/basic/BasicListUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthListUI";
pub const RENDERER: &str = "javax/swing/DefaultListCellRenderer";
pub const RESOURCE: &str = "javax/swing/DefaultListCellRenderer$UIResource";
pub const RENDER: &str = "(Ljavax/swing/JList;Ljava/lang/Object;IZZ)Ljava/awt/Component;";
pub const PROPS: [(&str, &str); 8] = [
    ("FixedCellWidth", "I"),
    ("FixedCellHeight", "I"),
    ("VisibleRowCount", "I"),
    ("LayoutOrientation", "I"),
    ("SelectionBackground", "Ljava/awt/Color;"),
    ("SelectionForeground", "Ljava/awt/Color;"),
    ("CellRenderer", "Ljavax/swing/ListCellRenderer;"),
    ("PrototypeCellValue", "Ljava/lang/Object;"),
];
pub const GEOMETRY: [(&str, &str); 3] = [
    ("locationToIndex", "(Ljava/awt/Point;)I"),
    ("indexToLocation", "(I)Ljava/awt/Point;"),
    ("getCellBounds", "(II)Ljava/awt/Rectangle;"),
];
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicListUI$Handler";
pub const HANDLER_TYPE: &str = "Ljavax/swing/plaf/basic/BasicListUI$Handler;";
pub const BIAS: &str = "javax/swing/text/Position$Bias";
pub fn binding(name: &str) -> bool {
    delegate::binding(name)
        || matches!(
            name,
            WIDGET
                | HANDLER
                | input::events::FOCUS
                | input::events::MOUSE
                | input::ACTIONS
                | CHILD
                | RELAY
                | RENDERER
                | RESOURCE
                | BIAS
        )
        || BACKINGS.contains(&name)
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    if delegate::binding(name) {
        return delegate::declare(f, name);
    }
    let a = PUBLIC | NATIVE;
    if name == input::ACTIONS {
        return input::action(f);
    }
    if name == CHILD {
        return child(f);
    }
    if matches!(name, input::events::FOCUS | input::events::MOUSE) {
        return input::events::declare(f, name);
    }
    if name == HANDLER {
        input::events::declare(f, name);
        f.declare_field(0, "list", LTYPE);
        f.interfaces.extend([
            list::DATA_LISTENER.into(),
            "java/beans/PropertyChangeListener".into(),
        ]);
        for k in list::CALLBACKS {
            f.declare_method(a, k, "(Ljavax/swing/event/ListDataEvent;)V");
        }
        f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
        return;
    }
    if name == BIAS {
        f.access |= FINAL;
        for k in ["Forward", "Backward"] {
            f.declare_field(
                PUBLIC | STATIC | FINAL,
                k,
                "Ljavax/swing/text/Position$Bias;",
            );
        }
        f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
        f.declare_method(a, "toString", "()Ljava/lang/String;");
        return;
    }
    if name == RELAY {
        f.interfaces.extend([
            selection::SELECTION_LISTENER.into(),
            "java/io/Serializable".into(),
        ]);
        f.declare_field(0, "list", LTYPE);
        f.declare_method(a, "valueChanged", selection::CHANGED_DESC);
        return;
    }
    if let Some(i) = BACKINGS.iter().position(|s| *s == name) {
        f.super_class = Some(list::BASE.into());
        if i < 2 {
            f.declare_field(0, "items", [OBJECTS, VECTOR][i]);
        }
        f.declare_method(a, "getSize", "()I");
        f.declare_method(a, "getElementAt", "(I)Ljava/lang/Object;");
        return;
    }
    f.declare_method(a, "<init>", "()V");
    if name == RESOURCE {
        f.super_class = Some(RENDERER.into());
        f.interfaces.push(resources::RESOURCE.into());
        return;
    }
    if name == RENDERER {
        f.super_class = Some(component::LABEL.into());
        f.interfaces.extend([
            "javax/swing/ListCellRenderer".into(),
            "java/io/Serializable".into(),
        ]);
        f.declare_field(
            PROTECTED | STATIC,
            "noFocusBorder",
            "Ljavax/swing/border/Border;",
        );
        f.declare_method(a, "getListCellRendererComponent", RENDER);
        for k in ["validate", "invalidate", "repaint", "revalidate"] {
            f.declare_method(a, k, "()V");
        }
        f.declare_method(a, "repaint", "(JIIII)V");
        f.declare_method(a, "repaint", "(Ljava/awt/Rectangle;)V");
        f.declare_method(a, "isOpaque", "()Z");
        f.declare_method(a, "setIcon", "(Ljavax/swing/Icon;)V");
        for t in ["B", "C", "S", "I", "J", "F", "D", "Z"] {
            f.declare_method(
                a,
                "firePropertyChange",
                &format!("(Ljava/lang/String;{t}{t})V"),
            );
        }
        f.declare_method(
            PROTECTED | NATIVE,
            "firePropertyChange",
            "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V",
        );
        return;
    }
    f.super_class = Some(component::COMPONENT.into());
    f.interfaces.extend([
        "javax/swing/Scrollable".into(),
        "javax/accessibility/Accessible".into(),
    ]);
    for (i, k) in ["VERTICAL", "VERTICAL_WRAP", "HORIZONTAL_WRAP"]
        .into_iter()
        .enumerate()
    {
        let idx = f.literal(Literal::Integer(i as i32));
        f.declare_field(PUBLIC | STATIC | FINAL, k, "I");
        f.fields.last_mut().unwrap().constant = Some(idx);
    }
    for (k, t) in PROPS {
        f.declare_field(PRIVATE, k, t);
        f.declare_method(a, &format!("get{k}"), &format!("(){t}"));
        f.declare_method(a, &format!("set{k}"), &format!("({t})V"));
    }
    for (k, t) in [
        ("model", &READ_MODEL[2..]),
        ("selectionModel", &READ_SEL[2..]),
        ("relay", LISTENER),
        ("dropMode", "Ljavax/swing/DropMode;"),
        ("updating", "Z"),
    ] {
        f.declare_field(PRIVATE, k, t);
    }
    for (k, d) in GEOMETRY {
        f.declare_method(a, k, d);
    }
    for &(k, d) in crate::SELECTION_METHODS {
        if matches!(
            k,
            "getSelectedIndices"
                | "getMinSelectionIndex"
                | "getMaxSelectionIndex"
                | "getSelectionMode"
                | "getValueIsAdjusting"
                | "getAnchorSelectionIndex"
                | "getLeadSelectionIndex"
                | "isSelectionEmpty"
                | "isSelectedIndex"
                | "setSelectionMode"
                | "setValueIsAdjusting"
                | "clearSelection"
                | "setSelectionInterval"
                | "addSelectionInterval"
                | "removeSelectionInterval"
        ) {
            f.declare_method(a, k, d);
        }
    }
    for (k, d) in [
        ("<init>", "(Ljavax/swing/ListModel;)V"),
        ("<init>", "([Ljava/lang/Object;)V"),
        ("<init>", "(Ljava/util/Vector;)V"),
        ("getUI", READ_UI),
        ("setUI", WRITE_UI),
        ("getUIClassID", "()Ljava/lang/String;"),
        ("getToolTipText", super::table_component::TOOL_TIP),
        ("updateUI", "()V"),
        ("getModel", READ_MODEL),
        ("setModel", "(Ljavax/swing/ListModel;)V"),
        ("setListData", "([Ljava/lang/Object;)V"),
        ("setListData", "(Ljava/util/Vector;)V"),
        ("getSelectionModel", READ_SEL),
        ("setSelectionModel", "(Ljavax/swing/ListSelectionModel;)V"),
        ("getSelectedIndex", "()I"),
        ("setSelectedIndex", "(I)V"),
        ("setSelectedIndices", "([I)V"),
        ("getSelectedValue", "()Ljava/lang/Object;"),
        ("setSelectedValue", "(Ljava/lang/Object;Z)V"),
        ("getSelectedValues", "()[Ljava/lang/Object;"),
        ("getSelectedValuesList", "()Ljava/util/List;"),
        ("addListSelectionListener", SUBSCRIBE),
        ("removeListSelectionListener", SUBSCRIBE),
        (
            "getListSelectionListeners",
            "()[Ljavax/swing/event/ListSelectionListener;",
        ),
        (
            "getNextMatch",
            "(Ljava/lang/String;ILjavax/swing/text/Position$Bias;)I",
        ),
        ("getFirstVisibleIndex", "()I"),
        ("getLastVisibleIndex", "()I"),
        ("ensureIndexIsVisible", "(I)V"),
        (
            "getPreferredScrollableViewportSize",
            "()Ljava/awt/Dimension;",
        ),
        ("getScrollableTracksViewportWidth", "()Z"),
        ("getScrollableTracksViewportHeight", "()Z"),
        ("getScrollableUnitIncrement", "(Ljava/awt/Rectangle;II)I"),
        ("getScrollableBlockIncrement", "(Ljava/awt/Rectangle;II)I"),
        ("getDragEnabled", "()Z"),
        ("setDragEnabled", "(Z)V"),
    ] {
        f.declare_method(a, k, d);
    }
    super::table_component::drop_target(f, WIDGET);
    f.declare_method(a | FINAL, "setDropMode", "(Ljavax/swing/DropMode;)V");
    f.declare_method(a | FINAL, "getDropMode", "()Ljavax/swing/DropMode;");
    f.declare_method(
        a | BRIDGE | SYNTHETIC,
        "getUI",
        "()Ljavax/swing/plaf/ComponentUI;",
    );
    f.declare_method(PROTECTED | NATIVE, "createSelectionModel", READ_SEL);
    f.declare_method(PROTECTED | NATIVE, "fireSelectionValueChanged", "(IIZ)V");
}
pub const ACCESS: &str = "javax/swing/JList$AccessibleJList";
pub const CHILD: &str = "javax/swing/JList$AccessibleJList$AccessibleJListChild";
pub const CHILD_CTOR: &str = "(Ljavax/swing/JList$AccessibleJList;Ljavax/swing/JList;I)V";
pub const HIT: &str = "(Ljava/awt/Point;)Ljavax/accessibility/Accessible;";
pub const STATES: &str = "()Ljavax/accessibility/AccessibleStateSet;";
pub fn accessible(f: &mut Definition) {
    let a = PUBLIC | NATIVE;
    f.interfaces.extend([
        "java/beans/PropertyChangeListener".into(),
        selection::SELECTION_LISTENER.into(),
        list::DATA_LISTENER.into(),
    ]);
    f.declare_field(PRIVATE, "lead", "I");
    f.declare_method(a, "getAccessibleAt", HIT);
    f.declare_method(a, "getAccessibleStateSet", STATES);
    f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V");
    f.declare_method(a, "valueChanged", selection::CHANGED_DESC);
    for key in list::CALLBACKS {
        f.declare_method(a, key, "(Ljavax/swing/event/ListDataEvent;)V");
    }
}
pub const DELEGATED: &[(&str, &str)] = &[
    ("getAccessibleName", "()Ljava/lang/String;"),
    ("setAccessibleName", "(Ljava/lang/String;)V"),
    ("getAccessibleDescription", "()Ljava/lang/String;"),
    ("setAccessibleDescription", "(Ljava/lang/String;)V"),
    (
        "getAccessibleRole",
        "()Ljavax/accessibility/AccessibleRole;",
    ),
    ("getAccessibleChildrenCount", "()I"),
    ("getAccessibleChild", "(I)Ljavax/accessibility/Accessible;"),
    ("getLocale", "()Ljava/util/Locale;"),
    (
        "addPropertyChangeListener",
        "(Ljava/beans/PropertyChangeListener;)V",
    ),
    (
        "removePropertyChangeListener",
        "(Ljava/beans/PropertyChangeListener;)V",
    ),
    (
        "getAccessibleSelection",
        "()Ljavax/accessibility/AccessibleSelection;",
    ),
    (
        "getAccessibleText",
        "()Ljavax/accessibility/AccessibleText;",
    ),
    (
        "getAccessibleValue",
        "()Ljavax/accessibility/AccessibleValue;",
    ),
    (
        "getAccessibleIcon",
        "()[Ljavax/accessibility/AccessibleIcon;",
    ),
];
pub const APPEARANCE: &[(&str, &str)] = &[
    ("getBackground", "()Ljava/awt/Color;"),
    ("setBackground", "(Ljava/awt/Color;)V"),
    ("getForeground", "()Ljava/awt/Color;"),
    ("setForeground", "(Ljava/awt/Color;)V"),
    ("getCursor", "()Ljava/awt/Cursor;"),
    ("setCursor", "(Ljava/awt/Cursor;)V"),
    ("getFont", "()Ljava/awt/Font;"),
    ("setFont", "(Ljava/awt/Font;)V"),
    ("getFontMetrics", "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"),
    ("isEnabled", "()Z"),
    ("setEnabled", "(Z)V"),
    ("contains", "(Ljava/awt/Point;)Z"),
    ("setBounds", "(Ljava/awt/Rectangle;)V"),
    ("setSize", "(Ljava/awt/Dimension;)V"),
    ("isFocusTraversable", "()Z"),
    ("requestFocus", "()V"),
    ("addFocusListener", "(Ljava/awt/event/FocusListener;)V"),
    ("removeFocusListener", "(Ljava/awt/event/FocusListener;)V"),
];
fn child(f: &mut Definition) {
    f.super_class = Some("javax/accessibility/AccessibleContext".into());
    for k in ["Accessible", "AccessibleComponent", "AccessibleAction"] {
        f.interfaces.push(format!("javax/accessibility/{k}"));
    }
    for (key, ty) in [
        ("parent", LTYPE),
        ("index", "I"),
        ("model", &READ_MODEL[2..]),
        ("renderer", "Ljavax/swing/ListCellRenderer;"),
    ] {
        f.declare_field(PRIVATE, key, ty);
    }
    f.declare_method(NATIVE, "getCurrentComponent", "()Ljava/awt/Component;");
    f.declare_method(
        NATIVE,
        "getCurrentAccessibleContext",
        super::accessible::CONTEXT_GET,
    );
    for &(k, d) in DELEGATED.iter().chain(APPEARANCE) {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    for (k, d) in [
        ("<init>", CHILD_CTOR),
        ("getAccessibleContext", super::accessible::CONTEXT_GET),
        ("getAccessibleStateSet", STATES),
        ("getAccessibleIndexInParent", "()I"),
        (
            "getAccessibleComponent",
            "()Ljavax/accessibility/AccessibleComponent;",
        ),
        ("getAccessibleAt", HIT),
        ("isVisible", "()Z"),
        ("setVisible", "(Z)V"),
        ("isShowing", "()Z"),
        ("getLocationOnScreen", "()Ljava/awt/Point;"),
        ("getLocation", "()Ljava/awt/Point;"),
        ("setLocation", "(Ljava/awt/Point;)V"),
        ("getBounds", "()Ljava/awt/Rectangle;"),
        ("getSize", "()Ljava/awt/Dimension;"),
        (
            "getAccessibleAction",
            "()Ljavax/accessibility/AccessibleAction;",
        ),
        ("doAccessibleAction", "(I)Z"),
        ("getAccessibleActionDescription", "(I)Ljava/lang/String;"),
        ("getAccessibleActionCount", "()I"),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}
