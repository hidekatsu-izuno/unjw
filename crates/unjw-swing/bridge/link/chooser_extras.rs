//! Chooser diagnostics, enabled-state propagation and the color dialog entry points.
use super::*;
use unjw_swing::api::{
    chooser_extras::{ALPHA, CHILDREN, COLOR, CREATE, FILE, OPEN},
    colorchooser as colors,
    component::COMPONENT,
};
const CONT: &str = "java/awt/Container";
const COMP: &str = "java/awt/Component";
const STR: &str = "java/lang/String";
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! parent {
        () => {
            Call(l.special_call(class, &method(COMPONENT, k, d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    match k {
        "setEnabled" => {
            nonnull(0, l, &mut c);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                parent!(),
                LocalGet(0),
                LocalGet(1),
                stat!(FILE, "setChildrenEnabled", CHILDREN),
            ]);
        }
        "setChildrenEnabled" => {
            locals.extend([PAYLOAD, ValType::I32, PAYLOAD]);
            let array = l.classes.load("[Ljava/awt/Component;")?;
            c.extend([
                LocalGet(0),
                call!(CONT, "getComponents", "()[Ljava/awt/Component;"),
                LocalSet(2),
                Block(E),
                Loop(E),
                LocalGet(3),
                LocalGet(2),
                cast(array),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(2),
                cast(array),
                LocalGet(3),
                ArrayGet(array),
                LocalTee(4),
                LocalGet(1),
                call!(COMP, "setEnabled", "(Z)V"),
                LocalGet(4),
                RefTestNonNull(HeapType::Concrete(l.classes.load(CONT)?)),
                If(E),
                LocalGet(4),
                LocalGet(1),
                stat!(FILE, "setChildrenEnabled", CHILDREN),
                End,
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
            ]);
        }
        "showDialog" if d == OPEN => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            I32Const(1),
            stat!(COLOR, k, ALPHA),
        ]),
        "showDialog" => {
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            let ty = l.allocate(class, COLOR)?;
            let ctor = l
                .construct(class, &method(COLOR, "<init>", colors::SET_COLOR), ty, ty)?
                .context("color chooser")?;
            let array = l.classes.load(colors::PANELS)?;
            let white = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: "java/awt/Color".into(),
                        name: "white".into(),
                        descriptor: colors::COLOR_TYPE.into(),
                    },
                    true,
                    false,
                )?
                .index;
            let color = l.classes.load("java/awt/Color")?;
            c.extend([
                l.new_object(ty),
                LocalTee(4),
                LocalGet(2),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                Call(l.initialize(color)),
                GlobalGet(white),
                Else,
                LocalGet(2),
                End,
                Call(ctor),
                LocalGet(4),
                call!(COLOR, "getChooserPanels", colors::GET_PANELS),
                LocalSet(5),
                Block(E),
                Loop(E),
                LocalGet(6),
                LocalGet(5),
                cast(array),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(5),
                cast(array),
                LocalGet(6),
                ArrayGet(array),
                LocalGet(3),
                call!(
                    colors::PANEL_BASE,
                    "setColorTransparencySelectionEnabled",
                    "(Z)V"
                ),
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalSet(6),
                Br(0),
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                I32Const(1),
                LocalGet(4),
                RefNull(NULL_REF),
                RefNull(NULL_REF),
                stat!(COLOR, "createDialog", CREATE),
                call!("javax/swing/JDialog", "show", "()V"),
                LocalGet(4),
                call!(COLOR, "getColor", colors::GET_COLOR),
            ]);
        }
        // This AWT backend cannot create a native modal peer.
        "createDialog" => throw(
            Builtin::Desktop(crate::wasm::bytecode::desktop::Class::HeadlessException),
            l,
            &mut c,
        ),
        "paramString" => {
            nonnull(0, l, &mut c);
            locals.extend([PAYLOAD, ValType::I32, PAYLOAD]);
            let concat = call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;");
            let object = stat!(STR, "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;");
            let result = BlockType::Result(PAYLOAD);
            c.extend([LocalGet(0), parent!()]);
            macro_rules! item {
                ($key:expr,$ty:expr) => {{
                    c.extend([lit!(format!(",{}=", $key)), concat.clone()]);
                    get!($key, $ty);
                    c.extend([
                        LocalTee(3),
                        RefIsNull,
                        If(result),
                        lit!(""),
                        Else,
                        LocalGet(3),
                        object.clone(),
                        End,
                        concat.clone(),
                    ]);
                }};
            }
            if n == COLOR {
                let array = l.classes.load(colors::PANELS)?;
                c.extend([lit!(",chooserPanels="), concat.clone(), LocalSet(3)]);
                get!("chooserPanels", colors::PANELS);
                c.extend([
                    LocalSet(1),
                    Block(E),
                    Loop(E),
                    LocalGet(2),
                    LocalGet(1),
                    cast(array),
                    ArrayLen,
                    I32GeU,
                    BrIf(1),
                    LocalGet(3),
                    lit!("["),
                    concat.clone(),
                    LocalGet(1),
                    cast(array),
                    LocalGet(2),
                    ArrayGet(array),
                    object.clone(),
                    concat.clone(),
                    lit!("]"),
                    concat.clone(),
                    LocalSet(3),
                    LocalGet(2),
                    I32Const(1),
                    I32Add,
                    LocalSet(2),
                    Br(0),
                    End,
                    End,
                    LocalGet(3),
                ]);
                item!("previewPanel", "Ljavax/swing/JComponent;");
            } else {
                item!("approveButtonText", "Ljava/lang/String;");
                item!("currentDirectory", "Ljava/io/File;");
                item!("dialogTitle", "Ljava/lang/String;");
                for (key, start, names) in [
                    (
                        "dialogType",
                        0,
                        ["OPEN_DIALOG", "SAVE_DIALOG", "CUSTOM_DIALOG"],
                    ),
                    (
                        "fileSelectionMode",
                        0,
                        ["FILES_ONLY", "DIRECTORIES_ONLY", "FILES_AND_DIRECTORIES"],
                    ),
                    (
                        "returnValue",
                        -1,
                        ["ERROR_OPTION", "APPROVE_OPTION", "CANCEL_OPTION"],
                    ),
                ] {
                    c.extend([lit!(format!(",{key}=")), concat.clone()]);
                    for (i, label) in names.iter().enumerate() {
                        get!(key, "I");
                        c.extend([
                            I32Const(start + i as i32),
                            I32Eq,
                            If(result),
                            lit!(label),
                            Else,
                        ]);
                    }
                    c.extend([lit!(""), End, End, End, concat.clone()]);
                }
                item!("selectedFile", "Ljava/io/File;");
                c.extend([lit!(",useFileHiding="), concat.clone()]);
                get!("useFileHiding", "Z");
                c.extend([stat!(STR, "valueOf", "(Z)Ljava/lang/String;"), concat]);
            }
        }
        _ => bail!("unknown chooser method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
