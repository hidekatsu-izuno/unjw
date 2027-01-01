//! Detached text shell and page-local title borders. Advance the page end
//! only at a complete row boundary, splitting rows taller than the page.
use super::*;
use unjw_swing::api::{
    editor_kit::{PANE, RICH},
    resources::{BORDER, EMPTY_BORDER, GET_INSETS, PAINT_EDGE, TITLE_ARGS, TITLED},
    text::{AREA, INPUT, PASSWORD, SET_DOC},
    views::printing::{FONT, FORMAT},
};
const G: &str = "java/awt/Graphics";
const PAGE: &str = "java/awt/print/PageFormat";
const RECT: &str = "java/awt/Rectangle";
const INSETS: &str = "java/awt/Insets";
const INT: BlockType = BlockType::Result(I);
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, DOC | BORDER))?
                    .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! init{($t:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
let ty=l.allocate(class,$t)?;
let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("text page dependency")?;
c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(ctor)]);
}}}
    macro_rules! write {
        ($key:expr,$ty:expr,$id:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($id),
                store(class, slot(l, class, m, PRINTABLE, $key, $ty)?),
            ])
        };
    }
    macro_rules! read {
        ($key:expr,$ty:expr) => {
            field(
                class,
                read_slot(l, class, m, PRINTABLE, $key, $ty)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! member {
        ($t:expr,$key:expr,$id:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $key, "I")?,
                $id,
                &mut c,
            )
        };
    }
    macro_rules! copy {
        ($t:expr,$k:expr,$d:expr) => {
            c.extend([
                LocalGet(4),
                LocalGet(1),
                call!($t, &format!("get{}", $k), &format!("(){}", $d)),
                call!($t, &format!("set{}", $k), &format!("({})V", $d)),
            ])
        };
    }
    if m.name == "<init>" {
        // A detached text component may have no inherited font. Keep the
        // fallback local to the print shell and derive only the titles in use.
        locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
        c.extend([
            LocalGet(1),
            call!(AWT, "getFont", "()Ljava/awt/Font;"),
            LocalTee(6),
            RefIsNull,
            If(E),
        ]);
        init!(
            "java/awt/Font",
            "(Ljava/lang/String;II)V",
            6,
            lit!("Dialog"),
            I32Const(0),
            I32Const(12)
        );
        c.push(End);
        for (p, fmt, bold, size) in [("header", 2, 1, 18f32), ("footer", 3, 0, 12f32)] {
            write!(&format!("{p}Format"), FORMAT, fmt);
            c.extend([
                LocalGet(fmt),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(6),
                I32Const(bold),
                F32Const(size.into()),
                call!("java/awt/Font", "deriveFont", "(IF)Ljava/awt/Font;"),
                LocalSet(5),
            ]);
            write!(&format!("{p}Font"), FONT, 5);
            c.push(End);
        }
        c.push(Block(E));
        for ty in [PASSWORD, INPUT, AREA, RICH, PANE] {
            let class_id = l.classes.load(ty)?;
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(class_id)),
                If(E),
            ]);
            init!(ty, "()V", 4);
            match ty {
                INPUT | PASSWORD => {
                    if ty == PASSWORD {
                        copy!(PASSWORD, "EchoChar", "C");
                    }
                    copy!(INPUT, "HorizontalAlignment", "I");
                }
                AREA => {
                    copy!(AREA, "LineWrap", "Z");
                    copy!(AREA, "WrapStyleWord", "Z");
                    copy!(AREA, "TabSize", "I");
                }
                _ => {
                    for property in [
                        "JEditorPane.honorDisplayProperties",
                        "JEditorPane.w3cLengthUnits",
                        "charset",
                    ] {
                        c.extend([
                            LocalGet(4),
                            lit!(property),
                            LocalGet(1),
                            lit!(property),
                            call!(
                                COMPONENT,
                                "getClientProperty",
                                "(Ljava/lang/Object;)Ljava/lang/Object;"
                            ),
                            call!(
                                COMPONENT,
                                "putClientProperty",
                                "(Ljava/lang/Object;Ljava/lang/Object;)V"
                            ),
                        ]);
                    }
                }
            }
            c.extend([Br(1), End]);
        }
        init!(AREA, "()V", 4);
        c.push(End);
        for (ty, name) in [
            (COMPONENT, "Opaque"),
            (TEXT_COMPONENT, "Editable"),
            (AWT, "Enabled"),
        ] {
            c.extend([
                LocalGet(4),
                LocalGet(1),
                call!(ty, &format!("is{name}"), "()Z"),
                call!(ty, &format!("set{name}"), "(Z)V"),
            ]);
        }
        c.extend([
            LocalGet(4),
            LocalGet(6),
            call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
        ]);
        for (k, d) in [
            ("Background", "Ljava/awt/Color;"),
            ("Foreground", "Ljava/awt/Color;"),
            ("ComponentOrientation", "Ljava/awt/ComponentOrientation;"),
        ] {
            copy!(AWT, k, d);
        }
        c.extend([
            LocalGet(4),
            LocalGet(1),
            call!(TEXT_COMPONENT, "getDocument", GET_DOC),
            call!(TEXT_COMPONENT, "setDocument", SET_DOC),
            // Pagination calls modelToView even when this detached shell
            // has never been added to a container. Install the view against
            // the shared document, then remove any UI-provided border.
            LocalGet(4),
            call!(
                TEXT_COMPONENT,
                "getUI",
                unjw_swing::api::highlighter::GET_TEXT_UI
            ),
            RefIsNull,
            If(E),
            LocalGet(4),
            call!(TEXT_COMPONENT, "updateUI", "()V"),
            End,
            LocalGet(4),
            RefNull(NULL_REF),
            call!(COMPONENT, "setBorder", "(Ljavax/swing/border/Border;)V"),
        ]);
        write!("printShell", SHELL, 4);
    } else {
        locals.extend([PAYLOAD; 6]);
        locals.extend([I; 10]);
        read!("printShell", SHELL);
        c.push(LocalSet(4));
        for (k, id) in [("getImageableWidth", 10), ("getImageableHeight", 11)] {
            c.extend([
                LocalGet(2),
                call!(PAGE, k, "()D"),
                F64Floor,
                I32TruncSatF64S,
                LocalSet(id),
            ]);
        }
        let field_class = l.classes.load(INPUT)?;
        c.extend([
            LocalGet(4),
            LocalGet(10),
            LocalGet(4),
            RefTestNonNull(HeapType::Concrete(field_class)),
            If(INT),
            LocalGet(4),
            call!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
            LocalSet(8),
        ]);
        member!("java/awt/Dimension", "height", 8);
        c.extend([
            Else,
            I32Const(i32::MAX - 1000),
            End,
            call!(AWT, "setSize", "(II)V"),
        ]);
        init!(
            EMPTY_BORDER,
            "(IIII)V",
            5,
            I32Const(0),
            I32Const(0),
            I32Const(0),
            I32Const(0)
        );
        let arr = l.classes.load("[Ljava/lang/Object;")?;
        for (part, position) in [("header", 1), ("footer", 6)] {
            read!(&format!("{part}Format"), FORMAT);
            c.extend([
                LocalTee(6),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(6),
                LocalGet(3),
                I32Const(1),
                I32Add,
                Call(l.call(
                    class,
                    &method("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                    false,
                )?),
                ArrayNewFixed {
                    array_type_index: arr,
                    array_size: 1,
                },
                call!(
                    "java/text/Format",
                    "format",
                    "(Ljava/lang/Object;)Ljava/lang/String;"
                ),
                LocalSet(6),
            ]);
            read!(&format!("{part}Font"), FONT);
            c.push(LocalSet(7));
            init!(
                TITLED,
                TITLE_ARGS[5],
                8,
                LocalGet(5),
                LocalGet(6),
                I32Const(2),
                I32Const(position),
                LocalGet(7),
                LocalGet(4),
                call!(AWT, "getForeground", "()Ljava/awt/Color;")
            );
            c.extend([LocalGet(8), LocalSet(5), End]);
        }
        c.extend([
            LocalGet(5),
            LocalGet(4),
            call!(BORDER, "getBorderInsets", GET_INSETS),
            LocalSet(6),
            LocalGet(11),
        ]);
        member!(INSETS, "top", 6);
        c.extend([LocalTee(12), I32Sub]);
        member!(INSETS, "bottom", 6);
        c.extend([
            I32Sub,
            LocalTee(13),
            I32Const(0),
            I32LeS,
            LocalGet(3),
            I32Const(0),
            I32LtS,
            I32Or,
            If(E),
            I32Const(1),
            Return,
            End,
            LocalGet(4),
            call!(TEXT_COMPONENT, "getDocument", GET_DOC),
            call!(DOC, "getLength", "()I"),
            LocalSet(14),
        ]);
        // Iterate model positions, retaining the next unconsumed row across page boundaries.
        c.extend([
            Block(E),
            Loop(E),
            LocalGet(15),
            LocalGet(14),
            I32GeS,
            If(E),
            I32Const(1),
            Return,
            End,
            LocalGet(17),
            LocalSet(16),
            Block(E),
            Loop(E),
            LocalGet(15),
            LocalGet(14),
            I32GeS,
            BrIf(1),
            LocalGet(4),
            LocalGet(15),
            call!(TEXT_COMPONENT, "modelToView", "(I)Ljava/awt/Rectangle;"),
            LocalTee(7),
            RefIsNull,
            I32Eqz,
            If(E),
        ]);
        member!(RECT, "y", 7);
        member!(RECT, "height", 7);
        c.extend([
            I32Add,
            LocalTee(18),
            LocalGet(16),
            I32Sub,
            LocalGet(13),
            I32GtS,
            If(E),
            LocalGet(17),
            LocalGet(16),
            I32Eq,
            If(E),
            LocalGet(16),
            LocalGet(13),
            I32Add,
            LocalSet(17),
            End,
            Br(3),
            End,
            LocalGet(18),
            LocalGet(17),
            I32GtS,
            If(E),
            LocalGet(18),
            LocalSet(17),
            End,
            End,
            LocalGet(15),
            I32Const(1),
            I32Add,
            LocalSet(15),
            Br(0),
            End,
            End,
            LocalGet(16),
            LocalGet(17),
            I32GeS,
            If(E),
            I32Const(1),
            Return,
            End,
            LocalGet(0),
            cast(class),
        ]);
        read!("pageCount", "I");
        c.extend([
            LocalGet(19),
            I32Const(1),
            I32Add,
            Call(l.call(class, &method("java/lang/Math", "max", "(II)I"), false)?),
            store(class, slot(l, class, m, PRINTABLE, "pageCount", "I")?),
            LocalGet(19),
            LocalGet(3),
            I32Eq,
            BrIf(1),
            LocalGet(19),
            I32Const(1),
            I32Add,
            LocalSet(19),
            Br(0),
            End,
            End,
        ]);
        c.extend([
            LocalGet(1),
            call!(G, "create", "()Ljava/awt/Graphics;"),
            LocalTee(9),
            LocalGet(2),
            call!(PAGE, "getImageableX", "()D"),
            LocalGet(2),
            call!(PAGE, "getImageableY", "()D"),
            call!("java/awt/Graphics2D", "translate", "(DD)V"),
            LocalGet(5),
            LocalGet(4),
            LocalGet(9),
            I32Const(0),
            I32Const(0),
            LocalGet(10),
            LocalGet(11),
            call!(BORDER, "paintBorder", PAINT_EDGE),
            LocalGet(9),
            I32Const(0),
            LocalGet(12),
            call!(G, "translate", "(II)V"),
            LocalGet(9),
            I32Const(0),
            I32Const(0),
            LocalGet(2),
            call!(PAGE, "getWidth", "()D"),
            I32TruncSatF64S,
            LocalGet(17),
            LocalGet(16),
            I32Sub,
            call!(G, "clipRect", "(IIII)V"),
            LocalGet(9),
            I32Const(0),
            I32Const(0),
            LocalGet(16),
            I32Sub,
            call!(G, "translate", "(II)V"),
            LocalGet(4),
            LocalGet(9),
            call!(COMPONENT, "print", "(Ljava/awt/Graphics;)V"),
            LocalGet(9),
            call!(G, "dispose", "()V"),
            I32Const(0),
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
