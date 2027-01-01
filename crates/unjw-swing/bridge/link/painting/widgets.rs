//! Focus, click accounting and item hit-testing shared by UI delegates.
use super::*;
const LIST: &str = "javax/swing/JList";
const TABLE: &str = "javax/swing/JTable";
const SEL: &str = "javax/swing/ListSelectionModel";
const COLUMNS: &str = "javax/swing/table/TableColumnModel";
const CONT: &str = "java/awt/Container";
const POLICY: &str = "java/awt/FocusTraversalPolicy";
const DIM: &str = "java/awt/Dimension";
const FOCUS: &str = "(Ljava/awt/Component;)Ljava/awt/Component;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    ops!(l, class, m, c);
    match k {
        "convertColumnIndexToView" | "convertColumnIndexToModel" => {
            c.extend([
                LocalGet(1),
                I32Const(0),
                I32LtS,
                If(E),
                LocalGet(1),
                Return,
                End,
            ]);
            let view = k.ends_with("View");
            if view {
                locals.push(I);
                c.extend([
                    Block(E),
                    Loop(E),
                    LocalGet(2),
                    LocalGet(0),
                    call!(COLUMNS, "getColumnCount", "()I"),
                    I32GeS,
                    BrIf(1),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(if view { 2 } else { 1 }),
                call!(COLUMNS, "getColumn", "(I)Ljavax/swing/table/TableColumn;"),
                call!("javax/swing/table/TableColumn", "getModelIndex", "()I"),
            ]);
            if view {
                c.extend([
                    LocalGet(1),
                    I32Eq,
                    If(E),
                    LocalGet(2),
                    Return,
                    End,
                    LocalGet(2),
                    I32Const(1),
                    I32Add,
                    LocalSet(2),
                    Br(0),
                    End,
                    End,
                    I32Const(-1),
                ]);
            }
        }
        "getTreePath" => {
            let path = "javax/swing/tree/TreePath";
            let id = l.allocate(class, path)?;
            locals.extend([PAYLOAD; 2]);
            c.extend([
                LocalGet(0),
                call!(
                    "javax/swing/event/TreeModelEvent",
                    "getTreePath",
                    "()Ljavax/swing/tree/TreePath;"
                ),
                LocalTee(2),
                RefIsNull,
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                I32And,
                If(E),
                LocalGet(1),
                call!(
                    "javax/swing/tree/TreeModel",
                    "getRoot",
                    "()Ljava/lang/Object;"
                ),
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(E),
                l.new_object(id),
                LocalTee(2),
                LocalGet(3),
                ctor!(path, "(Ljava/lang/Object;)V", id),
                End,
                End,
                LocalGet(2),
            ]);
        }
        "setLeadAnchorWithoutSelection" => {
            c.extend([
                LocalGet(2),
                I32Const(-1),
                I32Eq,
                If(E),
                LocalGet(1),
                LocalSet(2),
                End,
                LocalGet(1),
                I32Const(-1),
                I32Eq,
                If(E),
                LocalGet(0),
                I32Const(-1),
                call!(SEL, "setAnchorSelectionIndex", "(I)V"),
                LocalGet(0),
                I32Const(-1),
                call!(SEL, "setLeadSelectionIndex", "(I)V"),
                Else,
                LocalGet(0),
                LocalGet(1),
                call!(SEL, "isSelectedIndex", "(I)Z"),
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(1),
                call!(SEL, "addSelectionInterval", "(II)V"),
                Else,
                LocalGet(0),
                LocalGet(1),
                LocalGet(1),
                call!(SEL, "removeSelectionInterval", "(II)V"),
                End,
                LocalGet(0),
                LocalGet(2),
                call!(SEL, "setAnchorSelectionIndex", "(I)V"),
                End,
            ]);
        }
        "shouldIgnore" => c.extend([
            LocalGet(1),
            RefIsNull,
            If(E),
            I32Const(1),
            Return,
            End,
            LocalGet(1),
            call!(JC, "isEnabled", "()Z"),
            I32Eqz,
            If(E),
            I32Const(1),
            Return,
            End,
            LocalGet(0),
            stat!(SW, "isLeftMouseButton", "(Ljava/awt/event/MouseEvent;)Z"),
            I32Eqz,
            LocalGet(0),
            call!(MOUSE, "isConsumed", "()Z"),
            I32Or,
        ]),
        "adjustFocus" => c.extend([
            LocalGet(0),
            call!(JC, "hasFocus", "()Z"),
            I32Eqz,
            If(E),
            LocalGet(0),
            call!(JC, "isRequestFocusEnabled", "()Z"),
            If(E),
            LocalGet(0),
            call!(JC, "requestFocus", "()V"),
            End,
            End,
        ]),
        "setSkipClickCount" | "getAdjustedClickCount" => {
            let key = global(l, class, m, U, "SKIP_CLICK_COUNT", p::OBJ, false)?;
            if k.starts_with("set") {
                c.extend([
                    LocalGet(0),
                    test!(TEXT),
                    If(E),
                    LocalGet(0),
                    call!(TEXT, "getCaret", "()Ljavax/swing/text/Caret;"),
                    test!("javax/swing/text/DefaultCaret"),
                    If(E),
                    LocalGet(0),
                    key,
                    LocalGet(1),
                    stat!(INT, "valueOf", "(I)Ljava/lang/Integer;"),
                    call!(JC, "putClientProperty", PUT),
                    End,
                    End,
                ]);
            } else {
                locals.extend([I, PAYLOAD]);
                c.extend([
                    LocalGet(1),
                    call!(MOUSE, "getClickCount", "()I"),
                    LocalTee(2),
                    I32Const(1),
                    I32Eq,
                    If(E),
                    LocalGet(0),
                    key.clone(),
                    RefNull(NULL_REF),
                    call!(JC, "putClientProperty", PUT),
                    Else,
                    LocalGet(0),
                    key,
                    call!(JC, "getClientProperty", GET),
                    LocalTee(3),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    LocalGet(3),
                    call!(INT, "intValue", "()I"),
                    I32Sub,
                    Return,
                    End,
                    End,
                    LocalGet(2),
                ]);
            }
        }
        "tabbedPaneChangeFocusTo" => c.extend([
            LocalGet(0),
            RefIsNull,
            If(E),
            I32Const(0),
            Return,
            End,
            LocalGet(0),
            call!(A, "isFocusTraversable", "()Z"),
            If(E),
            LocalGet(0),
            stat!(U, "compositeRequestFocus", FOCUS),
            W::Drop,
            I32Const(1),
            Return,
            End,
            LocalGet(0),
            test!(JC),
            If(BlockType::Result(I)),
            LocalGet(0),
            call!(JC, "requestDefaultFocus", "()Z"),
            Else,
            I32Const(0),
            End,
        ]),
        "compositeRequestFocus" => {
            locals.extend([PAYLOAD; 2]);
            c.extend([LocalGet(0), test!(CONT), If(E)]);
            for direct in [true, false] {
                if direct {
                    c.extend([
                        LocalGet(0),
                        LocalTee(1),
                        call!(CONT, "isFocusCycleRoot", "()Z"),
                    ]);
                } else {
                    c.extend([
                        LocalGet(0),
                        call!(CONT, "getFocusCycleRootAncestor", "()Ljava/awt/Container;"),
                        LocalTee(1),
                        RefIsNull,
                        I32Eqz,
                    ]);
                }
                c.extend([
                    If(E),
                    LocalGet(1),
                    call!(
                        CONT,
                        "getFocusTraversalPolicy",
                        "()Ljava/awt/FocusTraversalPolicy;"
                    ),
                    LocalGet(1),
                ]);
                if direct {
                    c.push(call!(
                        POLICY,
                        "getDefaultComponent",
                        "(Ljava/awt/Container;)Ljava/awt/Component;"
                    ));
                } else {
                    c.extend([
                        LocalGet(0),
                        call!(
                            POLICY,
                            "getComponentAfter",
                            "(Ljava/awt/Container;Ljava/awt/Component;)Ljava/awt/Component;"
                        ),
                    ]);
                }
                c.extend([LocalTee(2), RefIsNull, I32Eqz, If(E)]);
                if !direct {
                    c.extend([
                        LocalGet(2),
                        LocalGet(0),
                        stat!(
                            SW,
                            "isDescendingFrom",
                            "(Ljava/awt/Component;Ljava/awt/Component;)Z"
                        ),
                        If(E),
                    ]);
                }
                c.extend([
                    LocalGet(2),
                    call!(A, "requestFocus", "()V"),
                    LocalGet(2),
                    Return,
                    End,
                    End,
                ]);
                if !direct {
                    c.push(End);
                }
            }
            c.extend([
                End,
                LocalGet(0),
                call!(A, "isFocusable", "()Z"),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                call!(A, "requestFocus", "()V"),
                LocalGet(0),
                Else,
                RefNull(NULL_REF),
                End,
            ]);
        }
        "loc2IndexFileList" => {
            locals.extend([I, PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(LIST, "locationToIndex", "(Ljava/awt/Point;)I"),
                LocalTee(2),
                I32Const(-1),
                I32Eq,
                If(E),
                I32Const(-1),
                Return,
                End,
                LocalGet(0),
                lit(l, "List.isFileList"),
                call!(JC, "getClientProperty", GET),
                LocalTee(3),
                test!(BOOL),
                If(E),
                LocalGet(3),
                call!(BOOL, "booleanValue", "()Z"),
                If(E),
                LocalGet(0),
                call!(LIST, "getCellRenderer", "()Ljavax/swing/ListCellRenderer;"),
                LocalGet(0),
                LocalGet(0),
                call!(LIST, "getModel", "()Ljavax/swing/ListModel;"),
                LocalGet(2),
                call!(
                    "javax/swing/ListModel",
                    "getElementAt",
                    "(I)Ljava/lang/Object;"
                ),
                LocalGet(2),
                I32Const(0),
                I32Const(0),
                call!(
                    "javax/swing/ListCellRenderer",
                    "getListCellRendererComponent",
                    "(Ljavax/swing/JList;Ljava/lang/Object;IZZ)Ljava/awt/Component;"
                ),
                LocalTee(3),
                call!(A, "getPreferredSize", "()Ljava/awt/Dimension;"),
                LocalSet(4),
                LocalGet(0),
                LocalGet(2),
                LocalGet(2),
                call!(LIST, "getCellBounds", "(II)Ljava/awt/Rectangle;"),
                LocalSet(5),
                LocalGet(3),
                call!(
                    A,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                I32Eqz,
                If(E),
            ]);
            let rt = l.classes.load(RECT)?;
            c.extend([LocalGet(5), cast(rt)]);
            read!(RECT, 5, "x");
            read!(RECT, 5, "width");
            read!(DIM, 4, "width");
            c.extend([
                I32Sub,
                I32Add,
                store(rt, slot(l, class, m, RECT, "x", "I")?),
                End,
                LocalGet(5),
                cast(rt),
            ]);
            read!(DIM, 4, "width");
            c.extend([
                store(rt, slot(l, class, m, RECT, "width", "I")?),
                LocalGet(5),
                LocalGet(1),
                call!(RECT, "contains", "(Ljava/awt/Point;)Z"),
                I32Eqz,
                If(E),
                I32Const(-1),
                Return,
                End,
                End,
                End,
                LocalGet(2),
            ]);
        }
        "pointOutsidePrefSize" => {
            locals.extend([PAYLOAD; 2]);
            c.extend([
                LocalGet(0),
                LocalGet(2),
                call!(TABLE, "convertColumnIndexToModel", "(I)I"),
                LocalGet(1),
                I32Const(-1),
                I32Eq,
                I32Or,
                If(E),
                I32Const(1),
                Return,
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(
                    TABLE,
                    "getCellRenderer",
                    "(II)Ljavax/swing/table/TableCellRenderer;"
                ),
                LocalGet(0),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(TABLE, "getValueAt", "(II)Ljava/lang/Object;"),
                I32Const(0),
                I32Const(0),
                LocalGet(1),
                LocalGet(2),
                call!(
                    "javax/swing/table/TableCellRenderer",
                    "getTableCellRendererComponent",
                    "(Ljavax/swing/JTable;Ljava/lang/Object;ZZII)Ljava/awt/Component;"
                ),
                call!(A, "getPreferredSize", "()Ljava/awt/Dimension;"),
                LocalSet(4),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                I32Const(0),
                call!(TABLE, "getCellRect", "(IIZ)Ljava/awt/Rectangle;"),
                LocalSet(5),
            ]);
            for (axis, len) in [("x", "width"), ("y", "height")] {
                read!("java/awt/Point", 3, axis);
                read!(RECT, 5, axis);
                read!(DIM, 4, len);
                c.extend([I32Add, I32GtS]);
            }
            c.push(I32Or);
        }
        _ => bail!("unknown widget helper {k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
