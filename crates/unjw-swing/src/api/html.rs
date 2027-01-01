//! HTML tag and attribute keys in the order exposed by the Swing API.
use super::*;
pub const HTML: &str = "javax/swing/text/html/HTML";
pub const TAG: &str = "javax/swing/text/html/HTML$Tag";
pub const ATTRIBUTE: &str = "javax/swing/text/html/HTML$Attribute";
pub const UNKNOWN: &str = "javax/swing/text/html/HTML$UnknownTag";
pub const TAG_TYPE: &str = "Ljavax/swing/text/html/HTML$Tag;";
pub const ATTRIBUTE_TYPE: &str = "Ljavax/swing/text/html/HTML$Attribute;";
pub const GET_TAG: &str = "(Ljava/lang/String;)Ljavax/swing/text/html/HTML$Tag;";
pub const GET_ATTRIBUTE: &str = "(Ljava/lang/String;)Ljavax/swing/text/html/HTML$Attribute;";
pub const INIT: &str = "(Ljava/lang/String;)V";
pub const TAG_INIT: &str = "(Ljava/lang/String;ZZ)V";
pub const TAG_ARRAY: &str = "[Ljavax/swing/text/html/HTML$Tag;";
pub const ATTRIBUTE_ARRAY: &str = "[Ljavax/swing/text/html/HTML$Attribute;";
pub const MAP_TYPE: &str = "Ljava/util/Hashtable;";
pub const KEYS: &str = "(Ljavax/swing/text/StyleConstants;)Ljavax/swing/text/html/HTML$Tag;";
pub const INTEGER: &str =
    "(Ljavax/swing/text/AttributeSet;Ljavax/swing/text/html/HTML$Attribute;I)I";
pub const TAGS:&str="A ADDRESS APPLET AREA B BASE BASEFONT BIG BLOCKQUOTE BODY BR CAPTION CENTER CITE CODE
 DD DFN DIR DIV DL DT EM FONT FORM FRAME FRAMESET H1 H2 H3 H4 H5 H6 HEAD HR HTML I IMG INPUT ISINDEX KBD LI LINK MAP MENU
 META NOBR NOFRAMES OBJECT OL OPTION P PARAM PRE SAMP SCRIPT SELECT SMALL SPAN STRIKE S STRONG STYLE SUB SUP TABLE TD TEXTAREA
 TH TITLE TR TT U UL VAR";
pub const ATTRIBUTES:&str="FACE COMMENT SIZE COLOR CLEAR BACKGROUND BGCOLOR TEXT LINK VLINK ALINK WIDTH HEIGHT ALIGN NAME HREF REL REV
 TITLE TARGET SHAPE COORDS ISMAP NOHREF ALT ID SRC HSPACE VSPACE USEMAP LOWSRC CODEBASE CODE ARCHIVE VALUE VALUETYPE TYPE CLASS
 STYLE LANG DIR DECLARE CLASSID DATA CODETYPE STANDBY BORDER SHAPES NOSHADE COMPACT START ACTION METHOD ENCTYPE CHECKED MAXLENGTH MULTIPLE
 SELECTED ROWS COLS DUMMY CELLSPACING CELLPADDING VALIGN HALIGN NOWRAP ROWSPAN COLSPAN PROMPT HTTPEQUIV CONTENT LANGUAGE VERSION N FRAMEBORDER
 MARGINWIDTH MARGINHEIGHT SCROLLING NORESIZE MEDIA ENDTAG";
pub const SYNTHETIC_TAGS: [&str; 3] = ["IMPLIED", "CONTENT", "COMMENT"];
pub fn names(tag: bool) -> impl Iterator<Item = &'static str> {
    (if tag { TAGS } else { ATTRIBUTES }).split_ascii_whitespace()
}
pub fn keys(tag: bool) -> impl Iterator<Item = &'static str> {
    names(tag).chain(SYNTHETIC_TAGS.into_iter().filter(move |_| tag))
}
pub fn label(name: &str) -> String {
    match name {
        "IMPLIED" => "p-implied".into(),
        "HTTPEQUIV" => "http-equiv".into(),
        _ => name.to_ascii_lowercase(),
    }
}
pub fn binding(name: &str) -> bool {
    matches!(name, HTML | TAG | ATTRIBUTE | UNKNOWN)
}
pub(super) fn declare(f: &mut Definition, name: &str) {
    let a = PUBLIC | NATIVE;
    if name == HTML {
        string_constant(f, PUBLIC, "NULL_ATTRIBUTE_VALUE", "#DEFAULT");
        f.declare_method(a, "<init>", "()V");
        for (k, d) in [
            ("getAllTags", "()[Ljavax/swing/text/html/HTML$Tag;"),
            ("getTag", GET_TAG),
            ("getIntegerAttributeValue", INTEGER),
            (
                "getAllAttributeKeys",
                "()[Ljavax/swing/text/html/HTML$Attribute;",
            ),
            ("getAttributeKey", GET_ATTRIBUTE),
        ] {
            f.declare_method(a | STATIC, k, d);
        }
        f.declare_method(STATIC | NATIVE, "getTagForStyleConstantsKey", KEYS);
    } else if name == UNKNOWN {
        f.super_class = Some(TAG.into());
        f.interfaces.push("java/io/Serializable".into());
        for (k, d) in [
            ("<init>", INIT),
            ("hashCode", "()I"),
            ("equals", "(Ljava/lang/Object;)Z"),
        ] {
            f.declare_method(a, k, d);
        }
    } else {
        let tag = name == TAG;
        let (ty, arr, all) = if tag {
            (TAG_TYPE, TAG_ARRAY, "allTags")
        } else {
            (ATTRIBUTE_TYPE, ATTRIBUTE_ARRAY, "allAttributes")
        };
        f.declare_field(if tag { 0 } else { PRIVATE }, "name", "Ljava/lang/String;");
        f.declare_field(STATIC | FINAL, all, arr);
        f.declare_field(STATIC | FINAL, "lookup", MAP_TYPE);
        for k in keys(tag) {
            let access = if matches!(k, "NOBR" | "MEDIA") {
                0
            } else {
                PUBLIC
            };
            f.declare_field(access | STATIC | FINAL, k, ty);
        }
        f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
        f.declare_method(a, "toString", "()Ljava/lang/String;");
        if tag {
            for k in ["blockTag", "breakTag", "unknown"] {
                f.declare_field(0, k, "Z");
            }
            f.declare_method(a, "<init>", "()V");
            f.declare_method(PROTECTED | NATIVE, "<init>", INIT);
            f.declare_method(PROTECTED | NATIVE, "<init>", TAG_INIT);
            for k in ["breaksFlow", "isBlock", "isPreformatted"] {
                f.declare_method(a, k, "()Z");
            }
            f.declare_method(NATIVE, "isParagraph", "()Z");
        } else {
            f.access |= FINAL;
            f.declare_method(NATIVE, "<init>", INIT);
        }
    }
}
