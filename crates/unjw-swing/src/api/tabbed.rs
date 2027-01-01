//! Tabbed pane entry points. Per-page data belongs to the pane, not its UI.
use super::*;
pub mod ui;
use crate::choice::tabs::Field;
pub const LAYOUT: &str = "javax/swing/plaf/basic/BasicTabbedPaneUI$TabbedPaneLayout";
pub const LAYOUT_INIT: &str = "(Ljavax/swing/plaf/basic/BasicTabbedPaneUI;)V";
pub const BASIC_TYPE: &str = "Ljavax/swing/plaf/basic/BasicTabbedPaneUI;";
pub const PANE: &str = "javax/swing/JTabbedPane";
pub const RELAY: &str = "javax/swing/JTabbedPane$ModelListener";
pub const UI: &str = "javax/swing/plaf/TabbedPaneUI";
pub const BASIC: &str = "javax/swing/plaf/basic/BasicTabbedPaneUI";
pub const METAL: &str = "javax/swing/plaf/metal/MetalTabbedPaneUI";
pub const SYNTH: &str = "javax/swing/plaf/synth/SynthTabbedPaneUI";
pub const READ_UI: &str = "()Ljavax/swing/plaf/TabbedPaneUI;";
pub const WRITE_UI: &str = "(Ljavax/swing/plaf/TabbedPaneUI;)V";
pub const MODEL: &str = "javax/swing/SingleSelectionModel";
pub const MD: &str = "Ljavax/swing/SingleSelectionModel;";
pub const CH: &str = "Ljavax/swing/event/ChangeListener;";
pub const LISTEN: &str = "(Ljavax/swing/event/ChangeListener;)V";
pub const READ_MODEL: &str = "()Ljavax/swing/SingleSelectionModel;";
pub const WRITE_MODEL: &str = "(Ljavax/swing/SingleSelectionModel;)V";
pub const OWNER: &str = "Ljavax/swing/JTabbedPane;";
pub const RELAY_INIT: &str = "(Ljavax/swing/JTabbedPane;)V";
pub const STATE: &str = "[Ljava/lang/Object;";
pub const INSERT: &str =
    "(Ljava/lang/String;Ljavax/swing/Icon;Ljava/awt/Component;Ljava/lang/String;I)V";
