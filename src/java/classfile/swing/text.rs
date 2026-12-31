use super::*;
pub(crate) const TAB_STOP: &str = "javax/swing/text/TabStop";
pub(crate) const TAB_SET: &str = "javax/swing/text/TabSet";
pub(crate) const TAB_ARRAY: &str = "[Ljavax/swing/text/TabStop;";
pub(crate) const GET_TAB: &str = "(I)Ljavax/swing/text/TabStop;";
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
pub(crate) const POSITION: &str = "javax/swing/text/Position";
pub(crate) const MARK: &str = "javax/swing/text/UnjwPosition";
pub(crate) const REV: &str = "javax/swing/text/UnjwRevision";
pub(crate) const ELEMENT_CHANGE: &str = "javax/swing/event/DocumentEvent$ElementChange";
pub(crate) const LINE_CHANGE: &str = "javax/swing/text/UnjwLineChange";
pub(crate) const ELEMENT_ARRAY: &str = "[Ljavax/swing/text/Element;";
pub(crate) const ELEMENT: &str = "javax/swing/text/Element";
pub(crate) const ABSTRACT_ELEMENT: &str = "javax/swing/text/AbstractDocument$AbstractElement";
pub(crate) const BRANCH: &str = "javax/swing/text/AbstractDocument$BranchElement";
pub(crate) const LEAF: &str = "javax/swing/text/AbstractDocument$LeafElement";
pub(crate) const OBJ: &str = "Ljava/lang/Object;";
pub(crate) const GET_POS: &str = "()Ljavax/swing/text/Position;";
pub(crate) const CREATE_POS: &str = "(I)Ljavax/swing/text/Position;";
pub(crate) const GET_ROOT: &str = "()Ljavax/swing/text/Element;";
pub(crate) const GET_LINE: &str = "(I)Ljavax/swing/text/Element;";
pub(crate) fn binding(name: &str) -> bool {
    matches!(
        name,
        TAB_SET
            | TAB_STOP
            | BASE_DOC
            | LINE_CHANGE
            | MARK
            | ABSTRACT_ELEMENT
            | BRANCH
            | LEAF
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
        DOC | ELEMENT_CHANGE
            | POSITION
            | ELEMENT
            | DOC_LISTENER
            | DOC_EVENT
            | "javax/swing/text/AttributeSet"
    ) {
        f.access |= ABSTRACT | INTERFACE;
        PUBLIC | ABSTRACT
    } else {
        PUBLIC | NATIVE
    };
    match name {
        TAB_SET | TAB_STOP => {
            use unjw_swing::text::style::TabStop;
            f.interfaces.push("java/io/Serializable".into());
            f.declare_method(a, "hashCode", "()I");
            f.declare_method(a, "equals", "(Ljava/lang/Object;)Z");
            f.declare_method(a, "toString", "()Ljava/lang/String;");
            if name == TAB_STOP {
                let leaders = [
                    ("LEAD_NONE", TabStop::LEAD_NONE),
                    ("LEAD_DOTS", TabStop::LEAD_DOTS),
                    ("LEAD_HYPHENS", TabStop::LEAD_HYPHENS),
                    ("LEAD_UNDERLINE", TabStop::LEAD_UNDERLINE),
                    ("LEAD_THICKLINE", TabStop::LEAD_THICKLINE),
                    ("LEAD_EQUALS", TabStop::LEAD_EQUALS),
                ];
                for (name, value) in TabStop::ALIGNMENTS
                    .into_iter()
                    .map(|(k, v, _)| (k, v))
                    .chain(leaders)
                {
                    let idx = f.pool.entries.len() as u16;
                    f.pool.entries.push(Constant::Number(Number::Int(value)));
                    f.declare_field(PUBLIC | STATIC | FINAL, name, "I");
                    f.fields.last_mut().unwrap().constant = Some(idx);
                }
                f.declare_method(a, "<init>", "(F)V");
                f.declare_method(a, "<init>", "(FII)V");
                for (field, method, ty) in [
                    ("position", "getPosition", "F"),
                    ("alignment", "getAlignment", "I"),
                    ("leader", "getLeader", "I"),
                ] {
                    f.declare_field(PRIVATE, field, ty);
                    f.declare_method(a, method, &format!("(){ty}"));
                }
            } else {
                f.declare_field(PRIVATE, "tabs", TAB_ARRAY);
                f.declare_field(PRIVATE, "hashCode", "I");
                for (method, d) in [
                    ("<init>", "([Ljavax/swing/text/TabStop;)V"),
                    ("getTabCount", "()I"),
                    ("getTab", GET_TAB),
                    ("getTabAfter", "(F)Ljavax/swing/text/TabStop;"),
                    ("getTabIndex", "(Ljavax/swing/text/TabStop;)I"),
                    ("getTabIndexAfter", "(F)I"),
                ] {
                    f.declare_method(a, method, d);
                }
            }
        }
        "javax/swing/text/AttributeSet" => {
            for (key, desc) in [
                ("getAttributeCount", "()I"),
                ("isDefined", "(Ljava/lang/Object;)Z"),
                ("isEqual", "(Ljavax/swing/text/AttributeSet;)Z"),
                ("copyAttributes", "()Ljavax/swing/text/AttributeSet;"),
                ("getAttribute", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                ("getAttributeNames", "()Ljava/util/Enumeration;"),
                (
                    "containsAttribute",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Z",
                ),
                ("containsAttributes", "(Ljavax/swing/text/AttributeSet;)Z"),
                ("getResolveParent", "()Ljavax/swing/text/AttributeSet;"),
            ] {
                f.declare_method(a, key, desc)
            }
        }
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
        ELEMENT_CHANGE | LINE_CHANGE => {
            if name == LINE_CHANGE {
                f.interfaces.push(ELEMENT_CHANGE.into());
                f.access = FINAL;
            }
            for (field, ty, key) in [
                ("element", "Ljavax/swing/text/Element;", "getElement"),
                ("index", "I", "getIndex"),
                ("removed", ELEMENT_ARRAY, "getChildrenRemoved"),
                ("added", ELEMENT_ARRAY, "getChildrenAdded"),
            ] {
                if name == LINE_CHANGE {
                    f.declare_field(0, field, ty);
                }
                f.declare_method(a, key, &format!("(){ty}"));
            }
        }
        DOC_EVENT | EVENT_IMPL => {
            f.declare_method(
                a,
                "getChange",
                "(Ljavax/swing/text/Element;)Ljavax/swing/event/DocumentEvent$ElementChange;",
            );
            if name == EVENT_IMPL {
                f.super_class = Some(undo::COMPOUND.into());
                f.interfaces.push(DOC_EVENT.into());
                f.declare_field(0, "change", "[C");
                f.declare_field(0, "lines", OBJ);
                for k in ["undo", "redo"] {
                    f.declare_method(a, k, "()V");
                }
                f.declare_method(a, "isSignificant", "()Z");
                for k in [
                    "getPresentationName",
                    "getUndoPresentationName",
                    "getRedoPresentationName",
                ] {
                    f.declare_method(a, k, "()Ljava/lang/String;");
                }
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
        REV => {
            f.declare_field(0, "next", OBJ);
            f.declare_field(0, "offset", "I");
            f.declare_field(0, "delta", "I");
        }
        POSITION | MARK => {
            if name == MARK {
                f.interfaces.push(POSITION.into());
                f.declare_field(0, "revision", OBJ);
                f.declare_field(0, "offset", "I");
            }
            f.declare_method(a, "getOffset", "()I");
        }
        ELEMENT | ABSTRACT_ELEMENT | BRANCH | LEAF => {
            if name == ABSTRACT_ELEMENT {
                f.access |= ABSTRACT;
                f.interfaces
                    .extend([ELEMENT.into(), "java/io/Serializable".into()]);
                f.declare_field(0, "document", OBJ);
                f.declare_field(0, "parent", OBJ);
            } else if name == BRANCH || name == LEAF {
                f.super_class = Some(ABSTRACT_ELEMENT.into());
                if name == BRANCH {
                    f.declare_field(0, "bounds", "[I");
                    f.declare_field(0, "children", "[Ljava/lang/Object;");
                } else {
                    f.declare_field(0, "start", OBJ);
                    f.declare_field(0, "end", OBJ);
                }
            }
            if name == ELEMENT {
                f.declare_method(a, "getAttributes", "()Ljavax/swing/text/AttributeSet;");
            }
            if matches!(name, ELEMENT | ABSTRACT_ELEMENT) {
                f.declare_method(a, "getDocument", GET_DOC);
                f.declare_method(a, "getParentElement", GET_ROOT);
            }
            for (key, desc) in [
                ("isLeaf", "()Z"),
                ("getName", "()Ljava/lang/String;"),
                ("getElementCount", "()I"),
                ("getElement", GET_LINE),
                ("getElementIndex", "(I)I"),
                ("getStartOffset", "()I"),
                ("getEndOffset", "()I"),
            ] {
                f.declare_method(
                    if name == ABSTRACT_ELEMENT {
                        PUBLIC | ABSTRACT
                    } else {
                        a
                    },
                    key,
                    desc,
                );
            }
        }
        DOC | BASE_DOC => {
            if name == DOC {
                string_constant(f, PUBLIC, "StreamDescriptionProperty", "stream");
                string_constant(f, PUBLIC, "TitleProperty", "title");
                f.declare_method(a, "getRootElements", "()[Ljavax/swing/text/Element;");
            }
            if name == BASE_DOC {
                f.access |= ABSTRACT;
                f.interfaces
                    .extend([DOC.into(), "java/io/Serializable".into()]);
                f.declare_field(PRIVATE, "units", "[C");
                f.declare_field(PRIVATE | TRANSIENT, "undoListeners", "Ljava/lang/Object;");
                f.declare_method(
                    a,
                    "getUndoableEditListeners",
                    "()[Ljavax/swing/event/UndoableEditListener;",
                );
                f.declare_method(
                    PROTECTED | NATIVE,
                    "fireUndoableEditUpdate",
                    undo::UNDO_CALLBACK,
                );
                f.declare_method(NATIVE, "unjwInsert", "(I[C)V");
                f.declare_method(NATIVE, "unjwRemove", "(II)V");
                f.declare_field(PRIVATE | TRANSIENT, "revision", OBJ);
                f.declare_field(PRIVATE | TRANSIENT, "root", OBJ);
                f.declare_method(a, "getParagraphElement", GET_LINE);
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
                ("getStartPosition", GET_POS),
                ("getEndPosition", GET_POS),
                ("createPosition", CREATE_POS),
                ("getDefaultRootElement", GET_ROOT),
                (
                    "addUndoableEditListener",
                    "(Ljavax/swing/event/UndoableEditListener;)V",
                ),
                (
                    "removeUndoableEditListener",
                    "(Ljavax/swing/event/UndoableEditListener;)V",
                ),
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
            f.interfaces.push("javax/accessibility/Accessible".into());
            f.interfaces.push("javax/swing/Scrollable".into());
            for (key, desc) in [
                (
                    "getPreferredScrollableViewportSize",
                    "()Ljava/awt/Dimension;",
                ),
                ("getScrollableUnitIncrement", "(Ljava/awt/Rectangle;II)I"),
                ("getScrollableBlockIncrement", "(Ljava/awt/Rectangle;II)I"),
                ("getScrollableTracksViewportWidth", "()Z"),
                ("getScrollableTracksViewportHeight", "()Z"),
            ] {
                f.declare_method(a, key, desc);
            }
            f.access |= ABSTRACT;
            f.super_class = Some(component::COMPONENT.into());
            f.declare_field(PRIVATE, "document", "Ljavax/swing/text/Document;");
            f.declare_field(PRIVATE, "editable", "Z");
            f.declare_field(PRIVATE, "dot", "I");
            f.declare_field(PRIVATE, "mark", "I");
            f.declare_method(PROTECTED | NATIVE, "<init>", "()V");
            for (key, desc) in [
                ("setDocument", SET_DOC),
                ("getDocument", GET_DOC),
                ("getText", "()Ljava/lang/String;"),
                ("setText", "(Ljava/lang/String;)V"),
                ("getText", READ),
                ("setEditable", "(Z)V"),
                ("isEditable", "()Z"),
                ("getCaretPosition", "()I"),
                ("setCaretPosition", "(I)V"),
                ("moveCaretPosition", "(I)V"),
                ("getSelectionStart", "()I"),
                ("getSelectionEnd", "()I"),
                ("setSelectionStart", "(I)V"),
                ("setSelectionEnd", "(I)V"),
                ("select", "(II)V"),
                ("selectAll", "()V"),
                ("getSelectedText", "()Ljava/lang/String;"),
                ("replaceSelection", "(Ljava/lang/String;)V"),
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
            if name == INPUT {
                super::component::declare_action(f);
                f.declare_field(PRIVATE, "command", "Ljava/lang/String;");
                f.declare_field(PRIVATE, "columnWidth", "I");
                for (k, d) in [
                    ("addActionListener", "(Ljava/awt/event/ActionListener;)V"),
                    ("removeActionListener", "(Ljava/awt/event/ActionListener;)V"),
                    ("getActionListeners", "()[Ljava/awt/event/ActionListener;"),
                    ("setActionCommand", "(Ljava/lang/String;)V"),
                    ("postActionEvent", "()V"),
                    ("isValidateRoot", "()Z"),
                    ("setDocument", SET_DOC),
                    ("getPreferredSize", "()Ljava/awt/Dimension;"),
                    ("setFont", "(Ljava/awt/Font;)V"),
                    ("scrollRectToVisible", "(Ljava/awt/Rectangle;)V"),
                ] {
                    f.declare_method(a, k, d);
                }
                for (k, d) in [
                    ("fireActionPerformed", "()V"),
                    ("getColumnWidth", "()I"),
                    ("createDefaultModel", GET_DOC),
                ] {
                    f.declare_method(PROTECTED | NATIVE, k, d);
                }
                f.declare_field(PRIVATE, "alignment", "I");
                f.declare_field(PRIVATE, "visibility", "Ljavax/swing/BoundedRangeModel;");
                f.declare_method(
                    a,
                    "getHorizontalVisibility",
                    "()Ljavax/swing/BoundedRangeModel;",
                );
                for prop in ["ScrollOffset", "HorizontalAlignment"] {
                    f.declare_method(a, &format!("get{prop}"), "()I");
                    f.declare_method(a, &format!("set{prop}"), "(I)V");
                }
            }
            if name == PASSWORD {
                f.declare_method(a, "getPassword", "()[C");
                f.declare_field(PRIVATE, "echo", "C");
                f.declare_method(a, "getEchoChar", "()C");
                f.declare_method(a, "setEchoChar", "(C)V");
                f.declare_method(a, "echoCharIsSet", "()Z");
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
                for name in ["columnWidth", "rowHeight"] {
                    f.declare_field(PRIVATE, name, "I");
                }
                for (k, d) in [
                    ("getColumnWidth", "()I"),
                    ("getRowHeight", "()I"),
                    ("createDefaultModel", GET_DOC),
                ] {
                    f.declare_method(PROTECTED | NATIVE, k, d);
                }
                for (k, d) in [
                    ("setDocument", SET_DOC),
                    ("setFont", "(Ljava/awt/Font;)V"),
                    ("getPreferredSize", "()Ljava/awt/Dimension;"),
                    (
                        "getPreferredScrollableViewportSize",
                        "()Ljava/awt/Dimension;",
                    ),
                    ("getScrollableUnitIncrement", "(Ljava/awt/Rectangle;II)I"),
                    ("getScrollableTracksViewportWidth", "()Z"),
                ] {
                    f.declare_method(a, k, d);
                }
                f.declare_field(PRIVATE, "tabSize", "Ljava/lang/Integer;");
                for prop in ["LineWrap", "WrapStyleWord"] {
                    f.declare_field(PRIVATE, prop, "Z");
                    f.declare_method(a, &format!("get{prop}"), "()Z");
                    f.declare_method(a, &format!("set{prop}"), "(Z)V");
                }
                for (key, desc) in [
                    ("setTabSize", "(I)V"),
                    ("getTabSize", "()I"),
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
