//! JTextComponent delegates Reader and Writer operations to its current editor
//! kit. Publish the new model only after a successful read.
use super::*;
use unjw_swing::api::{
    component::COMPONENT,
    editor_kit as kit,
    highlighter::{GET_TEXT_UI, SET_TEXT_UI},
    laf::{GET_UI, MANAGER, TEXT_DELEGATE},
    text::{BAD, DOC, GET_DOC, SET_DOC, TEXT_COMPONENT as TEXT},
};
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($n:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($n, $k, $d), $n == DOC)?.0)
        };
    }
    macro_rules! stat {
        ($n:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($n, $k, $d), false)?)
        };
    }
    macro_rules! parent {
        () => {
            Call(
                l.special_call(class, &method(COMPONENT, k, &m.descriptor), false)?
                    .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    match k {
        "read" | "write" => {
            let read = k == "read";
            let editor = if read { 3 } else { 2 };
            let doc = editor + 1;
            let exception = doc + 1;
            locals.extend([PAYLOAD; 3]);
            if !read {
                c.extend([
                    LocalGet(0),
                    call!(TEXT, "getDocument", GET_DOC),
                    LocalSet(doc),
                ]);
            }
            c.extend([
                LocalGet(0),
                call!(TEXT, "getUI", GET_TEXT_UI),
                LocalTee(editor),
                RefIsNull,
                If(E),
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(kit::PANE)?)),
                If(E),
                LocalGet(0),
                call!(kit::PANE, "getEditorKit", kit::GET_KIT),
                LocalSet(editor),
                Else,
            ]);
            let ty = l.allocate(class, kit::DEFAULT)?;
            let init = l
                .construct(class, &method(kit::DEFAULT, "<init>", "()V"), ty, ty)?
                .context("default editor kit")?;
            c.extend([
                Call(l.initialize(ty)),
                l.new_object(ty),
                LocalTee(editor),
                Call(init),
                End,
                Else,
                LocalGet(editor),
                LocalGet(0),
                call!(
                    TEXT_DELEGATE,
                    "getEditorKit",
                    "(Ljavax/swing/text/JTextComponent;)Ljavax/swing/text/EditorKit;"
                ),
                LocalSet(editor),
                End,
            ]);
            if read {
                c.extend([
                    LocalGet(editor),
                    call!(kit::KIT, "createDefaultDocument", GET_DOC),
                    LocalSet(doc),
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(doc),
                    lit!("stream"),
                    LocalGet(2),
                    call!(
                        DOC,
                        "putProperty",
                        "(Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    End,
                ]);
            }
            c.extend([
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    E,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                LocalGet(editor),
                LocalGet(1),
                LocalGet(doc),
                I32Const(0),
            ]);
            if read {
                c.extend([
                    call!(kit::KIT, k, kit::READ),
                    LocalGet(0),
                    LocalGet(doc),
                    call!(TEXT, "setDocument", SET_DOC),
                ]);
            } else {
                c.extend([
                    LocalGet(doc),
                    call!(DOC, "getLength", "()I"),
                    call!(kit::KIT, k, kit::WRITE),
                ]);
            }
            c.extend([
                Return,
                End,
                Unreachable,
                End,
                LocalTee(exception),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BAD)?)),
                I32Eqz,
                If(E),
                LocalGet(exception),
                Throw(exceptions::TAG),
                End,
            ]);
            exceptions::throw_new_with_detail(
                l.exception(Builtin::IOException),
                [
                    LocalGet(exception),
                    call!("java/lang/Throwable", "getMessage", "()Ljava/lang/String;"),
                ],
                &mut c,
            );
        }
        "getToolTipText" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                parent!(),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                Return,
                End,
                LocalGet(0),
                call!(TEXT, "getUI", GET_TEXT_UI),
                LocalTee(2),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
                LocalGet(0),
                LocalGet(1),
                call!(
                    "java/awt/event/MouseEvent",
                    "getPoint",
                    "()Ljava/awt/Point;"
                ),
                call!(
                    TEXT_DELEGATE,
                    k,
                    "(Ljavax/swing/text/JTextComponent;Ljava/awt/Point;)Ljava/lang/String;"
                ),
            ]);
        }
        "viewToModel2D" => {
            let array = l.classes.load("[Ljavax/swing/text/Position$Bias;")?;
            c.extend([LocalGet(0),call!(TEXT,"getUI",GET_TEXT_UI),LocalGet(0),LocalGet(1),I32Const(1),l.new_array(array),
                call!(TEXT_DELEGATE,k,"(Ljavax/swing/text/JTextComponent;Ljava/awt/geom/Point2D;[Ljavax/swing/text/Position$Bias;)I")]);
        }
        "setComponentOrientation" => {
            locals.push(PAYLOAD);
            let attr = Builtin::Text(crate::wasm::bytecode::text::Class::TextAttribute);
            let id = l.classes.load_builtin(attr);
            c.extend([
                LocalGet(0),
                call!(TEXT, "getDocument", GET_DOC),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                Call(l.initialize(id)),
                LocalGet(2),
                GlobalGet(l.object_constant(attr, "RUN_DIRECTION").index),
                LocalGet(1),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                I32Eqz,
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                call!(
                    DOC,
                    "putProperty",
                    "(Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
                End,
                LocalGet(0),
                LocalGet(1),
                parent!(),
            ]);
        }
        "updateUI" => c.extend([
            LocalGet(0),
            LocalGet(0),
            stat!(MANAGER, "getUI", GET_UI),
            call!(TEXT, "setUI", SET_TEXT_UI),
            LocalGet(0),
            call!(COMPONENT, "invalidate", "()V"),
        ]),
        "removeNotify" => c.extend([LocalGet(0), parent!()]),
        "paramString" => {
            locals.push(PAYLOAD);
            let concat = call!(
                "java/lang/String",
                "concat",
                "(Ljava/lang/String;)Ljava/lang/String;"
            );
            c.extend([LocalGet(0), parent!()]);
            for (name, getter) in [
                ("caretColor", "getCaretColor"),
                ("disabledTextColor", "getDisabledTextColor"),
                ("editable", "isEditable"),
                ("margin", "getMargin"),
                ("selectedTextColor", "getSelectedTextColor"),
                ("selectionColor", "getSelectionColor"),
            ] {
                c.extend([lit!(format!(",{name}=")), concat.clone(), LocalGet(0)]);
                if name == "editable" {
                    c.extend([
                        call!(TEXT, getter, "()Z"),
                        stat!("java/lang/String", "valueOf", "(Z)Ljava/lang/String;"),
                    ]);
                } else {
                    let sig = if name == "margin" {
                        "()Ljava/awt/Insets;"
                    } else {
                        "()Ljava/awt/Color;"
                    };
                    c.extend([
                        call!(TEXT, getter, sig),
                        LocalTee(1),
                        RefIsNull,
                        If(BlockType::Result(PAYLOAD)),
                        lit!(""),
                        Else,
                        LocalGet(1),
                        call!("java/lang/Object", "toString", "()Ljava/lang/String;"),
                        End,
                    ]);
                }
                c.push(concat.clone());
            }
        }
        _ => bail!("unknown text component method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
