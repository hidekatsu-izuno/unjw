//! Create and cache the two guest views. The chooser delegate may substitute
//! either view through its ordinary protected createList/createDetailsView hook.
use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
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
                    matches!($t, p::ACCESS | SELECTION),
                )?
                .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, p::PANE, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, p::PANE, $key, $d)?),
            ])
        };
    }
    macro_rules! own {
        ($k:expr,$d:expr) => {
            c.extend([LocalGet(0), call!(p::PANE, $k, $d)])
        };
    }
    macro_rules! make {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
let id=l.allocate(class,$t)?;let ctor=l.construct(class,&method($t,"<init>",$d),id,id)?.context("pane view")?;
c.extend([l.new_object(id),LocalTee($i),$($v,)*Call(ctor)]);
}};}
    match k {
        "setViewType" => {
            locals.extend([PAYLOAD, INT]);
            get!("viewType", "I");
            c.extend([
                LocalTee(3),
                LocalGet(1),
                I32Eq,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                I32Const(1),
                I32GtU,
                If(EMPTY),
                Return,
                End,
            ]);
            put!("viewType", "I", LocalGet(1));
            for (index, key, factory) in [
                (0, "listPanel", "createList"),
                (1, "detailsPanel", "createDetailsView"),
            ] {
                c.extend([LocalGet(1), I32Const(index), I32Eq, If(EMPTY)]);
                get!(key, def::PANEL);
                c.extend([LocalTee(2), RefIsNull, If(EMPTY)]);
                get!("fileChooserUIAccessor", p::ACCESS_REF);
                c.extend([
                    call!(p::ACCESS, factory, p::PANEL),
                    LocalTee(2),
                    RefIsNull,
                    If(EMPTY),
                ]);
                own!(factory, p::PANEL);
                c.extend([LocalSet(2), End]);
                put!(key, def::PANEL, LocalGet(2));
                c.extend([End, End]);
            }
            c.extend([
                LocalGet(0),
                call!(CONTAINER, "removeAll", "()V"),
                LocalGet(0),
                LocalGet(2),
                lit!("Center"),
                call!(
                    CONTAINER,
                    "add",
                    "(Ljava/awt/Component;Ljava/lang/Object;)V"
                ),
                LocalGet(0),
                call!(COMPONENT, "revalidate", "()V"),
                LocalGet(0),
                call!(COMPONENT, "repaint", "()V"),
            ]);
            get!("viewMenu", "Ljavax/swing/JMenu;");
            c.extend([
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                call!(p::PANE, "getViewMenu", p::MENU),
                Drop,
                End,
                LocalGet(0),
                lit!("viewType"),
                LocalGet(3),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", "(Ljava/lang/String;II)V"),
            ]);
        }
        "createList" | "createDetailsView" => {
            let list = k == "createList";
            let widget = if list { jlist::WIDGET } else { views::TABLE };
            locals.extend([PAYLOAD; 6]);
            make!("java/awt/BorderLayout", "()V", 1);
            make!(PANEL, "(Ljava/awt/LayoutManager;)V", 2, LocalGet(1));
            if list {
                make!(
                    widget,
                    "(Ljavax/swing/ListModel;)V",
                    3,
                    LocalGet(0),
                    call!(p::PANE, "getModel", dir::GET_MODEL)
                );
                put!("list", jlist::LTYPE, LocalGet(3));
                make!(p::RENDERER, p::INNER, 4, LocalGet(0));
                c.extend([
                    LocalGet(3),
                    LocalGet(4),
                    call!(
                        widget,
                        "setCellRenderer",
                        "(Ljavax/swing/ListCellRenderer;)V"
                    ),
                    LocalGet(3),
                    I32Const(1),
                    call!(widget, "setLayoutOrientation", "(I)V"),
                    LocalGet(3),
                    I32Const(-1),
                    call!(widget, "setVisibleRowCount", "(I)V"),
                    LocalGet(3),
                ]);
                get!("fileChooserUIAccessor", p::ACCESS_REF);
                c.extend([
                    LocalGet(3),
                    call!(p::ACCESS, "createDoubleClickListener", p::CLICK),
                    call!(
                        widget,
                        "addMouseListener",
                        "(Ljava/awt/event/MouseListener;)V"
                    ),
                ]);
            } else {
                make!(p::MODEL, p::INNER, 4, LocalGet(0));
                make!(widget, "(Ljavax/swing/table/TableModel;)V", 3, LocalGet(4));
                put!("detailsTable", p::TABLE, LocalGet(3));
                c.extend([
                    LocalGet(3),
                    LocalGet(0),
                    call!(
                        p::PANE,
                        "getMouseHandler",
                        "()Ljavax/swing/internal/FilePane$Handler;"
                    ),
                    call!(
                        widget,
                        "addMouseListener",
                        "(Ljava/awt/event/MouseListener;)V"
                    ),
                ]);
            }
            get!("listSelectionModel", p::SELECTION);
            c.extend([
                LocalTee(4),
                RefIsNull,
                If(EMPTY),
                LocalGet(3),
                call!(widget, "getSelectionModel", views::GET_SELECTION),
                LocalSet(4),
            ]);
            put!("listSelectionModel", p::SELECTION, LocalGet(4));
            c.extend([
                LocalGet(4),
                LocalGet(0),
                call!(p::PANE, "getFileChooser", p::GET_BOX),
                call!(CHOOSER, "isMultiSelectionEnabled", "()Z"),
                If(I),
                I32Const(2),
                Else,
                I32Const(0),
                End,
                call!(SELECTION, "setSelectionMode", "(I)V"),
                Else,
                LocalGet(3),
                LocalGet(4),
                call!(widget, "setSelectionModel", views::SET_SELECTION),
                End,
            ]);
            if list {
                c.extend([
                    LocalGet(3),
                    LocalGet(0),
                    call!(p::PANE, "createListSelectionListener", p::SELECT),
                    call!(
                        widget,
                        "addListSelectionListener",
                        "(Ljavax/swing/event/ListSelectionListener;)V"
                    ),
                ]);
            }
            make!(SCROLL, "(Ljava/awt/Component;)V", 5, LocalGet(3));
            make!(
                "java/awt/Dimension",
                "(II)V",
                6,
                I32Const(405),
                I32Const(135)
            );
            c.extend([
                LocalGet(5),
                LocalGet(6),
                call!(COMPONENT, "setPreferredSize", "(Ljava/awt/Dimension;)V"),
                LocalGet(2),
                LocalGet(5),
                call!(CONTAINER, "add", ADD),
                Drop,
                LocalGet(2),
            ]);
        }
        "propertyChange" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            get!("viewType", "I");
            c.extend([
                I32Const(-1),
                I32Eq,
                If(EMPTY),
                LocalGet(0),
                I32Const(0),
                call!(p::PANE, "setViewType", "(I)V"),
                End,
                LocalGet(1),
                call!(EVENT, "getPropertyName", GET_TEXT),
                LocalSet(2),
                LocalGet(0),
                call!(p::PANE, "getFileChooser", p::GET_BOX),
                LocalSet(3),
            ]);
            macro_rules! when {
                ($key:expr) => {
                    c.extend([
                        lit!($key),
                        LocalGet(2),
                        call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                        If(EMPTY),
                    ])
                };
            }
            for key in [
                "directoryChanged",
                "fileFilterChanged",
                "fileSelectionChanged",
            ] {
                when!(key);
                own!("clearSelection", "()V");
                c.extend([Return, End]);
            }
            when!("MultiSelectionEnabledChangedProperty");
            get!("listSelectionModel", p::SELECTION);
            c.extend([
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(4),
                LocalGet(3),
                call!(CHOOSER, "isMultiSelectionEnabled", "()Z"),
                If(I),
                I32Const(2),
                Else,
                I32Const(0),
                End,
                call!(SELECTION, "setSelectionMode", "(I)V"),
                End,
                Return,
                End,
            ]);
            when!("SelectedFileChangedProperty");
            get!("list", jlist::LTYPE);
            c.extend([
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                LocalGet(3),
                call!(CHOOSER, "isMultiSelectionEnabled", "()Z"),
                I32Eqz,
                I32And,
                If(EMPTY),
                LocalGet(1),
                call!(EVENT, "getNewValue", "()Ljava/lang/Object;"),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                call!(p::PANE, "clearSelection", "()V"),
                Else,
                LocalGet(4),
                LocalGet(1),
                call!(EVENT, "getNewValue", "()Ljava/lang/Object;"),
                I32Const(1),
                call!(jlist::WIDGET, "setSelectedValue", "(Ljava/lang/Object;Z)V"),
                End,
                End,
                End,
            ]);
        }
        _ => bail!("unknown file pane view {k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
