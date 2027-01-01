//! Keep the installed BasicTreeUI synchronized with its tree's model,
//! layout, and selection. Listeners are removed from the original source.
use super::*;
mod callbacks;
use unjw_swing::api::{
    tree_cache as cache,
    tree_selection::CONTRACT,
    tree_ui::{appearance as app, layout, state as spec},
    tree_widget::{
        self as widget, GET_SELECTION, PATH_ARG, SELECTION_TYPE, SET_SELECTION, SET_STATE,
    },
};
const B: &str = ui::BASIC;
const E: BlockType = BlockType::Empty;
const VOID: &str = "()V";
const CACHE: &str = cache::CACHE;
const STATE: &str = spec::CACHE_TYPE;
const ENUMERATION: &str = "java/util/Enumeration";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    if m.class != B {
        return callbacks::bind(l, class, m);
    }
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, TREE_API | CONTRACT | ENUMERATION),
                )?
                .0,
            )
        };
    }
    macro_rules! own {
        ($k:expr,$d:expr) => {
            call!(B, $k, $d)
        };
    }
    macro_rules! action {
        ($k:expr) => {
            c.extend([LocalGet(0), own!($k, VOID)])
        };
    }
    macro_rules! special {
        ($k:expr,$d:expr) => {
            Call(l.special_call(class, &method(B, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, B, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, B, $k, $d)?),
            ])
        };
    }
    macro_rules! tree {
        () => {
            get!("tree", TREE_TYPE)
        };
    }
    macro_rules! cache {
        () => {
            get!("treeState", STATE)
        };
    }
    macro_rules! present {
        () => {
            c.extend([RefIsNull, I32Eqz, If(E)])
        };
    }
    macro_rules! alloc{($t:expr,$d:expr,$id:expr $(,$arg:expr)*)=>{{
 let ty=l.allocate(class,$t)?;let init=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("tree state resource")?;
 c.extend([l.new_object(ty),LocalTee($id),$($arg,)*Call(init)]);
 }};}
    macro_rules! register {
        ($index:expr,$add:expr) => {{
            let (handler, key, suffix, interface) = spec::OBSERVERS[$index];
            let (owner, source, descriptor) = match handler {
                spec::MODEL => (TREE_API, "treeModel", cache::MODEL_TYPE),
                spec::MODEL_PROPERTY | spec::SELECTION => {
                    (CONTRACT, "treeSelectionModel", SELECTION_TYPE)
                }
                _ => (TREE, "tree", TREE_TYPE),
            };
            let ty = format!("L{interface};");
            let op = if $add { "add" } else { "remove" };
            let name = if handler == spec::MODEL_PROPERTY {
                "PropertyChangeListener"
            } else {
                suffix
            };
            get!(key, &ty);
            present!();
            get!(source, descriptor);
            present!();
            get!(source, descriptor);
            get!(key, &ty);
            c.extend([
                call!(owner, &format!("{op}{name}"), &format!("({ty})V")),
                End,
                End,
            ]);
        }};
    }
    match k {
        "prepareForUIInstall" => {
            locals.push(PAYLOAD);
            put!("stopEditingInCompleteEditing", "Z", I32Const(1));
            put!("lastSelectedRow", "I", I32Const(-1));
            put!("leadRow", "I", I32Const(-1));
            alloc!(DIM, "()V", 1);
            put!("preferredSize", app::SIZE_TYPE, LocalGet(1));
            c.extend([LocalGet(0), cast(class)]);
            tree!();
            c.extend([
                call!(TREE, "isLargeModel", "()Z"),
                LocalGet(0),
                own!("getRowHeight", "()I"),
                I32Const(0),
                I32GtS,
                I32And,
                store(class, slot(l, class, m, B, "largeModel", "Z")?),
                LocalGet(0),
            ]);
            tree!();
            c.extend([
                call!(TREE, "getModel", GET_TREE),
                own!("setModel", cache::SET_MODEL),
            ]);
        }
        "completeUIInstall" => {
            locals.push(PAYLOAD);
            c.push(LocalGet(0));
            tree!();
            c.extend([
                call!(TREE, "getShowsRootHandles", "()Z"),
                own!("setShowsRootHandles", "(Z)V"),
            ]);
            c.extend([LocalGet(0), special!("installTreeEditor", VOID)]);
            action!("updateDepthOffset");
            c.push(LocalGet(0));
            tree!();
            c.extend([
                call!(TREE, "getSelectionModel", GET_SELECTION),
                own!("setSelectionModel", SET_SELECTION),
                LocalGet(0),
                own!("createLayoutCache", layout::READ_CACHE),
                LocalSet(1),
            ]);
            put!("treeState", STATE, LocalGet(1));
            action!("configureLayoutCache");
            action!("updateSize");
        }
        "prepareForUIUninstall" => {} // Protected extension point.
        "completeUIUninstall" => {
            c.extend([
                LocalGet(0),
                special!("uninstallTreeEditor", VOID),
                LocalGet(0),
                RefNull(NULL_REF),
                own!("setSelectionModel", SET_SELECTION),
            ]);
            for (field_name, ty) in [
                ("rendererPane", ui::PANE_TYPE),
                ("treeState", STATE),
                ("treeModel", cache::MODEL_TYPE),
                ("treeSelectionModel", SELECTION_TYPE),
                ("drawingCache", ui::legs::CACHE),
                ("tree", TREE_TYPE),
            ] {
                put!(field_name, ty, RefNull(NULL_REF));
            }
        }
        "installObservers" | "uninstallObservers" => {
            let add = k == "installObservers";
            locals.push(PAYLOAD);
            for (i, (_, field_name, suffix, interface)) in spec::OBSERVERS.iter().enumerate() {
                let ty = format!("L{interface};");
                if add {
                    c.extend([
                        LocalGet(0),
                        own!(&format!("create{suffix}"), &format!("(){ty}")),
                        LocalSet(1),
                    ]);
                    put!(field_name, &ty, LocalGet(1));
                }
                register!(i, add);
                if !add {
                    put!(field_name, &ty, RefNull(NULL_REF));
                }
            }
        }
        "setModel" | "setSelectionModel" => {
            let model = k == "setModel";
            let (field_name, ty, indices): (&str, &str, &[usize]) = if model {
                ("treeModel", cache::MODEL_TYPE, &[2])
            } else {
                ("treeSelectionModel", SELECTION_TYPE, &[1, 3])
            };
            action!("completeEditing");
            for &i in indices {
                register!(i, false);
            }
            put!(field_name, ty, LocalGet(1));
            for &i in indices {
                register!(i, true);
            }
            cache!();
            present!();
            cache!();
            c.extend([LocalGet(1), call!(CACHE, k, &m.descriptor)]);
            if model {
                c.extend([LocalGet(0), special!("syncRoot", VOID)]);
                action!("updateSize");
            }
            c.push(End);
            if !model {
                tree!();
                present!();
                tree!();
                c.extend([call!(COMPONENT, "repaint", VOID), End]);
            }
        }
        "setLargeModel" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                LocalGet(0),
                own!("getRowHeight", "()I"),
                I32Const(0),
                I32GtS,
                I32And,
                LocalTee(1),
            ]);
            get!("largeModel", "Z");
            c.extend([I32Eq, If(E), Return, End]);
            action!("completeEditing");
            put!("largeModel", "Z", LocalGet(1));
            c.extend([
                LocalGet(0),
                own!("createLayoutCache", layout::READ_CACHE),
                LocalSet(2),
            ]);
            put!("treeState", STATE, LocalGet(2));
            action!("configureLayoutCache");
            action!("updateSize");
        }
        "setShowsRootHandles" | "setRootVisible" | "setRowHeight" => {
            action!("completeEditing");
            if k != "setRowHeight" {
                action!("updateDepthOffset");
            }
            cache!();
            present!();
            if k == "setRowHeight" {
                c.push(LocalGet(0));
                tree!();
                c.extend([
                    call!(TREE, "isLargeModel", "()Z"),
                    own!("setLargeModel", "(Z)V"),
                ]);
            }
            if k != "setShowsRootHandles" {
                cache!();
                c.extend([LocalGet(1), call!(CACHE, k, &m.descriptor)]);
            }
            if k != "setRowHeight" {
                cache!();
                c.push(call!(CACHE, "invalidateSizes", VOID));
            }
            action!("updateSize");
            c.push(End);
        }
        "configureLayoutCache" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            cache!();
            c.push(LocalTee(1));
            present!();
            tree!();
            c.push(LocalTee(2));
            present!();
            get!("nodeDimensions", cache::DIM_TYPE);
            c.extend([
                LocalTee(3),
                RefIsNull,
                If(E),
                LocalGet(0),
                own!("createNodeDimensions", cache::GET_DIM),
                LocalSet(3),
            ]);
            put!("nodeDimensions", cache::DIM_TYPE, LocalGet(3));
            c.extend([
                End,
                LocalGet(1),
                LocalGet(3),
                call!(CACHE, "setNodeDimensions", cache::SET_DIM),
                LocalGet(1),
                LocalGet(2),
                call!(TREE, "isRootVisible", "()Z"),
                call!(CACHE, "setRootVisible", "(Z)V"),
                LocalGet(1),
                LocalGet(2),
                call!(TREE, "getRowHeight", "()I"),
                call!(CACHE, "setRowHeight", "(I)V"),
                LocalGet(1),
                LocalGet(0),
                own!("getSelectionModel", GET_SELECTION),
                call!(CACHE, "setSelectionModel", SET_SELECTION),
                LocalGet(1),
                call!(CACHE, "getModel", GET_TREE),
                LocalGet(2),
                call!(TREE, "getModel", GET_TREE),
                LocalTee(3),
                RefEq,
                I32Eqz,
                If(E),
                LocalGet(1),
                LocalGet(3),
                call!(CACHE, "setModel", cache::SET_MODEL),
                End,
                LocalGet(0),
                special!("syncRoot", VOID),
                End,
                End,
            ]);
        }
        "updateLayoutCacheExpandedNodes" | "syncRoot" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("treeModel", cache::MODEL_TYPE);
            c.push(LocalTee(1));
            present!();
            c.extend([LocalGet(1), call!(TREE_API, "getRoot", OBJ), LocalTee(1)]);
            present!();
            alloc!(PATH, "(Ljava/lang/Object;)V", 2, LocalGet(1));
            if k == "syncRoot" {
                tree!();
                c.extend([LocalGet(2), call!(TREE, "isExpanded", CHECK), If(E)]);
                action!("updateLayoutCacheExpandedNodes");
                c.push(Else);
                cache!();
                c.extend([
                    LocalGet(2),
                    I32Const(0),
                    call!(CACHE, "setExpandedState", SET_STATE),
                    End,
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    own!("updateExpandedDescendants", PATH_ARG),
                ]);
            }
            c.extend([End, End]);
        }
        "updateExpandedDescendants" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            action!("completeEditing");
            cache!();
            c.push(LocalTee(2));
            present!();
            c.extend([
                LocalGet(2),
                LocalGet(1),
                I32Const(1),
                call!(CACHE, "setExpandedState", SET_STATE),
            ]);
            tree!();
            c.extend([
                LocalGet(1),
                call!(TREE, "getExpandedDescendants", widget::changes::ENUMERATE),
                LocalTee(3),
            ]);
            present!();
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(3),
                call!(ENUMERATION, "hasMoreElements", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(2),
                LocalGet(3),
                call!(ENUMERATION, "nextElement", OBJ),
                I32Const(1),
                call!(CACHE, "setExpandedState", SET_STATE),
                Br(0),
                End,
                End,
                End,
            ]);
            action!("updateLeadSelectionRow");
            action!("updateSize");
            c.push(End);
        }
        "pathWasExpanded" | "pathWasCollapsed" => {
            tree!();
            present!();
            tree!();
            c.extend([
                LocalGet(1),
                call!(
                    TREE,
                    if k == "pathWasExpanded" {
                        "fireTreeExpanded"
                    } else {
                        "fireTreeCollapsed"
                    },
                    PATH_ARG
                ),
                End,
            ]);
        }
        "updateCachedPreferredSize" => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(0),
                special!("measureTree", app::READ_SIZE),
                store(
                    class,
                    slot(l, class, m, B, "preferredSize", app::SIZE_TYPE)?,
                ),
            ]);
            put!("validCachedPreferredSize", "Z", I32Const(1));
        }
        _ => {
            let ty = spec::OBSERVERS
                .iter()
                .find(|item| k.strip_prefix("create") == Some(item.2))
                .context("tree observer factory")?
                .0;
            locals.push(PAYLOAD);
            alloc!(ty, ui::mouse::CTOR, 1, LocalGet(0));
            c.push(LocalGet(1));
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
