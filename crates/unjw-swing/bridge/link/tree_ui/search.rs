use super::*;
use unjw_swing::api::{
    action::STROKE,
    jlist::BIAS,
    maps::INPUT,
    tree_ui::{mouse, search as spec},
    tree_widget::{PATH_ARG, ROW},
    views::CONVERT,
};
const BASIC: &str = ui::BASIC;
const KEY: &str = "java/awt/event/KeyEvent";
const STR: &str = "java/lang/String";
const STRING: &str = "Ljava/lang/String;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($t:expr,$key:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $key, $d), false)?.0
        };
    }
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(vf!($t, $key, $d))
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, owner, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! tree {
        () => {
            get!("tree", TREE_TYPE)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $key, $d)?),
            ])
        };
    }
    macro_rules! forward {
        () => {{
            let ty = l.classes.load(BIAS)?;
            let ix = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: BIAS.into(),
                        name: "Forward".into(),
                        descriptor: "Ljavax/swing/text/Position$Bias;".into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(ty)), GlobalGet(ix)]);
        }};
    }
    macro_rules! reset {
        () => {{
            put!("typedString", STRING, RefNull(NULL_REF));
            put!("prefix", STRING, RefNull(NULL_REF));
            put!("lastTime", "J", I64Const(0));
        }};
    }
    match k {
        "searchText" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(PATH, "getLastPathComponent", OBJ),
            LocalGet(0),
            LocalGet(2),
            call!(TREE, "isRowSelected", "(I)Z"),
            LocalGet(0),
            LocalGet(2),
            call!(TREE, "isExpanded", "(I)Z"),
            I32Const(1),
            LocalGet(2),
            I32Const(0),
            call!(TREE, "convertValueToText", CONVERT),
        ]),
        "getNextMatch" => {
            locals.push(INT);
            c.extend([
                LocalGet(0),
                call!(TREE, "getRowCount", "()I"),
                LocalSet(4),
                LocalGet(1),
                RefIsNull,
                LocalGet(2),
                LocalGet(4),
                I32GeU,
                I32Or,
                If(EMPTY),
            ]);
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.extend([
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(4),
                LocalGet(3),
            ]);
            forward!();
            c.extend([
                RefEq,
                RefFunc(vf!(TREE, "getPathForRow", AT)),
                RefFunc(
                    l.special_call(class, &method(TREE, "searchText", spec::TEXT), false)?
                        .0,
                ),
                RefFunc(vf!(STR, "toUpperCase", "()Ljava/lang/String;")),
                RefFunc(vf!(STR, "startsWith", "(Ljava/lang/String;)Z")),
                Call(l.import(Import::SwingTreeMatch)),
            ]);
        }
        "createKeyListener" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, spec::HANDLER)?;
            let ctor = l
                .construct(class, &method(spec::HANDLER, "<init>", mouse::CTOR), ty, ty)?
                .context("tree key handler")?;
            c.extend([
                l.new_object(ty),
                LocalTee(1),
                LocalGet(0),
                Call(ctor),
                LocalGet(1),
            ]);
        }
        "installSearch" | "uninstallSearch" => {
            let install = k == "installSearch";
            locals.push(PAYLOAD);
            reset!();
            if install {
                c.extend([
                    Call(
                        l.string_literal(&"Tree.timeFactor".encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                    Call(l.call(
                        class,
                        &method(
                            look::MANAGER,
                            "get",
                            "(Ljava/lang/Object;)Ljava/lang/Object;",
                        ),
                        false,
                    )?),
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                ]);
                put!("timeFactor", "J", I64Const(1000));
                c.extend([
                    Else,
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    call!("java/lang/Long", "longValue", "()J"),
                    store(class, slot(l, class, m, BASIC, "timeFactor", "J")?),
                    End,
                    LocalGet(0),
                    call!(BASIC, "createKeyListener", spec::CREATE),
                    LocalSet(1),
                ]);
                put!("keyListener", spec::LISTENER, LocalGet(1));
            } else {
                get!("keyListener", spec::LISTENER);
                c.push(LocalSet(1));
                put!("keyListener", spec::LISTENER, RefNull(NULL_REF));
            }
            c.extend([LocalGet(1), RefIsNull, If(EMPTY), Return, End]);
            tree!();
            c.extend([
                LocalGet(1),
                call!(
                    AWT,
                    if install {
                        "addKeyListener"
                    } else {
                        "removeKeyListener"
                    },
                    "(Ljava/awt/event/KeyListener;)V"
                ),
            ]);
        }
        "<init>" => {
            let parent = "java/awt/event/KeyAdapter";
            let ty = l.classes.load(parent)?;
            let ctor = l
                .construct(class, &method(parent, "<init>", "()V"), ty, class)?
                .context("tree key adapter")?;
            c.extend([LocalGet(0), Call(ctor)]);
            put!("this$0", mouse::OWNER, LocalGet(1));
        }
        "keyReleased" => {}
        "keyPressed" | "keyTyped" => {
            get!("this$0", mouse::OWNER);
            c.extend([
                LocalGet(1),
                call!(
                    BASIC,
                    if k == "keyPressed" {
                        "searchPressed"
                    } else {
                        "searchTyped"
                    },
                    spec::KEY
                ),
            ]);
        }
        "searchPressed" | "searchTyped" => {
            let typed = k == "searchTyped";
            locals.extend([PAYLOAD, INT, INT, INT, PAYLOAD, PAYLOAD, ValType::I64]);
            tree!();
            c.extend([LocalTee(2), RefIsNull, If(EMPTY), Return, End]);
            if typed {
                c.extend([
                    LocalGet(2),
                    call!(TREE, "getRowCount", "()I"),
                    LocalTee(3),
                    I32Const(0),
                    I32LeS,
                    LocalGet(2),
                    call!(AWT, "hasFocus", "()Z"),
                    I32Eqz,
                    I32Or,
                    LocalGet(2),
                    call!(AWT, "isEnabled", "()Z"),
                    I32Eqz,
                    I32Or,
                    LocalGet(1),
                    call!(KEY, "isAltDown", "()Z"),
                    I32Or,
                    LocalGet(1),
                    call!(KEY, "isControlDown", "()Z"),
                    I32Or,
                    If(EMPTY),
                    Return,
                    End,
                ]);
            }
            c.extend([
                LocalGet(2),
                I32Const(1),
                call!(COMPONENT, "getInputMap", "(I)Ljavax/swing/InputMap;"),
                LocalTee(6),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(6),
                LocalGet(1),
                Call(l.call(
                    class,
                    &method(
                        STROKE,
                        "getKeyStrokeForEvent",
                        "(Ljava/awt/event/KeyEvent;)Ljavax/swing/KeyStroke;",
                    ),
                    false,
                )?),
                call!(INPUT, "get", "(Ljavax/swing/KeyStroke;)Ljava/lang/Object;"),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
            ]);
            if !typed {
                reset!();
            }
            c.extend([Return, End, End]);
            if typed {
                let chars = l.classes.load("[C")?;
                get!("typedString", STRING);
                get!("prefix", STRING);
                c.extend([
                    I32Const(0),
                    l.new_array(chars),
                    LocalGet(1),
                    call!(KEY, "getKeyChar", "()C"),
                    LocalGet(1),
                    call!(KEY, "getWhen", "()J"),
                    LocalTee(8),
                ]);
                get!("lastTime", "J");
                c.push(I64Sub);
                get!("timeFactor", "J");
                c.extend([
                    LocalGet(2),
                    call!(TREE, "getLeadSelectionRow", "()I"),
                    LocalGet(3),
                    RefFunc(vf!(STR, "toCharArray", "()[C")),
                    RefFunc(l.call(
                        class,
                        &method(STR, "valueOf", "([C)Ljava/lang/String;"),
                        false,
                    )?),
                    Call(l.import(Import::SwingTreePrefix)),
                    LocalSet(5),
                    LocalSet(4),
                    LocalSet(6),
                    LocalSet(7),
                ]);
                put!("lastTime", "J", LocalGet(8));
                put!("typedString", STRING, LocalGet(7));
                put!("prefix", STRING, LocalGet(6));
                c.extend([LocalGet(2), LocalGet(6), LocalGet(4)]);
                forward!();
                c.extend([
                    call!(TREE, "getNextMatch", spec::NEXT),
                    LocalTee(7),
                    RefIsNull,
                    LocalGet(5),
                    I32And,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(6),
                    I32Const(0),
                ]);
                forward!();
                c.extend([
                    call!(TREE, "getNextMatch", spec::NEXT),
                    LocalSet(7),
                    End,
                    LocalGet(7),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(2),
                    LocalGet(7),
                    call!(TREE, "setSelectionPath", PATH_ARG),
                    LocalGet(2),
                    LocalGet(2),
                    LocalGet(7),
                    call!(TREE, "getRowForPath", ROW),
                    call!(TREE, "scrollRowToVisible", "(I)V"),
                    End,
                ]);
            }
        }
        _ => bail!("tree search {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
