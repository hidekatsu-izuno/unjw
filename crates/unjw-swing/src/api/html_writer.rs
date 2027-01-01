//! AbstractWriter state belongs to the guest writer, including subclasses
//! overriding output, indentation, and section hooks.
use super::*;
pub const ABSTRACT_WRITER: &str = "javax/swing/text/AbstractWriter";
pub const HTML_WRITER: &str = "javax/swing/text/html/HTMLWriter";
pub const MINIMAL: &str = "javax/swing/text/html/MinimalHTMLWriter";
pub const HTML_INIT: &str = "(Ljava/io/Writer;Ljavax/swing/text/html/HTMLDocument;)V";
pub const HTML_RANGE: &str = "(Ljava/io/Writer;Ljavax/swing/text/html/HTMLDocument;II)V";
pub const MINIMAL_INIT: &str = "(Ljava/io/Writer;Ljavax/swing/text/StyledDocument;)V";
pub const MINIMAL_RANGE: &str = "(Ljava/io/Writer;Ljavax/swing/text/StyledDocument;II)V";
pub const DOC_INIT: &str = "(Ljava/io/Writer;Ljavax/swing/text/Document;)V";
pub const DOC_RANGE: &str = "(Ljava/io/Writer;Ljavax/swing/text/Document;II)V";
pub const ROOT_INIT: &str = "(Ljava/io/Writer;Ljavax/swing/text/Element;)V";
pub const ROOT_RANGE: &str = "(Ljava/io/Writer;Ljavax/swing/text/Element;II)V";
pub const ELEMENT_ARG: &str = "(Ljavax/swing/text/Element;)V";
pub const TEST: &str = "(Ljavax/swing/text/Element;)Z";
pub const GET_TEXT: &str = "(Ljavax/swing/text/Element;)Ljava/lang/String;";
pub const CHARS: &str = "([CII)V";
pub const STRING: &str = "(Ljava/lang/String;)V";
pub const READ: &str = "()Ljava/lang/String;";
pub const GET_ITER: &str = "()Ljavax/swing/text/ElementIterator;";
pub const OPTION: &str = "javax/swing/text/html/Option";
pub const OPTION_ARG: &str = "(Ljavax/swing/text/html/Option;)V";
pub const VECTOR: &str = "Ljava/util/Vector;";
pub const CONVERT: &str = "(Ljavax/swing/text/AttributeSet;Z)Ljavax/swing/text/AttributeSet;";
pub const MATCH: &str = "(Ljavax/swing/text/AttributeSet;Ljavax/swing/text/html/HTML$Tag;)Z";
pub const CONTENT: &str = "(Ljavax/swing/text/Element;Z)V";
pub const IT: &str = "Ljavax/swing/text/ElementIterator;";
pub const OUT: &str = "Ljava/io/Writer;";
pub const DOC_TYPE: &str = "Ljavax/swing/text/Document;";
pub const LINE: &str = "Ljava/lang/String;";
pub const PROPS: &[(&str, &str, &str)] = &[
    ("startOffset", "StartOffset", "I"),
    ("endOffset", "EndOffset", "I"),
    ("out", "Writer", OUT),
    ("doc", "Document", DOC_TYPE),
    ("it", "ElementIterator", IT),
    ("maxLineLength", "LineLength", "I"),
    ("currLength", "CurrentLineLength", "I"),
    ("canWrapLines", "CanWrapLines", "Z"),
    ("indentSpace", "IndentSpace", "I"),
    ("lineSeparator", "LineSeparator", LINE),
    ("indentLevel", "IndentLevel", "I"),
];
pub fn binding(n: &str) -> bool {
    matches!(n, ABSTRACT_WRITER | MINIMAL | HTML_WRITER | OPTION)
}
pub(super) fn declare(f: &mut Definition, n: &str) {
    let a = PUBLIC | NATIVE;
    let p = PROTECTED | NATIVE;
    if n == OPTION {
        f.interfaces.push("java/io/Serializable".into());
        for (k, d) in [
            ("attr", attributes::SET),
            ("label", LINE),
            ("selected", "Z"),
        ] {
            f.declare_field(PRIVATE, k, d);
        }
        for (k, d) in [
            ("<init>", attributes::ALL),
            ("getAttributes", attributes::PARENT),
            ("setLabel", STRING),
            ("getLabel", READ),
            ("toString", READ),
            ("getValue", READ),
            ("isSelected", "()Z"),
        ] {
            f.declare_method(a, k, d);
        }
        f.declare_method(p, "setSelection", "(Z)V");
        return;
    }
    if n == ABSTRACT_WRITER {
        f.access |= ABSTRACT;
        for d in [DOC_INIT, DOC_RANGE, ROOT_INIT, ROOT_RANGE] {
            f.declare_method(p, "<init>", d);
        }
        f.declare_method(PROTECTED | ABSTRACT, "write", "()V");
        let id = f.literal(Literal::Integer(10));
        f.declare_field(PROTECTED | STATIC | FINAL, "NEWLINE", "C");
        f.fields.last_mut().unwrap().constant = Some(id);
        f.declare_field(PRIVATE, "isLineEmpty", "Z");
        f.declare_field(PRIVATE, "offsetIndent", "I");
        for &(k, s, d) in PROPS {
            f.declare_field(PRIVATE, k, d);
            let flags = if matches!(s, "StartOffset" | "EndOffset" | "LineSeparator") {
                a
            } else {
                p
            };
            f.declare_method(flags, &format!("get{s}"), &format!("(){d}"));
            if matches!(
                s,
                "LineSeparator"
                    | "LineLength"
                    | "CurrentLineLength"
                    | "CanWrapLines"
                    | "IndentSpace"
            ) {
                f.declare_method(flags, &format!("set{s}"), &format!("({d})V"));
            }
        }
        for (k, d) in [
            ("inRange", TEST),
            ("getText", GET_TEXT),
            ("text", ELEMENT_ARG),
            ("isLineEmpty", "()Z"),
            ("incrIndent", "()V"),
            ("decrIndent", "()V"),
            ("indent", "()V"),
            ("write", "(C)V"),
            ("write", STRING),
            ("write", CHARS),
            ("writeLineSeparator", "()V"),
            ("output", CHARS),
        ] {
            f.declare_method(p, k, d);
        }
    } else {
        f.super_class = Some(ABSTRACT_WRITER.into());
        f.declare_method(a, "write", "()V");
        f.declare_method(p, "text", ELEMENT_ARG);
        if n == MINIMAL {
            f.declare_method(FINAL | NATIVE, "endMask", "()V");
            f.declare_method(FINAL | NATIVE, "endSpan", "()V");
            f.declare_method(a, "<init>", MINIMAL_INIT);
            f.declare_method(a, "<init>", MINIMAL_RANGE);
            f.declare_field(PRIVATE, "fontMask", "I");
            f.declare_field(PRIVATE, "fontAttributes", attributes::SET);
            for k in [
                "writeHeader",
                "writeStyles",
                "writeBody",
                "writeEndParagraph",
                "endFontTag",
            ] {
                f.declare_method(p, k, "()V");
            }
            for k in ["writeStartTag", "writeEndTag", "startFontTag"] {
                f.declare_method(p, k, STRING);
            }
            for k in [
                "writeStartParagraph",
                "writeLeaf",
                "writeImage",
                "writeComponent",
            ] {
                f.declare_method(p, k, ELEMENT_ARG);
            }
            for k in ["writeHTMLTags", "writeNonHTMLAttributes"] {
                f.declare_method(p, k, attributes::ALL);
            }
            for (k, d) in [
                ("isText", TEST),
                ("inFontTag", "()Z"),
                ("writeContent", CONTENT),
            ] {
                f.declare_method(p, k, d);
            }
        } else {
            f.declare_method(a, "<init>", HTML_INIT);
            f.declare_method(a, "<init>", HTML_RANGE);
            f.declare_method(FINAL | NATIVE, "writeElement", ELEMENT_ARG);
            f.declare_method(FINAL | NATIVE, "convertToHTML32", CONVERT);
            f.declare_field(PRIVATE, "wroteHead", "Z");
            f.declare_field(PRIVATE, "inPre", "Z");
            f.declare_field(PRIVATE, "preEndOffset", "I");
            f.declare_field(PRIVATE, "tags", VECTOR);
            f.declare_field(PRIVATE, "tagValues", VECTOR);
            for k in ["replaceEntities", "completeDoc", "inContent"] {
                f.declare_field(PRIVATE, k, "Z");
            }
            for k in ["emptyTag", "startTag", "endTag", "comment"] {
                f.declare_method(p, k, ELEMENT_ARG);
            }
            for k in [
                "textAreaContent",
                "selectContent",
                "writeEmbeddedTags",
                "closeOutUnwantedEmbeddedTags",
            ] {
                f.declare_method(p, k, attributes::ALL);
            }
            for (k, d) in [
                ("isBlockTag", "(Ljavax/swing/text/AttributeSet;)Z"),
                ("matchNameAttribute", MATCH),
                ("synthesizedElement", TEST),
                ("writeOption", "(Ljavax/swing/text/html/Option;)V"),
                ("writeLineSeparator", "()V"),
                ("output", CHARS),
            ] {
                f.declare_method(p, k, d);
            }
        }
    }
    f.declare_method(p, "writeAttributes", attributes::ALL);
}

