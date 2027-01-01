//! Keep the application-provided Action and KeyStroke objects in the guest
//! heap. Parent lookup is virtual, so custom implementations work as parents.
use super::*;
use unjw_swing::api::{
    look_keys, maps, table_component as drop_api,
    text::TEXT_COMPONENT as TEXT,
    text_keys::{
        ACTION, ACTION_WRAPPER, ADD, ADD_MAP, BIAS, BY_NAME, DEFAULT, FOCUS, INIT, INSETS, KEY,
        LOCATION, LOCATION_REF, MAP, MAP_REF, MARKER, NAME, WRAP_INIT, WRAPPER,
    },
};
const E: BlockType = BlockType::Empty;
const ACT: &str = "javax/swing/Action";
const COMPONENT: &str = "javax/swing/JComponent";
const HASH: &str = "java/util/HashMap";
const TABLE: &str = "java/util/Hashtable";
const TABLE_REF: &str = "Ljava/util/Hashtable;";
const ENUM: &str = "java/util/Enumeration";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
const PROP: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
const STROKES: &str = "[Ljavax/swing/KeyStroke;";
const ACTIONS: &str = "[Ljavax/swing/Action;";
const LIST: &str = "java/util/ArrayList";
const SB: &str = "java/lang/StringBuilder";
const STRING: &str = "()Ljava/lang/String;";
const APPEND: &str = "(Ljava/lang/String;)Ljava/lang/StringBuilder;";
const OBJECT: &str = "(Ljava/lang/Object;)Ljava/lang/StringBuilder;";
const USER_ACTION: &str = "javax/swing/text/DefaultEditorKit$DefaultKeyTypedAction";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if !matches!(k, "<clinit>" | "addKeymap" | "removeKeymap" | "loadKeymap") && d != BY_NAME {
        nonnull(0, l, &mut c);
    }
    macro_rules! get {
        ($key:expr,$sig:expr) => {
            field(class, read_slot(l, class, m, n, $key, $sig)?, 0, &mut c)
        };
    }
    macro_rules! put {($key:expr,$sig:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,n,$key,$sig)?)])}}
    macro_rules! call {
        ($owner:expr,$key:expr,$sig:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($owner, $key, $sig),
                    matches!($owner, MAP | ACT | ENUM),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($owner:expr,$key:expr,$sig:expr) => {
            Call(l.call(class, &method($owner, $key, $sig), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new {($ty:expr,$sig:expr,$id:expr $(,$v:expr)*)=>{{
let ty=l.allocate(class,$ty)?;
let init=l.construct(class,&method($ty,"<init>",$sig),ty,ty)?.with_context(||format!("text keymap state {}",$ty))?;
c.extend([Call(l.initialize(ty)),l.new_object(ty),LocalTee($id),$($v,)*Call(init)]);
}}}
    macro_rules! registry {
        () => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: DEFAULT.into(),
                    name: "registry".into(),
                    descriptor: "Ljava/util/HashMap;".into(),
                },
                true,
                k == "<clinit>",
            )?
            .index
        };
    }
    macro_rules! keymap {
        () => {{
            let id = l.classes.load(DEFAULT)?;
            c.extend([Call(l.initialize(id)), GlobalGet(registry!())]);
        }};
    }
    match (n, k) {
        (DEFAULT, "<clinit>") => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            new!(HASH, "()V", 0);
            c.extend([LocalGet(0), GlobalSet(registry!())]);
            new!(DEFAULT, INIT, 1, lit!("default"), RefNull(NULL_REF));
            new!(USER_ACTION, "()V", 2);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(MAP, "setDefaultAction", "(Ljavax/swing/Action;)V"),
                LocalGet(0),
                lit!("default"),
                LocalGet(1),
                call!(HASH, "put", PUT),
                Drop,
            ]);
        }
        (DEFAULT, "<init>") => {
            locals.push(PAYLOAD);
            put!("nm", NAME, LocalGet(1));
            put!("parent", MAP_REF, LocalGet(2));
            new!(TABLE, "()V", 3);
            put!("bindings", TABLE_REF, LocalGet(3));
        }
        (DEFAULT, "getName") => get!("nm", NAME),
        (DEFAULT, "getResolveParent") => get!("parent", MAP_REF),
        (DEFAULT, "setResolveParent") => put!("parent", MAP_REF, LocalGet(1)),
        (DEFAULT, "setDefaultAction") => put!("defaultAction", ACTION, LocalGet(1)),
        (DEFAULT, "getDefaultAction" | "getAction") => {
            let temp = if k == "getAction" { 2 } else { 1 };
            locals.push(PAYLOAD);
            if temp == 2 {
                get!("bindings", TABLE_REF);
                c.extend([LocalGet(1), call!(TABLE, "get", GET)]);
            } else {
                get!("defaultAction", ACTION);
            }
            c.extend([LocalTee(temp), RefIsNull, If(E)]);
            get!("parent", MAP_REF);
            c.extend([LocalTee(temp), RefIsNull, I32Eqz, If(E), LocalGet(temp)]);
            if temp == 2 {
                c.push(LocalGet(1));
            }
            c.extend([call!(MAP, k, d), Return, End, End, LocalGet(temp)]);
        }
        (DEFAULT, "addActionForKeyStroke") => {
            get!("bindings", TABLE_REF);
            c.extend([LocalGet(1), LocalGet(2), call!(TABLE, "put", PUT), Drop]);
        }
        (DEFAULT, "isLocallyDefined") => {
            get!("bindings", TABLE_REF);
            c.extend([
                LocalGet(1),
                call!(TABLE, "containsKey", "(Ljava/lang/Object;)Z"),
            ]);
        }
        (DEFAULT, "removeKeyStrokeBinding") => {
            get!("bindings", TABLE_REF);
            c.extend([LocalGet(1), call!(TABLE, "remove", GET), Drop]);
        }
        (DEFAULT, "removeBindings") => {
            get!("bindings", TABLE_REF);
            c.push(call!(TABLE, "clear", "()V"));
        }
        (DEFAULT, "getBoundKeyStrokes" | "getBoundActions") => {
            let keys = k == "getBoundKeyStrokes";
            let array = l.classes.load(if keys { STROKES } else { ACTIONS })?;
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            get!("bindings", TABLE_REF);
            c.extend([call!(TABLE, "size", "()I"), l.new_array(array), LocalSet(1)]);
            get!("bindings", TABLE_REF);
            c.extend([
                call!(
                    TABLE,
                    if keys { "keys" } else { "elements" },
                    "()Ljava/util/Enumeration;"
                ),
                LocalSet(2),
                Block(E),
                Loop(E),
                LocalGet(2),
                call!(ENUM, "hasMoreElements", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(1),
                cast(array),
                LocalGet(3),
                LocalGet(2),
                call!(ENUM, "nextElement", "()Ljava/lang/Object;"),
                ArraySet(array),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
                LocalGet(1),
            ]);
        }
        (DEFAULT, "getKeyStrokesForAction") => {
            let arr = l.classes.load(STROKES)?;
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, ValType::I32]);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
            new!(LIST, "()V", 2);
            for parent in [false, true] {
                if parent {
                    get!("parent", MAP_REF);
                    c.extend([
                        LocalTee(3),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(3),
                        LocalGet(1),
                        call!(MAP, k, d),
                        LocalTee(3),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                    ]);
                } else {
                    c.extend([
                        LocalGet(0),
                        call!(MAP, "getBoundKeyStrokes", "()[Ljavax/swing/KeyStroke;"),
                        LocalSet(3),
                    ]);
                }
                c.extend([
                    I32Const(0),
                    LocalSet(4),
                    Block(E),
                    Loop(E),
                    LocalGet(4),
                    LocalGet(3),
                    cast(arr),
                    ArrayLen,
                    I32GeU,
                    BrIf(1),
                    LocalGet(3),
                    cast(arr),
                    LocalGet(4),
                    ArrayGet(arr),
                    LocalSet(5),
                    LocalGet(0),
                    LocalGet(5),
                ]);
                if parent {
                    c.extend([
                        call!(MAP, "isLocallyDefined", "(Ljavax/swing/KeyStroke;)Z"),
                        I32Eqz,
                    ]);
                } else {
                    c.extend([
                        call!(
                            MAP,
                            "getAction",
                            "(Ljavax/swing/KeyStroke;)Ljavax/swing/Action;"
                        ),
                        LocalGet(1),
                        RefEq,
                    ]);
                }
                c.extend([
                    If(E),
                    LocalGet(2),
                    LocalGet(5),
                    call!(LIST, "add", "(Ljava/lang/Object;)Z"),
                    Drop,
                    End,
                    LocalGet(4),
                    I32Const(1),
                    I32Add,
                    LocalSet(4),
                    Br(0),
                    End,
                    End,
                ]);
                if parent {
                    c.extend([End, End]);
                }
            }
            c.extend([
                LocalGet(2),
                call!(LIST, "size", "()I"),
                LocalTee(6),
                I32Eqz,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                LocalGet(2),
                LocalGet(6),
                l.new_array(arr),
                call!(LIST, "toArray", "([Ljava/lang/Object;)[Ljava/lang/Object;"),
            ]);
        }
        (TEXT, "addKeymap") => {
            locals.push(PAYLOAD);
            new!(DEFAULT, INIT, 2, LocalGet(0), LocalGet(1));
            c.extend([LocalGet(0), RefIsNull, I32Eqz, If(E)]);
            keymap!();
            c.extend([
                LocalGet(0),
                LocalGet(2),
                call!(HASH, "put", PUT),
                Drop,
                End,
                LocalGet(2),
            ]);
        }
        (TEXT, "getKeymap" | "removeKeymap") if d == BY_NAME => {
            keymap!();
            c.extend([
                LocalGet(0),
                call!(HASH, if k == "getKeymap" { "get" } else { "remove" }, GET),
            ]);
        }
        (TEXT, "loadKeymap") => {
            let actions = l.classes.load(ACTIONS)?;
            let keys = l.classes.load(look_keys::ARRAY)?;
            let binding = l.classes.load(look_keys::BINDING)?;
            locals.extend([PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD]);
            new!(TABLE, "()V", 3);
            for (source, ty) in [(2, actions), (1, keys)] {
                c.extend([
                    I32Const(0),
                    LocalSet(4),
                    Block(E),
                    Loop(E),
                    LocalGet(4),
                    LocalGet(source),
                    cast(ty),
                    ArrayLen,
                    I32GeU,
                    BrIf(1),
                    LocalGet(source),
                    cast(ty),
                    LocalGet(4),
                    ArrayGet(ty),
                    LocalSet(5),
                    LocalGet(3),
                ]);
                if source == 2 {
                    c.extend([
                        LocalGet(5),
                        lit!("Name"),
                        call!(ACT, "getValue", "(Ljava/lang/String;)Ljava/lang/Object;"),
                        LocalTee(6),
                        RefIsNull,
                        If(BlockType::Result(PAYLOAD)),
                        lit!(""),
                        Else,
                        LocalGet(6),
                        End,
                        LocalGet(5),
                        call!(TABLE, "put", PUT),
                        Drop,
                    ]);
                } else {
                    field(
                        binding,
                        read_slot(l, class, m, look_keys::BINDING, "actionName", NAME)?,
                        5,
                        &mut c,
                    );
                    c.extend([
                        call!(TABLE, "get", GET),
                        LocalTee(6),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(0),
                    ]);
                    field(
                        binding,
                        read_slot(l, class, m, look_keys::BINDING, "key", KEY)?,
                        5,
                        &mut c,
                    );
                    c.extend([LocalGet(6), call!(MAP, "addActionForKeyStroke", ADD), End]);
                }
                c.extend([
                    LocalGet(4),
                    I32Const(1),
                    I32Add,
                    LocalSet(4),
                    Br(0),
                    End,
                    End,
                ]);
            }
        }
        (TEXT, "getKeymap") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("keymapSet", "Z");
            c.extend([I32Eqz, If(E)]);
            c.extend([lit!("BasicTextFieldUI"), LocalSet(1)]);
            for (ty, name) in [
                ("javax/swing/JTextArea", "BasicTextAreaUI"),
                ("javax/swing/JPasswordField", "BasicPasswordFieldUI"),
                (
                    "javax/swing/JFormattedTextField",
                    "BasicFormattedTextFieldUI",
                ),
                ("javax/swing/JEditorPane", "BasicEditorPaneUI"),
                ("javax/swing/JTextPane", "BasicTextPaneUI"),
            ] {
                let id = l.classes.load(ty)?;
                c.extend([
                    LocalGet(0),
                    RefTestNonNull(HeapType::Concrete(id)),
                    If(E),
                    lit!(name),
                    LocalSet(1),
                    End,
                ]);
            }
            c.extend([
                LocalGet(1),
                stat!(TEXT, "getKeymap", BY_NAME),
                LocalTee(2),
                RefIsNull,
                If(E),
                LocalGet(1),
                lit!("default"),
                stat!(TEXT, "getKeymap", BY_NAME),
                stat!(TEXT, "addKeymap", ADD_MAP),
                LocalSet(2),
                End,
            ]);
            put!("keymapSet", "Z", I32Const(1));
            put!("keymap", MAP_REF, LocalGet(2));
            c.push(End);
            get!("keymap", MAP_REF);
        }
        (TEXT, "getMargin") => get!("margin", INSETS),
        (TEXT, "setMargin" | "setKeymap") => {
            let keys = k == "setKeymap";
            let (key, sig) = if keys {
                ("keymap", MAP_REF)
            } else {
                ("margin", INSETS)
            };
            locals.push(PAYLOAD);
            if keys {
                c.extend([
                    LocalGet(0),
                    call!(TEXT, "getKeymap", "()Ljavax/swing/text/Keymap;"),
                ]);
            } else {
                get!(key, sig);
            }
            c.push(LocalSet(2));
            put!(key, sig, LocalGet(1));
            c.extend([
                LocalGet(0),
                lit!(key),
                LocalGet(2),
                LocalGet(1),
                call!("java/awt/Component", "firePropertyChange", PROP),
            ]);
            if keys {
                locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
                for (base, wrapper, obtain) in [
                    (maps::INPUT, WRAPPER, "getInputMap"),
                    (maps::ACTION_MAP, ACTION_WRAPPER, "getActionMap"),
                ] {
                    let id = l.allocate(class, wrapper)?;
                    let parent = format!("()L{base};");
                    let set = format!("(L{base};)V");
                    c.extend([
                        LocalGet(0),
                        call!(COMPONENT, obtain, &parent),
                        LocalTee(3),
                        LocalTee(4),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        Block(E),
                        Loop(E),
                        LocalGet(4),
                        RefIsNull,
                        BrIf(1),
                        LocalGet(4),
                        RefTestNonNull(HeapType::Concrete(id)),
                        BrIf(1),
                        LocalGet(4),
                        LocalTee(5),
                        call!(base, "getParent", &parent),
                        LocalSet(4),
                        Br(0),
                        End,
                        End,
                        LocalGet(4),
                        RefIsNull,
                        If(E),
                        LocalGet(3),
                        LocalTee(5),
                        call!(base, "getParent", &parent),
                        LocalSet(4),
                        Else,
                        LocalGet(4),
                        LocalGet(3),
                        RefEq,
                        If(E),
                        LocalGet(3),
                        LocalSet(5),
                        RefNull(NULL_REF),
                        LocalSet(4),
                        Else,
                        LocalGet(4),
                        call!(base, "getParent", &parent),
                        LocalSet(4),
                        End,
                        End,
                        LocalGet(1),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                    ]);
                    new!(wrapper, WRAP_INIT, 6, LocalGet(1));
                    c.extend([
                        LocalGet(6),
                        LocalGet(4),
                        call!(base, "setParent", &set),
                        LocalGet(6),
                        LocalSet(4),
                        End,
                        LocalGet(5),
                        LocalGet(4),
                        call!(base, "setParent", &set),
                        End,
                    ]);
                }
            } else {
                c.extend([
                    LocalGet(0),
                    call!("java/awt/Component", "invalidate", "()V"),
                ]);
            }
        }
        (TEXT, "getFocusAccelerator") => get!("focusAccelerator", "C"),
        (TEXT, "setFocusAccelerator") => {
            locals.push(ValType::I32);
            get!("focusAccelerator", "C");
            c.extend([
                LocalSet(2),
                LocalGet(1),
                stat!("java/lang/Character", "toUpperCase", "(C)C"),
                LocalSet(1),
            ]);
            put!("focusAccelerator", "C", LocalGet(1));
            for name in [FOCUS, "focusAccelerator"] {
                c.extend([
                    LocalGet(0),
                    lit!(name),
                    LocalGet(2),
                    LocalGet(1),
                    call!(COMPONENT, "firePropertyChange", "(Ljava/lang/String;CC)V"),
                ]);
            }
        }
        (TEXT, "getDragEnabled") => get!("dragEnabled", "Z"),
        (TEXT, "setDragEnabled") => {
            c.extend([
                LocalGet(1),
                If(E),
                stat!("java/awt/GraphicsEnvironment", "isHeadless", "()Z"),
                If(E),
            ]);
            throw(
                Builtin::Desktop(crate::wasm::bytecode::desktop::Class::HeadlessException),
                l,
                &mut c,
            );
            c.extend([End, End]);
            put!("dragEnabled", "Z", LocalGet(1));
        }
        (TEXT, "getDropLocation") => get!("dropLocation", LOCATION_REF),
        (TEXT, "getDropMode") => {
            get!("dropMode", drop_api::DROP_TYPE);
            c.extend([RefIsNull, If(E)]);
            let ty = l.classes.load(drop_api::DROP_MODE)?;
            c.extend([
                Call(l.initialize(ty)),
                GlobalGet(super::sorter::enum_field(
                    l,
                    class,
                    m,
                    drop_api::DROP_MODE,
                    "USE_SELECTION",
                )?),
                Return,
                End,
            ]);
            get!("dropMode", drop_api::DROP_TYPE);
        }
        (TEXT, "setDropMode") => {
            let ty = l.classes.load(drop_api::DROP_MODE)?;
            c.push(Call(l.initialize(ty)));
            for key in ["USE_SELECTION", "INSERT"] {
                c.extend([
                    LocalGet(1),
                    GlobalGet(super::sorter::enum_field(
                        l,
                        class,
                        m,
                        drop_api::DROP_MODE,
                        key,
                    )?),
                    RefEq,
                ]);
            }
            c.extend([I32Or, I32Eqz, If(E)]);
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.push(End);
            put!("dropMode", drop_api::DROP_TYPE, LocalGet(1));
        }
        (LOCATION, "<init>") => {
            let base = l.classes.load(drop_api::DROP)?;
            let init = l
                .construct(
                    class,
                    &method(drop_api::DROP, "<init>", drop_api::POINT),
                    base,
                    class,
                )?
                .context("text drop location")?;
            c.extend([LocalGet(0), LocalGet(1), Call(init)]);
            put!("index", "I", LocalGet(2));
            put!("bias", BIAS, LocalGet(3));
        }
        (LOCATION, "getIndex") => get!("index", "I"),
        (LOCATION, "getBias") => get!("bias", BIAS),
        (DEFAULT | LOCATION, "toString") => {
            locals.push(PAYLOAD);
            new!(SB, "()V", 1);
            c.push(LocalGet(1));
            if n == DEFAULT {
                c.extend([lit!("Keymap["), call!(SB, "append", APPEND)]);
                get!("nm", NAME);
                c.extend([
                    call!(SB, "append", APPEND),
                    lit!("]"),
                    call!(SB, "append", APPEND),
                ]);
                get!("bindings", TABLE_REF);
                c.push(call!(SB, "append", OBJECT));
            } else {
                c.extend([
                    lit!("javax.swing.text.JTextComponent$DropLocation[dropPoint="),
                    call!(SB, "append", APPEND),
                    LocalGet(0),
                    call!(drop_api::DROP, "getDropPoint", drop_api::GET_POINT),
                    call!(SB, "append", OBJECT),
                    lit!(",index="),
                    call!(SB, "append", APPEND),
                ]);
                get!("index", "I");
                c.extend([
                    call!(SB, "append", "(I)Ljava/lang/StringBuilder;"),
                    lit!(",bias="),
                    call!(SB, "append", APPEND),
                ]);
                get!("bias", BIAS);
                c.extend([
                    call!(SB, "append", OBJECT),
                    lit!("]"),
                    call!(SB, "append", APPEND),
                ]);
            }
            c.push(call!(SB, "toString", STRING));
        }
        (WRAPPER | ACTION_WRAPPER, _) => {
            let input = n == WRAPPER;
            let base = if input { maps::INPUT } else { maps::ACTION_MAP };
            macro_rules! marker {
                () => {
                    l.field(
                        class,
                        m,
                        &FieldRef {
                            class: WRAPPER.into(),
                            name: "DefaultActionKey".into(),
                            descriptor: MARKER.into(),
                        },
                        true,
                        k == "<clinit>",
                    )?
                    .index
                };
            }
            macro_rules! parent {
                () => {
                    Call(l.special_call(class, &method(base, k, d), false)?.0)
                };
            }
            match k {
                "<clinit>" => {
                    locals.push(PAYLOAD);
                    let object = l.allocate(class, "java/lang/Object")?;
                    c.extend([l.new_object(object), LocalSet(0)]);
                    c.extend([LocalGet(0), GlobalSet(marker!())]);
                }
                "<init>" => {
                    let ty = l.classes.load(base)?;
                    let init = l
                        .construct(class, &method(base, "<init>", "()V"), ty, class)?
                        .context("keymap parent")?;
                    c.extend([LocalGet(0), Call(init)]);
                    put!("keymap", MAP_REF, LocalGet(1));
                }
                "get" => {
                    locals.push(PAYLOAD);
                    let id = l.classes.load(WRAPPER)?;
                    c.push(Call(l.initialize(id)));
                    if input {
                        get!("keymap", MAP_REF);
                        c.extend([
                            LocalGet(1),
                            call!(
                                MAP,
                                "getAction",
                                "(Ljavax/swing/KeyStroke;)Ljavax/swing/Action;"
                            ),
                            LocalTee(2),
                            RefIsNull,
                            I32Eqz,
                            If(E),
                            LocalGet(2),
                            Return,
                            End,
                        ]);
                    }
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        parent!(),
                        LocalTee(2),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(2),
                        Return,
                        End,
                        LocalGet(1),
                    ]);
                    if input {
                        c.extend([
                            call!("javax/swing/KeyStroke", "getKeyChar", "()C"),
                            I32Const(65535),
                            I32Ne,
                            If(E),
                        ]);
                        get!("keymap", MAP_REF);
                        c.extend([
                            call!(MAP, "getDefaultAction", "()Ljavax/swing/Action;"),
                            RefIsNull,
                            I32Eqz,
                            If(E),
                            GlobalGet(marker!()),
                            Return,
                            End,
                            End,
                        ]);
                    } else {
                        c.extend([GlobalGet(marker!()), RefEq, If(E)]);
                        get!("keymap", MAP_REF);
                        c.extend([
                            call!(MAP, "getDefaultAction", "()Ljavax/swing/Action;"),
                            Return,
                            End,
                            LocalGet(1),
                            RefTestNonNull(HeapType::Concrete(l.classes.load(ACT)?)),
                            If(E),
                            LocalGet(1),
                            Return,
                            End,
                        ]);
                    }
                    c.push(RefNull(NULL_REF));
                }
                "keys" | "size" => {
                    let arr = l.classes.load(if input {
                        STROKES
                    } else {
                        "[Ljava/lang/Object;"
                    })?;
                    let bound = l.classes.load(if input { STROKES } else { ACTIONS })?;
                    locals.extend([
                        PAYLOAD,
                        PAYLOAD,
                        ValType::I32,
                        ValType::I32,
                        ValType::I32,
                        PAYLOAD,
                    ]);
                    get!("keymap", MAP_REF);
                    c.push(if input {
                        call!(MAP, "getBoundKeyStrokes", "()[Ljavax/swing/KeyStroke;")
                    } else {
                        call!(MAP, "getBoundActions", "()[Ljavax/swing/Action;")
                    });
                    c.extend([
                        LocalTee(2),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(2),
                        cast(bound),
                        ArrayLen,
                        LocalSet(4),
                        End,
                    ]);
                    if !input {
                        get!("keymap", MAP_REF);
                        c.extend([
                            call!(MAP, "getDefaultAction", "()Ljavax/swing/Action;"),
                            RefIsNull,
                            I32Eqz,
                            LocalSet(5),
                        ]);
                    }
                    c.extend([LocalGet(0), parent!()]);
                    if k == "size" {
                        c.extend([LocalGet(4), I32Add, LocalGet(5), I32Add]);
                    } else {
                        c.extend([
                            LocalTee(1),
                            RefIsNull,
                            I32Eqz,
                            If(E),
                            LocalGet(1),
                            cast(arr),
                            ArrayLen,
                            LocalSet(3),
                            End,
                            LocalGet(3),
                            LocalGet(4),
                            I32Add,
                            LocalGet(5),
                            I32Add,
                            l.new_array(arr),
                            LocalSet(6),
                        ]);
                        for (id, ty, len, at) in
                            [(1, arr, 3, I32Const(0)), (2, bound, 4, LocalGet(3))]
                        {
                            c.extend([
                                LocalGet(len),
                                If(E),
                                LocalGet(6),
                                cast(arr),
                                at,
                                LocalGet(id),
                                cast(ty),
                                I32Const(0),
                                LocalGet(len),
                                W::ArrayCopy {
                                    array_type_index_dst: arr,
                                    array_type_index_src: ty,
                                },
                                End,
                            ]);
                        }
                        if !input {
                            let id = l.classes.load(WRAPPER)?;
                            c.extend([
                                LocalGet(5),
                                If(E),
                                Call(l.initialize(id)),
                                LocalGet(6),
                                cast(arr),
                                LocalGet(3),
                                LocalGet(4),
                                I32Add,
                                GlobalGet(marker!()),
                                ArraySet(arr),
                                End,
                            ]);
                        }
                        c.push(LocalGet(6));
                    }
                }
                _ => bail!("unexpected keymap wrapper {m:?}"),
            }
        }
        _ => bail!("unknown text keymap operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
