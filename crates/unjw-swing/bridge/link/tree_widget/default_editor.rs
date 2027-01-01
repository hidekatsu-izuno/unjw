//! DefaultTreeCellEditor owns the component container, delegates editing to
//! the supplied TreeCellEditor and forwards selection and action callbacks.
use super::*;
mod interaction;
use unjw_swing::api::{
    column::CELL,
    component::{ICON_TYPE, LABEL},
    editor::{DEFAULT, FROM_TREE, ON_EVENT},
    laf::MANAGER,
    text::INPUT,
    tree_widget::{
        default_editor::{COMPONENT_TYPE, SET_TREE, *},
        editing::{EDITOR_API, EDITOR_TYPE, READ_EDITOR},
        geometry::ROW_BOUNDS,
        renderer::{COLOR, LABEL_RENDERER},
    },
};
use unjw_swing::tree_view::geometry::EditorGeometry;
const AWT: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const DIM: &str = "java/awt/Dimension";
const RECT: &str = "java/awt/Rectangle";
const ORIENT: &str = "java/awt/ComponentOrientation";
const MOUSE: &str = "java/awt/event/MouseEvent";
const ICON: &str = "javax/swing/Icon";
const READ_ICON: &str = "()Ljavax/swing/Icon;";
const GET_ORIENT: &str = "()Ljava/awt/ComponentOrientation;";
const WIDGET: &str = "(Ljavax/swing/JTextField;)V";
const READ_FONT: &str = "()Ljava/awt/Font;";
const NEW_SIZE: &str = "(II)V";
const ADD: &str = "(Ljava/awt/Component;)Ljava/awt/Component;";
const REMOVE: &str = "(Ljava/awt/Component;)V";

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let owner = m.class.as_str();
    if matches!(
        k,
        "isCellEditable" | "startEditingTimer" | "stopEditingTimer" | "paint"
    ) || k == "getFont" && owner == TEXT_FIELD
    {
        return interaction::bind(l, class, m);
    }
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, CELL | EDITOR_API | ICON),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! own {
        ($k:expr,$d:expr) => {
            call!(DEFAULT_EDITOR, $k, $d)
        };
    }
    macro_rules! direct {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($t, $k, $d), false)?.0)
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
    macro_rules! read {
        ($t:expr,$key:expr,$ty:expr,$i:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $key, $ty)?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! outer {
        ($key:expr,$ty:expr) => {
            read!(DEFAULT_EDITOR, $key, $ty, 1)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! init{($t:expr,$d:expr,$n:expr $(,$v:expr)*)=>{{
        let id=l.allocate(class,$t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),id,id)?.context("tree editor dependency")?;
        c.extend([l.new_object(id),LocalTee($n),$($v,)*Call(ctor)]);
    }}}
    macro_rules! real {
        () => {
            get!("realEditor", EDITOR_TYPE)
        };
    }
    macro_rules! present {
        ($i:expr) => {
            c.extend([LocalGet($i), RefIsNull, I32Eqz, If(EMPTY)])
        };
    }
    macro_rules! orientation {
        ($i:expr) => {
            c.extend([
                LocalGet($i),
                call!(AWT, "getComponentOrientation", GET_ORIENT),
                call!(ORIENT, "isLeftToRight", "()Z"),
                I32Eqz,
            ])
        };
    }
    if owner != DEFAULT_EDITOR {
        if k == "<init>" {
            put!("owner", OUTER, LocalGet(1));
            let parent = if owner == CONTAINER { CONT } else { INPUT };
            let ty = l.classes.load(parent)?;
            let ctor = l
                .construct(class, &method(parent, "<init>", "()V"), ty, class)?
                .context("tree editor component")?;
            c.extend([LocalGet(0), Call(ctor)]);
            if owner == CONTAINER {
                c.extend([
                    LocalGet(0),
                    RefNull(NULL_REF),
                    call!(CONT, "setLayout", "(Ljava/awt/LayoutManager;)V"),
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    call!(TEXT_FIELD, "setBorder", "(Ljavax/swing/border/Border;)V"),
                ]);
            }
        } else if owner == TEXT_FIELD {
            match k {
                "setBorder" => {
                    c.extend([LocalGet(0), LocalGet(1), direct!(INPUT, k, d)]);
                    put!("border", BORDER, LocalGet(1));
                }
                "getBorder" => get!("border", BORDER),
                "getPreferredSize" => {
                    locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
                    get!("owner", OUTER);
                    c.push(LocalSet(1));
                    c.extend([LocalGet(0), direct!(INPUT, k, d), LocalSet(2)]);
                    outer!("renderer", RENDERER_CLASS);
                    c.push(LocalSet(3));
                    present!(3);
                    c.extend([
                        LocalGet(1),
                        own!("getFont", READ_FONT),
                        RefIsNull,
                        If(EMPTY),
                        LocalGet(2),
                        cast(l.classes.load(DIM)?),
                        LocalGet(3),
                        call!(AWT, k, d),
                        LocalSet(3),
                    ]);
                    read!(DIM, "height", "I", 3);
                    c.extend([
                        store(l.classes.load(DIM)?, slot(l, class, m, DIM, "height", "I")?),
                        End,
                        End,
                        LocalGet(2),
                    ]);
                }
                _ => bail!("unknown default tree text field method {m:?}"),
            }
        } else {
            match k {
                "EditorContainer" => c.extend([
                    LocalGet(0),
                    RefNull(NULL_REF),
                    call!(CONT, "setLayout", "(Ljava/awt/LayoutManager;)V"),
                ]),
                "doLayout" => {
                    locals.extend([PAYLOAD, PAYLOAD, INT, INT]);
                    get!("owner", OUTER);
                    c.push(LocalSet(1));
                    outer!("editingComponent", COMPONENT_TYPE);
                    c.push(LocalSet(2));
                    present!(2);
                    c.extend([
                        I32Const(EditorGeometry::Layout as i32),
                        LocalGet(0),
                        call!(AWT, "getWidth", "()I"),
                    ]);
                    outer!("offset", "I");
                    orientation!(0);
                    c.extend([
                        I32Const(0),
                        I32Const(0),
                        I32Const(0),
                        Call(l.import(Import::SwingTreeEditorGeometry)),
                        LocalSet(4),
                        LocalSet(3),
                        LocalGet(2),
                        LocalGet(3),
                        I32Const(0),
                        LocalGet(4),
                        LocalGet(0),
                        call!(AWT, "getHeight", "()I"),
                        call!(AWT, "setBounds", "(IIII)V"),
                        End,
                    ]);
                }
                "getPreferredSize" => {
                    locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, INT, INT]);
                    get!("owner", OUTER);
                    c.push(LocalSet(1));
                    outer!("editingComponent", COMPONENT_TYPE);
                    c.push(LocalSet(2));
                    present!(2);
                    c.extend([
                        LocalGet(2),
                        call!(AWT, k, d),
                        LocalSet(3),
                        I32Const(EditorGeometry::Preferred as i32),
                    ]);
                    read!(DIM, "width", "I", 3);
                    read!(DIM, "height", "I", 3);
                    outer!("offset", "I");
                    outer!("renderer", RENDERER_CLASS);
                    c.extend([
                        LocalTee(4),
                        RefIsNull,
                        If(BlockType::Result(INT)),
                        I32Const(0),
                        Else,
                        LocalGet(4),
                        call!(AWT, k, d),
                        LocalSet(4),
                    ]);
                    read!(DIM, "height", "I", 4);
                    c.push(End);
                    outer!("editingIcon", ICON_TYPE);
                    c.extend([
                        LocalTee(4),
                        RefIsNull,
                        If(BlockType::Result(INT)),
                        I32Const(0),
                        Else,
                        LocalGet(4),
                        call!(ICON, "getIconHeight", "()I"),
                        End,
                        I32Const(0),
                        Call(l.import(Import::SwingTreeEditorGeometry)),
                        LocalSet(6),
                        LocalSet(5),
                        End,
                    ]);
                    init!(DIM, NEW_SIZE, 2, LocalGet(5), LocalGet(6));
                    c.push(LocalGet(2));
                }
                _ => bail!("unknown tree editor container {m:?}"),
            }
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    match k {
        "<init>" => {
            let n = if d == WITH_EDITOR { 4 } else { 3 };
            locals.push(PAYLOAD);
            put!("renderer", RENDERER_CLASS, LocalGet(2));
            if d == WITH_EDITOR {
                c.extend([LocalGet(3), RefIsNull, If(EMPTY)]);
            }
            c.extend([
                LocalGet(0),
                own!("createTreeCellEditor", READ_EDITOR),
                LocalSet(n),
            ]);
            if d == WITH_EDITOR {
                c.extend([Else, LocalGet(3), LocalSet(n), End]);
            }
            put!("realEditor", EDITOR_TYPE, LocalGet(n));
            c.extend([
                LocalGet(0),
                own!("createContainer", READ_CONTAINER),
                LocalSet(n),
            ]);
            put!("editingContainer", CONTAINER_TYPE, LocalGet(n));
            c.extend([
                LocalGet(0),
                LocalGet(1),
                own!("setTree", SET_TREE),
                LocalGet(0),
                lit!("Tree.editorBorderSelectionColor"),
                Call(l.call(
                    class,
                    &method(MANAGER, "getColor", "(Ljava/lang/Object;)Ljava/awt/Color;"),
                    false,
                )?),
                own!("setBorderSelectionColor", "(Ljava/awt/Color;)V"),
            ]);
        }
        "createTreeCellEditor" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            init!(
                TEXT_FIELD,
                INIT_TEXT,
                1,
                LocalGet(0),
                lit!("Tree.editorBorder"),
                Call(l.call(
                    class,
                    &method(
                        MANAGER,
                        "getBorder",
                        "(Ljava/lang/Object;)Ljavax/swing/border/Border;"
                    ),
                    false
                )?)
            );
            init!(DEFAULT, WIDGET, 2, LocalGet(1));
            c.extend([
                LocalGet(2),
                I32Const(1),
                call!(DEFAULT, "setClickCountToStart", "(I)V"),
                LocalGet(2),
            ]);
        }
        "createContainer" => {
            locals.push(PAYLOAD);
            init!(CONTAINER, INIT_CONTAINER, 1, LocalGet(0));
            c.push(LocalGet(1));
        }
        "setTree" => {
            locals.push(PAYLOAD);
            get!("tree", TREE_TYPE);
            c.extend([LocalTee(2), LocalGet(1), RefEq, If(EMPTY), Return, End]);
            present!(2);
            c.extend([
                LocalGet(2),
                LocalGet(0),
                call!(TREE, "removeTreeSelectionListener", LISTEN),
                End,
            ]);
            put!("tree", TREE_TYPE, LocalGet(1));
            present!(1);
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(TREE, "addTreeSelectionListener", LISTEN),
                End,
            ]);
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(DEFAULT_EDITOR, "stopEditingTimer", "()V"),
                        false,
                    )?
                    .0,
                ),
            ]);
        }
        "valueChanged" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("tree", TREE_TYPE);
            c.push(LocalSet(2));
            present!(2);
            c.extend([
                LocalGet(2),
                call!(TREE, "getSelectionCount", "()I"),
                I32Const(1),
                I32Eq,
                If(EMPTY),
                LocalGet(2),
                call!(TREE, "getSelectionPath", GET_PATH),
                LocalSet(3),
                End,
            ]);
            put!("lastPath", PATH_TYPE, LocalGet(3));
            c.push(End);
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method(DEFAULT_EDITOR, "stopEditingTimer", "()V"),
                        false,
                    )?
                    .0,
                ),
            ]);
        }
        "actionPerformed" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("tree", TREE_TYPE);
            c.push(LocalSet(2));
            get!("lastPath", PATH_TYPE);
            c.push(LocalSet(3));
            present!(2);
            present!(3);
            c.extend([
                LocalGet(2),
                LocalGet(3),
                call!(TREE, "startEditingAtPath", PATH_ARG),
                End,
                End,
            ]);
        }
        "getBorderSelectionColor" => get!("borderSelectionColor", COLOR),
        "setBorderSelectionColor" => put!("borderSelectionColor", COLOR, LocalGet(1)),
        "getFont" => get!("font", FONT),
        "setFont" => put!("font", FONT, LocalGet(1)),
        "getCellEditorListeners" => {
            real!();
            c.push(call!(DEFAULT, k, d));
        }
        "getCellEditorValue" => {
            real!();
            c.push(call!(CELL, k, d));
        }
        "addCellEditorListener" | "removeCellEditorListener" | "shouldSelectCell" => {
            real!();
            c.extend([LocalGet(1), call!(CELL, k, d)]);
        }
        "cancelCellEditing" | "stopCellEditing" => {
            real!();
            c.push(call!(CELL, k, d));
            if k == "stopCellEditing" {
                c.extend([I32Eqz, If(EMPTY), I32Const(0), Return, End]);
            }
            c.extend([
                LocalGet(0),
                direct!(DEFAULT_EDITOR, "cleanupAfterEditing", "()V"),
            ]);
            if k == "stopCellEditing" {
                c.push(I32Const(1));
            }
        }
        "cleanupAfterEditing" | "prepareForEditing" => {
            locals.push(PAYLOAD);
            get!("editingComponent", COMPONENT_TYPE);
            c.push(LocalSet(1));
            present!(1);
            get!("editingContainer", CONTAINER_TYPE);
            c.push(LocalGet(1));
            if k == "cleanupAfterEditing" {
                c.push(call!(CONT, "remove", REMOVE));
                put!("editingComponent", COMPONENT_TYPE, RefNull(NULL_REF));
            } else {
                c.extend([call!(CONT, "add", ADD), Drop]);
            }
            c.push(End);
        }
        "getTreeCellEditorComponent" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([LocalGet(0), LocalGet(1), own!("setTree", SET_TREE)]);
            put!("lastRow", "I", LocalGet(6));
            for i in 0..=6 {
                c.push(LocalGet(i));
            }
            c.extend([
                own!("determineOffset", OFFSET),
                LocalGet(0),
                direct!(DEFAULT_EDITOR, "cleanupAfterEditing", "()V"),
            ]);
            real!();
            for i in 1..=6 {
                c.push(LocalGet(i));
            }
            c.extend([call!(EDITOR_API, k, FROM_TREE), LocalSet(7)]);
            put!("editingComponent", COMPONENT_TYPE, LocalGet(7));
            get!("lastPath", PATH_TYPE);
            c.push(LocalSet(7));
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(7),
                RefIsNull,
                If(BlockType::Result(INT)),
                I32Const(0),
                Else,
                LocalGet(7),
                LocalGet(1),
                LocalGet(6),
                call!(TREE, "getPathForRow", AT),
                call!(PATH, "equals", EQ_OBJ),
                End,
                store(class, slot(l, class, m, owner, "canEdit", "Z")?),
                LocalGet(0),
                own!("getFont", READ_FONT),
                LocalSet(8),
            ]);
            get!("renderer", RENDERER_CLASS);
            c.push(LocalSet(9));
            c.extend([LocalGet(8), RefIsNull, If(EMPTY)]);
            present!(9);
            c.extend([
                LocalGet(9),
                call!(AWT, "getFont", READ_FONT),
                LocalSet(8),
                End,
                LocalGet(8),
                RefIsNull,
                If(EMPTY),
                LocalGet(1),
                call!(AWT, "getFont", READ_FONT),
                LocalSet(8),
                End,
                End,
            ]);
            get!("editingContainer", CONTAINER_TYPE);
            c.extend([
                LocalTee(7),
                LocalGet(1),
                call!(AWT, "getComponentOrientation", GET_ORIENT),
                call!(
                    AWT,
                    "setComponentOrientation",
                    "(Ljava/awt/ComponentOrientation;)V"
                ),
                LocalGet(7),
                LocalGet(8),
                call!(AWT, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(0),
                own!("prepareForEditing", "()V"),
                LocalGet(7),
            ]);
        }
        "determineOffset" => {
            locals.extend([PAYLOAD, PAYLOAD, INT]);
            get!("renderer", RENDERER_CLASS);
            c.push(LocalSet(7));
            present!(7);
            c.extend([
                LocalGet(5),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(7),
                call!(LABEL_RENDERER, "getLeafIcon", READ_ICON),
                Else,
                LocalGet(4),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(7),
                call!(LABEL_RENDERER, "getOpenIcon", READ_ICON),
                Else,
                LocalGet(7),
                call!(LABEL_RENDERER, "getClosedIcon", READ_ICON),
                End,
                End,
                LocalSet(8),
                LocalGet(7),
                call!(LABEL, "getIconTextGap", "()I"),
                LocalSet(9),
            ]);
            present!(8);
            c.extend([
                LocalGet(9),
                LocalGet(8),
                call!(ICON, "getIconWidth", "()I"),
                I32Add,
                LocalSet(9),
                End,
                End,
            ]);
            put!("editingIcon", ICON_TYPE, LocalGet(8));
            put!("offset", "I", LocalGet(9));
        }
        "canEditImmediately" | "shouldStartEditingTimer" => {
            if k == "canEditImmediately" {
                c.extend([LocalGet(1), RefIsNull, If(EMPTY), I32Const(1), Return, End]);
            }
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(MOUSE)?)),
                I32Eqz,
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                I32Const(EditorGeometry::Clicks as i32),
                I32Const(0),
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(
                        "javax/swing/SwingUtilities",
                        "isLeftMouseButton",
                        "(Ljava/awt/event/MouseEvent;)Z",
                    ),
                    false,
                )?),
                LocalGet(1),
                call!(MOUSE, "getClickCount", "()I"),
                LocalGet(0),
                LocalGet(1),
                call!(MOUSE, "getX", "()I"),
                LocalGet(1),
                call!(MOUSE, "getY", "()I"),
                own!("inHitRegion", "(II)Z"),
                I32Const(1),
                I32Const(1),
                Call(l.import(Import::SwingTreeEditorGeometry)),
            ]);
            if k == "canEditImmediately" {
                c.push(Drop);
            } else {
                locals.push(INT);
                c.extend([LocalSet(2), Drop, LocalGet(2)]);
            }
        }
        "inHitRegion" => {
            locals.extend([PAYLOAD, PAYLOAD, INT]);
            get!("tree", TREE_TYPE);
            c.push(LocalSet(3));
            get!("lastRow", "I");
            c.extend([
                LocalTee(5),
                I32Const(-1),
                I32Eq,
                LocalGet(3),
                RefIsNull,
                I32Or,
                If(EMPTY),
                I32Const(1),
                Return,
                End,
                LocalGet(3),
                LocalGet(5),
                call!(TREE, "getRowBounds", ROW_BOUNDS),
                LocalTee(4),
                RefIsNull,
                If(EMPTY),
                I32Const(1),
                Return,
                End,
                I32Const(EditorGeometry::Hit as i32),
                LocalGet(1),
            ]);
            read!(RECT, "x", "I", 4);
            read!(RECT, "width", "I", 4);
            get!("offset", "I");
            orientation!(3);
            c.extend([
                I32Const(0),
                Call(l.import(Import::SwingTreeEditorGeometry)),
                Drop,
            ]);
        }
        _ => bail!("unknown default tree cell editor method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
