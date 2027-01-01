//! Navigation and form submissions use the same hyperlink payload.
use super::*;
pub const FRAME: &str = "javax/swing/text/html/HTMLFrameHyperlinkEvent";
pub const SUBMIT: &str = "javax/swing/text/html/FormSubmitEvent";
pub const METHOD: &str = "Ljavax/swing/text/html/FormSubmitEvent$MethodType;";
pub const STRING: &str = "Ljava/lang/String;";
pub const FRAME_ARG: &str = "(Ljavax/swing/text/html/HTMLFrameHyperlinkEvent;)V";
pub const FORM_INIT: &str = "(Ljava/lang/Object;Ljavax/swing/event/HyperlinkEvent$EventType;Ljava/net/URL;Ljavax/swing/text/Element;Ljava/lang/String;Ljavax/swing/text/html/FormSubmitEvent$MethodType;Ljava/lang/String;)V";
pub const FRAME_INIT: &str = "(Ljava/lang/Object;Ljavax/swing/event/HyperlinkEvent$EventType;Ljava/net/URL;Ljavax/swing/text/Element;Ljava/lang/String;)V";
pub const HYPER_INIT: &str = "(Ljava/lang/Object;Ljavax/swing/event/HyperlinkEvent$EventType;Ljava/net/URL;Ljava/lang/String;Ljavax/swing/text/Element;Ljava/awt/event/InputEvent;)V";
pub fn binding(class: &str) -> bool {
    matches!(class, FRAME | SUBMIT)
}
pub fn handles(class: &str, name: &str) -> bool {
    binding(class) || class == html_kit::DOC && name == "processHTMLFrameHyperlinkEvent"
}
pub(super) fn document(f: &mut Definition) {
    f.declare_method(PUBLIC | NATIVE, "processHTMLFrameHyperlinkEvent", FRAME_ARG);
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == SUBMIT {
        f.access |= FINAL;
        f.super_class = Some(FRAME.into());
        f.declare_field(PRIVATE, "method", METHOD);
        f.declare_field(PRIVATE, "data", STRING);
        f.declare_method(NATIVE, "<init>", FORM_INIT);
        f.declare_method(a, "getMethod", &format!("(){METHOD}"));
        f.declare_method(a, "getData", "()Ljava/lang/String;");
    } else {
        f.super_class = Some(events::HYPER.into());
        f.declare_field(PRIVATE, "targetFrame", STRING);
        for middle in [
            "",
            STRING,
            element_cursor::NODE,
            "Ljava/lang/String;Ljavax/swing/text/Element;",
            "Ljava/lang/String;Ljavax/swing/text/Element;Ljava/awt/event/InputEvent;",
        ] {
            f.declare_method(
                a,
                "<init>",
                &format!(
                    "(Ljava/lang/Object;{}Ljava/net/URL;{middle}{STRING})V",
                    events::HYPER_DESC
                ),
            );
        }
        f.declare_method(a, "getTarget", "()Ljava/lang/String;");
    }
}
