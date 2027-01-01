//! Keep callbacks virtual for UI subclasses and custom TreeModel instances.
use super::*;
use unjw_swing::api::{events::EXPAND, tree_selection::GET_PATH};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    let basic = l.classes.load(B)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), $t == CONTRACT)?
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
            c.extend([LocalGet(2), own!($k, VOID)])
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(basic, read_slot(l, class, m, B, $k, $d)?, 2, &mut c)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! same {
        ($key:expr) => {
            c.extend([
                lit!($key),
                LocalGet(5),
                call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                If(E),
            ])
        };
    }
    if k == "<init>" {
        c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(
                class,
                slot(l, class, m, &m.class, "this$0", ui::mouse::OWNER)?,
            ),
        ]);
    } else {
        locals.extend([PAYLOAD; 4]);
        field(
            class,
            read_slot(l, class, m, &m.class, "this$0", ui::mouse::OWNER)?,
            0,
            &mut c,
        );
        c.push(LocalSet(2));
        nonnull(2, l, &mut c);
        get!("tree", TREE_TYPE);
        c.extend([LocalTee(3), RefIsNull, If(E), Return, End]);
        get!("treeState", STATE);
        c.push(LocalSet(4));
        match m.class.as_str() {
            spec::PROPERTY => {
                c.extend([
                    LocalGet(1),
                    call!(
                        "java/beans/PropertyChangeEvent",
                        "getPropertyName",
                        "()Ljava/lang/String;"
                    ),
                    LocalSet(5),
                ]);
                for (key, accessor, getter, setter) in [
                    ("model", "getModel", GET_TREE, cache::SET_MODEL),
                    (
                        "selectionModel",
                        "getSelectionModel",
                        GET_SELECTION,
                        SET_SELECTION,
                    ),
                    (
                        "cellEditor",
                        "getCellEditor",
                        READ_EDITOR,
                        widget::editing::SET_EDITOR,
                    ),
                    (
                        "cellRenderer",
                        "getCellRenderer",
                        READ_RENDERER,
                        widget::renderer::SET_RENDERER,
                    ),
                    ("rootVisible", "isRootVisible", "()Z", "(Z)V"),
                    ("showsRootHandles", "getShowsRootHandles", "()Z", "(Z)V"),
                    ("largeModel", "isLargeModel", "()Z", "(Z)V"),
                    ("editable", "isEditable", "()Z", "(Z)V"),
                    ("rowHeight", "getRowHeight", "()I", "(I)V"),
                ] {
                    same!(key);
                    let name = format!("set{}{}", &key[..1].to_ascii_uppercase(), &key[1..]);
                    c.extend([
                        LocalGet(2),
                        LocalGet(3),
                        call!(TREE, accessor, getter),
                        own!(&name, setter),
                        Return,
                        End,
                    ]);
                }
                same!("leadSelectionPath");
                action!("updateLeadSelectionRow");
                c.extend([Return, End]);
                for key in ["font", "componentOrientation", "border"] {
                    same!(key);
                    c.extend([
                        LocalGet(4),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(4),
                        call!(CACHE, "invalidateSizes", VOID),
                        End,
                    ]);
                    action!("updateSize");
                    c.extend([Return, End]);
                }
            }
            spec::MODEL_PROPERTY => {
                get!("treeSelectionModel", SELECTION_TYPE);
                c.extend([
                    LocalTee(5),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(5),
                    call!(CONTRACT, "resetRowSelection", VOID),
                    End,
                ]);
            }
            spec::EXPANSION => {
                c.extend([
                    LocalGet(4),
                    RefIsNull,
                    If(E),
                    Return,
                    End,
                    LocalGet(1),
                    call!(EXPAND, "getPath", GET_PATH),
                    LocalTee(5),
                    RefIsNull,
                    If(E),
                    Return,
                    End,
                ]);
                if k == "treeExpanded" {
                    c.extend([
                        LocalGet(2),
                        LocalGet(5),
                        own!("updateExpandedDescendants", PATH_ARG),
                    ]);
                } else {
                    action!("completeEditing");
                    c.extend([
                        LocalGet(4),
                        LocalGet(5),
                        I32Const(0),
                        call!(CACHE, "setExpandedState", SET_STATE),
                    ]);
                    action!("updateLeadSelectionRow");
                    action!("updateSize");
                }
            }
            spec::SELECTION => {
                action!("updateLeadSelectionRow");
                c.extend([
                    LocalGet(2),
                    cast(basic),
                    LocalGet(3),
                    call!(TREE, "getMinSelectionRow", "()I"),
                    store(basic, slot(l, class, m, B, "lastSelectedRow", "I")?),
                    LocalGet(3),
                    call!(COMPONENT, "repaint", VOID),
                ]);
            }
            spec::MODEL => {
                c.extend([
                    LocalGet(4),
                    RefIsNull,
                    If(E),
                    Return,
                    End,
                    LocalGet(4),
                    LocalGet(1),
                    call!(CACHE, k, &m.descriptor),
                ]);
                action!("updateLeadSelectionRow");
                action!("updateSize");
            }
            _ => bail!("unknown tree callback {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
