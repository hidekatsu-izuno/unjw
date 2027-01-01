//! JTree scrolling, tooltip coordinate translation, and selection event forwarding.
use super::*;
use unjw_swing::api::{
    component_events::LISTENER_TYPE,
    events::REGISTRY,
    layer::LAYER,
    table_layout::SIZE,
    tree_widget::{
        geometry::{GET_BOUNDS, ROW_BOUNDS},
        renderer::{READ_RENDERER, RENDER, RENDERER_API},
        support::*,
    },
    viewport::VIEW,
};
const AWT: &str = "java/awt/Component";
const RECT: &str = "java/awt/Rectangle";
const DIM: &str = "java/awt/Dimension";
const MOUSE: &str = "java/awt/event/MouseEvent";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const RESULT: BlockType = BlockType::Result(I);
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let (n, k) = (m.class.as_str(), m.name.as_str());
    if !matches!(k, "<clinit>" | "sharedInstance") {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, TREE_API | CONTRACT | RENDERER_API),
                )?
                .0,
            )
        };
    }
    macro_rules! tree {
        ($k:expr,$d:expr) => {
            call!(TREE, $k, $d)
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! set {
        ($key:expr,$ty:expr,$value:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $value,
                store(class, slot(l, class, m, n, $key, $ty)?),
            ])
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
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    if n == EMPTY_MODEL {
        match k {
            "<init>" => {
                let base = l.classes.load(CHOICE)?;
                let init = l
                    .construct(class, &method(CHOICE, k, "()V"), base, class)?
                    .context("empty selection")?;
                c.extend([LocalGet(0), Call(init)]);
            }
            "<clinit>" | "sharedInstance" => {
                let idx = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: n.into(),
                            name: "sharedInstance".into(),
                            descriptor: SHARED.into(),
                        },
                        true,
                        k == "<clinit>",
                    )?
                    .index;
                if k == "<clinit>" {
                    locals.push(PAYLOAD);
                    let ty = l.allocate(class, n)?;
                    let init = l
                        .construct(class, &method(n, "<init>", "()V"), ty, ty)?
                        .context("empty selection singleton")?;
                    c.extend([
                        l.new_object(ty),
                        LocalTee(0),
                        Call(init),
                        LocalGet(0),
                        GlobalSet(idx),
                    ]);
                } else {
                    c.extend([Call(l.initialize(class)), GlobalGet(idx)]);
                }
            }
            _ => {} // The shared empty model never accepts a selection, a row mapper or listeners.
        }
    } else {
        match k {
            "<init>" => set!("this$0", TREE_TYPE, LocalGet(1)),
            "valueChanged" => {
                get!("this$0", TREE_TYPE);
                c.push(LocalGet(1));
                get!("this$0", TREE_TYPE);
                c.extend([
                    call!(TREE_CHOICE, "cloneWithSource", GET),
                    tree!("fireValueChanged", FIRE),
                ]);
            }
            "addTreeSelectionListener" | "removeTreeSelectionListener" => {
                let add = k.starts_with("add");
                locals.push(PAYLOAD);
                let listener = l.classes.load(PATH_LISTENER)?;
                field(
                    class,
                    read_slot(l, class, m, COMPONENT, "listenerList", LISTENER_TYPE)?,
                    0,
                    &mut c,
                );
                c.extend([
                    Call(l.class_mirror(listener).1),
                    LocalGet(1),
                    call!(
                        REGISTRY,
                        if add { "add" } else { "remove" },
                        "(Ljava/lang/Class;Ljava/util/EventListener;)V"
                    ),
                ]);
                field(
                    class,
                    read_slot(l, class, m, COMPONENT, "listenerList", LISTENER_TYPE)?,
                    0,
                    &mut c,
                );
                c.extend([
                    Call(l.class_mirror(listener).1),
                    call!(REGISTRY, "getListenerCount", "(Ljava/lang/Class;)I"),
                    I32Const(if add { 1 } else { 0 }),
                    I32Eq,
                    If(E),
                ]);
                if add {
                    let ty = l.allocate(class, REDIRECT)?;
                    let init = l
                        .construct(class, &method(REDIRECT, "<init>", ADAPTER_CTOR), ty, ty)?
                        .context("tree selection redirector")?;
                    c.extend([l.new_object(ty), LocalTee(2), LocalGet(0), Call(init)]);
                    set!("selectionRedirector", REDIRECT_TYPE, LocalGet(2));
                }
                c.extend([LocalGet(0), tree!("getSelectionModel", GET_SELECTION)]);
                get!("selectionRedirector", REDIRECT_TYPE);
                c.push(call!(CONTRACT, k, LISTEN));
                if !add {
                    set!("selectionRedirector", REDIRECT_TYPE, RefNull(NULL_REF));
                }
                c.push(End);
            }
            "isLargeModel" => get!("largeModel", "Z"),
            "setLargeModel" => {
                c.extend([LocalGet(0), lit!("largeModel")]);
                get!("largeModel", "Z");
                set!("largeModel", "Z", LocalGet(1));
                c.extend([
                    LocalGet(1),
                    call!(COMPONENT, "firePropertyChange", "(Ljava/lang/String;ZZ)V"),
                ]);
            }
            "treeDidChange" => c.extend([
                LocalGet(0),
                call!(COMPONENT, "revalidate", "()V"),
                LocalGet(0),
                call!(COMPONENT, "repaint", "()V"),
            ]),
            "paramString" => {
                let concat = l
                    .virtual_call(
                        class,
                        &method(
                            "java/lang/String",
                            "concat",
                            "(Ljava/lang/String;)Ljava/lang/String;",
                        ),
                        false,
                    )?
                    .0;
                c.extend([
                    LocalGet(0),
                    Call(
                        l.special_call(
                            class,
                            &method(COMPONENT, "paramString", "()Ljava/lang/String;"),
                            false,
                        )?
                        .0,
                    ),
                ]);
                for (key, ty) in [
                    ("editable", "Z"),
                    ("invokesStopCellEditing", "Z"),
                    ("largeModel", "Z"),
                    ("rootVisible", "Z"),
                    ("rowHeight", "I"),
                    ("scrollsOnExpand", "Z"),
                    ("showsRootHandles", "Z"),
                    ("toggleClickCount", "I"),
                    ("visibleRowCount", "I"),
                ] {
                    c.extend([lit!((format!(",{key}="))), Call(concat)]);
                    get!(key, ty);
                    c.extend([
                        Call(l.call(
                            class,
                            &method(
                                "java/lang/String",
                                "valueOf",
                                &format!("({ty})Ljava/lang/String;"),
                            ),
                            false,
                        )?),
                        Call(concat),
                    ]);
                }
            }
            "getScrollableTracksViewportWidth" | "getScrollableTracksViewportHeight" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                let layer = l.classes.load(LAYER)?;
                let view = l.classes.load(VIEW)?;
                c.extend([
                    LocalGet(0),
                    LocalSet(1),
                    Loop(E),
                    LocalGet(1),
                    call!(AWT, "getParent", "()Ljava/awt/Container;"),
                    LocalTee(1),
                    RefTestNonNull(HeapType::Concrete(layer)),
                    BrIf(0),
                    End,
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(view)),
                    If(RESULT),
                    LocalGet(0),
                    call!(AWT, "getPreferredSize", SIZE),
                    LocalSet(2),
                    LocalGet(1),
                    call!(
                        AWT,
                        if k.ends_with("Width") {
                            "getWidth"
                        } else {
                            "getHeight"
                        },
                        "()I"
                    ),
                ]);
                member!(
                    DIM,
                    if k.ends_with("Width") {
                        "width"
                    } else {
                        "height"
                    },
                    2
                );
                c.extend([I32GtS, Else, I32Const(0), End]);
            }
            "getScrollableBlockIncrement" => {
                nonnull(1, l, &mut c);
                c.extend([LocalGet(2), I32Const(1), I32Eq, If(RESULT)]);
                member!(RECT, "height", 1);
                c.push(Else);
                member!(RECT, "width", 1);
                c.push(End);
            }
            "getScrollableUnitIncrement" => {
                locals.extend([PAYLOAD, I, I, I]);
                c.extend([
                    LocalGet(2),
                    I32Const(1),
                    I32Ne,
                    If(E),
                    I32Const(4),
                    Return,
                    End,
                ]);
                nonnull(1, l, &mut c);
                member!(RECT, "y", 1);
                c.extend([
                    LocalSet(5),
                    LocalGet(0),
                    I32Const(0),
                    LocalGet(5),
                    tree!("getClosestRowForLocation", "(II)I"),
                    LocalTee(6),
                    I32Const(-1),
                    I32Eq,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(0),
                    LocalGet(6),
                    tree!("getRowBounds", ROW_BOUNDS),
                    LocalSet(4),
                    LocalGet(5),
                ]);
                member!(RECT, "y", 4);
                c.extend([
                    I32Sub,
                    LocalSet(7),
                    LocalGet(3),
                    I32Const(0),
                    I32LtS,
                    If(E),
                    LocalGet(7),
                    If(E),
                    LocalGet(7),
                    I32Const(0),
                    I32GtS,
                    If(RESULT),
                    LocalGet(7),
                    Else,
                    I32Const(0),
                    End,
                    Return,
                    End,
                    LocalGet(6),
                    I32Eqz,
                    If(E),
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(0),
                    LocalGet(6),
                    I32Const(1),
                    I32Sub,
                    tree!("getRowBounds", ROW_BOUNDS),
                    LocalSet(4),
                    End,
                ]);
                member!(RECT, "height", 4);
                c.extend([LocalGet(7), I32Sub]);
            }
            "getPreferredScrollableViewportSize" => {
                locals.extend([PAYLOAD, PAYLOAD, I, I, I]);
                c.extend([
                    LocalGet(0),
                    call!(AWT, "getPreferredSize", SIZE),
                    LocalSet(1),
                    LocalGet(0),
                    tree!("getVisibleRowCount", "()I"),
                    LocalTee(3),
                    I32Const(16),
                    I32Mul,
                    LocalSet(4),
                    LocalGet(0),
                    tree!("isFixedRowHeight", "()Z"),
                    If(E),
                    LocalGet(0),
                    tree!("getRowHeight", "()I"),
                    LocalGet(3),
                    I32Mul,
                    LocalSet(4),
                    Else,
                    Block(E),
                    LocalGet(3),
                    I32Const(0),
                    I32LeS,
                    BrIf(0),
                    LocalGet(0),
                    tree!("getRowCount", "()I"),
                    LocalTee(5),
                    I32Const(0),
                    I32LeS,
                    BrIf(0),
                    LocalGet(0),
                    LocalGet(5),
                    LocalGet(3),
                    I32GeS,
                    If(RESULT),
                    LocalGet(3),
                    I32Const(1),
                    I32Sub,
                    Else,
                    I32Const(0),
                    End,
                    tree!("getRowBounds", ROW_BOUNDS),
                    LocalTee(2),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(5),
                    LocalGet(3),
                    I32GeS,
                    If(RESULT),
                ]);
                member!(RECT, "y", 2);
                member!(RECT, "height", 2);
                c.extend([I32Add, Else]);
                member!(RECT, "height", 2);
                c.extend([LocalGet(3), I32Mul, End, LocalSet(4), End, End]);
                let dim = l.allocate(class, DIM)?;
                let init = l
                    .construct(class, &method(DIM, "<init>", "(II)V"), dim, dim)?
                    .context("scrollable size")?;
                c.extend([l.new_object(dim), LocalTee(2)]);
                member!(DIM, "width", 1);
                c.extend([LocalGet(4), Call(init), LocalGet(2)]);
            }
            "getToolTipText" => {
                locals.extend([PAYLOAD; 5]);
                locals.push(I);
                let component = l.classes.load(COMPONENT)?;
                c.extend([
                    Block(E),
                    LocalGet(1),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(0),
                    LocalGet(1),
                    call!(MOUSE, "getX", "()I"),
                    LocalGet(1),
                    call!(MOUSE, "getY", "()I"),
                    tree!("getRowForLocation", "(II)I"),
                    LocalTee(7),
                    I32Const(-1),
                    I32Eq,
                    BrIf(0),
                    LocalGet(0),
                    tree!("getCellRenderer", READ_RENDERER),
                    LocalTee(2),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(0),
                    LocalGet(7),
                    tree!("getPathForRow", AT),
                    LocalTee(3),
                    call!(PATH, "getLastPathComponent", "()Ljava/lang/Object;"),
                    LocalSet(4),
                    LocalGet(2),
                    LocalGet(0),
                    LocalGet(4),
                    LocalGet(0),
                    LocalGet(7),
                    tree!("isRowSelected", "(I)Z"),
                    LocalGet(0),
                    LocalGet(7),
                    tree!("isExpanded", "(I)Z"),
                    LocalGet(0),
                    tree!("getModel", GET_TREE),
                    LocalGet(4),
                    call!(TREE_API, "isLeaf", EQ_OBJ),
                    LocalGet(7),
                    I32Const(1),
                    call!(RENDERER_API, "getTreeCellRendererComponent", RENDER),
                    LocalTee(5),
                    RefTestNonNull(HeapType::Concrete(component)),
                    I32Eqz,
                    BrIf(0),
                    LocalGet(0),
                    LocalGet(3),
                    tree!("getPathBounds", GET_BOUNDS),
                    LocalSet(6),
                ]);
                let ty = l.allocate(class, MOUSE)?;
                let init = l
                    .construct(
                        class,
                        &method(MOUSE, "<init>", "(Ljava/awt/Component;IJIIIIIIZI)V"),
                        ty,
                        ty,
                    )?
                    .context("tree tooltip")?;
                c.extend([
                    l.new_object(ty),
                    LocalTee(2),
                    LocalGet(5),
                    LocalGet(1),
                    call!(MOUSE, "getID", "()I"),
                    LocalGet(1),
                    call!(MOUSE, "getWhen", "()J"),
                    LocalGet(1),
                    call!(MOUSE, "getModifiers", "()I"),
                ]);
                for (getter, axis) in [("getX", "x"), ("getY", "y")] {
                    c.extend([LocalGet(1), call!(MOUSE, getter, "()I")]);
                    member!(RECT, axis, 6);
                    c.push(I32Sub);
                }
                for getter in ["getXOnScreen", "getYOnScreen", "getClickCount"] {
                    c.extend([LocalGet(1), call!(MOUSE, getter, "()I")]);
                }
                c.extend([
                    LocalGet(1),
                    call!(MOUSE, "isPopupTrigger", "()Z"),
                    I32Const(0),
                    Call(init),
                    LocalGet(5),
                    LocalGet(2),
                    call!(COMPONENT, "getToolTipText", TIP),
                    LocalTee(4),
                    RefIsNull,
                    BrIf(0),
                    LocalGet(4),
                    Return,
                    End,
                    LocalGet(0),
                    call!(COMPONENT, "getToolTipText", "()Ljava/lang/String;"),
                ]);
            }
            _ => bail!("unknown tree support operation {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
