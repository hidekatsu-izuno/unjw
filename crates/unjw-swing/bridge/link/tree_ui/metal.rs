//! Metal's tree line style, row separators and disclosure icon hit test.
use super::*;
use unjw_swing::api::tree_ui::{
    BASIC as B, METAL as M,
    metal::{DECODE, FIELD, INIT, LISTENER, OWNER},
};
const G: &str = "java/awt/Graphics";
const STYLE: &str = "JTree.lineStyle";
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($name:expr,$d:expr) => {
            field(class, read_slot(l, class, m, M, $name, $d)?, 0, &mut c)
        };
    }
    macro_rules! read {
        ($t:expr,$id:expr,$name:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $name, "I")?,
                $id,
                &mut c,
            )
        };
    }
    macro_rules! tree {
        () => {
            get!("tree", TREE_TYPE)
        };
    }
    macro_rules! put {
        ($name:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, M, $name, $d)?),
            ])
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == ICON)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! parent {
        () => {{
            let n = l.signature(&m.descriptor)?.params.len() as u32;
            c.extend((0..=n).map(LocalGet));
            c.push(Call(
                l.special_call(class, &method(B, k, &m.descriptor), false)?
                    .0,
            ));
        }};
    }
    match k {
        "<init>" if m.class == LISTENER => c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(class, slot(l, class, m, LISTENER, "this$0", OWNER)?),
        ]),
        "<init>" => {
            let parent = l.classes.load(B)?;
            let ctor = l
                .construct(class, &method(B, k, "()V"), parent, class)?
                .context("MetalTreeUI super")?;
            c.extend([LocalGet(0), Call(ctor)]);
            put!("lineStyle", "I", I32Const(2));
            locals.push(PAYLOAD);
            let id = l.allocate(class, LISTENER)?;
            let ctor = l
                .construct(class, &method(LISTENER, k, INIT), id, id)?
                .context("line listener")?;
            c.extend([l.new_object(id), LocalTee(1), LocalGet(0), Call(ctor)]);
            put!("lineStyleListener", FIELD, LocalGet(1));
        }
        "propertyChange" => {
            let event = "java/beans/PropertyChangeEvent";
            c.extend([
                lit!(STYLE),
                LocalGet(1),
                call!(event, "getPropertyName", "()Ljava/lang/String;"),
                call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                If(E),
            ]);
            field(
                class,
                read_slot(l, class, m, LISTENER, "this$0", OWNER)?,
                0,
                &mut c,
            );
            c.extend([
                LocalGet(1),
                call!(event, "getNewValue", OBJ),
                call!(M, "decodeLineStyle", DECODE),
                End,
            ]);
        }
        "installUI" => {
            parent!();
            c.extend([
                LocalGet(0),
                LocalGet(1),
                lit!(STYLE),
                call!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                call!(M, "decodeLineStyle", DECODE),
                LocalGet(1),
            ]);
            get!("lineStyleListener", FIELD);
            c.push(call!(
                AWT,
                "addPropertyChangeListener",
                "(Ljava/beans/PropertyChangeListener;)V"
            ));
        }
        "uninstallUI" => {
            c.push(LocalGet(1));
            get!("lineStyleListener", FIELD);
            c.push(call!(
                AWT,
                "removePropertyChangeListener",
                "(Ljava/beans/PropertyChangeListener;)V"
            ));
            parent!();
        }
        "getHorizontalLegBuffer" => c.push(I32Const(3)),
        "decodeLineStyle" => {
            c.extend([LocalGet(1), RefIsNull, If(E)]);
            put!("lineStyle", "I", I32Const(2));
            c.extend([Return, End]);
            for (key, n) in [("Angled", 2), ("None", 0), ("Horizontal", 1)] {
                c.extend([
                    LocalGet(1),
                    lit!(key),
                    call!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                    If(E),
                ]);
                put!("lineStyle", "I", I32Const(n));
                c.extend([Return, End]);
            }
        }
        "paintHorizontalPartOfLeg" | "paintVerticalPartOfLeg" => {
            get!("lineStyle", "I");
            c.extend([I32Const(2), I32Eq, If(E)]);
            parent!();
            c.push(End);
        }
        "paint" => {
            parent!();
            get!("lineStyle", "I");
            c.extend([I32Const(1), I32Eq]);
            get!("largeModel", "Z");
            c.extend([
                I32Eqz,
                I32And,
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(M, "paintHorizontalSeparators", ui::PAINT),
                End,
            ]);
        }
        "isLocationInExpandControl" => {
            locals.extend([PAYLOAD, INT, INT]);
            tree!();
            c.extend([
                RefIsNull,
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                call!(M, "isLeaf", "(I)Z"),
                If(E),
                I32Const(0),
                Return,
                End,
                LocalGet(0),
                call!(M, "getExpandedIcon", "()Ljavax/swing/Icon;"),
                LocalTee(5),
                RefIsNull,
                If(BlockType::Result(INT)),
                I32Const(8),
                Else,
                LocalGet(5),
                call!(ICON, "getIconWidth", "()I"),
                I32Const(6),
                I32Add,
                End,
                LocalSet(6),
            ]);
            tree!();
            c.extend([
                call!(TREE, "getInsets", "()Ljava/awt/Insets;"),
                LocalTee(5),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            read!("java/awt/Insets", 5, "left");
            c.extend([LocalSet(7), End, LocalGet(7), LocalGet(2)]);
            get!("depthOffset", "I");
            c.extend([I32Add, I32Const(1), I32Sub]);
            get!("totalChildIndent", "I");
            c.extend([
                I32Mul,
                I32Add,
                LocalGet(0),
                call!(M, "getLeftChildIndent", "()I"),
                I32Add,
                LocalGet(6),
                I32Const(2),
                I32DivS,
                I32Sub,
                LocalTee(7),
                LocalGet(3),
                I32LeS,
                LocalGet(7),
                LocalGet(6),
                I32Add,
                LocalGet(3),
                I32GeS,
                I32And,
            ]);
        }
        "paintHorizontalSeparators" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, INT, INT]);
            c.extend([
                LocalGet(1),
                lit!("Tree.line"),
                Call(l.call(
                    class,
                    &method(
                        look::MANAGER,
                        "getColor",
                        "(Ljava/lang/Object;)Ljava/awt/Color;",
                    ),
                    false,
                )?),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(1),
                call!(G, "getClipBounds", "()Ljava/awt/Rectangle;"),
                LocalTee(3),
                RefIsNull,
                If(E),
                Return,
                End,
            ]);
            tree!();
            c.extend([
                call!(TREE, "getRowCount", "()I"),
                LocalSet(7),
                Block(E),
                Loop(E),
                LocalGet(6),
                LocalGet(7),
                I32GeS,
                BrIf(1),
                Block(E),
            ]);
            tree!();
            c.extend([
                LocalGet(6),
                call!(TREE, "getPathForRow", AT),
                LocalTee(4),
                RefIsNull,
                BrIf(0),
                LocalGet(4),
                call!(PATH, "getPathCount", "()I"),
                I32Const(2),
                I32Ne,
                BrIf(0),
            ]);
            tree!();
            c.extend([
                LocalGet(4),
                call!(
                    TREE,
                    "getPathBounds",
                    unjw_swing::api::tree_widget::geometry::GET_BOUNDS
                ),
                LocalTee(5),
                RefIsNull,
                BrIf(0),
                LocalGet(1),
            ]);
            read!(RECT, 3, "x");
            read!(RECT, 5, "y");
            read!(RECT, 3, "x");
            read!(RECT, 3, "width");
            c.push(I32Add);
            read!(RECT, 5, "y");
            c.extend([
                call!(G, "drawLine", "(IIII)V"),
                End,
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalSet(6),
                Br(0),
                End,
                End,
            ]);
        }
        _ => bail!("unknown MetalTreeUI method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
