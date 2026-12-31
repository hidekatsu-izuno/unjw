use super::*;
pub(crate) const DOC: &str = "javax/swing/text/Document";
pub(crate) const BASE_DOC: &str = "javax/swing/text/AbstractDocument";
pub(crate) const PLAIN: &str = "javax/swing/text/PlainDocument";
pub(crate) const BAD: &str = "javax/swing/text/BadLocationException";
pub(crate) const SEGMENT: &str = "javax/swing/text/Segment";
pub(crate) const DOC_NODE: &str = "javax/swing/text/UnjwListener";
pub(crate) const DOC_LISTENER: &str = "javax/swing/event/DocumentListener";
pub(crate) const DOC_ARRAY: &str = "[Ljavax/swing/event/DocumentListener;";
pub(crate) const DOC_EVENT: &str = "javax/swing/event/DocumentEvent";
pub(crate) const EVENT_IMPL: &str = "javax/swing/text/AbstractDocument$DefaultDocumentEvent";
pub(crate) const EVENT_KIND: &str = "javax/swing/event/DocumentEvent$EventType";
pub(crate) const KIND_DESC: &str = "Ljavax/swing/event/DocumentEvent$EventType;";
pub(crate) const CALLBACK: &str = "(Ljavax/swing/event/DocumentEvent;)V";
pub(crate) const EVENT_INIT: &str =
    "(Ljavax/swing/text/AbstractDocument;IILjavax/swing/event/DocumentEvent$EventType;)V";
