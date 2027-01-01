use super::*;
pub const PRINTABLE: &str = "javax/swing/TablePrintable";
pub const MODE: &str = "javax/swing/JTable$PrintMode";
pub const MODE_TYPE: &str = "Ljavax/swing/JTable$PrintMode;";
pub const FORMAT: &str = "Ljava/text/MessageFormat;";
pub const GET_PRINTABLE: &str = "(Ljavax/swing/JTable$PrintMode;Ljava/text/MessageFormat;Ljava/text/MessageFormat;)Ljava/awt/print/Printable;";
pub const CTOR: &str = "(Ljavax/swing/JTable;Ljavax/swing/JTable$PrintMode;Ljava/text/MessageFormat;Ljava/text/MessageFormat;)V";
pub const PRINT_PAGE: &str = "(Ljava/awt/Graphics;Ljava/awt/print/PageFormat;I)I";
pub const PRINT_MODE: &str = "(Ljavax/swing/JTable$PrintMode;)Z";
pub const FORMATTED: &str =
    "(Ljavax/swing/JTable$PrintMode;Ljava/text/MessageFormat;Ljava/text/MessageFormat;)Z";
pub const OPTIONS: &str = "(Ljavax/swing/JTable$PrintMode;Ljava/text/MessageFormat;Ljava/text/MessageFormat;ZLjavax/print/attribute/PrintRequestAttributeSet;Z)Z";
pub const SERVICE: &str = "(Ljavax/swing/JTable$PrintMode;Ljava/text/MessageFormat;Ljava/text/MessageFormat;ZLjavax/print/attribute/PrintRequestAttributeSet;ZLjavax/print/PrintService;)Z";
pub const FONT: &str = "Ljava/awt/Font;";
pub fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == TABLE {
        for d in ["()Z", PRINT_MODE, FORMATTED, OPTIONS, SERVICE] {
            f.declare_method(a, "print", d);
        }
        f.declare_method(a, "getPrintable", GET_PRINTABLE);
    } else {
        f.access = FINAL;
        f.interfaces.push("java/awt/print/Printable".into());
        for (k, d) in [
            ("table", table_header::TABLE_TYPE),
            ("header", table_header::HEADER_TYPE),
            ("colModel", COLUMNS_TYPE),
            ("printMode", MODE_TYPE),
            ("headerFormat", FORMAT),
            ("footerFormat", FORMAT),
            ("headerFont", FONT),
            ("footerFont", FONT),
        ] {
            f.declare_field(PRIVATE | FINAL, k, d);
        }
        for k in [
            "totalColWidth",
            "headerHeight",
            "last",
            "row",
            "col",
            "x",
            "y",
            "width",
            "height",
        ] {
            f.declare_field(PRIVATE, k, "I");
        }
        f.declare_method(a, "<init>", CTOR);
        f.declare_method(a, "print", PRINT_PAGE);
        f.declare_method(PRIVATE | NATIVE, "findNextClip", "(II)V");
    }
}
