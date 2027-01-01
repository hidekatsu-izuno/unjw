use super::*;
pub mod drag;
pub const LIST_HANDLER: &str = "javax/swing/plaf/basic/BasicListUI$ListTransferHandler";
pub const LIST_INSTALL: &str = "(Ljavax/swing/JList;Z)V";
pub const TABLE_HANDLER: &str = "javax/swing/plaf/basic/BasicTableUI$TableTransferHandler";
pub const BASIC: &str = "javax/swing/plaf/basic/BasicTransferable";
pub const INSTALL: &str = "(Ljavax/swing/JTable;Z)V";
pub const TEXT_INIT: &str = "(Ljava/lang/String;Ljava/lang/String;)V";
pub const FLAVOR_ID: &str = "(Ljava/awt/datatransfer/DataFlavor;)I";
pub fn owns(name: &str) -> bool {
    drag::binding(name) || matches!(name, BASIC | TABLE_HANDLER | LIST_HANDLER)
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    if drag::binding(name) {
        return drag::declare(f, name);
    }
    f.access = 0;
    f.interfaces.push("javax/swing/plaf/UIResource".into());
    if matches!(name, TABLE_HANDLER | LIST_HANDLER) {
        f.super_class = Some(HANDLER.into());
        f.declare_field(PRIVATE | STATIC, "shared", HANDLER_TYPE);
        f.declare_method(NATIVE, "<init>", "()V");
        f.declare_method(
            STATIC | NATIVE,
            "install",
            if name == LIST_HANDLER {
                LIST_INSTALL
            } else {
                INSTALL
            },
        );
        f.declare_method(PUBLIC | NATIVE, "getSourceActions", SOURCE);
        f.declare_method(PROTECTED | NATIVE, "createTransferable", CREATE);
        return;
    }
    f.interfaces.push(TRANSFER.into());
    for k in ["plainData", "htmlData"] {
        f.declare_field(PROTECTED, k, "Ljava/lang/String;");
    }
    f.declare_field(
        PRIVATE | STATIC,
        "flavors",
        "[Ljava/awt/datatransfer/DataFlavor;",
    );
    f.declare_method(STATIC | PRIVATE | NATIVE, "formats", FLAVORS);
    f.declare_method(STATIC | PRIVATE | NATIVE, "flavorId", FLAVOR_ID);
    for (k, d) in [
        ("<init>", TEXT_INIT),
        ("getTransferDataFlavors", FLAVORS),
        ("isDataFlavorSupported", TEST),
        ("getTransferData", DATA),
    ] {
        f.declare_method(PUBLIC | NATIVE, k, d);
    }
    for (k, d) in [
        ("getRicherFlavors", FLAVORS),
        ("getRicherData", DATA),
        ("isRicherFlavor", TEST),
        ("isHTMLFlavor", TEST),
        ("isPlainFlavor", TEST),
        ("isStringFlavor", TEST),
        ("isPlainSupported", "()Z"),
        ("isHTMLSupported", "()Z"),
        ("getPlainData", "()Ljava/lang/String;"),
        ("getHTMLData", "()Ljava/lang/String;"),
    ] {
        f.declare_method(PROTECTED | NATIVE, k, d);
    }
}
