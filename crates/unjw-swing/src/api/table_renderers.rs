use super::*;
use crate::table_view::renderers::Renderer;
pub const NUMBER: &str = "javax/swing/JTable$NumberRenderer";
pub const DECIMAL: &str = "javax/swing/JTable$DoubleRenderer";
pub const DATE: &str = "javax/swing/JTable$DateRenderer";
pub const ICON: &str = "javax/swing/JTable$IconRenderer";
pub const BOOLEAN: &str = "javax/swing/JTable$BooleanRenderer";
pub const ACCESS: &str = "javax/swing/JTable$BooleanRenderer$AccessibleBooleanRenderer";
pub const CHECK_CONTEXT: &str = "javax/swing/JCheckBox$AccessibleJCheckBox";
pub const ACCESS_INIT: &str = "(Ljavax/swing/JTable$BooleanRenderer;)V";
pub const FORMATTER: &str = "Ljava/text/Format;";
pub const BORDER: &str = "Ljavax/swing/border/Border;";
pub fn renderer_class(kind: Renderer) -> &'static str {
    match kind {
        Renderer::Object => views::RESOURCE,
        Renderer::Number => NUMBER,
        Renderer::Decimal => DECIMAL,
        Renderer::Date => DATE,
        Renderer::Icon => ICON,
        Renderer::Boolean => BOOLEAN,
    }
}
pub fn nested(name: &str) -> bool {
    matches!(name, NUMBER | DECIMAL | DATE | ICON | BOOLEAN | ACCESS)
}
pub fn handles(name: &str, key: &str) -> bool {
    nested(name)
        || (name == views::TABLE
            && matches!(
                key,
                "createDefaultRenderers" | "getDefaultRenderer" | "makeDefaultRenderer"
            ))
}
pub(super) fn declare(f: &mut Definition) {
    f.declare_method(PROTECTED | NATIVE, "createDefaultRenderers", "()V");
    f.declare_method(PRIVATE | NATIVE, "makeDefaultRenderer", views::GET_RENDERER);
}
pub(super) fn declare_nested(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    f.access = 0;
    if name == ACCESS {
        f.super_class = Some(CHECK_CONTEXT.into());
        f.declare_method(NATIVE, "<init>", ACCESS_INIT);
        f.declare_method(
            a,
            "getAccessibleAction",
            "()Ljavax/accessibility/AccessibleAction;",
        );
        return;
    }
    let parent = match name {
        DECIMAL => NUMBER,
        BOOLEAN => component::CHECK,
        _ => views::RESOURCE,
    };
    f.super_class = Some(parent.into());
    f.declare_method(a, "<init>", "()V");
    match name {
        BOOLEAN => {
            f.interfaces.extend([
                column::RENDERER.into(),
                "javax/swing/plaf/UIResource".into(),
            ]);
            f.declare_field(PRIVATE | FINAL, "noFocusBorder", BORDER);
            f.declare_method(a, "getTableCellRendererComponent", views::RENDER);
            f.declare_method(a, "getAccessibleContext", accessible::CONTEXT_GET);
        }
        DATE | DECIMAL | ICON => {
            if name != ICON {
                f.declare_field(PRIVATE, "formatter", FORMATTER);
            }
            f.declare_method(a, "setValue", "(Ljava/lang/Object;)V");
        }
        _ => {}
    }
}
