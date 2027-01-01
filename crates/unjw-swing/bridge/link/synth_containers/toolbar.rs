//! The toolbar, content and drag window use independent Synth regions.
use super::*;
use unjw_swing::api::{
    component::{ABSTRACT_BUTTON as BUTTON, BUTTON_ARG},
    synth_buttons,
};
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! direct {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, TOOL, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! bar {
        () => {
            field(
                l.classes.load(tb::BASIC)?,
                read_slot(l, class, m, tb::BASIC, "toolBar", mt::BAR)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! icon_size {
        ($op:expr) => {
            c.extend([
                LocalGet(4),
                LocalGet(1),
                stat!(sy::GRAPHICS, $op, sy::graphics::ICON_SIZE),
            ])
        };
    }
    match k {
        "<init>" => {
            let ty = l.classes.load(mt::CONTAINER)?;
            let ctor = l
                .construct(
                    class,
                    &method(mt::CONTAINER, k, mt::ctor(mt::CONTAINER)),
                    ty,
                    class,
                )?
                .context("toolbar listener")?;
            c.extend([LocalGet(0), LocalGet(1), Call(ctor)]);
        }
        "componentAdded" | "componentRemoved" => {
            locals.extend([PAYLOAD; 2]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(mt::CONTAINER, k, d),
                LocalGet(1),
                call!(
                    "java/awt/event/ContainerEvent",
                    "getChild",
                    "()Ljava/awt/Component;"
                ),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BUTTON)?)),
                If(E),
                LocalGet(2),
                call!(BUTTON, "getUI", "()Ljavax/swing/plaf/ButtonUI;"),
                LocalTee(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(synth_buttons::BUTTON)?)),
                If(E),
                LocalGet(3),
                LocalGet(2),
                call!(synth_buttons::BUTTON, "refreshStyle", BUTTON_ARG),
                End,
                End,
            ]);
        }
        "installListeners" | "uninstallListeners" => {
            c.extend([LocalGet(0), direct!(tb::BASIC, k, d)]);
            bar!();
            c.extend([
                LocalGet(0),
                call!(
                    AWT,
                    if k == "installListeners" {
                        "addPropertyChangeListener"
                    } else {
                        "removePropertyChangeListener"
                    },
                    "(Ljava/beans/PropertyChangeListener;)V"
                ),
            ]);
        }
        "installComponents"
        | "uninstallComponents"
        | "setBorderToNonRollover"
        | "setBorderToRollover"
        | "setBorderToNormal" => {}
        "createLayout" | "createToolBarContListener" => {
            locals.push(PAYLOAD);
            let typ = if k == "createLayout" {
                sc::LAYOUT
            } else {
                sc::LISTENER
            };
            let id = l.allocate(class, typ)?;
            let ctor = l
                .construct(class, &method(typ, "<init>", sc::INIT), id, id)?
                .context("toolbar callback")?;
            c.extend([
                l.new_object(id),
                LocalTee(1),
                LocalGet(0),
                Call(ctor),
                LocalGet(1),
            ]);
        }
        "paint" if d == b::PAINT => return super::super::panel_ui::bind(l, class, m),
        "paint" => {
            locals.extend([PAYLOAD; 2]);
            bar!();
            c.push(LocalSet(3));
            get!("handleIcon", ICON_TYPE);
            c.extend([
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                LocalGet(3),
                call!(BAR, "isFloatable", "()Z"),
                I32And,
                If(E),
                LocalGet(4),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                If(BlockType::Result(I)),
                I32Const(0),
                Else,
                LocalGet(3),
                call!(AWT, "getWidth", "()I"),
            ]);
            icon_size!("getIconWidth");
            c.extend([I32Sub, End, I32Const(0)]);
            icon_size!("getIconWidth");
            icon_size!("getIconHeight");
            c.extend([
                stat!(sy::GRAPHICS, "paintIcon", sy::graphics::PAINT_ICON),
                End,
                LocalGet(0),
                LocalGet(0),
                LocalGet(3),
                LocalGet(1),
                call!(sy::CONTEXT, "getComponentState", "()I"),
                call!(TOOL, "contentContext", p::CONTEXT),
                LocalGet(2),
            ]);
            get!("contentRect", sc::RECT);
            c.push(call!(TOOL, "paintContent", sc::CONTENT));
        }
        "update" | "paintBorder" | "paintContent" | "paintDragWindow" => {
            let (ctx, painter, widget, g, part) = match k {
                "update" => (3, 4, 2, 1, "ToolBar"),
                "paintBorder" => (1, 7, 8, 2, "ToolBar"),
                "paintContent" => (1, 4, 5, 2, "ToolBarContent"),
                _ => (2, 3, 4, 1, "ToolBarDragWindow"),
            };
            if k == "update" {
                locals.extend([PAYLOAD; 2]);
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    call!(TOOL, "getContext", t::GET_CONTEXT),
                    LocalSet(ctx),
                ]);
            } else if k == "paintDragWindow" {
                locals.extend([PAYLOAD; 3]);
                field(
                    l.classes.load(tb::BASIC)?,
                    read_slot(l, class, m, tb::BASIC, "dragWindow", mt::WINDOW_TYPE)?,
                    0,
                    &mut c,
                );
                c.extend([LocalTee(widget), RefIsNull, If(E), Return, End, LocalGet(0)]);
                bar!();
                c.extend([
                    I32Const(1),
                    call!(TOOL, "dragContext", p::CONTEXT),
                    LocalSet(ctx),
                ]);
            } else {
                locals.extend([PAYLOAD; 2]);
                bar!();
                c.push(LocalSet(widget));
            }
            macro_rules! bounds {
                () => {{
                    if k == "paintContent" {
                        for key in ["x", "y", "width", "height"] {
                            field(
                                l.classes.load(RECT)?,
                                read_slot(l, class, m, RECT, key, "I")?,
                                3,
                                &mut c,
                            );
                        }
                    } else if k == "paintBorder" {
                        c.extend((3..=6).map(LocalGet));
                    } else {
                        c.extend([
                            I32Const(0),
                            I32Const(0),
                            LocalGet(widget),
                            call!(AWT, "getWidth", "()I"),
                            LocalGet(widget),
                            call!(AWT, "getHeight", "()I"),
                        ]);
                    }
                }};
            }
            if k != "paintBorder" {
                if k == "update" {
                    c.extend([LocalGet(widget), call!(JC, "isOpaque", "()Z")]);
                } else {
                    c.extend([
                        LocalGet(ctx),
                        call!(sy::CONTEXT, "getStyle", sy::GET_STYLE),
                        LocalGet(ctx),
                        call!(
                            sy::STYLE,
                            "isOpaque",
                            "(Ljavax/swing/plaf/synth/SynthContext;)Z"
                        ),
                    ]);
                }
                let color = l.classes.load(sy::COLOR)?;
                let idx = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: sy::COLOR.into(),
                            name: "BACKGROUND".into(),
                            descriptor: sy::COLOR_REF.into(),
                        },
                        true,
                        false,
                    )?
                    .index;
                c.extend([
                    If(E),
                    LocalGet(g),
                    LocalGet(ctx),
                    call!(sy::CONTEXT, "getStyle", sy::GET_STYLE),
                    LocalGet(ctx),
                    Call(l.initialize(color)),
                    GlobalGet(idx),
                    call!(sy::STYLE, "getColor", sy::GET_COLOR),
                    call!(G, "setColor", "(Ljava/awt/Color;)V"),
                    LocalGet(g),
                ]);
                bounds!();
                c.extend([call!(G, "fillRect", "(IIII)V"), End]);
            }
            c.extend([
                LocalGet(ctx),
                call!(sy::CONTEXT, "getStyle", sy::GET_STYLE),
                LocalGet(ctx),
                call!(sy::STYLE, "getPainter", sy::GET_PAINTER),
                LocalTee(painter),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            for (suffix, skip) in [("Background", "paintBorder"), ("Border", "update")] {
                if k == skip {
                    continue;
                }
                c.extend([LocalGet(painter), LocalGet(ctx), LocalGet(g)]);
                bounds!();
                c.extend([
                    LocalGet(widget),
                    call!(
                        if k == "paintDragWindow" {
                            mt::WINDOW
                        } else {
                            BAR
                        },
                        "getOrientation",
                        "()I"
                    ),
                    call!(sy::PAINTER, &format!("paint{part}{suffix}"), sy::ORIENT),
                ]);
            }
            c.push(End);
            if k == "update" {
                c.extend([
                    LocalGet(0),
                    LocalGet(ctx),
                    LocalGet(g),
                    call!(TOOL, "paint", t::PAINT_CONTEXT),
                ]);
            }
        }
        _ => bail!("Unexpected Synth toolbar method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
