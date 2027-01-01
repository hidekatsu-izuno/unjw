//! Keep guest references for descriptions and defensive copies of String[].
//! File type checks go through the application's virtual java.io.File methods.
use super::*;
mod widget;
use unjw_swing::api::filechooser::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    if unjw_swing::api::filechooser::widget::binding(&m.class) {
        return widget::bind(l, class, m);
    }
    if matches!(m.class.as_str(), ROOT | SYSTEM | UNIX) {
        return system(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    let key = m.name.as_str();
    nonnull(0, l, &mut c);
    if m.class != EXTENSIONS {
        if key != "<init>" {
            c.push(RefNull(NULL_REF));
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    let desc = slot(l, class, m, EXTENSIONS, "description", "Ljava/lang/String;")?;
    let extensions = slot(l, class, m, EXTENSIONS, "extensions", EXT_ARRAY)?;
    let array = l.classes.load(EXT_ARRAY)?;
    let chars = l.classes.load("[C")?;
    let string = "java/lang/String";
    let chars_fn = l
        .virtual_call(class, &method(string, "toCharArray", "()[C"), false)?
        .0;
    macro_rules! copy {
        ($source:expr,$target:expr) => {
            c.extend([
                LocalGet($source),
                cast(array),
                ArrayLen,
                l.new_array(array),
                LocalTee($target),
                cast(array),
                I32Const(0),
                LocalGet($source),
                cast(array),
                I32Const(0),
                LocalGet($source),
                cast(array),
                ArrayLen,
                W::ArrayCopy {
                    array_type_index_dst: array,
                    array_type_index_src: array,
                },
                LocalGet($target),
            ])
        };
    }
    match key {
        "<init>" => {
            locals.extend([PAYLOAD, ValType::I32]);
            c.extend([
                I32Const(0),
                I32Const(0),
                l.new_array(chars),
                cast(chars),
                RefNull(NULL_REF),
                LocalGet(2),
                RefFunc(chars_fn),
                Call(l.import(Import::SwingExtensionFilter)),
                Drop,
                LocalSet(4),
            ]);
            for (code, msg) in [
                (1, "Extensions must be non-null and not empty"),
                (2, "Each extension must be non-null and not empty"),
            ] {
                c.extend([LocalGet(4), I32Const(code), I32Eq, If(BlockType::Empty)]);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    Call(l.string_literal(&msg.encode_utf16().collect::<Vec<_>>()).1),
                    &mut c,
                );
                c.push(End);
            }
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, desc),
                LocalGet(0),
                cast(class),
            ]);
            copy!(2, 3);
            c.push(store(class, extensions));
        }
        "getDescription" => field(class, desc, 0, &mut c),
        "getExtensions" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            field(class, extensions, 0, &mut c);
            c.push(LocalSet(1));
            copy!(1, 2);
        }
        "accept" => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(BlockType::Empty),
                I32Const(0),
                Return,
                End,
                LocalGet(1),
                Call(
                    l.virtual_call(class, &method("java/io/File", "isDirectory", "()Z"), false)?
                        .0,
                ),
                If(BlockType::Empty),
                I32Const(1),
                Return,
                End,
                I32Const(1),
                LocalGet(1),
                Call(
                    l.virtual_call(
                        class,
                        &method("java/io/File", "getName", "()Ljava/lang/String;"),
                        false,
                    )?
                    .0,
                ),
                Call(chars_fn),
                cast(chars),
                RefNull(NULL_REF),
            ]);
            field(class, extensions, 0, &mut c);
            c.extend([
                RefFunc(chars_fn),
                Call(l.import(Import::SwingExtensionFilter)),
                Drop,
            ]);
        }
        "toString" => {
            locals.push(PAYLOAD);
            c.extend([
                I32Const(2),
                LocalGet(0),
                Call(
                    l.special_call(
                        class,
                        &method("java/lang/Object", "toString", "()Ljava/lang/String;"),
                        false,
                    )?
                    .0,
                ),
                Call(chars_fn),
                cast(chars),
            ]);
            field(class, desc, 0, &mut c);
            field(class, extensions, 0, &mut c);
            c.extend([
                RefFunc(chars_fn),
                Call(l.import(Import::SwingExtensionFilter)),
                Call(l.call(
                    class,
                    &method(string, "valueOf", "([C)Ljava/lang/String;"),
                    false,
                )?),
                LocalSet(1),
                Drop,
                LocalGet(1),
            ]);
        }
        _ => bail!("unknown file filter operation {key}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

// A guest without a configured home uses its own working directory.
fn home_path<R: Read + Seek>(l: &mut Linker<R>, class: u32, c: &mut Vec<W<'static>>) -> Result<()> {
    let property = l.call(
        class,
        &method(
            "java/lang/System",
            "getProperty",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
        ),
        false,
    )?;
    for s in ["user.home", "user.dir", "."] {
        c.push(Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1));
    }
    c.extend([Call(property), Call(property)]);
    Ok(())
}

