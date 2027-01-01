use super::*;
pub const HANDLER: &str = "javax/swing/plaf/basic/BasicTreeUI$TreeTransferHandler";
pub const INSTALL: &str = "(Ljavax/swing/JTree;Z)V";
pub const LABEL: &str = "(Ljavax/swing/JTree;Ljavax/swing/tree/TreePath;I)Ljava/lang/String;";
pub(super) fn declare(f: &mut Definition) {
    f.access = 0;
    f.super_class = Some(transfer::HANDLER.into());
    f.interfaces.push("javax/swing/plaf/UIResource".into());
    f.declare_field(PRIVATE | STATIC, "shared", transfer::HANDLER_TYPE);
    f.declare_method(NATIVE, "<init>", "()V");
    f.declare_method(STATIC | NATIVE, "install", INSTALL);
    f.declare_method(PRIVATE | STATIC | NATIVE, "label", LABEL);
    f.declare_method(PROTECTED | NATIVE, "createTransferable", transfer::CREATE);
    f.declare_method(PUBLIC | NATIVE, "getSourceActions", transfer::SOURCE);
}
