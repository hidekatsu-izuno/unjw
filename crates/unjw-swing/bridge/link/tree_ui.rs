//! Bind BasicTreeUI's renderer and layout hooks to the tree's live model.
mod actions;
mod appearance;
mod clipboard;
mod editor;
mod keys;
mod layout;
mod legs;
mod listeners;
mod metal;
mod mouse;
mod repost;
mod search;
mod state;
use super::*;
use unjw_swing::api::{
    component::{COMPONENT, ICON_TYPE},
    laf as look,
    path::PATH,
    renderer as cell, tree_ui as ui,
    tree_widget::{
        AT, CHECK, TREE_API, TREE_TYPE,
        editing::READ_EDITOR,
        geometry::ROW_BOUNDS,
        renderer::{READ_RENDERER, RENDER, RENDERER_API},
    },
    views::{GET_TREE, TREE},
};
const EMPTY: BlockType = BlockType::Empty;
const INT: ValType = ValType::I32;
const RECT: &str = "java/awt/Rectangle";
const CONTAINER: &str = "java/awt/Container";
const AWT: &str = "java/awt/Component";
const ICON: &str = "javax/swing/Icon";
const DIM: &str = "java/awt/Dimension";
const OBJ: &str = "()Ljava/lang/Object;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let k = m.name.as_str();
    if owner == ui::metal::LISTENER || owner == ui::METAL && k != "createUI" {
        return metal::bind(l, class, m);
    }
    if ui::actions::accepts(owner) {
        return actions::bind(l, class, m);
    }
    if owner == ui::BASIC && ui::appearance::handles(k) {
        return appearance::bind(l, class, m);
    }
    if ui::layout::handles(owner, k) {
        return layout::bind(l, class, m);
    }
    if owner == ui::BASIC && ui::legs::handles(k) {
        return legs::bind(l, class, m);
    }
    if ui::listeners::handles(owner, k) {
        return listeners::bind(l, class, m);
    }
    if ui::editor::handles(owner, k) {
        return editor::bind(l, class, m);
    }
    if ui::state::handles(owner, k) {
        return state::bind(l, class, m);
    }
    if ui::search::handles(owner, k) {
        return search::bind(l, class, m);
    }
    if owner == ui::repost::HANDLER || k == "forwardToEditor" {
        return repost::bind(l, class, m);
    }
    if owner == ui::clipboard::HANDLER {
        return clipboard::bind(l, class, m);
    }
    if owner == ui::mouse::HANDLER
        || owner == ui::BASIC && ui::mouse::METHODS.iter().any(|&(name, _)| name == k)
    {
        return mouse::bind(l, class, m);
    }
    let d = m.descriptor.as_str();
    if owner == ui::keys::ACTIONS
        || (owner == ui::BASIC
            && matches!(
                k,
                "getInputMap" | "installKeyboardActions" | "uninstallKeyboardActions"
            ))
    {
        return keys::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    let n = l.signature(d)?.params.len() as u32 + 1;
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, ICON | TREE_API | RENDERER_API),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, owner, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! tree {
        () => {
            get!("tree", TREE_TYPE)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $k, $d)?),
            ])
        };
    }
    macro_rules! lit {
        ($key:expr) => {
            Call(l.string_literal(&$key.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! init {($t:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
        let ty=l.allocate(class,$t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("tree UI dependency")?;
        c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(ctor)]);
    }};}
    macro_rules! rect {
        ($key:expr) => {
            field(
                l.classes.load(RECT)?,
                read_slot(l, class, m, RECT, $key, "I")?,
                4,
                &mut c,
            )
        };
    }
    match k {
        "getUI" if d == ui::GET_UI => field(
            class,
            read_slot(
                l,
                class,
                m,
                COMPONENT,
                "ui",
                "Ljavax/swing/plaf/ComponentUI;",
            )?,
            0,
            &mut c,
        ),
        "getUI" => c.extend([LocalGet(0), call!(TREE, "getUI", ui::GET_UI)]),
        "setUI" => {
            c.extend([
                LocalGet(0),
                call!(TREE, "getUI", ui::GET_UI),
                LocalGet(1),
                RefEq,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(
                        class,
                        &method(COMPONENT, "setUI", "(Ljavax/swing/plaf/ComponentUI;)V"),
                        false,
                    )?
                    .0,
                ),
            ]);
            c.push(End);
        }
        "updateUI" => {
            locals.push(PAYLOAD);
            get!("updateInProgress", "Z");
            c.extend([If(EMPTY), Return, End]);
            put!("updateInProgress", "Z", I32Const(1));
            c.extend([
                LocalGet(0),
                LocalGet(0),
                Call(l.call(class, &method(look::MANAGER, "getUI", look::GET_UI), false)?),
                call!(TREE, "setUI", ui::SET_UI),
            ]);
            for (key, desc) in [
                ("getCellRenderer", READ_RENDERER),
                ("getCellEditor", READ_EDITOR),
            ] {
                c.extend([LocalGet(0), call!(TREE, key, desc), LocalTee(1)]);
                let ty = l.classes.load(AWT)?;
                l.type_test(ty, &mut c);
                c.extend([
                    If(EMPTY),
                    LocalGet(1),
                    Call(l.call(
                        class,
                        &method(
                            "javax/swing/SwingUtilities",
                            "updateComponentTreeUI",
                            "(Ljava/awt/Component;)V",
                        ),
                        false,
                    )?),
                    End,
                ]);
            }
            put!("updateInProgress", "Z", I32Const(0));
        }
        _ if owner == TREE => {
            let desc = ui::route(k).context("TreeUI method")?;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(TREE, "getUI", ui::GET_UI),
                LocalTee(n),
                RefIsNull,
                If(EMPTY),
            ]);
            match k {
                "getRowForPath" => c.push(I32Const(-1)),
                "getRowCount" | "stopEditing" | "isEditing" => c.push(I32Const(0)),
                "cancelEditing" | "startEditingAtPath" => {}
                _ => c.push(RefNull(NULL_REF)),
            }
            c.extend([Return, End, LocalGet(n)]);
            for i in 0..n {
                c.push(LocalGet(i));
            }
            c.push(call!(ui::UI, k, desc));
        }
        "createUI" => {
            locals.push(PAYLOAD);
            init!(owner, "()V", 1);
            c.push(LocalGet(1));
        }
        "<init>" => {
            let parent = if owner == ui::BASIC {
                ui::UI
            } else {
                ui::BASIC
            };
            let ty = l.classes.load(parent)?;
            let ctor = l
                .construct(class, &method(parent, k, d), ty, class)?
                .context("TreeUI parent")?;
            c.extend([LocalGet(0), Call(ctor)]);
        }
        "installUI" => {
            nonnull(1, l, &mut c);
            put!("tree", TREE_TYPE, LocalGet(1));
            c.extend([
                LocalGet(0),
                call!(ui::BASIC, "prepareForUIInstall", "()V"),
                LocalGet(0),
                call!(ui::BASIC, "installDefaults", "()V"),
                LocalGet(0),
                Call(
                    l.special_call(class, &method(ui::BASIC, "initLegs", "()V"), false)?
                        .0,
                ),
                LocalGet(0),
                call!(ui::BASIC, "installKeyboardActions", "()V"),
                LocalGet(0),
                call!(ui::BASIC, "installComponents", "()V"),
                LocalGet(0),
                call!(ui::BASIC, "installListeners", "()V"),
                LocalGet(0),
                call!(ui::BASIC, "completeUIInstall", "()V"),
                LocalGet(1),
                I32Const(1),
                Call(l.call(
                    class,
                    &method(ui::clipboard::HANDLER, "install", ui::clipboard::INSTALL),
                    false,
                )?),
            ]);
        }
        "uninstallUI" => {
            c.extend([
                LocalGet(0),
                call!(ui::BASIC, "completeEditing", "()V"),
                LocalGet(0),
                call!(ui::BASIC, "prepareForUIUninstall", "()V"),
                LocalGet(0),
                call!(ui::BASIC, "uninstallDefaults", "()V"),
                LocalGet(0),
                call!(ui::BASIC, "uninstallListeners", "()V"),
                LocalGet(1),
                I32Const(0),
                Call(l.call(
                    class,
                    &method(ui::clipboard::HANDLER, "install", ui::clipboard::INSTALL),
                    false,
                )?),
                LocalGet(0),
                call!(ui::BASIC, "uninstallKeyboardActions", "()V"),
                LocalGet(0),
                call!(ui::BASIC, "uninstallComponents", "()V"),
                LocalGet(0),
                call!(ui::BASIC, "completeUIUninstall", "()V"),
            ]);
        }
        "getLeftChildIndent" => get!("leftChildIndent", "I"),
        "getRightChildIndent" => get!("rightChildIndent", "I"),
        "setLeftChildIndent" | "setRightChildIndent" => {
            let field_name = if k == "setLeftChildIndent" {
                "leftChildIndent"
            } else {
                "rightChildIndent"
            };
            put!(field_name, "I", LocalGet(1));
            c.extend([LocalGet(0), cast(class)]);
            get!("leftChildIndent", "I");
            get!("rightChildIndent", "I");
            c.extend([
                I32Add,
                store(class, slot(l, class, m, owner, "totalChildIndent", "I")?),
            ]);
            get!("treeState", ui::state::CACHE_TYPE);
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            get!("treeState", ui::state::CACHE_TYPE);
            c.extend([
                call!(unjw_swing::api::tree_cache::CACHE, "invalidateSizes", "()V"),
                End,
            ]);
            tree!();
            c.extend([
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                call!(ui::BASIC, "updateSize", "()V"),
                End,
            ]);
        }
        "getRowX" => {
            c.extend([LocalGet(0), call!(ui::BASIC, "updateDepthOffset", "()V")]);
            get!("totalChildIndent", "I");
            c.push(LocalGet(2));
            get!("depthOffset", "I");
            c.extend([I32Add, I32Mul]);
        }
        "installDefaults" => {
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(ui::BASIC, "installLineDefaults", "()V"),
                        false,
                    )?
                    .0,
                ),
            ]);
            let synth = l.classes.load(ui::SYNTH)?;
            for (key, metal, nimbus) in [
                ("setLeftChildIndent", 7, 12),
                ("setRightChildIndent", 13, 4),
            ] {
                c.extend([LocalGet(0), I32Const(nimbus), I32Const(metal), LocalGet(0)]);
                l.type_test(synth, &mut c);
                c.extend([Select, call!(ui::BASIC, key, "(I)V")]);
            }
            tree!();
            c.extend([lit!("Tree.background"),lit!("Tree.foreground"),lit!("Tree.font"),
                Call(l.call(class,&method(look::LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),false)?)]);
            tree!();
            c.extend([
                lit!("opaque"),
                I32Const(1),
                Call(l.call(
                    class,
                    &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    false,
                )?),
                Call(l.call(
                    class,
                    &method(
                        look::LAF,
                        "installProperty",
                        "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V",
                    ),
                    false,
                )?),
            ]);
            locals.push(PAYLOAD);
            c.push(LocalGet(0));
            l.type_test(synth, &mut c);
            c.extend([I32Eqz, If(EMPTY)]);
            for name in ["rowHeight", "scrollsOnExpand", "showsRootHandles"] {
                c.extend([
                    lit!(&format!("Tree.{name}")),
                    Call(l.call(
                        class,
                        &method(
                            look::MANAGER,
                            "get",
                            "(Ljava/lang/Object;)Ljava/lang/Object;",
                        ),
                        false,
                    )?),
                    LocalTee(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                ]);
                tree!();
                c.extend([
                    lit!(name),
                    LocalGet(1),
                    Call(l.call(
                        class,
                        &method(
                            look::LAF,
                            "installProperty",
                            "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V",
                        ),
                        false,
                    )?),
                    End,
                ]);
            }
            c.push(End);
            for (key, set) in [
                ("Tree.expandedIcon", "setExpandedIcon"),
                ("Tree.collapsedIcon", "setCollapsedIcon"),
            ] {
                c.extend([
                    LocalGet(0),
                    lit!(key),
                    Call(l.call(
                        class,
                        &method(
                            look::MANAGER,
                            "getIcon",
                            "(Ljava/lang/Object;)Ljavax/swing/Icon;",
                        ),
                        false,
                    )?),
                    call!(ui::BASIC, set, "(Ljavax/swing/Icon;)V"),
                ]);
            }
        }
        "uninstallDefaults" => {
            put!("expandedIcon", ICON_TYPE, RefNull(NULL_REF));
            put!("collapsedIcon", ICON_TYPE, RefNull(NULL_REF));
        }
        "getExpandedIcon" => get!("expandedIcon", ICON_TYPE),
        "getCollapsedIcon" => get!("collapsedIcon", ICON_TYPE),
        "setExpandedIcon" => put!("expandedIcon", ICON_TYPE, LocalGet(1)),
        "setCollapsedIcon" => put!("collapsedIcon", ICON_TYPE, LocalGet(1)),
        "getPathBounds" => {
            // getRowX is a subclass hook, so resolve the horizontal position
            // through the active delegate even on a fixed-height layout.
            locals.extend([PAYLOAD, PAYLOAD, INT]);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(
                    TREE,
                    "$tree$getPathBounds",
                    "(Ljavax/swing/tree/TreePath;)Ljava/awt/Rectangle;"
                ),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(4),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(TREE, "getRowForPath", "(Ljavax/swing/tree/TreePath;)I"),
                LocalGet(2),
                call!(PATH, "getPathCount", "()I"),
                I32Const(1),
                I32Sub,
                call!(ui::BASIC, "getRowX", "(II)I"),
                LocalSet(5),
            ]);
            let rect = l.classes.load(RECT)?;
            let insets = l.classes.load("java/awt/Insets")?;
            c.extend([
                LocalGet(3),
                cast(rect),
                LocalGet(1),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                If(BlockType::Result(INT)),
            ]);
            field(
                insets,
                read_slot(l, class, m, "java/awt/Insets", "left", "I")?,
                4,
                &mut c,
            );
            c.extend([
                LocalGet(5),
                I32Add,
                Else,
                LocalGet(1),
                call!(AWT, "getWidth", "()I"),
            ]);
            field(
                insets,
                read_slot(l, class, m, "java/awt/Insets", "right", "I")?,
                4,
                &mut c,
            );
            c.extend([I32Sub, LocalGet(5), I32Sub]);
            field(rect, read_slot(l, class, m, RECT, "width", "I")?, 3, &mut c);
            c.extend([
                I32Sub,
                End,
                store(rect, slot(l, class, m, RECT, "x", "I")?),
                LocalGet(3),
            ]);
        }
        _ if ui::route(k).is_some() => {
            for i in 1..n {
                c.push(LocalGet(i));
            }
            c.push(call!(TREE, &format!("$tree${k}"), &ui::tree_descriptor(d)));
        }
        "getMinimumSize" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(ui::BASIC, "getPreferredMinSize", ui::appearance::READ_SIZE),
                LocalTee(n),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(n),
                Return,
                End,
            ]);
            init!(DIM, "(II)V", n, I32Const(0), I32Const(0));
            c.push(LocalGet(n));
        }
        "getMaximumSize" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(ui::BASIC, "getPreferredSize", ui::SIZE),
        ]),
        "getPreferredSize" if d == ui::SIZE => c.extend([
            LocalGet(0),
            LocalGet(1),
            I32Const(1),
            call!(
                ui::BASIC,
                "getPreferredSize",
                "(Ljavax/swing/JComponent;Z)Ljava/awt/Dimension;"
            ),
        ]),
        "getPreferredSize" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, INT, INT]);
            get!("validCachedPreferredSize", "Z");
            c.extend([
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                call!(ui::BASIC, "updateCachedPreferredSize", "()V"),
                End,
                LocalGet(0),
                call!(ui::BASIC, "getPreferredMinSize", ui::appearance::READ_SIZE),
                LocalSet(3),
            ]);
            get!("preferredSize", ui::appearance::SIZE_TYPE);
            c.push(LocalSet(4));
            tree!();
            c.extend([
                RefIsNull,
                LocalGet(4),
                RefIsNull,
                I32Or,
                If(EMPTY),
                LocalGet(3),
                RefIsNull,
                If(EMPTY),
            ]);
            init!(DIM, "(II)V", 3, I32Const(0), I32Const(0));
            c.extend([End, LocalGet(3), Return, End]);
            let dim = l.classes.load(DIM)?;
            for (id, key) in [(6, "width"), (7, "height")] {
                field(dim, read_slot(l, class, m, DIM, key, "I")?, 4, &mut c);
                c.extend([
                    LocalSet(id),
                    LocalGet(3),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(id),
                ]);
                field(dim, read_slot(l, class, m, DIM, key, "I")?, 3, &mut c);
                c.extend([
                    Call(l.call(class, &method("java/lang/Math", "max", "(II)I"), false)?),
                    LocalSet(id),
                    End,
                ]);
            }
            init!(DIM, "(II)V", 5, LocalGet(6), LocalGet(7));
            c.push(LocalGet(5));
        }
        "paint" | "measureTree" => {
            locals.extend([PAYLOAD, INT, INT, PAYLOAD]);
            let ints = l.classes.load("[I")?;
            tree!();
            c.extend([RefIsNull, If(EMPTY)]);
            if k != "paint" {
                init!(DIM, "(II)V", n + 3, I32Const(0), I32Const(0));
                c.push(LocalGet(n + 3));
            }
            c.extend([Return, End, I32Const(4), l.new_array(ints), LocalSet(n)]);
            if k == "paint" {
                get!("drawingCache", ui::legs::CACHE);
                c.push(call!("java/util/Hashtable", "clear", "()V"));
            }
            for (i, name) in ["x", "y", "width", "height"].into_iter().enumerate() {
                c.extend([
                    LocalGet(n),
                    cast(ints),
                    I32Const(i as i32),
                    I32Const(read_slot(l, class, m, RECT, name, "I")? as i32),
                    ArraySet(ints),
                ]);
            }
            c.push(LocalGet(0));
            tree!();
            if k == "paint" {
                c.extend([
                    LocalGet(1),
                    LocalGet(1),
                    call!(
                        "java/awt/Graphics",
                        "getClipBounds",
                        "()Ljava/awt/Rectangle;"
                    ),
                ]);
            } else {
                c.extend([RefNull(NULL_REF), RefNull(NULL_REF)]);
            }
            c.extend([LocalGet(n), cast(ints)]);
            tree!();
            c.extend([
                call!(TREE, "getRowCount", "()I"),
                RefFunc(vf!(TREE, "getPathForRow", AT)),
                RefFunc(vf!(TREE, "getRowBounds", ROW_BOUNDS)),
                RefFunc(
                    l.special_call(class, &method(ui::BASIC, "drawRow", ui::DRAW), false)?
                        .0,
                ),
                Call(l.import(Import::SwingTreePaint)),
                LocalSet(n + 2),
                LocalSet(n + 1),
            ]);
            if k == "paint" {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(ui::BASIC, "paintDropLine", ui::appearance::PAINT_DROP),
                ]);
                get!("rendererPane", ui::PANE_TYPE);
                c.push(call!(CONTAINER, "removeAll", "()V"));
                get!("drawingCache", ui::legs::CACHE);
                c.push(call!("java/util/Hashtable", "clear", "()V"));
            } else {
                init!(DIM, "(II)V", n + 3, LocalGet(n + 1), LocalGet(n + 2));
                c.push(LocalGet(n + 3));
            }
        }
        "drawRow" => {
            locals.extend([INT, INT, INT, PAYLOAD, PAYLOAD, PAYLOAD]);
            // The Synth tree cell painter fills the entire selected row,
            // including the indent, before invoking the application's renderer.
            let g = "java/awt/Graphics";
            let synth = l.classes.load(ui::SYNTH)?;
            c.push(LocalGet(0));
            l.type_test(synth, &mut c);
            c.push(If(EMPTY));
            tree!();
            c.extend([
                LocalGet(5),
                call!(TREE, "isRowSelected", "(I)Z"),
                If(EMPTY),
                LocalGet(1),
                call!(g, "getColor", "()Ljava/awt/Color;"),
                LocalSet(10),
                lit!("nimbusSelectionBackground"),
                Call(l.call(
                    class,
                    &method(
                        look::MANAGER,
                        "getColor",
                        "(Ljava/lang/Object;)Ljava/awt/Color;",
                    ),
                    false,
                )?),
                LocalTee(11),
                RefIsNull,
                If(EMPTY),
            ]);
            init!("java/awt/Color", "(I)V", 11, I32Const(0x39698a));
            c.extend([
                End,
                LocalGet(1),
                LocalGet(11),
                call!(g, "setColor", "(Ljava/awt/Color;)V"),
                LocalGet(1),
                I32Const(0),
            ]);
            field(
                l.classes.load(RECT)?,
                read_slot(l, class, m, RECT, "y", "I")?,
                3,
                &mut c,
            );
            tree!();
            c.push(call!(AWT, "getWidth", "()I"));
            field(
                l.classes.load(RECT)?,
                read_slot(l, class, m, RECT, "height", "I")?,
                3,
                &mut c,
            );
            c.extend([
                call!(g, "fillRect", "(IIII)V"),
                LocalGet(1),
                LocalGet(10),
                call!(g, "setColor", "(Ljava/awt/Color;)V"),
                End,
                End,
            ]);
            tree!();
            c.extend([LocalGet(4), call!(TREE, "isExpanded", CHECK), LocalSet(6)]);
            tree!();
            c.extend([
                LocalGet(4),
                call!(TREE, "hasBeenExpanded", CHECK),
                LocalSet(7),
            ]);
            tree!();
            c.extend([
                call!(TREE, "getModel", GET_TREE),
                LocalGet(4),
                call!(PATH, "getLastPathComponent", OBJ),
                call!(TREE_API, "isLeaf", "(Ljava/lang/Object;)Z"),
                LocalSet(8),
            ]);
            tree!();
            c.extend([
                call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(9),
            ]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(9),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                LocalGet(7),
                LocalGet(8),
                Call(
                    l.special_call(class, &method(ui::BASIC, "paintLegs", ui::ROW_PAINT), false)?
                        .0,
                ),
            ]);
            c.extend([
                LocalGet(0),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                LocalGet(7),
                LocalGet(8),
                call!(ui::BASIC, "shouldPaintExpandControl", ui::CONTROL),
                If(EMPTY),
            ]);
            for key in ["paintExpandControl", "paintRow"] {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(9),
                    LocalGet(3),
                    LocalGet(4),
                    LocalGet(5),
                    LocalGet(6),
                    LocalGet(7),
                    LocalGet(8),
                    call!(ui::BASIC, key, ui::ROW_PAINT),
                ]);
                if key == "paintExpandControl" {
                    c.push(End);
                }
            }
        }
        "shouldPaintExpandControl" => {
            c.extend([LocalGet(5), I32Eqz]);
            tree!();
            c.extend([
                call!(TREE, "getShowsRootHandles", "()Z"),
                LocalGet(1),
                call!(PATH, "getPathCount", "()I"),
                I32Const(1),
            ]);
            tree!();
            c.extend([
                call!(TREE, "isRootVisible", "()Z"),
                I32Eqz,
                I32Add,
                I32GtS,
                I32Or,
                I32And,
            ]);
        }
        "paintExpandControl" => {
            locals.push(PAYLOAD);
            c.extend([LocalGet(9), If(EMPTY), Return, End, LocalGet(8), If(EMPTY)]);
            tree!();
            c.extend([
                call!(TREE, "getModel", GET_TREE),
                LocalGet(5),
                call!(PATH, "getLastPathComponent", OBJ),
                call!(TREE_API, "getChildCount", "(Ljava/lang/Object;)I"),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                End,
                LocalGet(7),
                If(EMPTY),
                LocalGet(0),
                call!(ui::BASIC, "getExpandedIcon", "()Ljavax/swing/Icon;"),
                LocalSet(10),
                Else,
                LocalGet(0),
                call!(ui::BASIC, "getCollapsedIcon", "()Ljavax/swing/Icon;"),
                LocalSet(10),
                End,
                LocalGet(10),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
            ]);
            tree!();
            c.extend([LocalGet(1), LocalGet(10)]);
            rect!("x");
            tree!();
            c.extend([
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                If(BlockType::Result(INT)),
                I32Const(1),
                LocalGet(0),
                call!(ui::BASIC, "getRightChildIndent", "()I"),
                I32Sub,
                Else,
            ]);
            rect!("width");
            c.extend([
                LocalGet(0),
                call!(ui::BASIC, "getRightChildIndent", "()I"),
                I32Const(1),
                I32Sub,
                I32Add,
                End,
                I32Add,
            ]);
            rect!("y");
            rect!("height");
            c.extend([
                I32Const(2),
                I32DivS,
                I32Add,
                call!(ui::BASIC, "drawCentered", ui::appearance::CENTER),
            ]);
        }
        "paintRow" => {
            locals.push(PAYLOAD);
            tree!();
            c.extend([call!(TREE, "isEditing", "()Z"), If(EMPTY)]);
            tree!();
            c.extend([
                call!(TREE, "getEditingPath", "()Ljavax/swing/tree/TreePath;"),
                LocalGet(5),
                call!(PATH, "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
                Return,
                End,
                End,
            ]);
            tree!();
            c.extend([
                call!(TREE, "getCellRenderer", READ_RENDERER),
                LocalTee(10),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
            ]);
            get!("rendererPane", ui::PANE_TYPE);
            c.extend([LocalGet(1), LocalGet(10)]);
            tree!();
            c.extend([LocalGet(5), call!(PATH, "getLastPathComponent", OBJ)]);
            tree!();
            c.extend([
                LocalGet(6),
                call!(TREE, "isRowSelected", "(I)Z"),
                LocalGet(7),
                LocalGet(9),
                LocalGet(6),
            ]);
            tree!();
            c.push(call!(AWT, "hasFocus", "()Z"));
            tree!();
            c.extend([
                call!(TREE, "getLeadSelectionRow", "()I"),
                LocalGet(6),
                I32Eq,
                I32And,
                call!(RENDERER_API, "getTreeCellRendererComponent", RENDER),
            ]);
            tree!();
            for member in ["x", "y", "width", "height"] {
                rect!(member);
            }
            c.extend([
                I32Const(1),
                call!(cell::PANE, "paintComponent", cell::VALIDATE),
            ]);
        }
        _ => bail!("unhandled tree ui method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
