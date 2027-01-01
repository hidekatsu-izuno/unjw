//! Map visible file-list rows back to guest File objects. A directory that
//! represents navigation is kept separate from the user-approved files.
use super::*;
use unjw_swing::api::{UTILITIES, jlist as jl, transfer};
const J: &str = jl::WIDGET;
const ME: &str = "java/awt/event/MouseEvent";
const AWT: &str = "java/awt/Component";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), $t == jl::MODEL_API)?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $ty)?),
            ])
        };
    }
    macro_rules! init{($ty:expr,$d:expr,$i:expr $(,$arg:expr)*)=>{{
 let id=l.allocate(class,$ty)?;let init=l.construct(class,&method($ty,"<init>",$d),id,id)?.context("file chooser listener")?;
 c.extend([l.new_object(id),LocalTee($i),$($arg,)*Call(init)]);
 }};}
    macro_rules! stop {
        () => {
            c.extend([If(E), Return, End])
        };
    }
    match k {
        "getModel" => get!("model", MODEL_TYPE),
        "createModel" => {
            locals.push(PAYLOAD);
            get!("model", MODEL_TYPE);
            c.extend([
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                call!(MODEL, "invalidateFileCache", "()V"),
                End,
            ]);
            init!(
                MODEL,
                CHOOSER_ARG,
                1,
                LocalGet(0),
                call!(BASIC, "getFileChooser", "()Ljavax/swing/JFileChooser;")
            );
            put!("model", MODEL_TYPE, LocalGet(1));
        }
        "createDoubleClickListener" => {
            locals.push(PAYLOAD);
            init!(spec::DOUBLE, spec::CLICK_INIT, 3, LocalGet(0), LocalGet(2));
            c.push(LocalGet(3));
        }
        "createListSelectionListener" => {
            locals.push(PAYLOAD);
            init!(spec::SELECT, UI_ARG, 2, LocalGet(0));
            c.push(LocalGet(2));
        }
        "<init>" => {
            if n == spec::DOUBLE {
                let adapter = "java/awt/event/MouseAdapter";
                let parent = l.classes.load(adapter)?;
                let init = l
                    .construct(class, &method(adapter, "<init>", "()V"), parent, class)?
                    .context("mouse adapter")?;
                c.extend([LocalGet(0), Call(init)]);
                put!("list", jl::LTYPE, LocalGet(2));
            }
            put!("this$0", spec::UI_TYPE, LocalGet(1));
        }
        "mouseEntered" | "mouseClicked" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, INT]);
            get!("list", jl::LTYPE);
            c.extend([LocalTee(2), RefIsNull]);
            stop!();
            get!("this$0", spec::UI_TYPE);
            c.extend([
                call!(BASIC, "getFileChooser", "()Ljavax/swing/JFileChooser;"),
                LocalSet(3),
            ]);
            if k == "mouseEntered" {
                c.extend([
                    LocalGet(3),
                    call!(COMPONENT, "getTransferHandler", transfer::GET),
                    LocalTee(4),
                    LocalGet(2),
                    call!(COMPONENT, "getTransferHandler", transfer::GET),
                    RefEq,
                    I32Eqz,
                    If(E),
                    LocalGet(2),
                    LocalGet(4),
                    call!(
                        COMPONENT,
                        "setTransferHandler",
                        "(Ljavax/swing/TransferHandler;)V"
                    ),
                    End,
                    LocalGet(3),
                    call!(CHOOSER, "getDragEnabled", "()Z"),
                    LocalTee(5),
                    LocalGet(2),
                    call!(J, "getDragEnabled", "()Z"),
                    I32Ne,
                    If(E),
                    LocalGet(2),
                    LocalGet(5),
                    call!(J, "setDragEnabled", "(Z)V"),
                    End,
                ]);
            } else {
                c.extend([LocalGet(3), call!(AWT, "isEnabled", "()Z"), I32Eqz]);
                stop!();
                c.extend([
                    LocalGet(1),
                    Call(l.call(
                        class,
                        &method(
                            UTILITIES,
                            "isLeftMouseButton",
                            "(Ljava/awt/event/MouseEvent;)Z",
                        ),
                        false,
                    )?),
                    I32Eqz,
                    LocalGet(1),
                    call!(ME, "getClickCount", "()I"),
                    I32Const(1),
                    I32And,
                    I32Or,
                ]);
                stop!();
                c.extend([
                    LocalGet(2),
                    LocalGet(1),
                    call!(ME, "getPoint", "()Ljava/awt/Point;"),
                    call!(J, "locationToIndex", jl::GEOMETRY[0].1),
                    LocalTee(5),
                    I32Const(0),
                    I32LtS,
                ]);
                stop!();
                c.extend([
                    LocalGet(3),
                    LocalGet(2),
                    call!(J, "getModel", jl::READ_MODEL),
                    LocalGet(5),
                    call!(jl::MODEL_API, "getElementAt", AT),
                    call!(FILE, "getCanonicalFile", GET_FILE),
                    LocalTee(4),
                    call!(CHOOSER, "isTraversable", FILE_TEST),
                    If(E),
                    LocalGet(2),
                    call!(J, "clearSelection", "()V"),
                    LocalGet(3),
                    LocalGet(4),
                    call!(CHOOSER, "setCurrentDirectory", SET_FILE),
                    Else,
                    LocalGet(3),
                    call!(CHOOSER, "approveSelection", "()V"),
                    End,
                ]);
            }
        }
        "valueChanged" => {
            // 2 delegate, 3 chooser, 4 filesystem view, 5 list, 6 selected values,
            // 7 current file, 8 accepted array, 9 multiple, 10 single pane, 11 i,
            // 12 accepted count, 13 selected count.
            locals.extend([PAYLOAD; 7]);
            locals.extend([INT; 5]);
            c.extend([
                LocalGet(1),
                call!(
                    "javax/swing/event/ListSelectionEvent",
                    "getValueIsAdjusting",
                    "()Z"
                ),
            ]);
            stop!();
            get!("this$0", spec::UI_TYPE);
            let arr = l.classes.load(jl::OBJECTS)?;
            let files = l.classes.load(FILES)?;
            c.extend([
                LocalTee(2),
                call!(BASIC, "getFileChooser", "()Ljavax/swing/JFileChooser;"),
                LocalTee(3),
                call!(CHOOSER, "getFileSystemView", GET_FS),
                LocalSet(4),
                LocalGet(1),
                call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                LocalSet(5),
                LocalGet(3),
                call!(CHOOSER, "isMultiSelectionEnabled", "()Z"),
                LocalSet(9),
                Call(
                    l.string_literal(
                        &"FileChooser.usesSingleFilePane"
                            .encode_utf16()
                            .collect::<Vec<_>>(),
                    )
                    .1,
                ),
                Call(l.call(
                    class,
                    &method(laf::MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                    false,
                )?),
                LocalSet(10),
                LocalGet(9),
                If(E),
                LocalGet(5),
                call!(J, "getSelectedValues", "()[Ljava/lang/Object;"),
                LocalTee(6),
                cast(arr),
                ArrayLen,
                LocalTee(13),
                I32Const(1),
                I32Eq,
                If(E),
                LocalGet(6),
                cast(arr),
                I32Const(0),
                ArrayGet(arr),
                LocalSet(7),
                End,
                Else,
                LocalGet(5),
                call!(J, "getSelectedValue", "()Ljava/lang/Object;"),
                LocalSet(7),
                End,
            ]);
            c.extend([
                Block(E),
                LocalGet(7),
                RefIsNull,
                BrIf(0),
                LocalGet(7),
                call!(FILE, "isDirectory", "()Z"),
                I32Eqz,
                BrIf(0),
                LocalGet(3),
                LocalGet(7),
                call!(CHOOSER, "isTraversable", FILE_TEST),
                I32Eqz,
                BrIf(0),
                LocalGet(10),
                LocalGet(3),
                call!(CHOOSER, "getFileSelectionMode", "()I"),
                I32Eqz,
                I32And,
                LocalGet(4),
                LocalGet(7),
                call!(SYSTEM, "isFileSystem", FILE_TEST),
                I32Eqz,
                I32Or,
                I32Eqz,
                BrIf(0),
                LocalGet(2),
                I32Const(1),
                call!(BASIC, "setDirectorySelected", "(Z)V"),
                LocalGet(2),
                LocalGet(7),
                call!(BASIC, "setDirectory", SET_FILE),
                LocalGet(9),
                If(E),
                LocalGet(3),
                RefNull(NULL_REF),
                call!(CHOOSER, "setSelectedFiles", SET_FILES),
                Else,
                LocalGet(10),
                If(E),
                LocalGet(3),
                RefNull(NULL_REF),
                call!(CHOOSER, "setSelectedFile", SET_FILE),
                End,
                End,
                Return,
                End,
            ]);
            c.extend([
                LocalGet(2),
                I32Const(0),
                call!(BASIC, "setDirectorySelected", "(Z)V"),
                LocalGet(9),
                I32Eqz,
                If(E),
                LocalGet(7),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(3),
                LocalGet(7),
                call!(CHOOSER, "setSelectedFile", SET_FILE),
                End,
                Return,
                End,
            ]);
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(11),
                LocalGet(13),
                I32GeS,
                BrIf(1),
                LocalGet(6),
                cast(arr),
                LocalGet(11),
                ArrayGet(arr),
                LocalTee(7),
                call!(FILE, "isDirectory", "()Z"),
                If(BlockType::Result(INT)),
                LocalGet(3),
                call!(CHOOSER, "isDirectorySelectionEnabled", "()Z"),
                LocalGet(4),
                LocalGet(7),
                call!(SYSTEM, "isFileSystem", FILE_TEST),
                I32And,
                Else,
                LocalGet(3),
                call!(CHOOSER, "isFileSelectionEnabled", "()Z"),
                End,
                If(E),
                LocalGet(6),
                cast(arr),
                LocalGet(12),
                LocalGet(7),
                ArraySet(arr),
                LocalGet(12),
                I32Const(1),
                I32Add,
                LocalSet(12),
                End,
                LocalGet(11),
                I32Const(1),
                I32Add,
                LocalSet(11),
                Br(0),
                End,
                End,
            ]);
            c.extend([
                LocalGet(12),
                If(E),
                LocalGet(12),
                l.new_array(files),
                LocalTee(8),
                cast(files),
                I32Const(0),
                LocalGet(6),
                cast(arr),
                I32Const(0),
                LocalGet(12),
                W::ArrayCopy {
                    array_type_index_dst: files,
                    array_type_index_src: arr,
                },
                End,
                LocalGet(3),
                LocalGet(8),
                call!(CHOOSER, "setSelectedFiles", SET_FILES),
            ]);
        }
        _ => bail!("unknown chooser selection method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
