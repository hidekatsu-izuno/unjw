//! Insert the current directory's ancestor chain immediately after its
//! matching root, then derive indentation from parents already in the list.
use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let mut c = vec![];
    nonnull(0, l, &mut c);
    // 1 directory, 2 chooser, 3 view, 4 dirs, 5 roots/depths, 6 ancestor list,
    // 7 file/property, 8 parent, 9 shell, 10 i, 11 j, 12 insertion index.
    let mut locals = vec![PAYLOAD; 7];
    locals.extend([INT; 4]);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! parent {
        () => {
            c.extend([
                LocalGet(9),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(7),
                call!(FILE, "getParentFile", GET_FILE),
                Else,
                LocalGet(3),
                LocalGet(7),
                call!(SYSTEM, "getParentDirectory", FILE_MAP),
                End,
            ])
        };
    }
    macro_rules! inc {
        ($i:expr,$v:expr) => {
            c.extend([LocalGet($i), I32Const($v), I32Add, LocalSet($i)])
        };
    }
    let arr = l.classes.load(FILES)?;
    let ints = l.classes.load("[I")?;
    c.extend([LocalGet(1), RefIsNull, If(E), Return, End]);
    get!(
        "this$0",
        if n == themed::DIRECTORY {
            themed::OWNER
        } else {
            spec::OWNER
        }
    );
    c.extend([
        call!(BASIC, "getFileChooser", "()Ljavax/swing/JFileChooser;"),
        LocalTee(2),
        call!(CHOOSER, "getFileSystemView", GET_FS),
        LocalSet(3),
        LocalGet(2),
        Call(
            l.string_literal(
                &"FileChooser.useShellFolder"
                    .encode_utf16()
                    .collect::<Vec<_>>(),
            )
            .1,
        ),
        call!(
            COMPONENT,
            "getClientProperty",
            "(Ljava/lang/Object;)Ljava/lang/Object;"
        ),
        LocalTee(7),
        RefIsNull,
        If(BlockType::Result(INT)),
        LocalGet(3),
        Call(l.call(class, &method(SYSTEM, "getFileSystemView", GET_FS), false)?),
        call!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
        Else,
        LocalGet(7),
        call!("java/lang/Boolean", "booleanValue", "()Z"),
        End,
        LocalSet(9),
    ]);
    get!("directories", LIST);
    c.extend([
        LocalTee(4),
        call!(VECTOR, "clear", "()V"),
        LocalGet(9),
        If(BlockType::Result(PAYLOAD)),
        LocalGet(3),
        call!(SYSTEM, "getChooserComboBoxFiles", "()[Ljava/io/File;"),
        Else,
        LocalGet(3),
        call!(SYSTEM, "getRoots", "()[Ljava/io/File;"),
        End,
        LocalSet(5),
        Block(E),
        Loop(E),
        LocalGet(10),
        LocalGet(5),
        cast(arr),
        ArrayLen,
        I32GeS,
        BrIf(1),
        LocalGet(4),
        LocalGet(5),
        cast(arr),
        LocalGet(10),
        ArrayGet(arr),
        call!(VECTOR, "addElement", spec::SET),
    ]);
    inc!(10, 1);
    let id = l.allocate(class, VECTOR)?;
    let ctor = l
        .construct(class, &method(VECTOR, "<init>", "()V"), id, id)?
        .context("directory ancestors")?;
    c.extend([
        Br(0),
        End,
        End,
        l.new_object(id),
        LocalTee(6),
        Call(ctor),
        LocalGet(1),
        call!(FILE, "getCanonicalFile", GET_FILE),
        LocalTee(1),
        LocalSet(7),
        Block(E),
        Loop(E),
        LocalGet(7),
        RefIsNull,
        BrIf(1),
        LocalGet(6),
        LocalGet(7),
        call!(VECTOR, "contains", "(Ljava/lang/Object;)Z"),
        BrIf(1),
        LocalGet(4),
        LocalGet(7),
        call!(VECTOR, "indexOf", "(Ljava/lang/Object;)I"),
        LocalTee(12),
        I32Const(0),
        I32GeS,
        If(E),
        LocalGet(6),
        call!(VECTOR, "size", "()I"),
        LocalSet(10),
        Block(E),
        Loop(E),
        LocalGet(10),
        I32Eqz,
        BrIf(1),
    ]);
    inc!(10, -1);
    inc!(12, 1);
    c.extend([
        LocalGet(4),
        LocalGet(6),
        LocalGet(10),
        call!(VECTOR, "get", spec::AT),
        LocalGet(12),
        call!(VECTOR, "insertElementAt", "(Ljava/lang/Object;I)V"),
        Br(0),
        End,
        End,
        Br(2),
        End,
        LocalGet(6),
        LocalGet(7),
        call!(VECTOR, "addElement", spec::SET),
    ]);
    parent!();
    c.extend([LocalSet(7), Br(0), End, End]);
    c.extend([
        LocalGet(4),
        call!(VECTOR, "size", "()I"),
        l.new_array(ints),
        LocalSet(5),
        I32Const(0),
        LocalSet(10),
        Block(E),
        Loop(E),
        LocalGet(10),
        LocalGet(5),
        cast(ints),
        ArrayLen,
        I32GeS,
        BrIf(1),
        LocalGet(4),
        LocalGet(10),
        call!(VECTOR, "get", spec::AT),
        LocalSet(7),
    ]);
    parent!();
    c.extend([
        LocalSet(8),
        LocalGet(10),
        LocalSet(11),
        Block(E),
        Loop(E),
        LocalGet(8),
        RefIsNull,
        BrIf(1),
        LocalGet(11),
        I32Eqz,
        BrIf(1),
    ]);
    inc!(11, -1);
    c.extend([
        LocalGet(8),
        LocalGet(4),
        LocalGet(11),
        call!(VECTOR, "get", spec::AT),
        call!(FILE, "equals", "(Ljava/lang/Object;)Z"),
        I32Eqz,
        BrIf(0),
        LocalGet(5),
        cast(ints),
        LocalGet(10),
        LocalGet(5),
        cast(ints),
        LocalGet(11),
        ArrayGet(ints),
        I32Const(1),
        I32Add,
        ArraySet(ints),
        Br(1),
        End,
        End,
    ]);
    inc!(10, 1);
    c.extend([
        Br(0),
        End,
        End,
        LocalGet(0),
        cast(class),
        LocalGet(5),
        store(class, slot(l, class, m, n, "depths", "[I")?),
        LocalGet(0),
        LocalGet(1),
        call!(n, "setSelectedItem", spec::SET),
        End,
    ]);
    Ok(Body::new(locals, c))
}
