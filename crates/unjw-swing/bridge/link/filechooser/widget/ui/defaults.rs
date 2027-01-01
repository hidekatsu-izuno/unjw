//! State belongs to each delegate. Lookups and cached icons must preserve
//! application objects, including overridden FileSystemView predicates.
use super::*;
use unjw_swing::api::filechooser::widget::{
    TEXT,
    defaults::{BUTTON, BUTTON_ICONS, BUTTONS, CACHE, ICON, PANEL, TABLE, VIEW_ICONS},
};
const HASH: &str = "java/util/Hashtable";
const CHANGE_LISTENER: &str = "Ljava/beans/PropertyChangeListener;";
const CHANGE_ARG: &str = "(Ljava/beans/PropertyChangeListener;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    let owner = m.class.as_str();
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$n:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $n, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$n:expr,$d:expr) => {
            Call(l.call(class, &method($t, $n, $d), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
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
    macro_rules! basic_field {
        ($key:expr,$ty:expr) => {{
            let basic = l.classes.load(BASIC)?;
            get!("this$0", OWNER);
            c.extend([
                cast(basic),
                StructGet {
                    struct_type_index: basic,
                    field_index: read_slot(l, class, m, BASIC, $key, $ty)?,
                },
            ]);
        }};
    }
    macro_rules! hook {
        ($key:expr) => {
            c.extend([LocalGet(0), LocalGet(1), call!(BASIC, $key, CHOOSER_ARG)])
        };
    }
    macro_rules! create {
        ($ty:expr,$tmp:expr) => {{
            let id = l.allocate(class, $ty)?;
            let init = l
                .construct(class, &method($ty, "<init>", "()V"), id, id)?
                .context("file chooser defaults dependency")?;
            c.extend([l.new_object(id), LocalTee($tmp), Call(init)]);
        }};
    }
    match (owner, k) {
        (BASIC_VIEW, "clearIconCache") => {
            locals.push(PAYLOAD);
            create!(HASH, 1);
            put!("iconCache", TABLE, LocalGet(1));
        }
        (BASIC_VIEW, "getCachedIcon") => {
            get!("iconCache", TABLE);
            c.extend([
                LocalGet(1),
                call!(HASH, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
            ]);
        }
        (BASIC_VIEW, "cacheIcon") => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                LocalGet(2),
                RefIsNull,
                I32Or,
                If(EMPTY),
                Return,
                End,
            ]);
            get!("iconCache", TABLE);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(
                    HASH,
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                Drop,
            ]);
        }
        (BASIC_VIEW, "isHidden") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(FILE, "getName", GET_TEXT),
                LocalTee(2),
                RefIsNull,
                If(BlockType::Result(INT)),
                I32Const(0),
                Else,
                LocalGet(2),
                I32Const(0),
                call!("java/lang/String", "charAt", "(I)C"),
                I32Const(46),
                I32Eq,
                End,
                stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
            ]);
        }
        (BASIC_VIEW, "getIcon") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(BASIC_VIEW, "getCachedIcon", FILE_ICON),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                Return,
                End,
            ]);
            basic_field!("fileIcon", ICON);
            c.extend([LocalSet(2), Block(EMPTY), LocalGet(1), RefIsNull, BrIf(0)]);
            get!("this$0", OWNER);
            c.extend([
                call!(BASIC, "getFileChooser", "()Ljavax/swing/JFileChooser;"),
                call!(CHOOSER, "getFileSystemView", GET_FS),
                LocalSet(3),
            ]);
            for (predicate, icon) in [
                ("isFloppyDrive", "floppyDriveIcon"),
                ("isDrive", "hardDriveIcon"),
                ("isComputerNode", "computerIcon"),
            ] {
                c.extend([
                    LocalGet(3),
                    LocalGet(1),
                    call!(SYSTEM, predicate, FILE_TEST),
                    If(EMPTY),
                ]);
                basic_field!(icon, ICON);
                c.extend([LocalSet(2), Br(1), End]);
            }
            c.extend([LocalGet(1), call!(FILE, "isDirectory", "()Z"), If(EMPTY)]);
            basic_field!("directoryIcon", ICON);
            c.extend([
                LocalSet(2),
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(BASIC_VIEW, "cacheIcon", CACHE),
                LocalGet(2),
            ]);
        }
        (BASIC_VIEW, "getTypeDescription") => {
            locals.push(PAYLOAD);
            get!("this$0", OWNER);
            c.extend([
                call!(BASIC, "getFileChooser", "()Ljavax/swing/JFileChooser;"),
                call!(CHOOSER, "getFileSystemView", GET_FS),
                LocalGet(1),
                call!(SYSTEM, "getSystemTypeDescription", FILE_TEXT),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                Return,
                End,
                LocalGet(1),
                call!(FILE, "isDirectory", "()Z"),
                If(BlockType::Result(PAYLOAD)),
            ]);
            basic_field!("directoryDescriptionText", TEXT);
            c.push(Else);
            basic_field!("fileDescriptionText", TEXT);
            c.push(End);
        }
        (BASIC, "clearIconCache") => {
            get!("fileView", VIEW_TYPE);
            c.push(call!(BASIC_VIEW, "clearIconCache", "()V"));
        }
        (BASIC, "installUI") => {
            locals.push(PAYLOAD);
            create!("javax/swing/JPanel", 2);
            locals.push(PAYLOAD);
            create!("java/awt/BorderLayout", 3);
            c.extend([
                LocalGet(2),
                LocalGet(3),
                call!(
                    "java/awt/Container",
                    "setLayout",
                    "(Ljava/awt/LayoutManager;)V"
                ),
            ]);
            put!("accessoryPanel", PANEL, LocalGet(2));
            put!("chooser", CHOOSER_TYPE, LocalGet(1));
            c.extend([
                LocalGet(0),
                call!(BASIC, "clearIconCache", "()V"),
                LocalGet(0),
                call!(BASIC, "createModel", "()V"),
            ]);
            for key in ["installDefaults", "installComponents", "installListeners"] {
                hook!(key);
            }
        }
        (BASIC, "uninstallUI") => {
            for key in [
                "uninstallListeners",
                "uninstallComponents",
                "uninstallDefaults",
            ] {
                hook!(key);
            }
            get!("accessoryPanel", PANEL);
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            get!("accessoryPanel", PANEL);
            c.extend([call!("java/awt/Container", "removeAll", "()V"), End]);
            put!("accessoryPanel", PANEL, RefNull(NULL_REF));
            get!("chooser", CHOOSER_TYPE);
            c.push(call!("java/awt/Container", "removeAll", "()V"));
        }
        (BASIC, "installListeners" | "uninstallListeners") => {
            locals.push(PAYLOAD);
            if k == "installListeners" {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(
                        BASIC,
                        "createPropertyChangeListener",
                        "(Ljavax/swing/JFileChooser;)Ljava/beans/PropertyChangeListener;"
                    ),
                    LocalSet(2),
                ]);
                put!("propertyChangeListener", CHANGE_LISTENER, LocalGet(2));
            } else {
                get!("propertyChangeListener", CHANGE_LISTENER);
                c.push(LocalSet(2));
            }
            let method_name = if k == "installListeners" {
                "addPropertyChangeListener"
            } else {
                "removePropertyChangeListener"
            };
            c.extend([
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                LocalGet(2),
                call!(CHOOSER, method_name, CHANGE_ARG),
                End,
            ]);
            use unjw_swing::api::filechooser::widget::directory as dir;
            c.extend([
                LocalGet(0),
                call!(BASIC, "getModel", dir::GET_MODEL),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                LocalGet(2),
                call!(CHOOSER, method_name, CHANGE_ARG),
            ]);
            if k == "uninstallListeners" {
                c.extend([LocalGet(2), call!(dir::MODEL, "invalidateFileCache", "()V")]);
            }
            c.push(End);
        }
        (BASIC, "installDefaults" | "uninstallDefaults") => {
            let prefix = k.trim_end_matches("Defaults");
            for suffix in ["Icons", "Strings"] {
                hook!(&format!("{prefix}{suffix}"));
            }
            if k == "installDefaults" {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    lit!("FileChooser.readOnly"),
                    stat!(laf::MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                    store(class, slot(l, class, m, BASIC, "readOnly", "Z")?),
                ]);
                c.extend([
                    LocalGet(1),
                    lit!("opaque"),
                    I32Const(0),
                    stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    stat!(
                        laf::LAF,
                        "installProperty",
                        "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
                    ),
                ]);
            }
        }
        (BASIC, "installIcons" | "uninstallIcons") => {
            for (prefix, names) in [("FileView", VIEW_ICONS), ("FileChooser", BUTTON_ICONS)] {
                for key in names {
                    c.extend([LocalGet(0), cast(class)]);
                    if k == "installIcons" {
                        c.extend([
                            lit!(format!("{prefix}.{key}")),
                            stat!(
                                laf::MANAGER,
                                "getIcon",
                                "(Ljava/lang/Object;)Ljavax/swing/Icon;"
                            ),
                        ]);
                    } else {
                        c.push(RefNull(NULL_REF));
                    }
                    c.push(store(class, slot(l, class, m, BASIC, key, ICON)?));
                }
            }
        }
        (BASIC, "installStrings" | "uninstallStrings") => {
            locals.push(PAYLOAD);
            if k == "installStrings" {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    call!(CHOOSER, "getLocale", "()Ljava/util/Locale;"),
                    LocalSet(3),
                ]);
            }
            let mut strings = vec![];
            for &(name, label, tip) in BUTTONS {
                strings.extend([
                    (format!("{name}Text"), label),
                    (format!("{name}ToolTipText"), tip),
                ]);
                if k == "installStrings" {
                    let key = format!("{name}Mnemonic");
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        lit!(format!("FileChooser.{key}")),
                        LocalGet(3),
                        stat!(
                            laf::MANAGER,
                            "getInt",
                            "(Ljava/lang/Object;Ljava/util/Locale;)I"
                        ),
                        store(class, slot(l, class, m, BASIC, &key, "I")?),
                    ]);
                }
            }
            if k == "installStrings" {
                strings.extend([
                    ("openDialogTitleText".into(), "Open"),
                    ("saveDialogTitleText".into(), "Save"),
                    ("fileDescriptionText".into(), "Generic File"),
                    ("directoryDescriptionText".into(), "Directory"),
                ]);
            }
            for (key, fallback) in strings {
                c.extend([LocalGet(0), cast(class)]);
                if k == "installStrings" {
                    c.extend([
                        lit!(format!("FileChooser.{key}")),
                        LocalGet(3),
                        stat!(
                            laf::MANAGER,
                            "getString",
                            "(Ljava/lang/Object;Ljava/util/Locale;)Ljava/lang/String;"
                        ),
                        LocalTee(2),
                        RefIsNull,
                        If(BlockType::Result(PAYLOAD)),
                        lit!(fallback),
                        Else,
                        LocalGet(2),
                        End,
                    ]);
                } else {
                    c.push(RefNull(NULL_REF));
                }
                c.push(store(class, slot(l, class, m, BASIC, &key, TEXT)?));
            }
        }
        (
            BASIC,
            "getApproveButtonText"
            | "getDialogTitle"
            | "getApproveButtonToolTipText"
            | "getApproveButtonMnemonic",
        ) => {
            let mnemonic = k == "getApproveButtonMnemonic";
            let ret = if mnemonic { INT } else { PAYLOAD };
            let ty = if mnemonic { "I" } else { TEXT };
            locals.extend([ret, INT]);
            c.extend([
                LocalGet(1),
                call!(CHOOSER, k, if mnemonic { "()I" } else { GET_TEXT }),
                LocalTee(2),
            ]);
            if mnemonic {
                c.extend([I32Const(0), I32GtS]);
            } else {
                c.extend([RefIsNull, I32Eqz]);
            }
            c.extend([
                If(EMPTY),
                LocalGet(2),
                Return,
                End,
                LocalGet(1),
                call!(CHOOSER, "getDialogType", "()I"),
                LocalSet(3),
            ]);
            let suffix = match k {
                "getDialogTitle" => {
                    c.extend([
                        LocalGet(3),
                        I32Const(2),
                        I32Eq,
                        If(EMPTY),
                        LocalGet(0),
                        LocalGet(1),
                        call!(UI, "getApproveButtonText", UI_TEXT),
                        Return,
                        End,
                    ]);
                    "DialogTitleText"
                }
                "getApproveButtonToolTipText" => {
                    c.extend([
                        LocalGet(3),
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(1),
                        call!(CHOOSER, "getFileSelectionMode", "()I"),
                        I32Const(1),
                        I32Eq,
                        If(EMPTY),
                    ]);
                    get!("directoryOpenButtonToolTipText", TEXT);
                    c.extend([
                        LocalTee(2),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(2),
                        Return,
                        End,
                        End,
                        End,
                    ]);
                    "ButtonToolTipText"
                }
                "getApproveButtonMnemonic" => "ButtonMnemonic",
                _ => "ButtonText",
            };
            c.extend([LocalGet(3), I32Const(1), I32Eq, If(BlockType::Result(ret))]);
            get!(&format!("save{suffix}"), ty);
            c.push(Else);
            get!(&format!("open{suffix}"), ty);
            c.push(End);
        }
        (BASIC, "getAccessoryPanel") => get!("accessoryPanel", PANEL),
        (BASIC, "getDirectory") => get!("directory", FILE_TYPE),
        (BASIC, "setDirectory") => put!("directory", FILE_TYPE, LocalGet(1)),
        (BASIC, "isDirectorySelected") => get!("directorySelected", "Z"),
        (BASIC, "setDirectorySelected") => put!("directorySelected", "Z", LocalGet(1)),
        (BASIC, "getDefaultButton") => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(BASIC, "getApproveButton", BUTTON),
        ]),
        (
            BASIC,
            "getApproveButton"
            | "getDirectoryName"
            | "getFileName"
            | "createPropertyChangeListener",
        ) => c.push(RefNull(NULL_REF)),
        (
            BASIC,
            "installComponents" | "uninstallComponents" | "setDirectoryName" | "setFileName",
        ) => {}
        _ => bail!("unknown file chooser delegate method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