fn system<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    const S: &str = "java/lang/String";
    const PATH: &str = "java/nio/file/Path";
    const EMPTY: BlockType = BlockType::Empty;
    const TEXT: &str = "()Ljava/lang/String;";
    const GET_FILE: &str = "()Ljava/io/File;";
    let mut c = vec![];
    let mut locals = vec![];
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    let unix = m.class == UNIX;
    macro_rules! f {
        ($owner:expr,$name:expr,$d:expr) => {
            l.virtual_call(class, &method($owner, $name, $d), $owner == PATH)?
                .0
        };
    }
    macro_rules! call {
        ($owner:expr,$name:expr,$d:expr) => {
            Call(f!($owner, $name, $d))
        };
    }
    macro_rules! literal {
        ($msg:expr) => {
            Call(l.string_literal(&$msg.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! static_fn {
        ($owner:expr,$name:expr,$d:expr) => {
            l.call(class, &method($owner, $name, $d), false)?
        };
    }
    macro_rules! null_return {
        ($arg:expr,$val:expr) => {
            c.extend([LocalGet($arg), RefIsNull, If(EMPTY), $val, Return, End])
        };
    }
    macro_rules! init {
        ($ty:expr,$d:expr) => {{
            let id = l.allocate(class, $ty)?;
            let init = l
                .construct(class, &method($ty, "<init>", $d), id, id)?
                .context("file system view constructor")?;
            (l.new_object(id), Call(init))
        }};
    }
    if key != "getFileSystemView" {
        nonnull(0, l, &mut c);
    }
    let arr = l.classes.load(FILES)?;
    match key {
        "getFileSystemView" => {
            let cache = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: SYSTEM.into(),
                        name: "unixFileSystemView".into(),
                        descriptor: FS_TYPE.into(),
                    },
                    true,
                    true,
                )?
                .index;
            let (view, ctor) = init!(UNIX, "()V");
            locals.push(PAYLOAD);
            c.extend([
                GlobalGet(cache),
                RefIsNull,
                If(EMPTY),
                view,
                LocalTee(0),
                ctor,
                LocalGet(0),
                GlobalSet(cache),
                End,
                GlobalGet(cache),
            ]);
        }
        "<init>" if m.class == ROOT => {
            let parent = l.classes.load(FILE)?;
            let copy = desc == "(Ljava/io/File;)V";
            let ctor = l
                .construct(
                    class,
                    &method(
                        FILE,
                        "<init>",
                        if copy {
                            "(Ljava/io/File;Ljava/lang/String;)V"
                        } else {
                            desc
                        },
                    ),
                    parent,
                    class,
                )?
                .context("file root")?;
            c.extend([LocalGet(0), LocalGet(1)]);
            if copy {
                c.push(literal!(""));
            }
            c.push(Call(ctor));
        }
        "<init>" => {}
        "getName" => c.extend([LocalGet(0), call!(FILE, "getPath", TEXT)]),
        "isFileSystem" | "isDirectory" => c.push(I32Const(1)),
        "isDrive" if unix => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(SYSTEM, "isFloppyDrive", FILE_TEST),
        ]),
        "isComputerNode" if unix => {
            null_return!(1, I32Const(0));
            c.extend([
                literal!("/net"),
                LocalGet(1),
                call!(FILE, "getParent", TEXT),
                call!(S, "equals", "(Ljava/lang/Object;)Z"),
            ]);
        }
        "isDrive" | "isComputerNode" | "isFloppyDrive" => c.push(I32Const(0)),
        "isFileSystemRoot" => {
            null_return!(1, I32Const(0));
            if unix {
                c.extend([
                    LocalGet(1),
                    call!(FILE, "getAbsolutePath", TEXT),
                    literal!("/"),
                    call!(S, "equals", "(Ljava/lang/Object;)Z"),
                ]);
            } else {
                c.extend([
                    LocalGet(1),
                    call!(FILE, "isAbsolute", "()Z"),
                    If(BlockType::Result(ValType::I32)),
                    LocalGet(1),
                    call!(FILE, "getParentFile", GET_FILE),
                    RefIsNull,
                    Else,
                    I32Const(0),
                    End,
                ]);
            }
        }
        "isRoot" => {
            null_return!(1, I32Const(0));
            locals.extend([PAYLOAD, ValType::I32]);
            c.extend([
                LocalGet(1),
                call!(FILE, "isAbsolute", "()Z"),
                If(EMPTY),
                LocalGet(0),
                call!(SYSTEM, "getRoots", GET_FILES),
                LocalSet(2),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(3),
                LocalGet(2),
                cast(arr),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(2),
                cast(arr),
                LocalGet(3),
                ArrayGet(arr),
                LocalGet(1),
                call!(FILE, "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
                I32Const(1),
                Return,
                End,
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
                End,
                I32Const(0),
            ]);
        }
        "isHiddenFile" => c.extend([LocalGet(1), call!(FILE, "isHidden", "()Z")]),
        "isTraversable" => c.extend([
            LocalGet(1),
            call!(FILE, "isDirectory", "()Z"),
            Call(static_fn!(
                "java/lang/Boolean",
                "valueOf",
                "(Z)Ljava/lang/Boolean;"
            )),
        ]),
        "isParent" => {
            null_return!(1, I32Const(0));
            null_return!(2, I32Const(0));
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(FILE, "getParentFile", GET_FILE),
                call!(FILE, "equals", "(Ljava/lang/Object;)Z"),
            ]);
        }
        "getSystemDisplayName" => {
            null_return!(1, RefNull(NULL_REF));
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(FILE, "getName", TEXT),
                LocalTee(2),
                call!(S, "isEmpty", "()Z"),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(1),
                call!(FILE, "getPath", TEXT),
                Else,
                LocalGet(2),
                End,
            ]);
        }
        "getSystemIcon" if desc == "(Ljava/io/File;)Ljavax/swing/Icon;" => {
            null_return!(1, RefNull(NULL_REF));
            c.extend([
                LocalGet(1),
                call!(FILE, "exists", "()Z"),
                I32Eqz,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(1),
                call!(FILE, "isDirectory", "()Z"),
                If(BlockType::Result(PAYLOAD)),
                literal!("FileView.directoryIcon"),
                Else,
                literal!("FileView.fileIcon"),
                End,
                Call(static_fn!(
                    unjw_swing::api::laf::MANAGER,
                    "getIcon",
                    "(Ljava/lang/Object;)Ljavax/swing/Icon;"
                )),
            ]);
        }
        "getSystemIcon" => {
            let buffered = "java/awt/image/BufferedImage";
            let icon = "javax/swing/Icon";
            let (image, make) = init!(buffered, "(III)V");
            let (wrapper, wrap) = init!("javax/swing/ImageIcon", "(Ljava/awt/Image;)V");
            let width = l
                .virtual_call(class, &method(icon, "getIconWidth", "()I"), true)?
                .0;
            let height = l
                .virtual_call(class, &method(icon, "getIconHeight", "()I"), true)?
                .0;
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(2),
                I32Const(1),
                I32LtS,
                LocalGet(3),
                I32Const(1),
                I32LtS,
                I32Or,
                If(EMPTY),
            ]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                literal!("Icon size can not be below 1"),
                &mut c,
            );
            c.extend([End, LocalGet(1), RefIsNull, If(EMPTY)]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                literal!("The file reference should not be null"),
                &mut c,
            );
            c.extend([
                End,
                LocalGet(0),
                LocalGet(1),
                call!(
                    SYSTEM,
                    "getSystemIcon",
                    "(Ljava/io/File;)Ljavax/swing/Icon;"
                ),
                LocalSet(4),
            ]);
            null_return!(4, RefNull(NULL_REF));
            c.extend([
                LocalGet(4),
                Call(width),
                LocalGet(2),
                I32Eq,
                If(EMPTY),
                LocalGet(4),
                Call(height),
                LocalGet(3),
                I32Eq,
                If(EMPTY),
                LocalGet(4),
                Return,
                End,
                End,
                image,
                LocalTee(5),
                LocalGet(2),
                LocalGet(3),
                I32Const(2),
                make,
                LocalGet(5),
                call!(buffered, "createGraphics", "()Ljava/awt/Graphics2D;"),
                LocalTee(6),
                LocalGet(2),
                F64ConvertI32S,
                LocalGet(4),
                Call(width),
                F64ConvertI32S,
                F64Div,
                LocalGet(3),
                F64ConvertI32S,
                LocalGet(4),
                Call(height),
                F64ConvertI32S,
                F64Div,
                call!("java/awt/Graphics2D", "scale", "(DD)V"),
                LocalGet(4),
                RefNull(NULL_REF),
                LocalGet(6),
                I32Const(0),
                I32Const(0),
                Call(
                    l.virtual_call(
                        class,
                        &method(
                            icon,
                            "paintIcon",
                            "(Ljava/awt/Component;Ljava/awt/Graphics;II)V",
                        ),
                        true,
                    )?
                    .0,
                ),
                LocalGet(6),
                call!("java/awt/Graphics", "dispose", "()V"),
                wrapper,
                LocalTee(4),
                LocalGet(5),
                wrap,
                LocalGet(4),
            ]);
        }
        "getSystemTypeDescription" => c.push(RefNull(NULL_REF)),
        "getChild" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            call!(SYSTEM, "createFileObject", MAKE_FILE),
        ]),
        "createFileObject" if desc == MAKE_FILE => {
            locals.push(PAYLOAD);
            let (file, ctor) = init!(FILE, "(Ljava/io/File;Ljava/lang/String;)V");
            c.extend([
                file,
                LocalTee(3),
                LocalGet(1),
                LocalGet(2),
                ctor,
                LocalGet(3),
            ]);
        }
        "createFileSystemRoot" => {
            let (file, ctor) = init!(ROOT, "(Ljava/io/File;)V");
            locals.push(PAYLOAD);
            c.extend([file, LocalTee(2), LocalGet(1), ctor, LocalGet(2)]);
        }
        "createFileObject" | "getParentDirectory" => {
            locals.push(PAYLOAD);
            if key == "createFileObject" {
                let (file, ctor) = init!(FILE, "(Ljava/lang/String;)V");
                c.extend([file, LocalTee(2), LocalGet(1), ctor]);
            } else {
                null_return!(1, RefNull(NULL_REF));
                c.extend([
                    LocalGet(1),
                    call!(FILE, "exists", "()Z"),
                    I32Eqz,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(1),
                    call!(FILE, "getParentFile", GET_FILE),
                    LocalSet(2),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(2),
                call!(SYSTEM, "isFileSystemRoot", FILE_TEST),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                LocalGet(2),
                call!(SYSTEM, "createFileSystemRoot", FILE_MAP),
                Else,
                LocalGet(2),
                End,
            ]);
        }
        "getDefaultDirectory" => {
            c.extend([LocalGet(0), call!(SYSTEM, "getHomeDirectory", GET_FILE)])
        }
        "getHomeDirectory" => {
            c.push(LocalGet(0));
            home_path(l, class, &mut c)?;
            c.push(call!(SYSTEM, "createFileObject", FROM_PATH));
        }
        "getChooserComboBoxFiles" => c.extend([LocalGet(0), call!(SYSTEM, "getRoots", GET_FILES)]),
        "getChooserShortcutPanelFiles" => {
            locals.push(PAYLOAD);
            c.extend([
                I32Const(1),
                l.new_array(arr),
                LocalTee(1),
                cast(arr),
                I32Const(0),
                LocalGet(0),
                call!(SYSTEM, "getHomeDirectory", GET_FILE),
                ArraySet(arr),
                LocalGet(1),
            ]);
        }
        "getRoots" => {
            locals.extend([PAYLOAD, ValType::I32, PAYLOAD]);
            c.extend([
                Call(static_fn!(FILE, "listRoots", GET_FILES)),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                l.new_array(arr),
                Return,
                End,
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(2),
                LocalGet(1),
                cast(arr),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(0),
                LocalGet(1),
                cast(arr),
                LocalGet(2),
                ArrayGet(arr),
                LocalTee(3),
                call!(SYSTEM, "isFileSystemRoot", FILE_TEST),
                If(EMPTY),
                LocalGet(1),
                cast(arr),
                LocalGet(2),
                LocalGet(0),
                LocalGet(3),
                call!(SYSTEM, "createFileSystemRoot", FILE_MAP),
                ArraySet(arr),
                End,
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
                LocalGet(1),
            ]);
        }
        "getFiles" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(FILE, "listFiles", GET_FILES),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                I32Const(0),
                l.new_array(arr),
                Return,
                End,
                LocalGet(0),
                Call(static_fn!(
                    "java/lang/Thread",
                    "currentThread",
                    "()Ljava/lang/Thread;"
                )),
                LocalGet(3),
                cast(arr),
                LocalGet(2),
                RefFunc(f!("java/lang/Thread", "isInterrupted", "()Z")),
                RefFunc(f!(SYSTEM, "isHiddenFile", FILE_TEST)),
                Call(l.import(Import::SwingFileEntries)),
            ]);
        }
        "isLink" | "getLinkLocation" => {
            c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::NullPointerException),
                literal!("file is null"),
                &mut c,
            );
            c.push(End);
            if key == "isLink" {
                c.extend([
                    LocalGet(1),
                    call!(FILE, "toPath", "()Ljava/nio/file/Path;"),
                    Call(static_fn!(
                        "java/nio/file/Files",
                        "isSymbolicLink",
                        "(Ljava/nio/file/Path;)Z"
                    )),
                ]);
            } else {
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(SYSTEM, "isLink", FILE_TEST),
                    I32Eqz,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
                exceptions::open_catch(&mut c);
                c.extend([
                    LocalGet(1),
                    call!(FILE, "toPath", "()Ljava/nio/file/Path;"),
                    call!(PATH, "toAbsolutePath", "()Ljava/nio/file/Path;"),
                    LocalTee(2),
                    LocalGet(2),
                    Call(static_fn!(
                        "java/nio/file/Files",
                        "readSymbolicLink",
                        "(Ljava/nio/file/Path;)Ljava/nio/file/Path;"
                    )),
                    call!(
                        PATH,
                        "resolveSibling",
                        "(Ljava/nio/file/Path;)Ljava/nio/file/Path;"
                    ),
                    call!(PATH, "normalize", "()Ljava/nio/file/Path;"),
                    call!(PATH, "toFile", GET_FILE),
                    Return,
                ]);
                exceptions::close_catch(&mut c);
                c.extend([
                    LocalTee(2),
                    RefTestNonNull(HeapType::Concrete(l.exception(Builtin::IOException))),
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    Throw(exceptions::TAG),
                    End,
                    LocalGet(1),
                    call!(FILE, "getPath", "()Ljava/lang/String;"),
                    LocalSet(3),
                ]);
                c.extend(exceptions::new_throwable(
                    l.exception(Builtin::FileNotFoundException),
                    LocalGet(2),
                    LocalGet(3),
                    true,
                ));
                c.push(Throw(exceptions::TAG));
            }
        }
        "createNewFolder" => {
            locals.extend([PAYLOAD, ValType::I32]);
            c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IOException),
                literal!("Containing directory is null:"),
                &mut c,
            );
            let get = static_fn!(
                unjw_swing::api::laf::MANAGER,
                "getString",
                "(Ljava/lang/Object;)Ljava/lang/String;"
            );
            let chars = f!(S, "toCharArray", "()[C");
            c.extend([
                End,
                LocalGet(0),
                LocalGet(1),
                literal!("FileChooser.other.newFolder"),
                Call(get),
                literal!("FileChooser.other.newFolder.subsequent"),
                Call(get),
                Call(chars),
                cast(l.classes.load("[C")?),
                RefFunc(f!(SYSTEM, "createFileObject", MAKE_FILE)),
                RefFunc(f!(FILE, "exists", "()Z")),
                RefFunc(f!(FILE, "mkdirs", "()Z")),
                RefFunc(f!(FILE, "getAbsolutePath", TEXT)),
                RefFunc(chars),
                RefFunc(static_fn!(S, "valueOf", "([C)Ljava/lang/String;")),
                Call(l.import(Import::SwingCreateFolder)),
                LocalSet(3),
                LocalSet(2),
                LocalGet(3),
                If(EMPTY),
            ]);
            exceptions::throw_new_with_detail(
                l.exception(Builtin::IOException),
                [
                    LocalGet(3),
                    I32Const(1),
                    I32Eq,
                    If(BlockType::Result(PAYLOAD)),
                    literal!("Directory already exists:"),
                    Else,
                    literal!(""),
                    End,
                    LocalGet(2),
                    call!(FILE, "getAbsolutePath", TEXT),
                    call!(S, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                ],
                &mut c,
            );
            c.extend([End, LocalGet(2)]);
        }
        _ => bail!("unknown file system view operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
