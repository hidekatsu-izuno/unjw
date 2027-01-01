//! Paint the selection background and focus outline behind the tree label.
use super::*;
use unjw_swing::api::resources::{self, EMPTY_UI};
const G: &str = "java/awt/Graphics";
const DIM: &str = "java/awt/Dimension";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const R: BlockType = BlockType::Result(PAYLOAD);
pub(super) fn bind<Rd: Read + Seek>(l: &mut Linker<Rd>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let (k, d) = (m.name.as_str(), m.descriptor.as_str());
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), $t == resources::ICON)?
                    .0,
            )
        };
    }
    macro_rules! base {
        () => {
            Call(l.special_call(class, &method(LABEL, k, d), false)?.0)
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(
                class,
                read_slot(l, class, m, LABEL_RENDERER, $key, $ty)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! put {
        ($key:expr,$id:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($id),
                store(class, slot(l, class, m, LABEL_RENDERER, $key, "Z")?),
            ])
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! lookup {
        ($s:expr,$key:expr,$d:expr) => {
            c.extend([
                lit!($s),
                Call(l.call(class, &method(MANAGER, $key, $d), false)?),
            ])
        };
    }
    macro_rules! alloc{($t:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
let ty=l.allocate(class,$t)?;
let init=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("tree cell appearance")?;
c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(init)]);
}}}
    match k {
        "getFont" => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(0), base!(), LocalTee(1), RefIsNull, If(E)]);
            get!("tree", TREE_TYPE);
            c.extend([
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                call!(AWT, k, d),
                Return,
                End,
                End,
                LocalGet(1),
            ]);
        }
        "setFont" | "setBackground" => {
            let res = l.classes.load(if k == "setFont" {
                resources::FONT
            } else {
                resources::COLOR
            })?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(res)),
                If(R),
                RefNull(NULL_REF),
                Else,
                LocalGet(1),
                End,
                base!(),
            ]);
        }
        "setIcon" => c.extend([LocalGet(0), LocalGet(1), base!()]),
        "getPreferredSize" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let ty = l.allocate(class, DIM)?;
            let init = l
                .construct(class, &method(DIM, "<init>", "(II)V"), ty, ty)?
                .context("renderer size")?;
            c.extend([
                LocalGet(0),
                base!(),
                LocalTee(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                l.new_object(ty),
                LocalTee(2),
            ]);
            field(ty, read_slot(l, class, m, DIM, "width", "I")?, 1, &mut c);
            c.extend([I32Const(3), I32Add]);
            field(ty, read_slot(l, class, m, DIM, "height", "I")?, 1, &mut c);
            c.extend([Call(init), LocalGet(2)]);
        }
        "updatePaintDefaults" => {
            locals.extend([PAYLOAD, PAYLOAD, I]);
            for (field, prop, default) in [
                (
                    "drawsFocusBorderAroundIcon",
                    "Tree.drawsFocusBorderAroundIcon",
                    0,
                ),
                (
                    "drawDashedFocusIndicator",
                    "Tree.drawDashedFocusIndicator",
                    0,
                ),
                ("fillBackground", "Tree.rendererFillBackground", 1),
            ] {
                lookup!(prop, "get", GET);
                let boolean = l.classes.load("java/lang/Boolean")?;
                c.extend([
                    LocalTee(1),
                    RefTestNonNull(HeapType::Concrete(boolean)),
                    If(BlockType::Result(I)),
                    LocalGet(1),
                    call!("java/lang/Boolean", "booleanValue", "()Z"),
                    Else,
                    I32Const(default),
                    End,
                    LocalSet(3),
                ]);
                put!(field, 3);
            }
            get!("inited", "Z");
            c.extend([
                I32Eqz,
                LocalGet(0),
                call!(COMPONENT, "getBorder", "()Ljavax/swing/border/Border;"),
            ]);
            let resource = l.classes.load(resources::RESOURCE)?;
            l.type_test(resource, &mut c);
            c.extend([I32Or, If(E)]);
            lookup!(
                "Tree.rendererMargins",
                "getInsets",
                "(Ljava/lang/Object;)Ljava/awt/Insets;"
            );
            c.extend([LocalTee(1), RefIsNull, If(E)]);
            alloc!(
                EMPTY_UI,
                "(IIII)V",
                2,
                I32Const(0),
                I32Const(0),
                I32Const(0),
                I32Const(0)
            );
            c.push(Else);
            alloc!(EMPTY_UI, "(Ljava/awt/Insets;)V", 2, LocalGet(1));
            c.extend([
                End,
                LocalGet(0),
                LocalGet(2),
                call!(COMPONENT, "setBorder", "(Ljavax/swing/border/Border;)V"),
                End,
            ]);
        }
        "getLabelStart" => {
            locals.extend([PAYLOAD, I]);
            c.extend([
                LocalGet(0),
                call!(LABEL, "getIcon", ICON_GET),
                LocalTee(1),
                RefIsNull,
                LocalGet(0),
                call!(LABEL, "getText", "()Ljava/lang/String;"),
                RefIsNull,
                I32Or,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(1),
                call!(resources::ICON, "getIconWidth", "()I"),
                LocalGet(0),
                call!(LABEL, "getIconTextGap", "()I"),
                I32Const(1),
                I32Sub,
                LocalTee(2),
                I32Const(0),
                I32GtS,
                If(BlockType::Result(I)),
                LocalGet(2),
                Else,
                I32Const(0),
                End,
                I32Add,
            ]);
        }
        "firePropertyChange" if d == PROPERTY => {
            c.extend([
                Block(E),
                LocalGet(1),
                lit!("text"),
                RefEq,
                BrIf(0),
                Block(E),
            ]);
            for name in ["graphicsConfiguration", "font", "foreground"] {
                c.extend([LocalGet(1), lit!(name), RefEq, BrIf(0)]);
            }
            c.extend([
                Return,
                End,
                LocalGet(2),
                LocalGet(3),
                RefEq,
                If(E),
                Return,
                End,
                LocalGet(0),
                lit!("html"),
                call!(COMPONENT, "getClientProperty", GET),
                RefIsNull,
                If(E),
                Return,
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                base!(),
            ]);
        }
        "paint" => {
            locals.extend([PAYLOAD, PAYLOAD, I, I, I, I, I, I]);
            get!("isDropCell", "Z");
            c.push(If(R));
            lookup!(
                "Tree.dropCellBackground",
                "getColor",
                "(Ljava/lang/Object;)Ljava/awt/Color;"
            );
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(R),
                LocalGet(0),
                call!(LABEL_RENDERER, "getBackgroundSelectionColor", COLOR_GET),
                Else,
                LocalGet(2),
                End,
                Else,
            ]);
            get!("selected", "Z");
            c.extend([
                If(R),
                LocalGet(0),
                call!(LABEL_RENDERER, "getBackgroundSelectionColor", COLOR_GET),
                Else,
                LocalGet(0),
                call!(LABEL_RENDERER, "getBackgroundNonSelectionColor", COLOR_GET),
                LocalTee(2),
                RefIsNull,
                If(R),
                LocalGet(0),
                call!(AWT, "getBackground", COLOR_GET),
                Else,
                LocalGet(2),
                End,
                End,
                End,
                LocalSet(2),
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(LABEL_RENDERER, "getLabelStart", "()I"),
                        false,
                    )?
                    .0,
                ),
                LocalSet(4),
                LocalGet(0),
                call!(AWT, "getWidth", "()I"),
                LocalGet(4),
                I32Sub,
                LocalSet(5),
                LocalGet(0),
                call!(AWT, "getHeight", "()I"),
                LocalSet(6),
                LocalGet(0),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                LocalGet(4),
                I32Mul,
                LocalSet(7),
            ]);
            get!("fillBackground", "Z");
            c.extend([
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                I32And,
                If(E),
                LocalGet(1),
                LocalGet(2),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(1),
                LocalGet(7),
                I32Const(0),
                LocalGet(5),
                LocalGet(6),
                call!(G, "fillRect", "(IIII)V"),
                End,
            ]);
            get!("hasFocus", "Z");
            c.push(If(E));
            get!("drawsFocusBorderAroundIcon", "Z");
            c.extend([
                If(E),
                I32Const(0),
                LocalSet(7),
                LocalGet(0),
                call!(AWT, "getWidth", "()I"),
                LocalSet(5),
                End,
            ]);
            get!("drawDashedFocusIndicator", "Z");
            c.extend([LocalTee(8), I32Eqz]);
            get!("selected", "Z");
            c.extend([
                I32Or,
                LocalGet(0),
                call!(LABEL_RENDERER, "getBorderSelectionColor", COLOR_GET),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                I32And,
                If(E),
                LocalGet(1),
                LocalGet(3),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(1),
                LocalGet(7),
                I32Const(0),
                LocalGet(5),
                I32Const(1),
                I32Sub,
                LocalGet(6),
                I32Const(1),
                I32Sub,
                call!(G, "drawRect", "(IIII)V"),
                End,
                LocalGet(8),
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                I32And,
                If(E),
            ]);
            alloc!(
                "java/awt/Color",
                "(I)V",
                3,
                LocalGet(2),
                call!("java/awt/Color", "getRGB", "()I"),
                I32Const(-1),
                I32Xor
            );
            c.extend([
                LocalGet(1),
                LocalGet(3),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
            ]);
            for horizontal in [true, false] {
                c.extend([
                    I32Const(0),
                    LocalSet(9),
                    Block(E),
                    Loop(E),
                    LocalGet(9),
                    LocalGet(if horizontal { 5 } else { 6 }),
                    I32GeS,
                    BrIf(1),
                ]);
                for far in [false, true] {
                    c.extend([LocalGet(1), LocalGet(7)]);
                    if horizontal {
                        c.extend([LocalGet(9), I32Add]);
                    } else if far {
                        c.extend([LocalGet(5), I32Add, I32Const(1), I32Sub]);
                    }
                    if !horizontal {
                        c.push(LocalGet(9));
                    } else if far {
                        c.extend([LocalGet(6), I32Const(1), I32Sub]);
                    } else {
                        c.push(I32Const(0));
                    }
                    c.extend([I32Const(1), I32Const(1), call!(G, "fillRect", "(IIII)V")]);
                }
                c.extend([
                    LocalGet(9),
                    I32Const(2),
                    I32Add,
                    LocalSet(9),
                    Br(0),
                    End,
                    End,
                ]);
            }
            c.extend([End, End, LocalGet(0), LocalGet(1), base!()]);
        }
        "validate" | "invalidate" | "revalidate" | "repaint" | "firePropertyChange" => {}
        _ => bail!("unknown renderer paint operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
