//! JTextComponent printing uses a detached component sharing its Document.
use super::*;
pub mod support;
pub const PRINTABLE: &str = "javax/swing/internal/text/TextComponentPrintable";
pub const TASK: &str = "javax/swing/text/JTextComponent$PrintTask";
pub const SHELL: &str = "Ljavax/swing/text/JTextComponent;";
pub const CTOR: &str =
    "(Ljavax/swing/text/JTextComponent;Ljava/text/MessageFormat;Ljava/text/MessageFormat;)V";
pub const GET_PRINTABLE: &str =
    "(Ljava/text/MessageFormat;Ljava/text/MessageFormat;)Ljava/awt/print/Printable;";
pub const FORMATTED: &str = "(Ljava/text/MessageFormat;Ljava/text/MessageFormat;)Z";
pub const OPTIONS: &str = "(Ljava/text/MessageFormat;Ljava/text/MessageFormat;ZLjavax/print/PrintService;Ljavax/print/attribute/PrintRequestAttributeSet;Z)Z";
pub const JOB_TYPE: &str = "Ljava/awt/print/PrinterJob;";
pub const ATTR_TYPE: &str = "Ljavax/print/attribute/PrintRequestAttributeSet;";
pub const JOB_CTOR: &str =
    "(Ljava/awt/print/PrinterJob;Ljavax/print/attribute/PrintRequestAttributeSet;)V";
pub fn binding(n: &str) -> bool {
    matches!(n, PRINTABLE | TASK) || support::binding(n)
}
pub fn handles(n: &str, k: &str, d: &str) -> bool {
    binding(n)
        || n == text::TEXT_COMPONENT
            && (k == "getPrintable" || k == "print" && matches!(d, "()Z" | FORMATTED | OPTIONS))
}
pub(super) fn component(f: &mut Definition) {
    for d in ["()Z", FORMATTED, OPTIONS] {
        f.declare_method(PUBLIC | NATIVE, "print", d);
    }
    f.declare_method(PUBLIC | NATIVE, "getPrintable", GET_PRINTABLE);
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    if support::binding(n) {
        return support::declare(f, n);
    }
    if n == TASK {
        f.access = FINAL;
        f.interfaces.push("java/lang/Runnable".into());
        f.declare_field(PRIVATE | FINAL, "job", JOB_TYPE);
        f.declare_field(PRIVATE | FINAL, "attributes", ATTR_TYPE);
        f.declare_method(NATIVE, "<init>", JOB_CTOR);
        f.declare_method(a, "run", "()V");
    } else {
        f.access = PUBLIC;
        support::declare(f, n);
        f.declare_field(PRIVATE | FINAL, "printShell", SHELL);
        for p in ["header", "footer"] {
            f.declare_field(
                PRIVATE | FINAL,
                &format!("{p}Format"),
                views::printing::FORMAT,
            );
            f.declare_field(PRIVATE | FINAL, &format!("{p}Font"), views::printing::FONT);
        }
        f.declare_method(a, "<init>", CTOR);
        f.declare_method(a, "print", views::printing::PRINT_PAGE);
    }
}
