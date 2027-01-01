//! Host the list, table and tree Synth styles on their UI delegates. Painters
//! and selection colours are looked up through the application's live style.
use super::*;
mod cells;
use unjw_swing::{
    api::{
        button_ui::UI_ARG,
        frame::{self, desktop, internal},
        jlist as list, panel_ui as panel,
        resources::RESOURCE,
        synth as sy,
        synth_views::{HEADER, LIST, TABLE, TREE, cells as spec},
        table_header, table_ui as table,
        text_views::themes as t,
        tree_ui as tree, tree_widget, views,
    },
    plaf::synth::SynthConstants as state,
};
const AWT: &str = "java/awt/Component";
const E: BlockType = BlockType::Empty;
const INT: ValType = ValType::I32;
const GET_INT: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;I)I";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    if n == unjw_swing::api::combo::SYNTH || unjw_swing::api::combo::synth::binding(n) {
        return super::combo::synth::bind(l, class, m);
    }
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    if spec::binding(n) || matches!(k, "createDefaultCellRenderer" | "createDefaultCellEditor") {
        return cells::bind(l, class, m);
    }
    if matches!(
        k,
        "createUI" | "getContext" | "updateStyle" | "update" | "paintBorder" | "propertyChange"
    ) || k == "paint" && d == tree::PAINT
    {
        return super::panel_ui::bind(l, class, m);
    }
    let (parent, name, desc, widget) = match n {
        desktop::SYNTH => (desktop::BASIC, "desktop", desktop::PANE_REF, desktop::PANE),
        internal::SYNTH => (internal::BASIC, "frame", desktop::TYPE, frame::FRAME),
        HEADER => (
            table_header::BASIC,
            "header",
            table_header::HEADER_TYPE,
            table_header::HEADER,
        ),
        LIST => (list::BASIC, "list", list::LTYPE, list::WIDGET),
        TREE => (tree::BASIC, "tree", tree_widget::TREE_TYPE, views::TREE),
        TABLE => (
            table::BASIC,
            "table",
            table_header::TABLE_TYPE,
            views::TABLE,
        ),
        _ => bail!("unknown Synth view delegate {n}"),
    };
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! view {
        () => {
            get!(name, desc)
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! direct {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! base {
        () => {{
            let count = l.signature(d)?.params.len() as u32;
            c.extend((0..=count).map(LocalGet));
            c.push(direct!(parent, k, d));
        }};
    }
    macro_rules! style {
        ($id:expr,$key:expr) => {{
            get!("style", sy::STYLE_REF);
            c.extend([LocalGet($id), lit!($key)]);
        }};
    }
    macro_rules! install {
        ($name:expr,$v:expr) => {
            c.extend([
                LocalGet(1),
                lit!($name),
                $v,
                stat!(
                    unjw_swing::api::laf::LAF,
                    "installProperty",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
                ),
            ])
        };
    }
    match k {
        "rolloverColumnUpdated" if n == HEADER => {
            for column in [1, 2] {
                view!();
                view!();
                c.extend([
                    LocalGet(column),
                    call!(widget, "getHeaderRect", table_header::HEADER_RECT),
                    call!(widget, "repaint", "(Ljava/awt/Rectangle;)V"),
                ]);
            }
        }
        "installDefaults" | "uninstallDefaults" => {
            base!();
            if n == LIST && k == "installDefaults" {
                locals.push(PAYLOAD);
                view!();
                c.push(call!(
                    widget,
                    "getCellRenderer",
                    "()Ljavax/swing/ListCellRenderer;"
                ));
                let resource = l.classes.load(RESOURCE)?;
                l.type_test(resource, &mut c);
                c.push(If(E));
                let id = l.allocate(class, spec::LIST_CELL)?;
                let ctor = l
                    .construct(class, &method(spec::LIST_CELL, "<init>", "()V"), id, id)?
                    .context("Synth list renderer")?;
                c.extend([l.new_object(id), LocalTee(1), Call(ctor)]);
                view!();
                c.extend([
                    LocalGet(1),
                    call!(
                        widget,
                        "setCellRenderer",
                        "(Ljavax/swing/ListCellRenderer;)V"
                    ),
                    End,
                ]);
            }
            c.push(LocalGet(0));
            view!();
            c.push(direct!(
                n,
                if k == "installDefaults" {
                    "updateStyle"
                } else {
                    "clearStyle"
                },
                UI_ARG
            ));
        }
        "installListeners" | "uninstallListeners" => {
            base!();
            view!();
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
        "clearStyle" => {
            get!("style", sy::STYLE_REF);
            c.extend([RefIsNull, If(E), Return, End]);
            get!("style", sy::STYLE_REF);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(state::ENABLED as i32),
                direct!(n, "getContext", panel::CONTEXT),
                call!(
                    sy::STYLE,
                    "uninstallDefaults",
                    "(Ljavax/swing/plaf/synth/SynthContext;)V"
                ),
                LocalGet(0),
                cast(class),
                RefNull(NULL_REF),
                store(class, slot(l, class, m, n, "style", sy::STYLE_REF)?),
            ]);
        }
        "applyStyle" if matches!(n, desktop::SYNTH | internal::SYNTH) => {}
        "applyStyle" => {
            locals.extend([PAYLOAD, PAYLOAD, INT]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(state::ENABLED as i32),
                direct!(n, "getContext", panel::CONTEXT),
                LocalSet(2),
            ]);
            if n != LIST {
                style!(
                    2,
                    if n == TREE {
                        "Tree.rowHeight"
                    } else {
                        "Table.rowHeight"
                    }
                );
                c.extend([
                    call!(sy::STYLE, "get", sy::READ),
                    LocalTee(3),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                ]);
                install!("rowHeight", LocalGet(3));
                c.push(End);
            }
            if n == TREE {
                for property in ["scrollsOnExpand", "showsRootHandles"] {
                    style!(2, &format!("Tree.{property}"));
                    c.extend([
                        I32Const(1),
                        call!(
                            sy::STYLE,
                            "getBoolean",
                            "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;Z)Z"
                        ),
                        stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                        LocalSet(3),
                    ]);
                    install!(property, LocalGet(3));
                }
                for (key, default) in [("leftChildIndent", 12), ("rightChildIndent", 4)] {
                    c.push(LocalGet(0));
                    style!(2, &format!("Tree.{key}"));
                    let setter = format!("set{}{}", &key[..1].to_ascii_uppercase(), &key[1..]);
                    c.extend([
                        I32Const(default),
                        call!(sy::STYLE, "getInt", GET_INT),
                        call!(n, &setter, "(I)V"),
                    ]);
                }
                for (key, ty, method_name, sig, fallback) in [
                    (
                        "drawHorizontalLines",
                        "Z",
                        "getBoolean",
                        "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;Z)Z",
                        Some(1),
                    ),
                    (
                        "drawVerticalLines",
                        "Z",
                        "getBoolean",
                        "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;Z)Z",
                        Some(1),
                    ),
                    ("padding", "I", "getInt", GET_INT, Some(0)),
                    ("linesStyle", "Ljava/lang/Object;", "get", sy::READ, None),
                ] {
                    c.extend([LocalGet(0), cast(class)]);
                    style!(2, &format!("Tree.{key}"));
                    if let Some(v) = fallback {
                        c.push(I32Const(v));
                    }
                    c.extend([
                        call!(sy::STYLE, method_name, sig),
                        store(class, slot(l, class, m, n, key, ty)?),
                    ]);
                }
                let icon_id = l.allocate(class, spec::ICON)?;
                let ctor = l
                    .construct(
                        class,
                        &method(spec::ICON, "<init>", spec::WRAP),
                        icon_id,
                        icon_id,
                    )?
                    .context("Synth tree icon")?;
                locals.push(PAYLOAD);
                for (key, setter, wrapper) in [
                    (
                        "Tree.expandedIcon",
                        "setExpandedIcon",
                        "expandedIconWrapper",
                    ),
                    (
                        "Tree.collapsedIcon",
                        "setCollapsedIcon",
                        "collapsedIconWrapper",
                    ),
                ] {
                    style!(2, key);
                    c.extend([call!(sy::STYLE,"getIcon","(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;)Ljavax/swing/Icon;"),LocalSet(3),LocalGet(0),LocalGet(3),call!(n,setter,"(Ljavax/swing/Icon;)V")]);
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        l.new_object(icon_id),
                        LocalTee(5),
                        LocalGet(0),
                        LocalGet(3),
                        Call(ctor),
                        LocalGet(5),
                        store(class, slot(l, class, m, n, wrapper, "Ljavax/swing/Icon;")?),
                    ]);
                }
            } else {
                if n == LIST {
                    style!(2, "List.cellHeight");
                    c.extend([
                        I32Const(-1),
                        call!(sy::STYLE, "getInt", GET_INT),
                        LocalTee(4),
                        I32Const(-1),
                        I32Ne,
                        If(E),
                        LocalGet(1),
                        LocalGet(4),
                        call!(widget, "setFixedCellHeight", "(I)V"),
                        End,
                    ]);
                } else {
                    style!(2, "Table.showGrid");
                    c.extend([
                        call!(sy::STYLE, "get", sy::READ),
                        LocalTee(3),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(1),
                        LocalGet(3),
                        call!("java/lang/Boolean", "booleanValue", "()Z"),
                        call!(widget, "setShowGrid", "(Z)V"),
                        End,
                    ]);
                    style!(2, "Table.intercellSpacing");
                    c.extend([
                        call!(sy::STYLE, "get", sy::READ),
                        LocalTee(3),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(1),
                        LocalGet(3),
                        call!(widget, "setIntercellSpacing", "(Ljava/awt/Dimension;)V"),
                        End,
                    ]);
                }
                let selected = if n == TABLE {
                    state::ENABLED | state::SELECTED
                } else {
                    state::SELECTED
                };
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    I32Const(selected as i32),
                    direct!(n, "getContext", panel::CONTEXT),
                    LocalSet(2),
                ]);
                for (key, color) in [
                    ("SelectionBackground", "TEXT_BACKGROUND"),
                    ("SelectionForeground", "TEXT_FOREGROUND"),
                ] {
                    c.extend([
                        LocalGet(1),
                        call!(widget, &format!("get{key}"), "()Ljava/awt/Color;"),
                        LocalTee(3),
                        RefIsNull,
                        LocalGet(3),
                    ]);
                    let resource = l.classes.load(RESOURCE)?;
                    l.type_test(resource, &mut c);
                    c.extend([I32Or, If(E)]);
                    get!("style", sy::STYLE_REF);
                    let ty = l.classes.load(sy::COLOR)?;
                    let idx = l
                        .field(
                            class,
                            m,
                            &FieldRef {
                                class: sy::COLOR.into(),
                                name: color.into(),
                                descriptor: sy::COLOR_REF.into(),
                            },
                            true,
                            false,
                        )?
                        .index;
                    c.extend([
                        LocalGet(2),
                        Call(l.initialize(ty)),
                        GlobalGet(idx),
                        call!(sy::STYLE, "getColor", sy::GET_COLOR),
                        LocalTee(3),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(1),
                        LocalGet(3),
                        call!(widget, &format!("set{key}"), "(Ljava/awt/Color;)V"),
                        End,
                        End,
                    ]);
                }
            }
        }
        "paint" => {
            c.extend([
                LocalGet(0),
                LocalGet(2),
                LocalGet(1),
                call!(sy::CONTEXT, "getComponent", sy::GET_COMPONENT),
            ]);
            c.push(if n == LIST {
                call!(n, "paint", tree::PAINT)
            } else {
                direct!(parent, "paint", tree::PAINT)
            });
        }
        "getRowX" => {
            base!();
            get!("padding", "I");
            c.push(I32Add);
        }
        "paintHorizontalPartOfLeg" | "paintVerticalPartOfLeg" => {
            get!(
                if k == "paintHorizontalPartOfLeg" {
                    "drawHorizontalLines"
                } else {
                    "drawVerticalLines"
                },
                "Z"
            );
            c.push(If(E));
            base!();
            c.push(End);
        }
        "paintHorizontalLine" | "paintVerticalLine" => {
            locals.push(PAYLOAD);
            let horizontal = k == "paintHorizontalLine";
            get!("style", sy::STYLE_REF);
            c.push(LocalGet(0));
            view!();
            c.extend([call!(n,"getContext",t::GET_CONTEXT),LocalTee(6),call!(sy::STYLE,"getGraphicsUtils","(Ljavax/swing/plaf/synth/SynthContext;)Ljavax/swing/plaf/synth/SynthGraphicsUtils;"),LocalGet(6),lit!(if horizontal{"Tree.horizontalLine"}else{"Tree.verticalLine"}),LocalGet(1)]);
            for i in if horizontal {
                [4, 3, 5, 3]
            } else {
                [3, 4, 3, 5]
            } {
                c.push(LocalGet(i));
            }
            get!("linesStyle", "Ljava/lang/Object;");
            c.push(call!(sy::GRAPHICS, "drawLine", sy::graphics::LINE_STYLE));
        }
        "drawCentered" => {
            locals.extend([PAYLOAD, INT, INT]);
            c.push(LocalGet(0));
            view!();
            c.extend([call!(n, "getContext", t::GET_CONTEXT), LocalSet(6)]);
            for (i, getter) in [(7, "getIconWidth"), (8, "getIconHeight")] {
                c.extend([
                    LocalGet(3),
                    LocalGet(6),
                    stat!(sy::GRAPHICS, getter, sy::graphics::ICON_SIZE),
                    LocalSet(i),
                ]);
            }
            c.extend([
                LocalGet(3),
                LocalGet(6),
                LocalGet(2),
                LocalGet(4),
                LocalGet(7),
            ]);
            view!();
            c.extend([
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                I32Add,
                I32Const(2),
                I32DivS,
                I32Sub,
                LocalGet(5),
                LocalGet(8),
                I32Const(2),
                I32DivS,
                I32Sub,
                LocalGet(7),
                LocalGet(8),
                stat!(sy::GRAPHICS, "paintIcon", sy::graphics::PAINT_ICON),
            ]);
        }
        "treeContext" => {
            c.push(LocalGet(0));
            view!();
            c.push(call!(n, "getContext", t::GET_CONTEXT));
        }
        "getExpandedIcon" | "getCollapsedIcon" => get!(
            if k == "getExpandedIcon" {
                "expandedIconWrapper"
            } else {
                "collapsedIconWrapper"
            },
            "Ljavax/swing/Icon;"
        ),
        "paintDropLine" | "paintExpandControl" => base!(),
        _ => bail!("unknown Synth view method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