/// A line operation returns the number of units to output and consume,
/// followed by 0 for no separator, 1 for newline, or 2 for newline + indent.
pub fn line(units: &[u16], current: i32, max: i32, wrap: bool) -> (i32, i32, i32) {
    let n = units.len();
    let newline = units.iter().position(|&u| u == 10);
    let len = newline.unwrap_or(n);
    if !wrap || i64::from(current) + (len as i64) < i64::from(max) {
        return (
            len as i32,
            (len + usize::from(newline.is_some())) as i32,
            if newline.is_none() {
                0
            } else if wrap && len + 1 < n {
                2
            } else {
                1
            },
        );
    }
    let limit = (i64::from(max) - i64::from(current) - 1).clamp(0, n as i64) as usize;
    let space = |&u: &u16| matches!(u,9..=13|28..=32|0x1680|0x2000..=0x2006|0x2008..=0x200a|0x2028|0x2029|0x205f|0x3000);
    let point = units[..limit]
        .iter()
        .rposition(space)
        .or_else(|| units[limit..].iter().position(space).map(|i| i + limit));
    match point {
        None => (n as i32, n as i32, 0),
        Some(i) if units[i] == 10 => (i as i32, i as i32 + 1, if i + 1 < n { 2 } else { 1 }),
        Some(i) => (i as i32 + 1, i as i32 + 1, 2),
    }
}
pub fn entities(chars: &[u16]) -> Vec<u16> {
    let mut v = Vec::with_capacity(chars.len());
    for &u in chars {
        match u {
            60 => v.extend("&lt;".encode_utf16()),
            62 => v.extend("&gt;".encode_utf16()),
            38 => v.extend("&amp;".encode_utf16()),
            34 => v.extend("&quot;".encode_utf16()),
            9 | 10 | 13 | 32..=127 => v.push(u),
            _ => v.extend(format!("&#{u};").encode_utf16()),
        }
    }
    v
}
