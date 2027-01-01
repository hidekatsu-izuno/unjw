//! Selection, navigation and view actions are shared between menus and keys.
use super::*;
use unjw_swing::api::{ACTION_API, action::ACTION, maps::ACTION_MAP};
const MENU: &str = "javax/swing/JMenu";
const POPUP: &str = "javax/swing/JPopupMenu";
const RADIO: &str = "javax/swing/JRadioButtonMenuItem";
const GROUP: &str = "javax/swing/ButtonGroup";
const ADD_ITEM: &str = "(Ljavax/swing/JMenuItem;)Ljavax/swing/JMenuItem;";
const VALUE: &str = "(Ljava/lang/String;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljavax/swing/Action;)V";
const LOOKUP: &str = "(Ljava/lang/Object;)Ljavax/swing/Action;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if !matches!(k, "addActionsToMap" | "installFilterKeys") {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, p::ACCESS | SELECTION | ACTION_API | combo::MODEL),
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
            field(class, read_slot(l, class, m, n, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $d)?),
            ])
        };
    }
    macro_rules! own {
        ($k:expr,$d:expr) => {
            c.extend([LocalGet(0), call!(p::PANE, $k, $d)])
        };
    }
    macro_rules! make {($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
let id=l.allocate(class,$t)?;let ctor=l.construct(class,&method($t,"<init>",$d),id,id)?.context("pane action")?;
c.extend([l.new_object(id),LocalTee($i),$($v,)*Call(ctor)]);
}};}
    match k {
        "installFilterKeys" => {
            locals.push(PAYLOAD);
            make!(p::FILTERS, p::FILTER_KEYS, 1, LocalGet(0));
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(
                    combo::BOX,
                    "setKeySelectionManager",
                    "(Ljavax/swing/JComboBox$KeySelectionManager;)V"
                ),
            ]);
        }
        "<init>" if n == p::FILTERS => put!("filters", combo::BOX_TYPE, LocalGet(1)),
        "selectionForKey" => {
            locals.extend([PAYLOAD, INT, INT, INT, INT]);
            get!("filters", combo::BOX_TYPE);
            c.extend([
                call!(combo::BOX, "getSelectedIndex", "()I"),
                I32Const(1),
                I32Add,
                LocalSet(4),
                LocalGet(2),
                call!(combo::MODEL, "getSize", "()I"),
                LocalSet(5),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(6),
                LocalGet(5),
                I32GeS,
                BrIf(1),
                LocalGet(2),
                LocalGet(4),
                LocalGet(6),
                I32Add,
                LocalGet(5),
                I32RemS,
                LocalTee(7),
                call!(combo::MODEL, "getElementAt", ELEMENT),
                LocalTee(3),
            ]);
            let ty = l.classes.load(FILTER)?;
            l.type_test(ty, &mut c);
            c.extend([
                If(EMPTY),
                LocalGet(3),
                call!(FILTER, "getDescription", GET_TEXT),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(3),
                I32Const(1),
                I32Const(0),
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(STRING, "valueOf", "(C)Ljava/lang/String;"),
                    false,
                )?),
                I32Const(0),
                I32Const(1),
                call!(STRING, "regionMatches", "(ZILjava/lang/String;II)Z"),
                If(EMPTY),
                LocalGet(7),
                Return,
                End,
                End,
                End,
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalSet(6),
                Br(0),
                End,
                End,
                I32Const(-1),
            ]);
        }
        "<init>" => {
            locals.push(PAYLOAD);
            let base = l.classes.load(ACTION)?;
            let ctor = l
                .construct(class, &method(ACTION, "<init>", SET_TEXT), base, class)?
                .context("file pane command")?;
            put!("this$0", p::OWNER, LocalGet(1));
            if n == p::VIEW {
                c.extend([
                    LocalGet(2),
                    If(OBJ),
                    lit!("viewTypeDetails"),
                    Else,
                    lit!("viewTypeList"),
                    End,
                    LocalSet(3),
                    LocalGet(0),
                    LocalGet(2),
                    If(OBJ),
                    lit!("Details"),
                    Else,
                    lit!("List"),
                    End,
                    Call(ctor),
                ]);
            } else {
                c.extend([
                    LocalGet(2),
                    LocalSet(3),
                    LocalGet(0),
                    LocalGet(3),
                    Call(ctor),
                ]);
            }
            put!("command", "Ljava/lang/String;", LocalGet(3));
            c.extend([
                LocalGet(0),
                lit!("ActionCommandKey"),
                LocalGet(3),
                call!(
                    ACTION,
                    "putValue",
                    "(Ljava/lang/String;Ljava/lang/Object;)V"
                ),
            ]);
        }
        "isEnabled" if n == p::VIEW => c.push(I32Const(1)),
        "isEnabled" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("command", "Ljava/lang/String;");
            c.extend([
                LocalTee(1),
                lit!("refresh"),
                call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
                I32Const(1),
                Return,
                End,
            ]);
            get!("this$0", p::OWNER);
            c.push(LocalSet(2));
            c.extend([
                LocalGet(1),
                lit!("editFileName"),
                call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
            ]);
            let pane = l.classes.load(p::PANE)?;
            field(
                pane,
                read_slot(l, class, m, p::PANE, "readOnly", "Z")?,
                2,
                &mut c,
            );
            c.extend([
                If(EMPTY),
                I32Const(0),
                Return,
                End,
                End,
                LocalGet(2),
                call!(p::PANE, "getFileChooser", p::GET_BOX),
                call!(CHOOSER, "isEnabled", "()Z"),
            ]);
        }
        "actionPerformed" => {
            locals.extend([PAYLOAD, PAYLOAD, INT]);
            get!("this$0", p::OWNER);
            c.push(LocalSet(2));
            get!("command", "Ljava/lang/String;");
            c.push(LocalSet(3));
            if n == p::VIEW {
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    lit!("viewTypeDetails"),
                    call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                    call!(p::PANE, "setViewType", "(I)V"),
                ]);
            } else {
                for (cmd, method) in [
                    ("cancelSelection", "cancelSelection"),
                    ("refresh", "rescanCurrentDirectory"),
                ] {
                    c.extend([
                        LocalGet(3),
                        lit!(cmd),
                        call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                        If(EMPTY),
                        LocalGet(2),
                        call!(p::PANE, "getFileChooser", p::GET_BOX),
                        call!(CHOOSER, method, "()V"),
                        Return,
                        End,
                    ]);
                }
                let pane = l.classes.load(p::PANE)?;
                field(
                    pane,
                    read_slot(l, class, m, p::PANE, "listSelectionModel", p::SELECTION)?,
                    2,
                    &mut c,
                );
                c.extend([
                    LocalTee(3),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(3),
                    call!(SELECTION, "getMinSelectionIndex", "()I"),
                    LocalTee(4),
                    I32Const(0),
                    I32LtS,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(2),
                    I32Const(1),
                    call!(p::PANE, "setViewType", "(I)V"),
                ]);
                field(
                    pane,
                    read_slot(l, class, m, p::PANE, "detailsTable", p::TABLE)?,
                    2,
                    &mut c,
                );
                c.extend([
                    LocalGet(4),
                    I32Const(0),
                    call!(views::TABLE, "editCellAt", "(II)Z"),
                    Drop,
                ]);
            }
        }
        "getViewTypeAction" => {
            locals.push(PAYLOAD);
            make!(p::VIEW, p::VIEW_INIT, 2, LocalGet(0), LocalGet(1));
            c.push(LocalGet(2));
        }
        "createActionMap" => {
            own!("getActionMap", controls::components::MAP);
            own!("getActions", p::GET_ACTIONS);
            c.push(Call(l.call(
                class,
                &method(p::PANE, "addActionsToMap", p::ADD_ACTIONS),
                false,
            )?));
        }
        "getActions" => {
            let arr = l.classes.load(p::ACTIONS)?;
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, INT]);
            get!("actions", p::ACTIONS);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                I32Const(8),
                l.new_array(arr),
                LocalSet(1),
            ]);
            for index in 0..8 {
                match index {
                    0..=2 => make!(
                        p::COMMAND,
                        p::CMD_INIT,
                        2,
                        LocalGet(0),
                        lit!(p::COMMANDS[index + 1].1)
                    ),
                    3 | 4 => {
                        get!("fileChooserUIAccessor", p::ACCESS_REF);
                        c.extend([
                            call!(
                                p::ACCESS,
                                if index == 3 {
                                    "getApproveSelectionAction"
                                } else {
                                    "getChangeToParentDirectoryAction"
                                },
                                a::GET_ACTION
                            ),
                            LocalSet(2),
                        ]);
                    }
                    5 => {
                        own!("getNewFolderAction", a::GET_ACTION);
                        c.push(LocalSet(2));
                    }
                    _ => c.extend([
                        LocalGet(0),
                        I32Const(index as i32 - 6),
                        call!(p::PANE, "getViewTypeAction", p::VIEW_ACTION),
                        LocalSet(2),
                    ]),
                }
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    cast(arr),
                    LocalGet(4),
                    LocalGet(2),
                    ArraySet(arr),
                    LocalGet(4),
                    I32Const(1),
                    I32Add,
                    LocalSet(4),
                    End,
                ]);
            }
            let copy = W::ArrayCopy {
                array_type_index_dst: arr,
                array_type_index_src: arr,
            };
            c.extend([
                LocalGet(4),
                l.new_array(arr),
                LocalTee(3),
                cast(arr),
                I32Const(0),
                LocalGet(1),
                cast(arr),
                I32Const(0),
                LocalGet(4),
                copy.clone(),
                LocalGet(3),
                LocalSet(1),
            ]);
            put!("actions", p::ACTIONS, LocalGet(1));
            c.extend([
                End,
                LocalGet(1),
                cast(arr),
                ArrayLen,
                LocalTee(4),
                l.new_array(arr),
                LocalTee(3),
                cast(arr),
                I32Const(0),
                LocalGet(1),
                cast(arr),
                I32Const(0),
                LocalGet(4),
                copy,
                LocalGet(3),
            ]);
        }
        "addActionsToMap" => {
            let arr = l.classes.load(p::ACTIONS)?;
            locals.extend([PAYLOAD, PAYLOAD, INT]);
            c.extend([
                LocalGet(0),
                RefIsNull,
                LocalGet(1),
                RefIsNull,
                I32Or,
                If(EMPTY),
                Return,
                End,
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(4),
                LocalGet(1),
                cast(arr),
                ArrayLen,
                I32GeS,
                BrIf(1),
                LocalGet(1),
                cast(arr),
                LocalGet(4),
                ArrayGet(arr),
                LocalTee(2),
                lit!("ActionCommandKey"),
                call!(ACTION_API, "getValue", VALUE),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                LocalGet(2),
                lit!("Name"),
                call!(ACTION_API, "getValue", VALUE),
                LocalSet(3),
                End,
                LocalGet(0),
                LocalGet(3),
                LocalGet(2),
                call!(ACTION_MAP, "put", PUT),
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
            ]);
        }
        "getViewMenu" => {
            locals.extend([PAYLOAD; 4]);
            get!("viewMenu", "Ljavax/swing/JMenu;");
            c.extend([LocalTee(1), RefIsNull, If(EMPTY)]);
            make!(MENU, SET_TEXT, 1, lit!("View"));
            make!(GROUP, "()V", 2);
            for i in 0..2 {
                make!(
                    RADIO,
                    "(Ljavax/swing/Action;)V",
                    3,
                    LocalGet(0),
                    I32Const(i),
                    call!(p::PANE, "getViewTypeAction", p::VIEW_ACTION)
                );
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    call!(GROUP, "add", "(Ljavax/swing/AbstractButton;)V"),
                    LocalGet(1),
                    LocalGet(3),
                    call!(MENU, "add", ADD_ITEM),
                    Drop,
                ]);
            }
            put!("viewMenu", "Ljavax/swing/JMenu;", LocalGet(1));
            c.extend([
                End,
                LocalGet(0),
                call!(p::PANE, "getViewType", "()I"),
                I32Const(0),
                I32GeS,
                If(EMPTY),
                LocalGet(1),
                LocalGet(0),
                call!(p::PANE, "getViewType", "()I"),
                call!(MENU, "getItem", "(I)Ljavax/swing/JMenuItem;"),
                I32Const(1),
                call!(RADIO, "setSelected", "(Z)V"),
                End,
                LocalGet(1),
            ]);
        }
        "getComponentPopupMenu" => {
            locals.extend([PAYLOAD; 2]);
            get!("fileChooserUIAccessor", p::ACCESS_REF);
            c.extend([RefIsNull, If(EMPTY), RefNull(NULL_REF), Return, End]);
            own!("getFileChooser", p::GET_BOX);
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
                call!(CHOOSER, k, p::POPUP),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                Return,
                End,
            ]);
            get!("popup", "Ljavax/swing/JPopupMenu;");
            c.extend([LocalTee(1), RefIsNull, If(EMPTY)]);
            make!(POPUP, "()V", 1);
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(p::PANE, "getViewMenu", p::MENU),
                call!(POPUP, "add", ADD_ITEM),
                Drop,
            ]);
            for key in ["refresh", "New Folder"] {
                own!("getActionMap", controls::components::MAP);
                c.extend([
                    lit!(key),
                    call!(ACTION_MAP, "get", LOOKUP),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(2),
                    call!(
                        POPUP,
                        "add",
                        "(Ljavax/swing/Action;)Ljavax/swing/JMenuItem;"
                    ),
                    Drop,
                    End,
                ]);
            }
            put!("popup", "Ljavax/swing/JPopupMenu;", LocalGet(1));
            c.extend([End, LocalGet(1)]);
        }
        _ => bail!("unknown file pane command {k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