pub(crate) const INSERT_TEXT: &str = "(ILjava/lang/String;Ljavax/swing/text/AttributeSet;)V";
pub(crate) const REPLACE: &str = "(IILjava/lang/String;Ljavax/swing/text/AttributeSet;)V";
pub(crate) const READ: &str = "(II)Ljava/lang/String;";
pub(crate) const GET_DOC: &str = "()Ljavax/swing/text/Document;";
pub(crate) const SET_DOC: &str = "(Ljavax/swing/text/Document;)V";
pub(crate) const TEXT_COMPONENT: &str = "javax/swing/text/JTextComponent";
pub(crate) const AREA: &str = "javax/swing/JTextArea";
pub(crate) const INPUT: &str = "javax/swing/JTextField";
pub(crate) const PASSWORD: &str = "javax/swing/JPasswordField";
pub(crate) fn binding(name: &str) -> bool {
    matches!(
        name,
        BASE_DOC
            | PLAIN
            | BAD
            | SEGMENT
            | EVENT_IMPL
            | EVENT_KIND
            | TEXT_COMPONENT
            | AREA
            | INPUT
            | PASSWORD
    )
}
pub(super) fn declare(f: &mut ClassFile, name: &str) -> bool {
    let a = if matches!(
        name,
        DOC | DOC_LISTENER | DOC_EVENT | "javax/swing/text/AttributeSet"
    ) {
        f.access |= ABSTRACT | INTERFACE;
        PUBLIC | ABSTRACT
    } else {
        PUBLIC | NATIVE
    };
    match name {
        "javax/swing/text/AttributeSet" => {}
        DOC_LISTENER => {
            f.interfaces.push("java/util/EventListener".into());
            for key in ["insertUpdate", "removeUpdate", "changedUpdate"] {
                f.declare_method(a, key, CALLBACK);
            }
        }
        EVENT_KIND => {
            f.access |= FINAL;
            for key in ["INSERT", "REMOVE", "CHANGE"] {
                f.declare_field(PUBLIC | STATIC | FINAL, key, KIND_DESC);
            }
            f.declare_field(PRIVATE, "name", "Ljava/lang/String;");
            f.declare_method(STATIC | NATIVE, "<clinit>", "()V");
            f.declare_method(a, "toString", "()Ljava/lang/String;");
        }
        DOC_EVENT | EVENT_IMPL => {
            if name == EVENT_IMPL {
                f.interfaces.push(DOC_EVENT.into());
                f.declare_method(a, "<init>", EVENT_INIT);
                for (field, ty) in [
                    ("document", "Ljavax/swing/text/Document;"),
                    ("offset", "I"),
                    ("length", "I"),
                    ("type", KIND_DESC),
                ] {
                    f.declare_field(PRIVATE, field, ty);
                }
            }
            for (key, desc) in [
                ("getOffset", "()I"),
                ("getLength", "()I"),
                ("getDocument", GET_DOC),
                ("getType", "()Ljavax/swing/event/DocumentEvent$EventType;"),
            ] {
                f.declare_method(a, key, desc);
            }
        }
        DOC | BASE_DOC => {
            if name == BASE_DOC {
                f.access |= ABSTRACT;
                f.interfaces
                    .extend([DOC.into(), "java/io/Serializable".into()]);
                f.declare_field(PRIVATE, "units", "[C");
                f.declare_field(PRIVATE | TRANSIENT, "listeners", "Ljava/lang/Object;");
                f.declare_field(PRIVATE, "properties", "Ljava/util/HashMap;");
                f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
                f.declare_method(
                    a,
                    "getDocumentListeners",
                    "()[Ljavax/swing/event/DocumentListener;",
                );
                f.declare_method(
                    a,
                    "getListeners",
                    "(Ljava/lang/Class;)[Ljava/util/EventListener;",
                );
                f.declare_method(a, "replace", REPLACE);
                for key in ["fireInsertUpdate", "fireRemoveUpdate", "fireChangedUpdate"] {
                    f.declare_method(PROTECTED | NATIVE, key, CALLBACK);
                }
            }
            for (key, desc) in [
                ("getLength", "()I"),
                ("insertString", INSERT_TEXT),
                ("remove", "(II)V"),
                ("getText", READ),
                ("getText", "(IILjavax/swing/text/Segment;)V"),
                ("getProperty", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                ("putProperty", "(Ljava/lang/Object;Ljava/lang/Object;)V"),
                ("render", "(Ljava/lang/Runnable;)V"),
                (
                    "addDocumentListener",
                    "(Ljavax/swing/event/DocumentListener;)V",
                ),
                (
                    "removeDocumentListener",
                    "(Ljavax/swing/event/DocumentListener;)V",
                ),
            ] {
                f.declare_method(a, key, desc);
            }
        }
        PLAIN => {
            f.super_class = Some(BASE_DOC.into());
            f.declare_method(a, "<init>", "()V");
        }
        BAD => {
            f.super_class = Some("java/lang/Exception".into());
            f.declare_field(PRIVATE, "offs", "I");
            f.declare_method(a, "<init>", "(Ljava/lang/String;I)V");
            f.declare_method(a, "offsetRequested", "()I");
        }
        SEGMENT => {
            f.interfaces.extend([
                "java/lang/Cloneable".into(),
                "java/lang/CharSequence".into(),
                "java/text/CharacterIterator".into(),
            ]);
            for (key, ty) in [("array", "[C"), ("offset", "I"), ("count", "I")] {
                f.declare_field(PUBLIC, key, ty);
            }
            f.declare_field(PRIVATE, "partialReturn", "Z");
            f.declare_field(PRIVATE, "pos", "I");
            for (key, desc) in [
                ("<init>", "()V"),
                ("<init>", "([CII)V"),
                ("toString", "()Ljava/lang/String;"),
                ("length", "()I"),
                ("charAt", "(I)C"),
                ("setPartialReturn", "(Z)V"),
                ("isPartialReturn", "()Z"),
                ("getBeginIndex", "()I"),
                ("getEndIndex", "()I"),
                ("getIndex", "()I"),
                ("setIndex", "(I)C"),
                ("first", "()C"),
                ("last", "()C"),
                ("next", "()C"),
                ("previous", "()C"),
                ("current", "()C"),
                ("subSequence", "(II)Ljava/lang/CharSequence;"),
                ("clone", "()Ljava/lang/Object;"),
            ] {
                f.declare_method(a, key, desc);
            }
        }
        TEXT_COMPONENT => {
            f.access |= ABSTRACT;
            f.super_class = Some(component::COMPONENT.into());
            f.declare_field(PRIVATE, "document", "Ljavax/swing/text/Document;");
            f.declare_field(PRIVATE, "editable", "Z");
            f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
            for (key, desc) in [
                ("setDocument", SET_DOC),
                ("getDocument", GET_DOC),
                ("getText", "()Ljava/lang/String;"),
                ("setText", "(Ljava/lang/String;)V"),
                ("getText", READ),
                ("setEditable", "(Z)V"),
                ("isEditable", "()Z"),
            ] {
                f.declare_method(a, key, desc);
            }
        }
        AREA | INPUT | PASSWORD => {
            f.super_class = Some(
                if name == PASSWORD {
                    INPUT
                } else {
                    TEXT_COMPONENT
                }
                .into(),
            );
            f.declare_method(a, "getUIClassID", "()Ljava/lang/String;");
            for desc in ["()V", "(Ljava/lang/String;)V"] {
                f.declare_method(a, "<init>", desc);
            }
            let variants: &[&str] = if name == AREA {
                &[
                    "(II)V",
                    "(Ljava/lang/String;II)V",
                    "(Ljavax/swing/text/Document;)V",
                    "(Ljavax/swing/text/Document;Ljava/lang/String;II)V",
                ]
            } else {
                &[
                    "(I)V",
                    "(Ljava/lang/String;I)V",
                    "(Ljavax/swing/text/Document;Ljava/lang/String;I)V",
                ]
            };
            for desc in variants {
                f.declare_method(a, "<init>", desc);
            }
            if name == PASSWORD {
                f.declare_method(a, "getPassword", "()[C");
            } else {
                for prop in if name == AREA {
                    &["Rows", "Columns"][..]
                } else {
                    &["Columns"][..]
                } {
                    f.declare_field(PRIVATE, prop, "I");
                    f.declare_method(a, &format!("get{prop}"), "()I");
                    f.declare_method(a, &format!("set{prop}"), "(I)V");
                }
            }
            if name == AREA {
                for (key, desc) in [
                    ("getLineCount", "()I"),
                    ("getLineOfOffset", "(I)I"),
                    ("getLineStartOffset", "(I)I"),
                    ("getLineEndOffset", "(I)I"),
                    ("append", "(Ljava/lang/String;)V"),
                    ("insert", "(Ljava/lang/String;I)V"),
                    ("replaceRange", "(Ljava/lang/String;II)V"),
                ] {
                    f.declare_method(a, key, desc);
                }
            }
        }
        _ => return false,
    }
    true
}
