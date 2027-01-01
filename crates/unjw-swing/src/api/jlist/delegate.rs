//! Extension points exposed by BasicListUI to guest applications.
use super::*;
pub const DATA: &str = "javax/swing/plaf/basic/BasicListUI$ListDataHandler";
pub const SELECT: &str = "javax/swing/plaf/basic/BasicListUI$ListSelectionHandler";
pub const PROPERTY: &str = "javax/swing/plaf/basic/BasicListUI$PropertyChangeHandler";
pub const PANE: &str = "Ljavax/swing/CellRendererPane;";
pub const DRAW: &str = "(Ljava/awt/Graphics;ILjava/awt/Rectangle;Ljavax/swing/ListCellRenderer;Ljavax/swing/ListModel;Ljavax/swing/ListSelectionModel;I)V";
pub const OBSERVERS: [(&str, &str, &str, &str); 3] = [
    (
        DATA,
        "listDataListener",
        "ListDataListener",
        list::DATA_LISTENER,
    ),
    (
        SELECT,
        "listSelectionListener",
        "ListSelectionListener",
        selection::SELECTION_LISTENER,
    ),
    (
        PROPERTY,
        "propertyChangeListener",
        "PropertyChangeListener",
        "java/beans/PropertyChangeListener",
    ),
];
pub const DIRTY: [&str; 7] = [
    "model",
    "selectionModel",
    "font",
    "fixedCellWidth",
    "fixedCellHeight",
    "prototypeCellValue",
    "cellRenderer",
];
const METHODS: &[(&str, &str)] = &[
    ("installDefaults", "()V"),
    ("uninstallDefaults", "()V"),
    ("getRowHeight", "(I)I"),
    ("convertRowToY", "(I)I"),
    ("convertYToRow", "(I)I"),
    ("updateLayoutState", "()V"),
    ("maybeUpdateLayoutState", "()V"),
    ("paintCell", DRAW),
];
const PUBLIC_METHODS: &[(&str, &str)] = &[
    ("paint", table_header::paint::PAINT),
    ("getBaseline", table_header::paint::BASELINE),
    (
        "getBaselineResizeBehavior",
        "(Ljavax/swing/JComponent;)Ljava/awt/Component$BaselineResizeBehavior;",
    ),
];
pub fn binding(n: &str) -> bool {
    matches!(n, DATA | SELECT | PROPERTY)
}
pub fn handles(n: &str, k: &str) -> bool {
    binding(n)
        || n == BASIC
            && (matches!(
                k,
                "createUI" | "installModelListeners" | "uninstallModelListeners"
            ) || METHODS
                .iter()
                .chain(PUBLIC_METHODS)
                .any(|&(name, _)| k == name)
                || k.strip_prefix("create")
                    .is_some_and(|s| OBSERVERS.iter().any(|i| s == i.2)))
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if n != BASIC {
        f.interfaces
            .push(OBSERVERS.iter().find(|i| i.0 == n).unwrap().3.into());
        f.declare_field(FINAL | SYNTHETIC, "this$0", input::events::OWNER);
        f.declare_method(a, "<init>", input::events::CTOR);
        match n {
            DATA => {
                for k in list::CALLBACKS {
                    f.declare_method(a, k, "(Ljavax/swing/event/ListDataEvent;)V");
                }
            }
            SELECT => f.declare_method(a, "valueChanged", selection::CHANGED_DESC),
            _ => f.declare_method(a, "propertyChange", "(Ljava/beans/PropertyChangeEvent;)V"),
        }
        return;
    }
    f.declare_method(a | STATIC, "createUI", laf::GET_UI);
    for (name, d) in [
        ("rendererPane", PANE),
        ("cellHeights", "[I"),
        ("cellHeight", "I"),
        ("cellWidth", "I"),
        ("updateLayoutStateNeeded", "I"),
    ] {
        f.declare_field(PROTECTED, name, d);
    }
    for (i, prop) in DIRTY.iter().enumerate() {
        let value = f.literal(Literal::Integer(1 << i));
        f.declare_field(PROTECTED | STATIC | FINAL, &format!("{prop}Changed"), "I");
        f.fields.last_mut().unwrap().constant = Some(value);
    }
    for (_, name, suffix, ty) in OBSERVERS {
        f.declare_field(PROTECTED, name, &format!("L{ty};"));
        f.declare_method(
            PROTECTED | NATIVE,
            &format!("create{suffix}"),
            &format!("()L{ty};"),
        );
    }
    for &(k, d) in METHODS {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
    for &(k, d) in PUBLIC_METHODS {
        f.declare_method(a, k, d);
    }
    for k in ["installModelListeners", "uninstallModelListeners"] {
        f.declare_method(PRIVATE | NATIVE, k, "()V");
    }
}
