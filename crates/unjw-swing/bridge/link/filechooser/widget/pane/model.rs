//! The details view reads guest files on demand. It observes changes on the
//! same BasicDirectoryModel as the list view and delegates renames to it.
use super::*;
use unjw_swing::api::table::TABLE_BASE;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! owner {
        () => {
            field(
                class,
                read_slot(l, class, m, n, "this$0", p::OWNER)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! chooser {
        () => {{
            owner!();
            c.push(call!(p::PANE, "getFileChooser", p::GET_BOX));
        }};
    }
    macro_rules! model {
        () => {{
            owner!();
            c.push(call!(p::PANE, "getModel", dir::GET_MODEL));
        }};
    }
    match k {
        "<init>" => {
            let parent = match n {
                p::RENDERER => jlist::RENDERER,
                p::HANDLER => "java/awt/event/MouseAdapter",
                _ => TABLE_BASE,
            };
            let base = l.classes.load(parent)?;
            let ctor = l
                .construct(class, &method(parent, "<init>", "()V"), base, class)?
                .context("pane adapter")?;
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, n, "this$0", p::OWNER)?),
                LocalGet(0),
                Call(ctor),
            ]);
            if n == p::MODEL {
                model!();
                c.extend([
                    LocalGet(0),
                    call!(
                        dir::MODEL,
                        "addListDataListener",
                        "(Ljavax/swing/event/ListDataListener;)V"
                    ),
                ]);
            }
        }
        "getListCellRendererComponent" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend((0..=5).map(LocalGet));
            c.extend([
                Call(
                    l.special_call(class, &method(jlist::RENDERER, k, d), false)?
                        .0,
                ),
                Drop,
            ]);
            chooser!();
            c.extend([
                LocalSet(6),
                LocalGet(0),
                LocalGet(6),
                LocalGet(2),
                call!(CHOOSER, "getName", FILE_TEXT),
                call!(LABEL, "setText", SET_TEXT),
                LocalGet(0),
                LocalGet(1),
                call!(jlist::WIDGET, "getFont", "()Ljava/awt/Font;"),
                call!(LABEL, "setFont", "(Ljava/awt/Font;)V"),
                LocalGet(6),
                LocalGet(2),
                call!(CHOOSER, "getIcon", FILE_ICON),
                LocalTee(7),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(7),
                call!(LABEL, "setIcon", "(Ljavax/swing/Icon;)V"),
                End,
                LocalGet(0),
                lit!("html.disable"),
                LocalGet(6),
                lit!("html.disable"),
                call!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                call!(
                    COMPONENT,
                    "putClientProperty",
                    "(Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
                LocalGet(0),
            ]);
        }
        "getRowCount" => {
            model!();
            c.push(call!(dir::MODEL, "getSize", "()I"));
        }
        "getColumnCount" => c.push(I32Const(3)),
        "getColumnName" => {
            for (i, name) in ["Name", "Size", "Modified"].into_iter().enumerate() {
                c.extend([
                    LocalGet(1),
                    I32Const(i as i32),
                    I32Eq,
                    If(EMPTY),
                    lit!(name),
                    Return,
                    End,
                ]);
            }
            c.push(lit!(""));
        }
        "getValueAt" => {
            locals.push(PAYLOAD);
            model!();
            c.extend([
                LocalGet(1),
                call!(dir::MODEL, "getElementAt", ELEMENT),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
                I32Eqz,
                If(EMPTY),
                LocalGet(3),
                Return,
                End,
                LocalGet(2),
                I32Const(1),
                I32Eq,
                If(OBJ),
                LocalGet(3),
                call!(FILE, "isDirectory", "()Z"),
                If(OBJ),
                RefNull(NULL_REF),
                Else,
                LocalGet(3),
                call!(FILE, "length", "()J"),
                Call(l.call(
                    class,
                    &method("java/lang/Long", "valueOf", "(J)Ljava/lang/Long;"),
                    false,
                )?),
                End,
                Else,
                LocalGet(3),
                call!(FILE, "lastModified", "()J"),
                Call(l.call(
                    class,
                    &method("java/lang/Long", "valueOf", "(J)Ljava/lang/Long;"),
                    false,
                )?),
                End,
            ]);
        }
        "isCellEditable" => {
            locals.push(PAYLOAD);
            owner!();
            c.push(LocalSet(3));
            let pane = l.classes.load(p::PANE)?;
            field(
                pane,
                read_slot(l, class, m, p::PANE, "readOnly", "Z")?,
                3,
                &mut c,
            );
            c.extend([LocalGet(2), I32Or, I32Eqz, If(I)]);
            owner!();
            chooser!();
            c.extend([
                call!(CHOOSER, "getCurrentDirectory", GET_FILE),
                call!(p::PANE, "canWrite", FILE_TEST),
                Else,
                I32Const(0),
                End,
            ]);
        }
        "setValueAt" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(1),
                RefIsNull,
                LocalGet(3),
                I32Or,
                If(EMPTY),
                Return,
                End,
            ]);
            model!();
            c.extend([
                LocalGet(2),
                call!(dir::MODEL, "getElementAt", ELEMENT),
                LocalSet(4),
            ]);
            chooser!();
            c.extend([
                call!(CHOOSER, "getFileSystemView", GET_FS),
                LocalGet(4),
                call!(FILE, "getParentFile", GET_FILE),
                LocalGet(1),
                call!("java/lang/Object", "toString", GET_TEXT),
                call!(STRING, "trim", GET_TEXT),
                call!(
                    SYSTEM,
                    "createFileObject",
                    "(Ljava/io/File;Ljava/lang/String;)Ljava/io/File;"
                ),
                LocalSet(5),
            ]);
            model!();
            c.extend([
                LocalGet(4),
                LocalGet(5),
                call!(dir::MODEL, "renameFile", dir::TWO_FILES),
                If(EMPTY),
            ]);
            chooser!();
            c.extend([
                LocalGet(5),
                call!(CHOOSER, "setSelectedFile", SET_FILE),
                End,
            ]);
        }
        "contentsChanged" | "intervalAdded" | "intervalRemoved" => c.extend([
            LocalGet(0),
            call!(TABLE_BASE, "fireTableDataChanged", "()V"),
        ]),
        "mouseClicked" => {
            locals.extend([PAYLOAD, INT]);
            c.extend([
                LocalGet(1),
                call!("java/awt/event/MouseEvent", "getClickCount", "()I"),
                I32Const(2),
                I32Ne,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                call!(views::TABLE, "getSelectedRow", "()I"),
                LocalTee(3),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                Return,
                End,
            ]);
            model!();
            c.extend([
                LocalGet(3),
                call!(dir::MODEL, "getElementAt", ELEMENT),
                LocalSet(2),
            ]);
            chooser!();
            c.extend([
                LocalGet(2),
                call!(CHOOSER, "isTraversable", FILE_TEST),
                If(EMPTY),
            ]);
            chooser!();
            c.extend([
                LocalGet(2),
                call!(CHOOSER, "setCurrentDirectory", SET_FILE),
                Else,
            ]);
            chooser!();
            c.extend([LocalGet(2), call!(CHOOSER, "setSelectedFile", SET_FILE)]);
            chooser!();
            c.extend([call!(CHOOSER, "approveSelection", "()V"), End]);
        }
        _ => bail!("unknown pane model {k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
