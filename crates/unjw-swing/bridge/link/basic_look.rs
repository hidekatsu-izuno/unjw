//! Invoke overridable BasicLookAndFeel installation hooks on a fresh table.
use super::*;
use unjw_swing::{
    api::{
        action::ACTION,
        basic_look::{EVENT, TABLE, *},
        defaults::{GET, PUT},
        laf::{BASIC, DEFAULTS, MANAGER},
        resources::{COLOR, FONT},
    },
    defaults::{UIDefaults, Value as DefaultValue},
    plaf::basic::BasicLookAndFeel,
};
const E: BlockType = BlockType::Empty;
const R: BlockType = BlockType::Result(PAYLOAD);
const CLIP_API: &str = "javax/sound/sampled/Clip";
const CLIP_EVENT: &str = "javax/sound/sampled/LineEvent";
const LISTENER_REF: &str = "Ljavax/sound/sampled/LineListener;";
const INTERFACE: &str = "javax/swing/Action";
const AWT_COLOR: &str = "java/awt/Color";
const OBJECTS: &str = "[Ljava/lang/Object;";
const ACTION_MAP: &str = "javax/swing/plaf/ActionMapUIResource";
const AUDIO_API: &str = "javax/sound/sampled/AudioSystem";
const ACTION_EVENT: &str = "java/awt/event/ActionEvent";
const CANCEL: &str = "(Ljavax/sound/sampled/Clip;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k) = (m.class.as_str(), m.name.as_str());
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $k, $d),
                    matches!($t, INTERFACE | CLIP_API),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    macro_rules! ctor {
        ($t:expr,$d:expr,$id:expr) => {
            Call(
                l.construct(class, &method($t, "<init>", $d), $id, $id)?
                    .context("Basic L&F constructor")?,
            )
        };
    }
    macro_rules! abort {
        ($i:expr) => {
            c.extend([LocalGet($i), RefIsNull, If(E), Return, End])
        };
    }
    match k {
        "getDefaults" => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, DEFAULTS)?;
            c.extend([
                l.new_object(id),
                LocalTee(1),
                I32Const(610),
                F32Const(0.75.into()),
                ctor!(DEFAULTS, "(IF)V", id),
            ]);
            for hook in [
                "initClassDefaults",
                "initSystemColorDefaults",
                "initComponentDefaults",
            ] {
                c.extend([LocalGet(0), LocalGet(1), call!(BASIC, hook, TABLE)]);
            }
            c.push(LocalGet(1));
        }
        "initialize" => {}
        "uninitialize" => c.extend([
            LocalGet(0),
            RefNull(NULL_REF),
            call!(BASIC, "cancelCurrentSound", CANCEL),
        ]),
        "initClassDefaults"
        | "initSystemColorDefaults"
        | "initComponentDefaults"
        | "installKeybindings" => {
            let mut table = UIDefaults::default();
            match k {
                "installKeybindings" => {
                    if n == unjw_swing::api::desktop_property::GTK {
                        unjw_swing::internal::GTKKeybindings::install(&mut table);
                    } else {
                        unjw_swing::internal::WindowsKeybindings::install(&mut table);
                    }
                    locals.push(PAYLOAD);
                    c.extend([LocalGet(0), LocalSet(1)]);
                }
                "initClassDefaults" => BasicLookAndFeel::init_class_defaults(&mut table),
                "initSystemColorDefaults" => {
                    BasicLookAndFeel::init_system_color_defaults(&mut table)
                }
                _ => {
                    BasicLookAndFeel::init_system_color_defaults(&mut table);
                    BasicLookAndFeel::init_component_defaults(&mut table);
                }
            }
            let keys = table.keys().cloned().collect::<Vec<_>>();
            locals.extend([PAYLOAD, PAYLOAD]);
            let put = call!(DEFAULTS, "put", PUT);
            for name in keys {
                if k == "initComponentDefaults" && !name.contains('.') {
                    continue;
                }
                let Some(value) = table.get(&name) else {
                    continue;
                };
                c.extend([LocalGet(1), lit!(name)]);
                match value {
                    DefaultValue::Text(text) => c.push(lit!(text)),
                    DefaultValue::Boolean(b) => c.extend([
                        I32Const(i32::from(b)),
                        stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    ]),
                    DefaultValue::Integer(i) => c.extend([
                        I32Const(i),
                        stat!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                    ]),
                    DefaultValue::Color(rgb) => {
                        let id = l.allocate(class, COLOR)?;
                        c.extend([
                            l.new_object(id),
                            LocalTee(2),
                            I32Const(rgb as i32),
                            ctor!(COLOR, "(I)V", id),
                            LocalGet(2),
                        ]);
                    }
                    DefaultValue::Font {
                        family,
                        style,
                        size,
                    } => {
                        let id = l.allocate(class, FONT)?;
                        c.extend([
                            l.new_object(id),
                            LocalTee(2),
                            lit!(family),
                            I32Const(style),
                            I32Const(size),
                            ctor!(FONT, "(Ljava/lang/String;II)V", id),
                            LocalGet(2),
                        ]);
                    }
                    // BasicRootPaneUI passes this value to loadKeyBindings.
                    // Preserve the original strings in a flat Object[].
                    DefaultValue::KeyBindings(_)
                        if name == "RootPane.defaultButtonWindowKeyBindings" =>
                    {
                        let array = l.classes.load(OBJECTS)?;
                        let pairs: Vec<_> = include_str!("../../resources/basic-keys.tsv")
                            .lines()
                            .skip_while(|line| *line != "[RootPane.defaultButtonWindowKeyBindings]")
                            .skip(1)
                            .take_while(|line| !line.starts_with('['))
                            .flat_map(|line| line.split('\t'))
                            .collect();
                        c.extend([
                            I32Const(pairs.len() as i32),
                            l.new_array(array),
                            LocalSet(3),
                        ]);
                        for (i, text) in pairs.into_iter().enumerate() {
                            c.extend([
                                LocalGet(3),
                                cast(array),
                                I32Const(i as i32),
                                lit!(text),
                                ArraySet(array),
                            ]);
                        }
                        c.push(LocalGet(3));
                    }
                    DefaultValue::KeyBindings(bindings) => {
                        use unjw_swing::api::{
                            action::STROKE, defaults::PAIRS, lazy_defaults::INPUT,
                        };
                        let array = l.classes.load(OBJECTS)?;
                        let map = l.allocate(class, INPUT)?;
                        c.extend([
                            I32Const((bindings.len() * 2) as i32),
                            l.new_array(array),
                            LocalSet(3),
                        ]);
                        for (i, (stroke, action)) in bindings.iter().enumerate() {
                            c.extend([LocalGet(3), cast(array), I32Const((i * 2) as i32)]);
                            if let Some(ch) = stroke.key_char {
                                c.extend([
                                    I32Const(ch as i32),
                                    stat!(STROKE, "getKeyStroke", "(C)Ljavax/swing/KeyStroke;"),
                                ]);
                            } else {
                                c.extend([
                                    I32Const(stroke.key_code),
                                    I32Const(stroke.modifiers),
                                    I32Const(i32::from(stroke.on_key_release)),
                                    stat!(STROKE, "getKeyStroke", "(IIZ)Ljavax/swing/KeyStroke;"),
                                ]);
                            }
                            c.extend([
                                ArraySet(array),
                                LocalGet(3),
                                cast(array),
                                I32Const((i * 2 + 1) as i32),
                                lit!(action),
                                ArraySet(array),
                            ]);
                        }
                        c.extend([
                            l.new_object(map),
                            LocalTee(2),
                            LocalGet(3),
                            ctor!(INPUT, PAIRS, map),
                            LocalGet(2),
                        ]);
                    }
                    _ => bail!("unsupported basic default {name}"),
                }
                c.extend([put.clone(), Drop]);
            }
            if k == "initComponentDefaults" {
                use unjw_swing::api::resources::INSETS;
                use unjw_swing::api::table_header::paint::arrow;
                let inset = l.allocate(class, INSETS)?;
                c.extend([
                    l.new_object(inset),
                    LocalTee(2),
                    I32Const(2),
                    I32Const(2),
                    I32Const(2),
                    I32Const(2),
                    ctor!(INSETS, "(IIII)V", inset),
                ]);
                for name in [
                    "Menu",
                    "MenuItem",
                    "CheckBoxMenuItem",
                    "RadioButtonMenuItem",
                ] {
                    c.extend([
                        LocalGet(1),
                        lit!(format!("{name}.margin")),
                        LocalGet(2),
                        put.clone(),
                        Drop,
                    ]);
                }
                let ty = l.allocate(class, arrow::ICON)?;
                c.extend([
                    LocalGet(1),
                    lit!("Table.sortIconColor"),
                    LocalGet(1),
                    lit!("controlShadow"),
                    call!(DEFAULTS, "get", GET),
                    put.clone(),
                    Drop,
                ]);
                for (key, ascending) in [
                    ("Table.ascendingSortIcon", 1),
                    ("Table.descendingSortIcon", 0),
                ] {
                    c.extend([
                        l.new_object(ty),
                        LocalTee(2),
                        I32Const(ascending),
                        lit!("Table.sortIconColor"),
                        ctor!(arrow::ICON, arrow::KEY, ty),
                        LocalGet(1),
                        lit!(key),
                        LocalGet(2),
                        put.clone(),
                        Drop,
                    ]);
                }
            }
        }
        "loadSystemColors" => {
            let array = l.classes.load("[Ljava/lang/String;")?;
            let id = l.allocate(class, COLOR)?;
            locals.extend([ValType::I32, PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(4),
                LocalGet(2),
                cast(array),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(2),
                cast(array),
                LocalGet(4),
                ArrayGet(array),
                LocalSet(5),
                l.new_object(id),
                LocalSet(6),
                Block(E),
            ]);
            exceptions::open_catch(&mut c);
            let system = l.classes.load("java/awt/SystemColor")?;
            c.extend([
                LocalGet(6),
                LocalGet(3),
                If(R),
                Call(l.class_mirror(system).1),
                LocalGet(5),
                call!(
                    "java/lang/Class",
                    "getField",
                    "(Ljava/lang/String;)Ljava/lang/reflect/Field;"
                ),
                RefNull(NULL_REF),
                call!("java/lang/reflect/Field", "get", GET),
                Else,
                LocalGet(2),
                cast(array),
                LocalGet(4),
                I32Const(1),
                I32Add,
                ArrayGet(array),
                stat!(AWT_COLOR, "decode", "(Ljava/lang/String;)Ljava/awt/Color;"),
                End,
                ctor!(COLOR, "(Ljava/awt/Color;)V", id),
                Br(2),
            ]);
            exceptions::close_catch(&mut c);
            c.extend([
                LocalTee(7),
                RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/Exception")?)),
                I32Eqz,
                If(E),
                LocalGet(7),
                Throw(exceptions::TAG),
                End,
                LocalGet(6),
                I32Const(0),
                ctor!(COLOR, "(I)V", id),
                End,
                LocalGet(1),
                LocalGet(5),
                LocalGet(6),
                call!(DEFAULTS, "put", PUT),
                Drop,
                LocalGet(4),
                I32Const(2),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
            ]);
        }
        "getAudioActionMap" => {
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            let arr = l.classes.load(OBJECTS)?;
            let id = l.allocate(class, ACTION_MAP)?;
            c.extend([
                lit!("AuditoryCues.actionMap"),
                stat!(MANAGER, "get", GET),
                LocalTee(1),
                RefIsNull,
                If(E),
                lit!("AuditoryCues.cueList"),
                stat!(MANAGER, "get", GET),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                l.new_object(id),
                LocalTee(1),
                ctor!(ACTION_MAP, "()V", id),
                LocalGet(2),
                cast(arr),
                ArrayLen,
                LocalSet(3),
                Block(E),
                Loop(E),
                LocalGet(3),
                I32Eqz,
                BrIf(1),
                LocalGet(1),
                LocalGet(2),
                cast(arr),
                LocalGet(3),
                I32Const(1),
                I32Sub,
                LocalTee(3),
                ArrayGet(arr),
                LocalGet(0),
                LocalGet(2),
                cast(arr),
                LocalGet(3),
                ArrayGet(arr),
                call!(BASIC, "createAudioAction", CREATE),
                call!(
                    ACTION_MAP,
                    "put",
                    "(Ljava/lang/Object;Ljavax/swing/Action;)V"
                ),
                Br(0),
                End,
                End,
                End,
                stat!(
                    MANAGER,
                    "getLookAndFeelDefaults",
                    "()Ljavax/swing/UIDefaults;"
                ),
                lit!("AuditoryCues.actionMap"),
                LocalGet(1),
                call!(DEFAULTS, "put", PUT),
                Drop,
                End,
                LocalGet(1),
            ]);
        }
        "createAudioAction" => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, AUDIO)?;
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(E),
                RefNull(NULL_REF),
                Return,
                End,
                l.new_object(id),
                LocalTee(2),
                LocalGet(0),
                LocalGet(1),
                LocalGet(1),
                stat!(MANAGER, "get", GET),
                ctor!(AUDIO, AUDIO_INIT, id),
                LocalGet(2),
            ]);
        }
        "playSound" => {
            abort!(1);
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]);
            let arr = l.classes.load(OBJECTS)?;
            let event = l.allocate(class, ACTION_EVENT)?;
            c.extend([
                lit!("AuditoryCues.playList"),
                stat!(MANAGER, "get", GET),
                LocalSet(2),
            ]);
            abort!(2);
            c.extend([
                LocalGet(1),
                lit!("Name"),
                call!(
                    INTERFACE,
                    "getValue",
                    "(Ljava/lang/String;)Ljava/lang/Object;"
                ),
                LocalSet(3),
                Block(E),
                Loop(E),
                LocalGet(4),
                LocalGet(2),
                cast(arr),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(2),
                cast(arr),
                LocalGet(4),
                ArrayGet(arr),
                LocalGet(3),
                stat!(
                    "java/util/Objects",
                    "equals",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Z"
                ),
                If(E),
                l.new_object(event),
                LocalTee(5),
                LocalGet(0),
                I32Const(1001),
                LocalGet(3),
                ctor!(
                    ACTION_EVENT,
                    "(Ljava/lang/Object;ILjava/lang/String;)V",
                    event
                ),
                LocalGet(1),
                LocalGet(5),
                call!(INTERFACE, "actionPerformed", EVENT),
                Return,
                End,
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
            ]);
        }
        "<init>" => {
            let parent = l.classes.load(ACTION)?;
            let init = l
                .construct(
                    class,
                    &method(ACTION, "<init>", "(Ljava/lang/String;)V"),
                    parent,
                    class,
                )?
                .context("audio action parent")?;
            c.extend([LocalGet(0), LocalGet(2), Call(init)]);
            put!("owner", OWNER, LocalGet(1));
            put!("audioResource", "Ljava/lang/String;", LocalGet(3));
        }
        "actionPerformed" => {
            locals.extend([PAYLOAD; 4]);
            let stream = l.allocate(class, "java/io/ByteArrayInputStream")?;
            let owner = l.classes.load(BASIC)?;
            let bytes = l.classes.load("[B")?;
            get!("owner", OWNER);
            c.push(LocalSet(2));
            exceptions::open_catch(&mut c);
            get!("audioBuffer", "[B");
            c.extend([LocalTee(3), RefIsNull, If(E)]);
            get!("audioResource", "Ljava/lang/String;");
            c.push(LocalSet(4));
            abort!(4);
            c.extend([
                LocalGet(2),
                call!("java/lang/Object", "getClass", "()Ljava/lang/Class;"),
                LocalGet(4),
                call!(
                    "java/lang/Class",
                    "getResourceAsStream",
                    "(Ljava/lang/String;)Ljava/io/InputStream;"
                ),
                LocalSet(5),
            ]);
            abort!(5);

            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            super::lazy_defaults::read_resource(l, class, 5, 6, &mut c)?;
            c.extend([
                LocalSet(3),
                LocalGet(3),
                cast(bytes),
                ArrayLen,
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
            put!("audioBuffer", "[B", LocalGet(3));
            c.extend([
                End,
                LocalGet(2),
                RefNull(NULL_REF),
                call!(BASIC, "cancelCurrentSound", CANCEL),
                l.new_object(stream),
                LocalTee(4),
                LocalGet(3),
                ctor!("java/io/ByteArrayInputStream", "([B)V", stream),
                LocalGet(4),
                stat!(
                    AUDIO_API,
                    "getAudioInputStream",
                    "(Ljava/io/InputStream;)Ljavax/sound/sampled/AudioInputStream;"
                ),
                LocalSet(4),
                stat!(AUDIO_API, "getClip", "()Ljavax/sound/sampled/Clip;"),
                LocalTee(5),
                LocalGet(4),
                call!(
                    CLIP_API,
                    "open",
                    "(Ljavax/sound/sampled/AudioInputStream;)V"
                ),
                LocalGet(5),
                LocalGet(0),
                call!(
                    CLIP_API,
                    "addLineListener",
                    "(Ljavax/sound/sampled/LineListener;)V"
                ),
                LocalGet(2),
                cast(owner),
                LocalGet(5),
                store(owner, slot(l, class, m, BASIC, "clipPlaying", CLIP)?),
                LocalGet(2),
                cast(owner),
                LocalGet(0),
                store(
                    owner,
                    slot(l, class, m, BASIC, "clipListener", LISTENER_REF)?,
                ),
                LocalGet(5),
                call!(CLIP_API, "start", "()V"),
                Return,
            ]);
            exceptions::close_catch(&mut c);
            c.extend([
                LocalTee(4),
                RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/Exception")?)),
                I32Eqz,
                If(E),
                LocalGet(4),
                Throw(exceptions::TAG),
                End,
            ]);
        }
        "update" => {
            let ty = "javax/sound/sampled/LineEvent$Type";
            let id = l.classes.load(ty)?;
            let stop = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: ty.into(),
                        name: "STOP".into(),
                        descriptor: "Ljavax/sound/sampled/LineEvent$Type;".into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([
                Call(l.initialize(id)),
                LocalGet(1),
                call!(
                    CLIP_EVENT,
                    "getType",
                    "()Ljavax/sound/sampled/LineEvent$Type;"
                ),
                GlobalGet(stop),
                RefEq,
                If(E),
            ]);
            get!("owner", OWNER);
            c.extend([
                LocalGet(1),
                call!(CLIP_EVENT, "getLine", "()Ljavax/sound/sampled/Line;"),
                call!(BASIC, "cancelCurrentSound", CANCEL),
                End,
            ]);
        }
        "cancelCurrentSound" => {
            locals.push(PAYLOAD);
            get!("clipPlaying", CLIP);
            c.push(LocalSet(2));
            abort!(2);
            c.extend([
                LocalGet(1),
                RefIsNull,
                LocalGet(1),
                LocalGet(2),
                RefEq,
                I32Or,
                If(E),
            ]);
            put!("clipPlaying", CLIP, RefNull(NULL_REF));
            c.push(LocalGet(2));
            get!("clipListener", LISTENER_REF);
            c.push(call!(
                CLIP_API,
                "removeLineListener",
                "(Ljavax/sound/sampled/LineListener;)V"
            ));
            put!("clipListener", LISTENER_REF, RefNull(NULL_REF));
            c.extend([LocalGet(2), call!(CLIP_API, "close", "()V"), End]);
        }
        _ => bail!("unexpected basic look operation {n}.{k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
