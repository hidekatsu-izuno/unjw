//! Delayed editing is armed only by a left click on the sole selected path.
use super::*;
use unjw_swing::api::{
    resources,
    timer::{TIMER, TIMER_TYPE},
    tree_widget::geometry::FIND_PATH,
};
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const G: &str = "java/awt/Graphics";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, CELL | ICON | TREE_API),
                )?
                .0,
            )
        };
    }
    macro_rules! own {
        ($k:expr,$d:expr) => {
            call!(DEFAULT_EDITOR, $k, $d)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! outer {
        ($k:expr,$d:expr) => {
            field(
                l.classes.load(DEFAULT_EDITOR)?,
                read_slot(l, class, m, DEFAULT_EDITOR, $k, $d)?,
                2,
                &mut c,
            )
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$id:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($id),
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    match k {
        "startEditingTimer" => {
            locals.push(PAYLOAD);
            get!("timer", TIMER_TYPE);
            c.extend([LocalTee(1), RefIsNull, If(E)]);
            let timer = l.allocate(class, TIMER)?;
            let init = l
                .construct(
                    class,
                    &method(TIMER, "<init>", "(ILjava/awt/event/ActionListener;)V"),
                    timer,
                    timer,
                )?
                .context("tree editing timer")?;
            c.extend([
                l.new_object(timer),
                LocalTee(1),
                I32Const(1200),
                LocalGet(0),
                Call(init),
                LocalGet(1),
                I32Const(0),
                call!(TIMER, "setRepeats", "(Z)V"),
            ]);
            put!("timer", TIMER_TYPE, 1);
            c.extend([End, LocalGet(1), call!(TIMER, "start", "()V")]);
        }
        "stopEditingTimer" => {
            locals.push(PAYLOAD);
            get!("timer", TIMER_TYPE);
            c.extend([
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                call!(TIMER, "stop", "()V"),
                End,
            ]);
        }
        "isCellEditable" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I]);
            let tree = l.classes.load(TREE)?;
            let mouse = l.classes.load(MOUSE)?;
            c.extend([
                Block(E),
                LocalGet(1),
                RefIsNull,
                BrIf(0),
                LocalGet(1),
                call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(tree)),
                I32Eqz,
                BrIf(0),
                LocalGet(0),
                LocalGet(2),
                own!("setTree", SET_TREE),
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(mouse)),
                I32Eqz,
                BrIf(0),
                LocalGet(2),
                LocalGet(1),
                call!(MOUSE, "getX", "()I"),
                LocalGet(1),
                call!(MOUSE, "getY", "()I"),
                call!(TREE, "getPathForLocation", FIND_PATH),
                LocalTee(3),
                RefIsNull,
                BrIf(0),
            ]);
            get!("lastPath", PATH_TYPE);
            c.extend([
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                LocalGet(3),
                call!(PATH, "equals", "(Ljava/lang/Object;)Z"),
                LocalSet(5),
                End,
                LocalGet(2),
                LocalGet(3),
                call!(TREE, "getRowForPath", ROW),
                LocalSet(6),
            ]);
            put!("lastRow", "I", 6);
            c.extend([
                LocalGet(3),
                call!(PATH, "getLastPathComponent", "()Ljava/lang/Object;"),
                LocalSet(4),
                LocalGet(0),
                LocalGet(2),
                LocalGet(4),
                LocalGet(2),
                LocalGet(6),
                call!(TREE, "isRowSelected", "(I)Z"),
                LocalGet(2),
                LocalGet(3),
                call!(TREE, "isExpanded", CHECK),
                LocalGet(2),
                call!(TREE, "getModel", GET_TREE),
                LocalGet(4),
                call!(TREE_API, "isLeaf", "(Ljava/lang/Object;)Z"),
                LocalGet(6),
                own!("determineOffset", OFFSET),
                End,
            ]);
            get!("realEditor", EDITOR_TYPE);
            c.extend([
                LocalGet(1),
                call!(CELL, k, ON_EVENT),
                I32Eqz,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                own!("canEditImmediately", ON_EVENT),
                If(E),
                LocalGet(0),
                own!("prepareForEditing", "()V"),
                I32Const(1),
                Return,
                End,
                LocalGet(5),
                If(E),
                LocalGet(0),
                LocalGet(1),
                own!("shouldStartEditingTimer", ON_EVENT),
                If(E),
                LocalGet(0),
                own!("startEditingTimer", "()V"),
                I32Const(0),
                Return,
                End,
                End,
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(DEFAULT_EDITOR, "stopEditingTimer", "()V"),
                        false,
                    )?
                    .0,
                ),
                I32Const(0),
            ]);
        }
        "getFont" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let font = l.classes.load(resources::FONT)?;
            c.extend([
                Block(E),
                LocalGet(0),
                Call(l.special_call(class, &method(INPUT, k, d), false)?.0),
                LocalTee(1),
                RefTestNonNull(HeapType::Concrete(font)),
                I32Eqz,
                BrIf(0),
                LocalGet(0),
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
                LocalTee(2),
                RefIsNull,
                BrIf(0),
                LocalGet(2),
                call!(AWT, "getFont", READ_FONT),
                LocalTee(2),
                RefIsNull,
                BrIf(0),
                LocalGet(2),
                Return,
                End,
                LocalGet(1),
            ]);
        }
        "paint" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I, I, I, I, I, I]);
            get!("owner", OUTER);
            c.push(LocalSet(2));
            c.extend([
                LocalGet(0),
                call!(AWT, "getWidth", "()I"),
                LocalSet(5),
                LocalGet(0),
                call!(AWT, "getHeight", "()I"),
                LocalSet(6),
            ]);
            outer!("editingIcon", ICON_TYPE);
            c.extend([
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(3),
                call!(ICON, "getIconHeight", "()I"),
                LocalSet(7),
            ]);
            outer!("editingComponent", COMPONENT_TYPE);
            c.extend([
                LocalTee(4),
                LocalGet(4),
                call!(AWT, "getFont", READ_FONT),
                call!(
                    AWT,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
                call!("java/awt/FontMetrics", "getHeight", "()I"),
                LocalSet(8),
                LocalGet(7),
                I32Const(2),
                I32DivS,
                LocalGet(8),
                I32Const(2),
                I32DivS,
                I32Sub,
                LocalTee(9),
                I32Const(0),
                I32LtS,
                If(BlockType::Result(I)),
                LocalGet(9),
                Else,
                I32Const(0),
                End,
                LocalSet(10),
                LocalGet(9),
                LocalGet(8),
                I32Add,
                LocalTee(11),
                LocalGet(7),
                I32GtS,
                If(BlockType::Result(I)),
                LocalGet(11),
                Else,
                LocalGet(7),
                End,
                LocalGet(10),
                I32Sub,
                LocalSet(11),
                LocalGet(3),
                LocalGet(0),
                LocalGet(1),
                LocalGet(0),
                call!(AWT, "getComponentOrientation", GET_ORIENT),
                call!(ORIENT, "isLeftToRight", "()Z"),
                If(BlockType::Result(I)),
                I32Const(0),
                Else,
                LocalGet(5),
                LocalGet(3),
                call!(ICON, "getIconWidth", "()I"),
                I32Sub,
                End,
                LocalGet(6),
                I32Const(2),
                I32DivS,
                LocalGet(10),
                I32Sub,
                LocalGet(11),
                I32Const(2),
                I32DivS,
                I32Sub,
                call!(
                    ICON,
                    "paintIcon",
                    "(Ljava/awt/Component;Ljava/awt/Graphics;II)V"
                ),
                End,
                LocalGet(2),
                own!("getBorderSelectionColor", "()Ljava/awt/Color;"),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(3),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(1),
                I32Const(0),
                I32Const(0),
                LocalGet(5),
                I32Const(1),
                I32Sub,
                LocalGet(6),
                I32Const(1),
                I32Sub,
                call!(G, "drawRect", "(IIII)V"),
                End,
                LocalGet(0),
                LocalGet(1),
                Call(l.special_call(class, &method(CONT, k, d), false)?.0),
            ]);
        }
        _ => bail!("tree editor operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
