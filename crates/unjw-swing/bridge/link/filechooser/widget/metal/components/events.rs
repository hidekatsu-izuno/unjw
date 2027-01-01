//! Keep the filename field, controls and accessory synchronized with the chooser.
use super::*;
const EVENT: &str = "java/beans/PropertyChangeEvent";
const STRING: &str = "java/lang/String";
const CONCAT: &str = "(Ljava/lang/String;)Ljava/lang/String;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let mut locals = vec![PAYLOAD; if k == "refreshApproval" { 6 } else { 5 }];
    locals.extend([INT, INT]);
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
    macro_rules! get {
        ($field:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, n, $field, $ty)?, 0, &mut c)
        };
    }
    macro_rules! when {
        ($s:expr) => {
            c.extend([
                lit!($s),
                LocalGet(3),
                call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                If(E),
            ])
        };
    }
    macro_rules! set_file {
        ($v:expr) => {
            c.extend([LocalGet(0), $v, call!(BASIC, "setFileName", SET_TEXT)])
        };
    }
    macro_rules! set_name {
        ($v:expr) => {
            c.extend([
                LocalGet(0),
                LocalGet(0),
                $v,
                call!(n, "fileNameString", FILE_TEXT),
                call!(BASIC, "setFileName", SET_TEXT),
            ])
        };
    }
    macro_rules! append {
        ($v:expr) => {
            c.extend([
                LocalGet(6),
                $v,
                call!(STRING, "concat", CONCAT),
                LocalSet(6),
            ])
        };
    }
    macro_rules! quote {
        () => {{
            c.extend([LocalGet(7), I32Const(1), I32GtS, If(E)]);
            append!(lit!("\""));
            c.push(End);
        }};
    }
    c.extend([
        LocalGet(0),
        call!(BASIC, "getFileChooser", GET),
        LocalSet(2),
    ]);
    match k {
        "refreshApproval" => {
            get!("approveButton", s::APPROVE);
            c.extend([LocalTee(3), RefIsNull, If(E), Return, End]);
            for (prop, key, action) in [
                ("directoryOpenButtonText", "getApproveButtonText", "setText"),
                (
                    "directoryOpenButtonToolTipText",
                    "getApproveButtonToolTipText",
                    "setToolTipText",
                ),
            ] {
                c.extend([
                    LocalGet(3),
                    LocalGet(0),
                    call!(BASIC, "isDirectorySelected", "()Z"),
                    If(OBJ),
                ]);
                get!(prop, "Ljava/lang/String;");
                c.extend([
                    Else,
                    LocalGet(0),
                    LocalGet(2),
                    call!(BASIC, key, UI_TEXT),
                    End,
                    call!(PUSH, action, SET_TEXT),
                ]);
            }
        }
        "setDirectorySelected" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(l.special_call(class, &method(BASIC, k, "(Z)V"), false)?.0),
                LocalGet(0),
                call!(n, "refreshApproval", "()V"),
            ]);
        }
        "valueChanged" => {
            c.extend([
                LocalGet(1),
                call!(
                    "javax/swing/event/ListSelectionEvent",
                    "getValueIsAdjusting",
                    "()Z"
                ),
                If(E),
                Return,
                End,
                LocalGet(2),
                call!(CHOOSER, "getSelectedFile", GET_FILE),
                LocalTee(4),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(2),
                LocalGet(4),
                call!(CHOOSER, "isTraversable", FILE_TEST),
                I32Eqz,
                If(E),
            ]);
            set_name!(LocalGet(4));
            c.push(End);
        }
        "fileNameString" => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
                call!(CHOOSER, "isDirectorySelectionEnabled", "()Z"),
                If(E),
                LocalGet(2),
                call!(CHOOSER, "isFileSelectionEnabled", "()Z"),
                If(I),
                LocalGet(2),
                call!(CHOOSER, "getFileSystemView", GET_FS),
                LocalGet(1),
                call!(SYSTEM, "isFileSystemRoot", FILE_TEST),
                Else,
                I32Const(1),
                End,
                If(E),
                LocalGet(1),
                call!(FILE, "getPath", GET_TEXT),
                Return,
                End,
                End,
                LocalGet(1),
                call!(FILE, "getName", GET_TEXT),
            ]);
        }
        "chooserChanged" | "applyChooserEvent" => {
            c.extend([
                LocalGet(1),
                call!(EVENT, "getPropertyName", GET_TEXT),
                LocalSet(3),
                LocalGet(1),
                call!(EVENT, "getNewValue", spec::OBJ),
                LocalSet(4),
                LocalGet(1),
                call!(EVENT, "getOldValue", spec::OBJ),
                LocalSet(5),
            ]);
            when!("SelectedFileChangedProperty");
            c.extend([
                LocalGet(4),
                RefIsNull,
                If(E),
                LocalGet(5),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(0),
                LocalGet(5),
                call!(n, "fileNameString", FILE_TEXT),
                LocalGet(0),
                call!(BASIC, "getFileName", GET_TEXT),
                call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                If(E),
            ]);
            set_file!(RefNull(NULL_REF));
            c.extend([
                End,
                End,
                Else,
                LocalGet(4),
                call!(FILE, "isDirectory", "()Z"),
                If(I),
                LocalGet(2),
                call!(CHOOSER, "isDirectorySelectionEnabled", "()Z"),
                Else,
                LocalGet(2),
                call!(CHOOSER, "isFileSelectionEnabled", "()Z"),
                End,
                If(E),
            ]);
            set_name!(LocalGet(4));
            c.extend([End, End, Return, End]);
            when!("SelectedFilesChangedProperty");
            let arr = l.classes.load(FILES)?;
            c.extend([
                LocalGet(4),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(4),
                cast(arr),
                ArrayLen,
                LocalTee(7),
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(7),
                I32Const(1),
                I32Eq,
                LocalGet(2),
                call!(CHOOSER, "isDirectorySelectionEnabled", "()Z"),
                I32Eqz,
                I32And,
                If(E),
                LocalGet(4),
                cast(arr),
                I32Const(0),
                ArrayGet(arr),
                call!(FILE, "isDirectory", "()Z"),
                If(E),
                Return,
                End,
                End,
                lit!(""),
                LocalSet(6),
                I32Const(0),
                LocalSet(8),
                Block(E),
                Loop(E),
                LocalGet(8),
                LocalGet(7),
                I32GeS,
                BrIf(1),
                LocalGet(8),
                If(E),
            ]);
            append!(lit!(" "));
            c.push(End);
            quote!();
            c.extend([
                LocalGet(6),
                LocalGet(0),
                LocalGet(4),
                cast(arr),
                LocalGet(8),
                ArrayGet(arr),
                call!(n, "fileNameString", FILE_TEXT),
                call!(STRING, "concat", CONCAT),
                LocalSet(6),
            ]);
            quote!();
            c.extend([
                LocalGet(8),
                I32Const(1),
                I32Add,
                LocalSet(8),
                Br(0),
                End,
                End,
            ]);
            set_file!(LocalGet(6));
            c.extend([Return, End]);
            for key in [
                "ApproveButtonTextChangedProperty",
                "ApproveButtonToolTipTextChangedProperty",
                "DialogTypeChangedProperty",
            ] {
                when!(key);
                c.extend([LocalGet(0), call!(n, "refreshApproval", "()V"), Return, End]);
            }
            when!("ControlButtonsAreShownChangedProperty");
            c.extend([
                LocalGet(2),
                call!(CHOOSER, "getControlButtonsAreShown", "()Z"),
                If(E),
                LocalGet(0),
                call!(
                    if n == SYNTH { SYNTH_IMPL } else { n },
                    "addControlButtons",
                    "()V"
                ),
                Else,
                LocalGet(0),
                call!(
                    if n == SYNTH { SYNTH_IMPL } else { n },
                    "removeControlButtons",
                    "()V"
                ),
                End,
                Return,
                End,
            ]);
            when!("AccessoryChangedProperty");
            c.extend([
                LocalGet(0),
                call!(BASIC, "getAccessoryPanel", s::PANEL),
                LocalTee(6),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(5),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(6),
                LocalGet(5),
                call!(CONTAINER, "remove", "(Ljava/awt/Component;)V"),
                End,
                LocalGet(4),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(6),
                LocalGet(4),
                call!(CONTAINER, "add", ADD),
                Drop,
                End,
                Return,
                End,
            ]);
            when!("fileFilterChanged");
            c.extend([
                LocalGet(0),
                call!(BASIC, "clearIconCache", "()V"),
                Return,
                End,
            ]);
            for key in [
                "directoryChanged",
                "fileSelectionChanged",
                "FileChooser.useShellFolder",
            ] {
                when!(key);
                c.extend([
                    LocalGet(0),
                    call!(BASIC, "clearIconCache", "()V"),
                    LocalGet(2),
                    call!(CHOOSER, "getCurrentDirectory", GET_FILE),
                    LocalSet(4),
                ]);
                if key != "fileSelectionChanged" {
                    c.extend([
                        LocalGet(4),
                        RefIsNull,
                        If(E),
                        Return,
                        End,
                        LocalGet(0),
                        call!(n, "directoryCombo", spec::COMBO),
                        call!(combo::BOX, "getModel", "()Ljavax/swing/ComboBoxModel;"),
                        LocalGet(4),
                        call!(
                            if n == SYNTH {
                                themed::DIRECTORY
                            } else {
                                spec::DIRECTORY
                            },
                            "addItem",
                            SET_FILE
                        ),
                    ]);
                }
                c.extend([
                    LocalGet(2),
                    call!(CHOOSER, "getFileSelectionMode", "()I"),
                    I32Const(1),
                    I32Eq,
                    LocalGet(4),
                    RefIsNull,
                    I32Eqz,
                    I32And,
                    If(E),
                    LocalGet(2),
                    call!(CHOOSER, "getFileSystemView", GET_FS),
                    LocalGet(4),
                    call!(SYSTEM, "isFileSystem", FILE_TEST),
                    If(E),
                ]);
                set_name!(LocalGet(4));
                c.push(Else);
                set_file!(RefNull(NULL_REF));
                c.push(End);
                if key == "fileSelectionChanged" {
                    c.push(Else);
                    set_file!(RefNull(NULL_REF));
                }
                c.extend([End, Return, End]);
            }
        }
        _ => bail!("metal chooser event {k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
