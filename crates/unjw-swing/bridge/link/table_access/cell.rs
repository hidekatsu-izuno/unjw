//! Each accessible cell is a proxy. Its view coordinates belong to the
//! table, while its accessible metadata belongs to the current renderer.
use super::*;
pub(super) fn header_renderer<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
    header: u32,
    col: u32,
    tmp: u32,
) -> Result<()> {
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, COLUMN_MODEL | RENDERER),
                )?
                .0,
            )
        };
    }
    c.extend([
        LocalGet(col),
        LocalGet(header),
        call!(h::HEADER, "getColumnModel", COLS),
        LocalTee(tmp),
        call!(COLUMN_MODEL, "getColumnCount", "()I"),
        I32GeU,
        If(E),
        RefNull(NULL_REF),
        Return,
        End,
        LocalGet(tmp),
        LocalGet(col),
        call!(COLUMN_MODEL, "getColumn", COL_GET),
        LocalTee(tmp),
        call!(COLUMN, "getHeaderRenderer", h::GET_RENDERER),
        RefIsNull,
        If(BlockType::Result(PAYLOAD)),
        LocalGet(header),
        call!(h::HEADER, "getDefaultRenderer", h::GET_RENDERER),
        RefIsNull,
        If(E),
        RefNull(NULL_REF),
        Return,
        End,
        LocalGet(header),
        call!(h::HEADER, "getDefaultRenderer", h::GET_RENDERER),
        Else,
        LocalGet(tmp),
        call!(COLUMN, "getHeaderRenderer", h::GET_RENDERER),
        End,
        LocalGet(header),
        call!(h::HEADER, "getTable", h::GET_TABLE),
        LocalGet(tmp),
        call!(COLUMN, "getHeaderValue", OBJ),
        I32Const(0),
        I32Const(0),
        I32Const(-1),
        LocalGet(col),
        call!(RENDERER, "getTableCellRendererComponent", RENDER),
    ]);
    Ok(())
}
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let entry = n == a::ENTRY;
    let header = n != a::CELL;
    let owner = l.signature(d)?.params.len() as u32 + 1;
    let tmp = owner + 1;
    let row = owner + 2;
    let col = owner + 3;
    let table = owner + 4;
    let other = owner + 5;
    let locals = vec![PAYLOAD, PAYLOAD, INT, INT, PAYLOAD, PAYLOAD];
    methods!(l, class, m, c, n);
    macro_rules! current {
        () => {
            c.extend([
                LocalGet(0),
                own!("getCurrentAccessibleContext", ax::CONTEXT_GET),
            ])
        };
    }
    macro_rules! state {
        ($key:expr,$action:expr) => {{
            c.push(LocalGet(tmp));
            constant(l, class, m, &mut c, STATE, $key)?;
            c.extend([
                call!(STATES, $action, "(Ljavax/accessibility/AccessibleState;)Z"),
                Drop,
            ]);
        }};
    }
    if k != "<init>" {
        get!("table", h::TABLE_TYPE);
        c.push(LocalSet(table));
        if header {
            get!("header", h::HEADER_TYPE);
            c.push(LocalSet(owner));
        } else {
            c.extend([LocalGet(table), LocalSet(owner)]);
        }
        get!("row", "I");
        c.push(LocalSet(row));
        get!("column", "I");
        c.push(LocalSet(col));
    }
    match k {
        "<init>" => {
            let base = l.classes.load(a::CTX)?;
            if let Some(init) = l.construct(class, &method(a::CTX, k, "()V"), base, class)? {
                c.extend([LocalGet(0), Call(init)]);
            }
            if entry {
                set!("column", "I", LocalGet(2));
                set!("index", "I", LocalGet(2));
                set!("header", h::HEADER_TYPE, LocalGet(3));
                set!("table", h::TABLE_TYPE, LocalGet(4));
            } else if header {
                set!("row", "I", LocalGet(2));
                set!("column", "I", LocalGet(3));
                set!("index", "I", LocalGet(3));
                set!("header", h::HEADER_TYPE, LocalGet(4));
                set!("renderer", "Ljava/awt/Component;", LocalGet(5));
                c.extend([
                    LocalGet(4),
                    call!(h::HEADER, "getTable", h::GET_TABLE),
                    LocalSet(tmp),
                ]);
                set!("table", h::TABLE_TYPE, LocalGet(tmp));
            } else {
                set!("table", h::TABLE_TYPE, LocalGet(2));
                set!("row", "I", LocalGet(3));
                set!("column", "I", LocalGet(4));
                set!("index", "I", LocalGet(5));
            }
            c.extend([
                LocalGet(0),
                LocalGet(if entry {
                    3
                } else if header {
                    4
                } else {
                    2
                }),
                call!(
                    a::CTX,
                    "setAccessibleParent",
                    "(Ljavax/accessibility/Accessible;)V"
                ),
            ]);
        }
        "getAccessibleContext" | "getAccessibleComponent" => c.push(LocalGet(0)),
        "getAccessibleParent" => c.push(LocalGet(owner)),
        "getAccessibleIndexInParent" => get!("index", "I"),
        "getCurrentComponent" | "getCurrentAccessibleContext" => {
            if n == a::BAR_CELL {
                get!("renderer", "Ljava/awt/Component;");
            } else if entry {
                header_renderer(l, class, &mut c, owner, col, tmp)?;
            } else {
                c.extend([
                    LocalGet(table),
                    LocalGet(row),
                    LocalGet(col),
                    call!(TABLE, "getCellRenderer", RENDERER_AT),
                    LocalGet(table),
                ]);
                if k == "getCurrentComponent" {
                    c.push(RefNull(NULL_REF));
                } else {
                    c.extend([
                        LocalGet(table),
                        LocalGet(row),
                        LocalGet(col),
                        call!(TABLE, "getValueAt", "(II)Ljava/lang/Object;"),
                    ]);
                }
                c.extend([
                    I32Const(0),
                    I32Const(0),
                    LocalGet(row),
                    LocalGet(col),
                    call!(RENDERER, "getTableCellRendererComponent", RENDER),
                ]);
            }
            if k == "getCurrentAccessibleContext" {
                c.push(LocalTee(tmp));
                let ty = l.classes.load(a::ACCESSIBLE)?;
                l.type_test(ty, &mut c);
                c.extend([
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(tmp),
                    call!(a::ACCESSIBLE, "getAccessibleContext", ax::CONTEXT_GET),
                    Else,
                    RefNull(NULL_REF),
                    End,
                ]);
            }
        }
        "getBounds" | "getLocation" | "getLocationOnScreen" | "getSize" => {
            c.push(LocalGet(owner));
            if header {
                c.extend([
                    LocalGet(col),
                    call!(h::HEADER, "getHeaderRect", "(I)Ljava/awt/Rectangle;"),
                ]);
            } else {
                c.extend([
                    LocalGet(row),
                    LocalGet(col),
                    I32Const(0),
                    call!(TABLE, "getCellRect", "(IIZ)Ljava/awt/Rectangle;"),
                ]);
            }
            if k == "getSize" {
                c.push(call!(RECT, k, d));
            }
            if k.starts_with("getLocation") {
                c.push(call!(RECT, "getLocation", d));
                if k == "getLocationOnScreen" {
                    let point = l.classes.load("java/awt/Point")?;
                    c.extend([
                        LocalSet(tmp),
                        LocalGet(owner),
                        call!(AWT, k, d),
                        LocalTee(other),
                        RefIsNull,
                        If(E),
                        RefNull(NULL_REF),
                        Return,
                        End,
                        LocalGet(tmp),
                    ]);
                    for axis in ["x", "y"] {
                        field(
                            point,
                            read_slot(l, class, m, "java/awt/Point", axis, "I")?,
                            other,
                            &mut c,
                        );
                    }
                    c.extend([call!("java/awt/Point", "translate", "(II)V"), LocalGet(tmp)]);
                }
            }
        }
        "setLocation" => {}
        "getAccessibleStateSet" => {
            current!();
            c.extend([LocalTee(other), RefIsNull, If(E)]);
            let init = alloc!(STATES, "()V", tmp);
            c.extend([
                init,
                Else,
                LocalGet(other),
                call!(a::CTX, k, d),
                LocalSet(tmp),
                End,
            ]);
            if entry {
                c.extend([LocalGet(0), own!("isShowing", "()Z"), If(E)]);
                state!("SHOWING", "add");
                c.push(End);
            } else {
                c.extend([
                    LocalGet(table),
                    call!(COMPONENT, "getVisibleRect", "()Ljava/awt/Rectangle;"),
                    LocalGet(table),
                    LocalGet(row),
                    LocalGet(col),
                    I32Const(0),
                    call!(TABLE, "getCellRect", "(IIZ)Ljava/awt/Rectangle;"),
                    call!(RECT, "intersects", "(Ljava/awt/Rectangle;)Z"),
                    If(E),
                ]);
                state!("SHOWING", "add");
                c.push(Else);
                state!("SHOWING", "remove");
                c.push(End);
                c.extend([
                    LocalGet(table),
                    LocalGet(row),
                    LocalGet(col),
                    call!(TABLE, "isCellSelected", "(II)Z"),
                    If(E),
                ]);
                state!("SELECTED", "add");
                c.push(Else);
                state!("SELECTED", "remove");
                c.push(End);
                c.extend([
                    LocalGet(table),
                    call!(TABLE, "getSelectedRow", "()I"),
                    LocalGet(row),
                    I32Eq,
                    LocalGet(table),
                    call!(TABLE, "getSelectedColumn", "()I"),
                    LocalGet(col),
                    I32Eq,
                    I32And,
                    If(E),
                ]);
                state!("ACTIVE", "add");
                c.push(End);
                state!("TRANSIENT", "add");
            }
            c.push(LocalGet(tmp));
        }
        "getAccessibleName" => {
            current!();
            c.extend([
                LocalTee(tmp),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(tmp),
                call!(a::CTX, k, d),
                LocalTee(tmp),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(tmp),
                call!("java/lang/String", "length", "()I"),
                If(E),
                LocalGet(tmp),
                Return,
                End,
                End,
                End,
                LocalGet(0),
                Call(l.special_call(class, &method(a::CTX, k, d), false)?.0),
                LocalTee(tmp),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(tmp),
                Return,
                End,
                LocalGet(owner),
                lit!("AccessibleName"),
                call!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
            ]);
            if entry {
                c.extend([
                    LocalTee(tmp),
                    RefIsNull,
                    If(E),
                    LocalGet(table),
                    LocalGet(col),
                    call!(TABLE, "getColumnName", "(I)Ljava/lang/String;"),
                    Return,
                    End,
                    LocalGet(tmp),
                ]);
            }
        }
        _ if jlist::DELEGATED.contains(&(k, d)) || k == "getAccessibleAction" => {
            current!();
            c.extend([LocalTee(tmp), RefIsNull, I32Eqz, If(E), LocalGet(tmp)]);
            c.extend((1..owner).map(LocalGet));
            c.push(call!(a::CTX, k, d));
            if k == "getAccessibleChild" {
                c.extend([
                    LocalGet(tmp),
                    LocalGet(0),
                    call!(
                        a::CTX,
                        "setAccessibleParent",
                        "(Ljavax/accessibility/Accessible;)V"
                    ),
                ]);
            }
            c.extend([Return, End]);
            match k {
                "getAccessibleRole" => constant(
                    l,
                    class,
                    m,
                    &mut c,
                    ROLE,
                    if entry { "COLUMN_HEADER" } else { "UNKNOWN" },
                )?,
                "setAccessibleName" | "getAccessibleDescription" | "setAccessibleDescription" => {
                    c.extend((0..owner).map(LocalGet));
                    c.push(Call(l.special_call(class, &method(a::CTX, k, d), false)?.0));
                }
                _ if d.ends_with('I') => c.push(I32Const(0)),
                _ if d.ends_with('V') => {}
                _ => c.push(RefNull(NULL_REF)),
            }
        }
        _ => {
            current!();
            c.push(LocalTee(tmp));
            let ty = l.classes.load(AC)?;
            l.type_test(ty, &mut c);
            c.extend([If(E), LocalGet(tmp)]);
            c.extend((1..owner).map(LocalGet));
            c.extend([call!(AC, k, d), Return, End]);
            if k == "getAccessibleAt" {
                c.push(RefNull(NULL_REF));
            } else {
                c.extend([
                    LocalGet(0),
                    own!("getCurrentComponent", a::GET_AWT),
                    LocalTee(tmp),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(tmp),
                ]);
                c.extend((1..owner).map(LocalGet));
                c.extend([call!(AWT, k, d), Return, End]);
                if d.ends_with('Z') {
                    c.push(I32Const(0));
                } else if !d.ends_with('V') {
                    c.push(RefNull(NULL_REF));
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