pub const CONTENT: &str = "Ljava/awt/Component;";
pub const CHILD: &str = "(Ljava/awt/Component;)V";
pub const PAGE_INTS: [(&str, &str); 3] = [
    ("Enabled", "Z"),
    ("Mnemonic", "I"),
    ("DisplayedMnemonicIndex", "I"),
];
pub fn descriptor(field: Field) -> &'static str {
    match field {
        Field::Title | Field::ToolTipText => "Ljava/lang/String;",
        Field::Icon | Field::DisabledIcon => "Ljavax/swing/Icon;",
        Field::Component | Field::TabComponent => CONTENT,
        Field::Background | Field::Foreground => "Ljava/awt/Color;",
    }
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if name == PAGE {
        return declare_page(f);
    }
    if name == LAYOUT {
        ui::layout(f, false);
        f.interfaces.push("java/awt/LayoutManager".into());
        f.declare_field(FINAL, "delegate", BASIC_TYPE);
        for (k, d) in [
            ("<init>", LAYOUT_INIT),
            (
                "addLayoutComponent",
                "(Ljava/lang/String;Ljava/awt/Component;)V",
            ),
            ("removeLayoutComponent", CHILD),
            ("layoutContainer", "(Ljava/awt/Container;)V"),
            (
                "preferredLayoutSize",
                "(Ljava/awt/Container;)Ljava/awt/Dimension;",
            ),
            (
                "minimumLayoutSize",
                "(Ljava/awt/Container;)Ljava/awt/Dimension;",
            ),
        ] {
            f.declare_method(a, k, d);
        }
        return;
    }
    if name == RELAY {
        f.interfaces.extend([
            "javax/swing/event/ChangeListener".into(),
            "java/io/Serializable".into(),
        ]);
        f.declare_field(FINAL, "pane", OWNER);
        f.declare_method(p, "<init>", RELAY_INIT);
        f.declare_method(a, "stateChanged", "(Ljavax/swing/event/ChangeEvent;)V");
        return;
    }
    f.super_class = Some(component::COMPONENT.into());
    f.interfaces.extend([
        "javax/swing/SwingConstants".into(),
        "javax/accessibility/Accessible".into(),
        "java/io/Serializable".into(),
    ]);
    f.declare_field(PROTECTED, "model", MD);
    f.declare_field(PROTECTED, "changeListener", CH);
    f.declare_field(
        PROTECTED | TRANSIENT,
        "changeEvent",
        "Ljavax/swing/event/ChangeEvent;",
    );
    f.declare_field(PRIVATE | TRANSIENT, "listeners", "Ljava/lang/Object;");
    f.declare_field(PRIVATE, "tabState", STATE);
    f.declare_method(NATIVE, "accessiblePageAt", PAGE_GET);
    f.declare_field(PRIVATE, "haveRegistered", "Z");
    f.declare_field(PROTECTED, "tabPlacement", "I");
    f.declare_field(PRIVATE, "tabLayoutPolicy", "I");
    for d in ["()V", "(I)V", "(II)V"] {
        f.declare_method(a, "<init>", d);
    }
    for (k, d) in [
        ("getUI", READ_UI),
        ("getUI", "()Ljavax/swing/plaf/ComponentUI;"),
        ("setUI", WRITE_UI),
        ("getUIClassID", "()Ljava/lang/String;"),
        ("updateUI", "()V"),
        ("getModel", READ_MODEL),
        ("setModel", WRITE_MODEL),
        ("addChangeListener", LISTEN),
        ("removeChangeListener", LISTEN),
        (
            "getChangeListeners",
            "()[Ljavax/swing/event/ChangeListener;",
        ),
        ("getTabPlacement", "()I"),
        ("setTabPlacement", "(I)V"),
        ("getTabLayoutPolicy", "()I"),
        ("setTabLayoutPolicy", "(I)V"),
        ("getSelectedIndex", "()I"),
        ("setSelectedIndex", "(I)V"),
        ("getSelectedComponent", "()Ljava/awt/Component;"),
        ("setSelectedComponent", CHILD),
        ("getTabCount", "()I"),
        ("getTabRunCount", "()I"),
        ("getBoundsAt", "(I)Ljava/awt/Rectangle;"),
        ("indexAtLocation", "(II)I"),
        (
            "getToolTipText",
            "(Ljava/awt/event/MouseEvent;)Ljava/lang/String;",
        ),
        ("indexOfTab", "(Ljava/lang/String;)I"),
        ("indexOfTab", "(Ljavax/swing/Icon;)I"),
        ("indexOfComponent", "(Ljava/awt/Component;)I"),
        ("indexOfTabComponent", "(Ljava/awt/Component;)I"),
        ("addTab", "(Ljava/lang/String;Ljava/awt/Component;)V"),
        (
            "addTab",
            "(Ljava/lang/String;Ljavax/swing/Icon;Ljava/awt/Component;)V",
        ),
        (
            "addTab",
            "(Ljava/lang/String;Ljavax/swing/Icon;Ljava/awt/Component;Ljava/lang/String;)V",
        ),
        ("add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
        (
            "add",
            "(Ljava/lang/String;Ljava/awt/Component;)Ljava/awt/Component;",
        ),
        ("add", "(Ljava/awt/Component;I)Ljava/awt/Component;"),
        ("add", "(Ljava/awt/Component;Ljava/lang/Object;)V"),
        ("add", "(Ljava/awt/Component;Ljava/lang/Object;I)V"),
        ("insertTab", INSERT),
        ("remove", CHILD),
        ("remove", "(I)V"),
        ("removeTabAt", "(I)V"),
        ("removeAll", "()V"),
    ] {
        f.declare_method(a, k, d);
    }
    for (k, d) in Field::ALL
        .map(|field| (field.name(), descriptor(field)))
        .into_iter()
        .chain(PAGE_INTS)
    {
        let get = if d == "Z" { "is" } else { "get" };
        f.declare_method(a, &format!("{get}{k}At"), &format!("(I){d}"));
        f.declare_method(a, &format!("set{k}At"), &format!("(I{d})V"));
    }
    f.declare_method(p, "fireStateChanged", "()V");
    f.declare_method(
        p,
        "createChangeListener",
        "()Ljavax/swing/event/ChangeListener;",
    );
    for (k, d) in [
        ("attachTab", CHILD),
        ("detachTab", "(Ljava/awt/Component;)Z"),
        ("refreshTabs", "()V"),
    ] {
        f.declare_method(FINAL | SYNTHETIC | NATIVE, k, d);
    }
}
pub const ACCESS: &str = "javax/swing/JTabbedPane$AccessibleJTabbedPane";
pub const PAGE: &str = "javax/swing/JTabbedPane$Page";
pub const PAGE_INIT: &str = "(Ljavax/swing/JTabbedPane;[Ljava/lang/Object;)V";
pub const PAGE_GET: &str = "(I)Ljavax/accessibility/Accessible;";
fn declare_page(f: &mut Definition) {
    f.super_class = Some("javax/accessibility/AccessibleContext".into());
    f.interfaces.extend(
        [
            "java/io/Serializable",
            "javax/accessibility/Accessible",
            "javax/accessibility/AccessibleComponent",
            "javax/accessibility/AccessibleValue",
        ]
        .map(String::from),
    );
    f.declare_field(FINAL, "pane", OWNER);
    f.declare_field(FINAL, "record", STATE);
    f.declare_method(NATIVE, "<init>", PAGE_INIT);
    for (k, d) in [
        ("getAccessibleContext", accessible::CONTEXT_GET),
        ("getAccessibleName", accessible::STRING_GET),
        ("getAccessibleDescription", accessible::STRING_GET),
        ("getAccessibleRole", accessible::ROLE_GET),
        ("getAccessibleStateSet", jlist::STATES),
        (
            "getAccessibleValue",
            "()Ljavax/accessibility/AccessibleValue;",
        ),
        ("getCurrentAccessibleValue", "()Ljava/lang/Number;"),
        ("setCurrentAccessibleValue", "(Ljava/lang/Number;)Z"),
        ("getMinimumAccessibleValue", "()Ljava/lang/Number;"),
        ("getMaximumAccessibleValue", "()Ljava/lang/Number;"),
        ("getAccessibleIndexInParent", "()I"),
        ("getAccessibleChildrenCount", "()I"),
        ("getAccessibleChild", PAGE_GET),
        ("getLocale", "()Ljava/util/Locale;"),
        (
            "getAccessibleComponent",
            "()Ljavax/accessibility/AccessibleComponent;",
        ),
        ("getAccessibleAt", jlist::HIT),
        ("getBounds", "()Ljava/awt/Rectangle;"),
        ("getLocation", "()Ljava/awt/Point;"),
        ("getLocationOnScreen", "()Ljava/awt/Point;"),
        ("setLocation", "(Ljava/awt/Point;)V"),
        ("getSize", "()Ljava/awt/Dimension;"),
        ("isVisible", "()Z"),
        ("isShowing", "()Z"),
        ("setVisible", "(Z)V"),
    ]
    .into_iter()
    .chain(jlist::APPEARANCE.iter().copied())
    {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
}
