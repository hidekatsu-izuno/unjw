//! AWT callbacks for viewport children, geometry and resize notifications.
use super::*;
use crate::java::classfile::swing::{
    component::COMPONENT,
    laf::{GET_UI, MANAGER},
    viewport::*,
};
const AWT: &str = "java/awt/Component";
const CONTAINER: &str = "java/awt/Container";
const DIM: &str = "java/awt/Dimension";
const POINT: &str = "java/awt/Point";
const RECT: &str = "java/awt/Rectangle";
const SCROLLABLE: &str = "javax/swing/Scrollable";
const EVENT: &str = "(Ljava/awt/event/ComponentListener;)V";
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    let next = 1 + l.signature(desc)?.params.len() as u32;
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($ty:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($ty, $k, $d), $ty == SCROLLABLE)?
                    .0,
            )
        };
    }
    macro_rules! direct {
        ($ty:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($ty, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! read {
        ($ty:expr,$k:expr,$d:expr,$v:expr) => {
            field(
                l.classes.load($ty)?,
                slot(l, class, m, $ty, $k, $d)?,
                $v,
                &mut c,
            )
        };
    }
    macro_rules! flag {
        ($k:expr) => {
            read!(VIEW, $k, "Z", 0)
        };
    }
    macro_rules! set {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, VIEW, $k, $d)?),
            ])
        };
    }
    macro_rules! change {
        () => {
            c.extend([LocalGet(0), call!(VIEW, "fireStateChanged", "()V")])
        };
    }
    macro_rules! create{($ty:expr,$d:expr,$local:expr,$($args:expr),*)=>{{
        let id=l.allocate(class,$ty)?;
        let init=l.construct(class,&method($ty,"<init>",$d),id,id)?.context("viewport object")?;
        c.extend([l.new_object(id),LocalTee($local),$($args,)* Call(init),LocalGet($local)]);
    }}}
    macro_rules! set_int {
        ($ty:expr,$k:expr,$v:expr,$n:expr) => {
            c.extend([
                LocalGet($v),
                cast(l.classes.load($ty)?),
                $n,
                store(l.classes.load($ty)?, slot(l, class, m, $ty, $k, "I")?),
            ])
        };
    }
    macro_rules! orientation {
        ($v:expr,$temp:expr) => {{
            c.extend([
                LocalGet($v),
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
                LocalTee($temp),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                I32Const(1),
                Else,
                LocalGet($temp),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                End,
            ]);
        }};
    }
    if m.class == RESIZE {
        let index = slot(l, class, m, RESIZE, "viewport", VIEW_TYPE)?;
        if key == "<init>" {
            let base = "java/awt/event/ComponentAdapter";
            let id = l.classes.load(base)?;
            if let Some(init) = l.construct(class, &method(base, key, "()V"), id, class)? {
                c.extend([LocalGet(0), Call(init)]);
            }
            c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, index)]);
        } else if key == "componentResized" {
            // AWT currently dispatches bounds changes inline. Post the viewport
            // notification so setViewSize can finish changing its flags first.
            c.extend([
                LocalGet(0),
                Call(l.call(
                    class,
                    &method(
                        "java/awt/EventQueue",
                        "invokeLater",
                        "(Ljava/lang/Runnable;)V",
                    ),
                    false,
                )?),
            ]);
        } else {
            field(class, index, 0, &mut c);
            let viewport = l.classes.load(VIEW)?;
            c.extend([
                cast(viewport),
                StructGet {
                    struct_type_index: viewport,
                    field_index: slot(l, class, m, VIEW, "viewListener", HANDLER)?,
                },
                LocalGet(0),
                RefEq,
                I32Eqz,
                If(EMPTY),
                Return,
                End,
            ]);
            field(class, index, 0, &mut c);
            c.push(call!(VIEW, "fireStateChanged", "()V"));
            field(class, index, 0, &mut c);
            c.push(call!(COMPONENT, "revalidate", "()V"));
        }
    } else if m.class == LAYOUT {
        match key {
            "<init>" | "addLayoutComponent" | "removeLayoutComponent" => (),
            "minimumLayoutSize" => {
                locals.push(PAYLOAD);
                create!(DIM, "(II)V", 2, I32Const(4), I32Const(4));
            }
            "preferredLayoutSize" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(1),
                    call!(VIEW, "getView", GET_VIEW),
                    LocalTee(2),
                    RefIsNull,
                    If(EMPTY),
                ]);
                create!(DIM, "(II)V", 3, I32Const(0), I32Const(0));
                c.extend([Return, End, LocalGet(2)]);
                let iface = l.classes.load(SCROLLABLE)?;
                l.type_test(iface, &mut c);
                c.extend([
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(2),
                    call!(SCROLLABLE, "getPreferredScrollableViewportSize", GET_SIZE),
                    Else,
                    LocalGet(2),
                    call!(AWT, "getPreferredSize", GET_SIZE),
                    End,
                ]);
            }
            "layoutContainer" => {
                locals.extend([PAYLOAD; 6]);
                locals.extend([ValType::I32; 5]);
                c.extend([
                    LocalGet(1),
                    call!(VIEW, "getView", GET_VIEW),
                    LocalTee(2),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(2),
                    call!(AWT, "getPreferredSize", GET_SIZE),
                    LocalSet(3),
                    LocalGet(1),
                    call!(AWT, "getSize", GET_SIZE),
                    LocalSet(4),
                    LocalGet(1),
                    LocalGet(4),
                    call!(
                        VIEW,
                        "toViewCoordinates",
                        "(Ljava/awt/Dimension;)Ljava/awt/Dimension;"
                    ),
                    LocalSet(5),
                    LocalGet(2),
                ]);
                let iface = l.classes.load(SCROLLABLE)?;
                l.type_test(iface, &mut c);
                c.extend([
                    LocalTee(8),
                    If(EMPTY),
                    LocalGet(2),
                    call!(SCROLLABLE, "getScrollableTracksViewportWidth", "()Z"),
                    LocalSet(9),
                    LocalGet(2),
                    call!(SCROLLABLE, "getScrollableTracksViewportHeight", "()Z"),
                    LocalSet(10),
                    End,
                    LocalGet(1),
                    call!(VIEW, "getViewPosition", GET_POINT),
                    LocalSet(6),
                ]);
                for k in ["x", "y"] {
                    read!(POINT, k, "I", 6);
                }
                for v in [4, 5, 3] {
                    for k in ["width", "height"] {
                        read!(DIM, k, "I", v);
                    }
                }
                c.extend([LocalGet(8), LocalGet(9), LocalGet(10)]);
                orientation!(1, 7);
                c.extend([
                    Call(l.import(Import::SwingViewportLayout)),
                    LocalSet(12),
                    LocalSet(11),
                    LocalSet(10),
                    LocalSet(9),
                ]);
                set_int!(POINT, "x", 6, LocalGet(9));
                set_int!(POINT, "y", 6, LocalGet(10));
                c.extend([
                    LocalGet(1),
                    LocalGet(6),
                    call!(VIEW, "setViewPosition", SET_POINT),
                    LocalGet(1),
                ]);
                create!(DIM, "(II)V", 7, LocalGet(11), LocalGet(12));
                c.push(call!(VIEW, "setViewSize", SET_SIZE));
            }
            _ => unreachable!(),
        }
    } else {
        match key {
            "<init>" => {
                let id = l.classes.load(COMPONENT)?;
                if let Some(init) = l.construct(class, &method(COMPONENT, key, desc), id, class)? {
                    c.extend([LocalGet(0), Call(init)]);
                }
                set!("scrollMode", "I", I32Const(1));
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    call!(VIEW, "createLayoutManager", GET_LAYOUT),
                    call!(CONTAINER, "setLayout", "(Ljava/awt/LayoutManager;)V"),
                    LocalGet(0),
                    call!(VIEW, "updateUI", "()V"),
                    LocalGet(0),
                    I32Const(1),
                    call!(COMPONENT, "setInheritsPopupMenu", "(Z)V"),
                ]);
            }
            "updateUI" => c.extend([
                LocalGet(0),
                LocalGet(0),
                Call(l.call(class, &method(MANAGER, "getUI", GET_UI), false)?),
                call!(VIEW, "setUI", VIEW_UI),
            ]),
            "getUI" if m.descriptor == "()Ljavax/swing/plaf/ComponentUI;" => c.extend([
                LocalGet(0),
                call!(VIEW, "getUI", "()Ljavax/swing/plaf/ViewportUI;"),
            ]),
            "getUI" => read!(COMPONENT, "ui", "Ljavax/swing/plaf/ComponentUI;", 0),
            "setUI" => c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(COMPONENT, key, "(Ljavax/swing/plaf/ComponentUI;)V"),
            ]),
            "getUIClassID" => c.push(lit!("ViewportUI")),
            "createLayoutManager" => {
                locals.push(PAYLOAD);
                create!(LAYOUT, "()V", 1,);
            }
            "createViewListener" => {
                locals.push(PAYLOAD);
                create!(RESIZE, RESIZE_INIT, 1, LocalGet(0));
            }
            "getScrollMode" => read!(VIEW, "scrollMode", "I", 0),
            "setScrollMode" => {
                set!("scrollMode", "I", LocalGet(1));
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    I32Const(2),
                    I32Eq,
                    store(class, slot(l, class, m, VIEW, "backingStore", "Z")?),
                ]);
            }
            "setBackingStoreEnabled" => c.extend([
                LocalGet(0),
                I32Const(2),
                I32Const(1),
                LocalGet(1),
                Select,
                call!(VIEW, "setScrollMode", "(I)V"),
            ]),
            "isPaintingOrigin" | "isBackingStoreEnabled" => {
                read!(VIEW, "scrollMode", "I", 0);
                c.extend([I32Const(2), I32Eq]);
            }
            "isOptimizedDrawingEnabled" => c.push(I32Const(0)),
            "setBorder" => {
                c.extend([LocalGet(1), RefIsNull, I32Eqz, If(EMPTY)]);
                let msg = lit!("JViewport.setBorder() not supported");
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    msg,
                    &mut c,
                );
                c.push(End);
            }
            "getInsets" => {
                let ty = "java/awt/Insets";
                if next == 1 {
                    locals.push(PAYLOAD);
                    create!(
                        ty,
                        "(IIII)V",
                        1,
                        I32Const(0),
                        I32Const(0),
                        I32Const(0),
                        I32Const(0)
                    );
                } else {
                    nonnull(1, l, &mut c);
                    for k in ["top", "left", "bottom", "right"] {
                        set_int!(ty, k, 1, I32Const(0));
                    }
                    c.push(LocalGet(1));
                }
            }
            "addChangeListener"
            | "removeChangeListener"
            | "getChangeListeners"
            | "fireStateChanged" => {
                return super::event_dispatch::bind(
                    l,
                    class,
                    m,
                    c,
                    COMPONENT,
                    "javax/swing/event/ChangeListener",
                    "javax/swing/event/ChangeEvent",
                    true,
                    Some("changeEvent"),
                );
            }
            "getView" => c.extend([
                LocalGet(0),
                call!(CONTAINER, "getComponentCount", "()I"),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                I32Const(0),
                call!(CONTAINER, "getComponent", "(I)Ljava/awt/Component;"),
                Else,
                RefNull(NULL_REF),
                End,
            ]),
            "addImpl" => c.extend([LocalGet(0), LocalGet(1), call!(VIEW, "setView", SET_VIEW)]),
            "remove" => {
                c.push(LocalGet(1));
                read!(VIEW, "viewListener", HANDLER, 0);
                c.extend([
                    call!(AWT, "removeComponentListener", EVENT),
                    LocalGet(0),
                    LocalGet(1),
                    direct!(CONTAINER, key, desc),
                    LocalGet(0),
                    call!(VIEW, "getView", GET_VIEW),
                    RefIsNull,
                    If(EMPTY),
                ]);
                set!("viewListener", HANDLER, RefNull(NULL_REF));
                c.push(End);
            }
            "setView" => {
                c.extend([
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(0),
                    call!(CONTAINER, "getComponentCount", "()I"),
                    I32Eqz,
                    BrIf(1),
                    LocalGet(0),
                    LocalGet(0),
                    call!(VIEW, "getView", GET_VIEW),
                    call!(VIEW, "remove", SET_VIEW),
                    Br(0),
                    End,
                    End,
                ]);
                set!("isViewSizeSet", "Z", I32Const(0));
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    RefNull(NULL_REF),
                    I32Const(-1),
                    direct!(
                        CONTAINER,
                        "addImpl",
                        "(Ljava/awt/Component;Ljava/lang/Object;I)V"
                    ),
                    LocalGet(0),
                    cast(class),
                    LocalGet(0),
                    call!(VIEW, "createViewListener", CREATE),
                    store(class, slot(l, class, m, VIEW, "viewListener", HANDLER)?),
                    LocalGet(1),
                ]);
                read!(VIEW, "viewListener", HANDLER, 0);
                c.extend([call!(AWT, "addComponentListener", EVENT), End]);
                flag!("hasHadValidView");
                c.push(If(EMPTY));
                change!();
                c.extend([Else, LocalGet(1), RefIsNull, I32Eqz, If(EMPTY)]);
                set!("hasHadValidView", "Z", I32Const(1));
                c.extend([End, End]);
                set!("viewChanged", "Z", I32Const(1));
                c.extend([
                    LocalGet(0),
                    call!(COMPONENT, "revalidate", "()V"),
                    LocalGet(0),
                    call!(AWT, "repaint", "()V"),
                ]);
            }
            "reshape" => {
                locals.push(ValType::I32);
                c.extend([
                    LocalGet(0),
                    call!(AWT, "getWidth", "()I"),
                    LocalGet(3),
                    I32Ne,
                    LocalGet(0),
                    call!(AWT, "getHeight", "()I"),
                    LocalGet(4),
                    I32Ne,
                    I32Or,
                    LocalTee(5),
                    If(EMPTY),
                ]);
                set!("backingStoreImage", "Ljava/awt/Image;", RefNull(NULL_REF));
                c.extend([
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    direct!(COMPONENT, key, desc),
                    LocalGet(5),
                ]);
                flag!("viewChanged");
                c.extend([I32Or, If(EMPTY)]);
                set!("viewChanged", "Z", I32Const(0));
                change!();
                c.push(End);
            }
            "getViewSize" | "getViewPosition" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(0),
                    call!(VIEW, "getView", GET_VIEW),
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                ]);
                create!(
                    if key == "getViewSize" { DIM } else { POINT },
                    "(II)V",
                    2,
                    I32Const(0),
                    I32Const(0)
                );
                c.extend([Return, End]);
                if key == "getViewSize" {
                    flag!("isViewSizeSet");
                    c.extend([
                        If(BlockType::Result(PAYLOAD)),
                        LocalGet(1),
                        call!(AWT, "getSize", GET_SIZE),
                        Else,
                        LocalGet(1),
                        call!(AWT, "getPreferredSize", GET_SIZE),
                        End,
                    ]);
                } else {
                    create!(
                        POINT,
                        "(II)V",
                        2,
                        I32Const(0),
                        LocalGet(1),
                        call!(AWT, "getX", "()I"),
                        I32Sub,
                        I32Const(0),
                        LocalGet(1),
                        call!(AWT, "getY", "()I"),
                        I32Sub
                    );
                }
            }
            "setViewPosition" => {
                locals.extend([PAYLOAD, ValType::I32, ValType::I32]);
                c.extend([
                    LocalGet(0),
                    call!(VIEW, "getView", GET_VIEW),
                    LocalTee(2),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                ]);
                nonnull(1, l, &mut c);
                for (i, k) in ["x", "y"].into_iter().enumerate() {
                    c.push(I32Const(0));
                    read!(POINT, k, "I", 1);
                    c.extend([
                        I32Sub,
                        LocalTee(i as u32 + 3),
                        LocalGet(2),
                        call!(AWT, if i == 0 { "getX" } else { "getY" }, "()I"),
                        I32Ne,
                    ]);
                }
                c.extend([I32Or, If(EMPTY)]);
                set!("scrollUnderway", "Z", I32Const(1));
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    call!(AWT, "setLocation", "(II)V"),
                    LocalGet(0),
                    call!(COMPONENT, "revalidate", "()V"),
                ]);
                change!();
                c.push(End);
            }
            "getExtentSize" => c.extend([LocalGet(0), call!(AWT, "getSize", GET_SIZE)]),
            "setExtentSize" | "setViewSize" => {
                let view = key == "setViewSize";
                locals.push(PAYLOAD);
                if view {
                    c.extend([
                        LocalGet(0),
                        call!(VIEW, "getView", GET_VIEW),
                        LocalTee(2),
                        RefIsNull,
                        If(EMPTY),
                        Return,
                        End,
                    ]);
                } else {
                    c.extend([LocalGet(0), LocalSet(2)]);
                }
                nonnull(1, l, &mut c);
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    if view {
                        call!(AWT, "getSize", GET_SIZE)
                    } else {
                        call!(VIEW, "getExtentSize", GET_SIZE)
                    },
                    call!(DIM, "equals", "(Ljava/lang/Object;)Z"),
                    I32Eqz,
                    If(EMPTY),
                ]);
                if view {
                    set!("scrollUnderway", "Z", I32Const(0));
                }
                c.extend([LocalGet(2), LocalGet(1), call!(AWT, "setSize", SET_SIZE)]);
                if view {
                    set!("isViewSizeSet", "Z", I32Const(1));
                }
                change!();
                c.push(End);
            }
            "toViewCoordinates" => {
                locals.push(PAYLOAD);
                nonnull(1, l, &mut c);
                if desc.starts_with("(Ljava/awt/Point;") {
                    create!(POINT, SET_POINT, 2, LocalGet(1));
                } else {
                    create!(DIM, SET_SIZE, 2, LocalGet(1));
                }
            }
            "getViewRect" => {
                locals.push(PAYLOAD);
                create!(
                    RECT,
                    "(Ljava/awt/Point;Ljava/awt/Dimension;)V",
                    1,
                    LocalGet(0),
                    call!(VIEW, "getViewPosition", GET_POINT),
                    LocalGet(0),
                    call!(VIEW, "getExtentSize", GET_SIZE)
                );
            }
            "computeBlit" => {
                locals.push(PAYLOAD);
                locals.extend([ValType::I32; 10]);
                c.extend([
                    LocalGet(0),
                    call!(VIEW, "getExtentSize", GET_SIZE),
                    LocalSet(7),
                ]);
                for k in ["width", "height"] {
                    read!(DIM, k, "I", 7);
                }
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    Call(l.import(Import::SwingViewportBlit)),
                ]);
                for i in (8..18).rev() {
                    c.push(LocalSet(i));
                }
                c.extend([I32Eqz, If(EMPTY), I32Const(0), Return, End]);
                let mut i = 8;
                for (v, ty, keys) in [
                    (3, POINT, &["x", "y"][..]),
                    (4, POINT, &["x", "y"][..]),
                    (5, DIM, &["width", "height"][..]),
                    (6, RECT, &["x", "y", "width", "height"][..]),
                ] {
                    nonnull(v, l, &mut c);
                    for k in keys {
                        set_int!(ty, k, v, LocalGet(i));
                        i += 1;
                    }
                }
                c.push(I32Const(1));
            }
            "scrollRectToVisible" => {
                locals.extend([PAYLOAD; 5]);
                locals.extend([ValType::I32; 2]);
                c.extend([
                    LocalGet(0),
                    call!(VIEW, "getView", GET_VIEW),
                    LocalTee(2),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                ]);
                nonnull(1, l, &mut c);
                c.extend([
                    LocalGet(0),
                    call!(VIEW, "getViewPosition", GET_POINT),
                    LocalSet(3),
                    LocalGet(0),
                    call!(VIEW, "getExtentSize", GET_SIZE),
                    LocalSet(4),
                    LocalGet(2),
                    call!(AWT, "getSize", GET_SIZE),
                    LocalSet(5),
                ]);
                for k in ["x", "y"] {
                    read!(POINT, k, "I", 3);
                }
                c.extend([
                    LocalGet(0),
                    call!(AWT, "getWidth", "()I"),
                    LocalGet(0),
                    call!(AWT, "getHeight", "()I"),
                ]);
                for v in [4, 5] {
                    for k in ["width", "height"] {
                        read!(DIM, k, "I", v);
                    }
                }
                for k in ["x", "y", "width", "height"] {
                    read!(RECT, k, "I", 1);
                }
                c.extend([LocalGet(2), call!(AWT, "isValid", "()Z")]);
                orientation!(0, 6);
                c.extend([
                    Call(l.import(Import::SwingViewportVisible)),
                    LocalSet(8),
                    LocalSet(7),
                ]);
                read!(POINT, "x", "I", 3);
                c.extend([LocalGet(7), I32Ne]);
                read!(POINT, "y", "I", 3);
                c.extend([LocalGet(8), I32Ne, I32Or, If(EMPTY)]);
                set_int!(POINT, "x", 3, LocalGet(7));
                set_int!(POINT, "y", 3, LocalGet(8));
                c.extend([
                    LocalGet(0),
                    LocalGet(3),
                    call!(VIEW, "setViewPosition", SET_POINT),
                ]);
                set!("scrollUnderway", "Z", I32Const(0));
                c.push(End);
            }
            "repaint" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(AWT, "getParent", "()Ljava/awt/Container;"),
                    LocalTee(6),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    LocalGet(5),
                    direct!(COMPONENT, key, desc),
                    Else,
                    LocalGet(6),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(0),
                    call!(AWT, "getX", "()I"),
                    I32Add,
                    LocalGet(3),
                    LocalGet(0),
                    call!(AWT, "getY", "()I"),
                    I32Add,
                    LocalGet(4),
                    LocalGet(5),
                    call!(AWT, key, desc),
                    End,
                ]);
            }
            "firePropertyChange" => {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    direct!(COMPONENT, key, desc),
                    lit!("EnableWindowBlit"),
                    LocalGet(1),
                    call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(3),
                    RefIsNull,
                    I32Eqz,
                    call!(VIEW, "setScrollMode", "(I)V"),
                    End,
                ]);
            }
            "paint" => c.extend([LocalGet(0), LocalGet(1), direct!(COMPONENT, key, desc)]),
            "paramString" => {
                let string = "java/lang/String";
                let concat = l
                    .virtual_call(
                        class,
                        &method(string, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                        false,
                    )?
                    .0;
                let value = l.call(
                    class,
                    &method(string, "valueOf", "(Z)Ljava/lang/String;"),
                    false,
                )?;
                c.push(lit!(",isViewSizeSet="));
                flag!("isViewSizeSet");
                c.extend([
                    Call(value),
                    Call(concat),
                    lit!(",lastPaintPosition="),
                    Call(concat),
                ]);
                read!(VIEW, "lastPaintPosition", "Ljava/awt/Point;", 0);
                c.extend([RefIsNull, I32Eqz, If(BlockType::Result(PAYLOAD))]);
                read!(VIEW, "lastPaintPosition", "Ljava/awt/Point;", 0);
                c.extend([
                    call!(POINT, "toString", "()Ljava/lang/String;"),
                    Else,
                    lit!(""),
                    End,
                    Call(concat),
                    lit!(",scrollUnderway="),
                    Call(concat),
                ]);
                flag!("scrollUnderway");
                c.extend([Call(value), Call(concat)]);
            }
            _ => unreachable!(),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
