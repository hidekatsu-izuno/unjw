use super::*;
mod paint;
use unjw_swing::api::{
    component::LABEL,
    laf::MANAGER,
    tree_widget::renderer::{COLOR, PROPERTIES, TEXT, *},
    views::CONVERT,
};
const AWT: &str = "java/awt/Component";
const COLOR_GET: &str = "()Ljava/awt/Color;";
const ICON_GET: &str = "()Ljavax/swing/Icon;";
const ICON_SET: &str = "(Ljavax/swing/Icon;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let owner = m.class.as_str();
    if owner == LABEL_RENDERER && unjw_swing::api::tree_widget::renderer::paint::handles(k) {
        return paint::bind(l, class, m);
    }

    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $k, $d), false)?.0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! direct {
        ($k:expr,$d:expr) => {
            RefFunc(
                l.special_call(class, &method(LABEL_RENDERER, $k, $d), false)?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, owner, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $key, $ty)?),
            ])
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! lookup {
        ($key:expr,$ty:expr) => {
            c.extend([
                lit!($key),
                Call(l.call(
                    class,
                    &method(
                        MANAGER,
                        if $ty == COLOR { "getColor" } else { "getIcon" },
                        &format!("(Ljava/lang/Object;){}", $ty),
                    ),
                    false,
                )?),
            ])
        };
    }
    match k {
        "getCellRenderer" => get!("cellRenderer", RENDERER_TYPE),
        "setCellRenderer" => {
            locals.push(PAYLOAD);
            get!("cellRenderer", RENDERER_TYPE);
            c.push(LocalSet(2));
            put!("cellRenderer", RENDERER_TYPE, LocalGet(1));
            c.extend([
                LocalGet(0),
                lit!("cellRenderer"),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", PROPERTY),
                LocalGet(0),
                call!(AWT, "invalidate", "()V"),
            ]);
        }
        "<init>" => {
            let parent = l.classes.load(LABEL)?;
            let ctor = l
                .construct(class, &method(LABEL, "<init>", "()V"), parent, class)?
                .context("tree renderer label")?;
            c.extend([LocalGet(0), Call(ctor)]);
            put!("inited", "Z", I32Const(1));
        }
        "updateUI" => {
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(LABEL, "updateUI", "()V"), false)?
                        .0,
                ),
            ]);
            let resource = l.classes.load("javax/swing/plaf/UIResource")?;
            for (suffix, _, ty, key) in PROPERTIES {
                get!("inited", "Z");
                c.extend([
                    I32Eqz,
                    LocalGet(0),
                    call!(LABEL_RENDERER, &format!("get{suffix}"), &format!("(){ty}")),
                ]);
                l.type_test(resource, &mut c);
                c.extend([I32Or, If(EMPTY), LocalGet(0)]);
                lookup!(key, ty);
                c.extend([
                    call!(LABEL_RENDERER, &format!("set{suffix}"), &format!("({ty})V")),
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(LABEL_RENDERER, "updatePaintDefaults", "()V"),
                        false,
                    )?
                    .0,
                ),
                LocalGet(0),
                lit!("Tree.cellRenderer"),
                call!(AWT, "setName", "(Ljava/lang/String;)V"),
            ]);
        }
        "getTreeCellRendererComponent" => {
            locals.extend([PAYLOAD, INT]);
            let location = unjw_swing::api::table_component::TREE;
            c.extend([
                Block(EMPTY),
                LocalGet(1),
                call!(
                    TREE,
                    "getDropLocation",
                    "()Ljavax/swing/JTree$DropLocation;"
                ),
                LocalTee(8),
                RefIsNull,
                BrIf(0),
                LocalGet(8),
                call!(location, "getChildIndex", "()I"),
                I32Const(-1),
                I32Ne,
                BrIf(0),
                LocalGet(1),
                LocalGet(8),
                call!(location, "getPath", GET_PATH),
                call!(TREE, "getRowForPath", ROW),
                LocalGet(6),
                I32Eq,
                LocalSet(9),
                End,
            ]);
            put!("isDropCell", "Z", LocalGet(9));
            for i in 0..=7 {
                c.push(LocalGet(i));
            }
            c.extend([
                RefFunc(vf!(TREE, "convertValueToText", CONVERT)),
                direct!("setCellText", TEXT),
                RefFunc(vf!(LABEL_RENDERER, "getTextSelectionColor", COLOR_GET)),
                RefFunc(vf!(LABEL_RENDERER, "getTextNonSelectionColor", COLOR_GET)),
                RefFunc(vf!(LABEL_RENDERER, "getLeafIcon", ICON_GET)),
                RefFunc(vf!(LABEL_RENDERER, "getOpenIcon", ICON_GET)),
                RefFunc(vf!(LABEL_RENDERER, "getClosedIcon", ICON_GET)),
                direct!("configureCell", CONFIGURE),
                Call(l.import(Import::SwingTreeRender)),
            ]);
        }
        "setCellText" => {
            put!("tree", TREE_TYPE, LocalGet(1));
            put!("hasFocus", "Z", LocalGet(3));
            c.extend([
                LocalGet(0),
                LocalGet(2),
                call!(LABEL, "setText", "(Ljava/lang/String;)V"),
            ]);
        }
        "configureCell" => {
            locals.push(PAYLOAD);
            get!("isDropCell", "Z");
            c.push(If(EMPTY));
            lookup!("Tree.dropCellForeground", COLOR);
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                call!(LABEL_RENDERER, "getTextSelectionColor", COLOR_GET),
                LocalSet(2),
                End,
                End,
            ]);
            c.extend([
                LocalGet(0),
                LocalGet(2),
                call!(AWT, "setForeground", "(Ljava/awt/Color;)V"),
                LocalGet(0),
                LocalGet(1),
                call!(AWT, "isEnabled", "()Z"),
                call!(AWT, "setEnabled", "(Z)V"),
                LocalGet(1),
                call!(AWT, "isEnabled", "()Z"),
                If(EMPTY),
                LocalGet(0),
                LocalGet(3),
                call!(LABEL, "setIcon", ICON_SET),
                Else,
                Call(l.call(
                    class,
                    &method(MANAGER, "getLookAndFeel", unjw_swing::api::laf::GET_LAF),
                    false,
                )?),
                LocalGet(1),
                LocalGet(3),
                call!(
                    unjw_swing::api::laf::LAF,
                    "getDisabledIcon",
                    unjw_swing::api::laf::DISABLED_ICON
                ),
                LocalTee(5),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(5),
                LocalSet(3),
                End,
                LocalGet(0),
                LocalGet(3),
                call!(LABEL, "setDisabledIcon", ICON_SET),
                End,
                LocalGet(0),
                LocalGet(1),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!(
                    AWT,
                    "setComponentOrientation",
                    "(Ljava/awt/ComponentOrientation;)V"
                ),
            ]);
            put!("selected", "Z", LocalGet(4));
        }
        _ => {
            let suffix = k.strip_prefix("getDefault").unwrap_or(&k[3..]);
            let (_, field_name, ty, key) = PROPERTIES
                .iter()
                .copied()
                .find(|p| p.0 == suffix)
                .context("tree renderer property")?;
            if k.starts_with("getDefault") {
                lookup!(key, ty);
            } else if k.starts_with("get") {
                get!(field_name, ty);
            } else {
                put!(field_name, ty, LocalGet(1));
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
