//! Guest caret, selection callbacks and document tracking. Keep the active caret
//! and filters in the heap so application implementations can intercept edits.
use super::*;
mod visual;
use unjw_swing::api::{
    UTILITIES,
    caret::{
        API, BASIC, BIAS_TYPE, BYPASS, CT, DEF, DEFAULT, DOC_CHANGE, DOC_HANDLER, EDITOR, FB,
        FB_TYPE, FILTER_STEP, FIRE, GET, GET_NAV, HANDLER, INIT_OWNER, INSTALL, MUTABLE, NAV,
        NAV_TYPE, NEXT_VISUAL, NOTIFY, NOTIFY_ARRAY, POINT, RELAY, SET, STEP,
    },
    events::{CARET, REGISTRY},
    jlist::BIAS,
    laf::TEXT_DELEGATE,
    spinner::{CHANGE_DESC, GET_LISTENERS, REG_TYPE},
    text::{DOC, DOC_EVENT, GET_DOC, TEXT_COMPONENT as TEXT},
};
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const STR: &str = "java/lang/String";
fn lit<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let name = m.class.as_str();
    let key = m.name.as_str();
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($o, $k, $d),
                    matches!($o, API | NOTIFY | DOC | DOC_EVENT),
                )?
                .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, name, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put{($k:expr,$d:expr,$($x:expr),+)=>{c.extend([LocalGet(0),cast(class),$($x,)+store(class,slot(l,class,m,name,$k,$d)?)])};}
    macro_rules! make{($ty:expr,$sig:expr,$i:expr $(,$x:expr)*)=>{{let id=l.allocate(class,$ty)?;let init=l.construct(class,&method($ty,"<init>",$sig),id,id)?.context("caret dependency")?;c.extend([l.new_object(id),LocalTee($i),$($x,)*Call(init)]);}};}
    macro_rules! parent{($ty:expr,$sig:expr $(,$x:expr)*)=>{{let id=l.classes.load($ty)?;let init=l.construct(class,&method($ty,"<init>",$sig),id,class)?.context("caret super")?;c.extend([LocalGet(0),$($x,)*Call(init)]);}};}
    macro_rules! bias {
        ($k:expr) => {{
            let id = l.classes.load(BIAS)?;
            let f = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: BIAS.into(),
                        name: $k.into(),
                        descriptor: BIAS_TYPE.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(id)), GlobalGet(f)]);
        }};
    }
    macro_rules! editor {
        () => {
            get!("component", EDITOR)
        };
    }
    macro_rules! doc {
        () => {{
            editor!();
            c.push(call!(TEXT, "getDocument", GET_DOC));
        }};
    }
    macro_rules! reject {
        ($s:expr) => {{
            c.push(If(E));
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                lit(l, $s),
                &mut c,
            );
            c.push(End);
        }};
    }
    if matches!(
        key,
        "addChangeListener"
            | "removeChangeListener"
            | "getChangeListeners"
            | "getListeners"
            | "fireStateChanged"
            | "addCaretListener"
            | "removeCaretListener"
            | "getCaretListeners"
            | "fireCaretUpdate"
    ) {
        let component = name == TEXT;
        let ty = l.classes.load(if component { NOTIFY } else { LISTENER })?;
        get!("listenerList", REG_TYPE);
        c.push(if key == "getListeners" {
            LocalGet(1)
        } else {
            Call(l.class_mirror(ty).1)
        });
        if key.starts_with("add") || key.starts_with("remove") {
            c.extend([
                LocalGet(1),
                call!(
                    REGISTRY,
                    if key.starts_with("add") {
                        "add"
                    } else {
                        "remove"
                    },
                    "(Ljava/lang/Class;Ljava/util/EventListener;)V"
                ),
            ]);
        } else {
            c.push(call!(REGISTRY, "getListeners", GET_LISTENERS));
            if key.starts_with("fire") {
                l.classes.load(if component {
                    NOTIFY_ARRAY
                } else {
                    "[Ljavax/swing/event/ChangeListener;"
                })?;
                let array = l.classes.reference_array().context("caret listeners")?;
                c.extend([
                    LocalTee(2),
                    cast(array),
                    ArrayLen,
                    LocalTee(3),
                    I32Eqz,
                    If(E),
                    Return,
                    End,
                ]);
                if !component {
                    return super::change_callbacks(l, class, m, c, array);
                }
                locals.extend([PAYLOAD, I, I]);
                c.extend([
                    Loop(E),
                    LocalGet(2),
                    cast(array),
                    LocalGet(4),
                    ArrayGet(array),
                    LocalGet(1),
                    call!(NOTIFY, "caretUpdate", FIRE),
                    LocalGet(4),
                    I32Const(1),
                    I32Add,
                    LocalTee(4),
                    LocalGet(3),
                    I32LtU,
                    BrIf(0),
                    End,
                ]);
            }
        }
    } else {
        match (name, key) {
            (TEXT, "initCaret") => {
                locals.push(PAYLOAD);
                make!(MUTABLE, INSTALL, 1, LocalGet(0));
                put!("caretEvent", RELAY, LocalGet(1));
                make!(BASIC, "()V", 1);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(TEXT, "setCaret", SET),
                    LocalGet(1),
                    I32Const(500),
                    call!(API, "setBlinkRate", "(I)V"),
                ]);
            }
            (TEXT, "getCaretColor") => get!("caretColor", "Ljava/awt/Color;"),
            (TEXT, "setCaretColor") => {
                locals.push(PAYLOAD);
                get!("caretColor", "Ljava/awt/Color;");
                c.push(LocalSet(2));
                put!("caretColor", "Ljava/awt/Color;", LocalGet(1));
                c.extend([
                    LocalGet(0),
                    lit(l, "caretColor"),
                    LocalGet(2),
                    LocalGet(1),
                    call!(
                        TEXT,
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                ]);
            }
            (TEXT, "getNavigationFilter") => get!("navigationFilter", NAV_TYPE),
            (TEXT, "setNavigationFilter") => put!("navigationFilter", NAV_TYPE, LocalGet(1)),
            (TEXT, "getCaret") => get!("caret", CT),
            (TEXT, "setCaret") => {
                locals.push(PAYLOAD);
                get!("caret", CT);
                c.extend([LocalTee(2), RefIsNull, I32Eqz, If(E), LocalGet(2)]);
                get!("caretEvent", RELAY);
                c.extend([
                    call!(API, "removeChangeListener", CHANGE_DESC),
                    LocalGet(2),
                    LocalGet(0),
                    call!(API, "deinstall", INSTALL),
                    End,
                ]);
                put!("caret", CT, LocalGet(1));
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(1),
                    LocalGet(0),
                    call!(API, "install", INSTALL),
                    LocalGet(1),
                ]);
                get!("caretEvent", RELAY);
                c.extend([
                    call!(API, "addChangeListener", CHANGE_DESC),
                    End,
                    LocalGet(0),
                    lit(l, "caret"),
                    LocalGet(2),
                    LocalGet(1),
                    call!(
                        TEXT,
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                ]);
            }
            (TEXT, "caretDocumentChanged") => {
                get!("caret", CT);
                c.extend([
                    RefTestNonNull(HeapType::Concrete(l.classes.load(DEFAULT)?)),
                    If(E),
                ]);
                get!("caret", CT);
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    call!(DEFAULT, "documentChanged", DOC_CHANGE),
                    End,
                ]);
            }
            (MUTABLE, "<init>") => parent!(CARET, "(Ljava/lang/Object;)V", LocalGet(1)),
            (MUTABLE, "stateChanged") => {
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(0),
                    call!(CARET, "getSource", "()Ljava/lang/Object;"),
                    LocalTee(2),
                    call!(TEXT, "getCaret", GET),
                    LocalSet(3),
                ]);
                for (k, read) in [("dot", "getDot"), ("mark", "getMark")] {
                    put!(k, "I", LocalGet(3), call!(API, read, "()I"));
                }
                c.extend([
                    LocalGet(2),
                    LocalGet(0),
                    call!(TEXT, "fireCaretUpdate", FIRE),
                ]);
            }
            (MUTABLE | DEFAULT, "getDot" | "getMark") => {
                get!(if key == "getDot" { "dot" } else { "mark" }, "I")
            }
            (NAV | BYPASS, "<init>") => {}
            (NAV, "getNextVisualPositionFrom") => {
                c.extend([
                    LocalGet(1),
                    call!(TEXT, "getUI", "()Ljavax/swing/plaf/ComponentUI;"),
                ]);
                c.extend((1..next).map(LocalGet));
                c.push(call!(TEXT_DELEGATE, key, NEXT_VISUAL));
            }
            (NAV, _) => c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                call!(BYPASS, key, STEP),
            ]),
            (FB | HANDLER, "<init>") => put!("owner", DEF, LocalGet(1)),
            (FB, "getCaret") => get!("owner", DEF),
            (FB, _) => {
                get!("owner", DEF);
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    call!(
                        DEFAULT,
                        if key == "setDot" {
                            "handleSetDot"
                        } else {
                            "handleMoveDot"
                        },
                        STEP
                    ),
                ]);
            }
            (BASIC, "<init>") => parent!(DEFAULT, "()V"),
            (DEFAULT, "<init>") => {
                parent!("java/awt/Rectangle", "()V");
                locals.push(PAYLOAD);
                make!(REGISTRY, "()V", 1);
                put!("listenerList", REG_TYPE, LocalGet(1));
                make!(HANDLER, INIT_OWNER, 1, LocalGet(0));
                put!("handler", DOC_HANDLER, LocalGet(1));
                make!(FB, INIT_OWNER, 1, LocalGet(0));
                put!("filterBypass", FB_TYPE, LocalGet(1));
            }
            (DEFAULT, "install" | "deinstall") => {
                let install = key == "install";
                if install {
                    put!("component", EDITOR, LocalGet(1));
                }
                c.push(LocalGet(0));
                if install {
                    c.push(RefNull(NULL_REF));
                }
                c.extend([LocalGet(1), call!(TEXT, "getDocument", GET_DOC)]);
                if !install {
                    c.push(RefNull(NULL_REF));
                }
                c.push(call!(DEFAULT, "documentChanged", DOC_CHANGE));
                for (k, t) in [
                    ("Focus", "FocusListener"),
                    ("Mouse", "MouseListener"),
                    ("MouseMotion", "MouseMotionListener"),
                ] {
                    c.extend([
                        LocalGet(1),
                        LocalGet(0),
                        call!(
                            TEXT,
                            &format!("{}{k}Listener", if install { "add" } else { "remove" }),
                            &format!("(Ljava/awt/event/{t};)V")
                        ),
                    ]);
                }
                if !install {
                    put!("component", EDITOR, RefNull(NULL_REF));
                }
            }
            (DEFAULT, "documentChanged") => {
                for (idx, k) in [(1, "removeDocumentListener"), (2, "addDocumentListener")] {
                    c.extend([LocalGet(idx), RefIsNull, I32Eqz, If(E), LocalGet(idx)]);
                    get!("handler", DOC_HANDLER);
                    c.extend([
                        call!(DOC, k, "(Ljavax/swing/event/DocumentListener;)V"),
                        End,
                    ]);
                }
                c.extend([
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    LocalGet(1),
                    RefIsNull,
                    I32Or,
                    If(E),
                ]);
                for k in ["dot", "mark"] {
                    put!(k, "I", I32Const(0));
                }
                for k in ["dotBias", "markBias"] {
                    c.extend([LocalGet(0), cast(class)]);
                    bias!("Forward");
                    c.push(store(class, slot(l, class, m, name, k, BIAS_TYPE)?));
                }
                c.push(End);
            }
            (DEFAULT, "getComponent") => editor!(),
            (DEFAULT, "getBlinkRate") => get!("blinkRate", "I"),
            (DEFAULT, "getUpdatePolicy") => get!("updatePolicy", "I"),
            (DEFAULT, "setUpdatePolicy") => put!("updatePolicy", "I", LocalGet(1)),
            (DEFAULT, "setBlinkRate") => {
                c.extend([LocalGet(1), I32Const(0), I32LtS]);
                reject!("Invalid blink rate");
                put!("blinkRate", "I", LocalGet(1));
            }
            (DEFAULT, "isVisible") => get!("visible", "Z"),
            (DEFAULT, "isActive") => get!("active", "Z"),
            (DEFAULT, "isSelectionVisible") => get!("selectionVisible", "Z"),
            (DEFAULT, "setSelectionVisible") => {
                get!("selectionVisible", "Z");
                c.extend([LocalGet(1), I32Eq, If(E), Return, End]);
                put!("selectionVisible", "Z", LocalGet(1));
                c.extend([LocalGet(0), call!(DEFAULT, "refreshSelection", "()V")]);
            }
            (DEFAULT, "setVisible") => {
                put!("active", "Z", LocalGet(1));
                editor!();
                c.extend([RefIsNull, I32Eqz, If(E)]);
                put!("visible", "Z", LocalGet(1));
                c.push(End);
            }
            (DEFAULT, "focusGained" | "focusLost") => {
                let on = key == "focusGained";
                if on {
                    editor!();
                    c.extend([call!(TEXT, "isEnabled", "()Z"), I32Eqz, If(E), Return, End]);
                }
                c.extend([
                    LocalGet(0),
                    I32Const(on as i32),
                    call!(DEFAULT, "setVisible", "(Z)V"),
                    LocalGet(0),
                    I32Const(on as i32),
                    call!(DEFAULT, "setSelectionVisible", "(Z)V"),
                ]);
            }
            (DEFAULT, "setMagicCaretPosition") => put!("magicCaretPosition", POINT, LocalGet(1)),
            (DEFAULT, "getMagicCaretPosition") => get!("magicCaretPosition", POINT),
            (DEFAULT, "getDotBias" | "getMarkBias") => get!(
                if key == "getDotBias" {
                    "dotBias"
                } else {
                    "markBias"
                },
                BIAS_TYPE
            ),
            (DEFAULT, "equals") => c.extend([LocalGet(0), LocalGet(1), RefEq]),
            (DEFAULT, "toString") => {
                c.push(lit(l, "Dot=("));
                for (n, (k, b)) in [("dot", "dotBias"), ("mark", "markBias")]
                    .iter()
                    .enumerate()
                {
                    get!(k, "I");
                    c.extend([
                        Call(l.call(
                            class,
                            &method(STR, "valueOf", "(I)Ljava/lang/String;"),
                            false,
                        )?),
                        call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                        lit(l, ", "),
                        call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                    ]);
                    get!(b, BIAS_TYPE);
                    c.extend([
                        Call(l.call(
                            class,
                            &method(STR, "valueOf", "(Ljava/lang/Object;)Ljava/lang/String;"),
                            false,
                        )?),
                        call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                        lit(l, if n == 0 { ") Mark=(" } else { ")" }),
                        call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                    ]);
                }
            }
            (DEFAULT, "setDot" | "moveDot") => {
                if next == 2 {
                    c.extend([LocalGet(0), LocalGet(1)]);
                    bias!("Forward");
                    c.push(call!(DEFAULT, key, STEP));
                } else {
                    c.extend([LocalGet(2), RefIsNull]);
                    reject!("null bias");
                    if key == "moveDot" {
                        editor!();
                        c.extend([
                            call!(TEXT, "isEnabled", "()Z"),
                            I32Eqz,
                            If(E),
                            LocalGet(0),
                            LocalGet(1),
                            LocalGet(2),
                            call!(DEFAULT, "setDot", STEP),
                            Return,
                            End,
                        ]);
                        get!("dot", "I");
                        c.extend([LocalGet(1), I32Eq, If(E), Return, End]);
                    }
                    locals.push(PAYLOAD);
                    editor!();
                    c.extend([
                        call!(TEXT, "getNavigationFilter", GET_NAV),
                        LocalTee(3),
                        RefIsNull,
                        If(E),
                        LocalGet(0),
                        LocalGet(1),
                        LocalGet(2),
                        call!(
                            DEFAULT,
                            if key == "setDot" {
                                "handleSetDot"
                            } else {
                                "handleMoveDot"
                            },
                            STEP
                        ),
                        Else,
                        LocalGet(3),
                    ]);
                    get!("filterBypass", FB_TYPE);
                    c.extend([LocalGet(1), LocalGet(2), call!(NAV, key, FILTER_STEP), End]);
                }
            }
            (DEFAULT, "handleSetDot" | "handleMoveDot") => {
                let set = key == "handleSetDot";
                if set {
                    locals.push(PAYLOAD);
                    doc!();
                    c.extend([
                        LocalTee(3),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(1),
                        LocalGet(3),
                        call!(DOC, "getLength", "()I"),
                        Call(l.call(class, &method("java/lang/Math", "min", "(II)I"), false)?),
                        LocalSet(1),
                        End,
                        LocalGet(1),
                        I32Const(0),
                        I32LeS,
                        If(E),
                        I32Const(0),
                        LocalSet(1),
                    ]);
                    bias!("Forward");
                    c.extend([LocalSet(2), End]);
                    put!("mark", "I", LocalGet(1));
                    get!("dot", "I");
                    c.extend([LocalGet(1), I32Ne]);
                    get!("dotBias", BIAS_TYPE);
                    c.extend([LocalGet(2), RefEq, I32Eqz, I32Or, If(E)]);
                }
                put!("dot", "I", LocalGet(1));
                put!("dotBias", BIAS_TYPE, LocalGet(2));
                c.extend([
                    LocalGet(0),
                    call!(DEFAULT, "fireStateChanged", "()V"),
                    LocalGet(0),
                    RefNull(NULL_REF),
                    call!(DEFAULT, "setMagicCaretPosition", "(Ljava/awt/Point;)V"),
                ]);
                if set {
                    c.push(End);
                    put!("markBias", BIAS_TYPE, LocalGet(2));
                }
                c.extend([LocalGet(0), call!(DEFAULT, "refreshSelection", "()V")]);
            }
            (HANDLER, "changedUpdate") => {}
            (HANDLER, "insertUpdate" | "removeUpdate") => {
                let insert = key == "insertUpdate";
                // Capture both ends before notifying the application about a selection update.
                locals.extend([PAYLOAD, I, I, I, I, I, PAYLOAD, PAYLOAD]);
                let caret = l.classes.load(DEFAULT)?;
                get!("owner", DEF);
                c.extend([
                    LocalTee(2),
                    call!(DEFAULT, "getUpdatePolicy", "()I"),
                    LocalTee(3),
                    I32Const(1),
                    I32Eq,
                    LocalGet(3),
                    I32Eqz,
                    Call(l.call(
                        class,
                        &method(UTILITIES, "isEventDispatchThread", "()Z"),
                        false,
                    )?),
                    I32Eqz,
                    I32And,
                    I32Or,
                    If(E),
                ]);
                if !insert {
                    c.extend([
                        LocalGet(1),
                        call!(DOC_EVENT, "getDocument", GET_DOC),
                        call!(DOC, "getLength", "()I"),
                        LocalSet(3),
                    ]);
                    for k in ["dot", "mark"] {
                        let index = slot(l, class, m, DEFAULT, k, "I")?;
                        c.extend([LocalGet(2), cast(caret)]);
                        field(caret, index, 2, &mut c);
                        c.extend([
                            LocalGet(3),
                            Call(l.call(
                                class,
                                &method("java/lang/Math", "min", "(II)I"),
                                false,
                            )?),
                            store(caret, index),
                        ]);
                    }
                }
                c.extend([
                    Return,
                    End,
                    LocalGet(1),
                    call!(DOC_EVENT, "getOffset", "()I"),
                    LocalSet(4),
                    LocalGet(1),
                    call!(DOC_EVENT, "getLength", "()I"),
                    LocalSet(5),
                ]);
                for (i, k, b) in [(6, "getDot", "getDotBias"), (7, "getMark", "getMarkBias")] {
                    c.extend([
                        LocalGet(2),
                        call!(DEFAULT, b, "()Ljavax/swing/text/Position$Bias;"),
                        LocalSet(i + 2),
                        LocalGet(2),
                        call!(DEFAULT, k, "()I"),
                        LocalTee(i),
                        LocalGet(4),
                        I32GeS,
                        If(E),
                    ]);
                    if insert && i == 6 {
                        c.extend([
                            LocalGet(6),
                            LocalGet(4),
                            I32Eq,
                            If(E),
                            LocalGet(1),
                            call!(DOC_EVENT, "getDocument", GET_DOC),
                            LocalGet(4),
                            LocalGet(5),
                            I32Add,
                            I32Const(1),
                            I32Sub,
                            I32Const(1),
                            call!(DOC, "getText", "(II)Ljava/lang/String;"),
                            I32Const(0),
                            call!(STR, "charAt", "(I)C"),
                            I32Const(10),
                            I32Eq,
                            If(BlockType::Result(PAYLOAD)),
                        ]);
                        bias!("Forward");
                        c.push(Else);
                        bias!("Backward");
                        c.extend([End, LocalSet(8), End]);
                    }
                    c.extend([LocalGet(i), LocalGet(5)]);
                    if insert {
                        c.push(I32Add);
                    } else {
                        c.extend([
                            I32Sub,
                            LocalGet(4),
                            Call(l.call(
                                class,
                                &method("java/lang/Math", "max", "(II)I"),
                                false,
                            )?),
                        ]);
                    }
                    c.extend([LocalSet(i), I32Const(1), LocalSet(3), End]);
                }
                c.extend([
                    LocalGet(6),
                    LocalGet(7),
                    I32Eq,
                    If(E),
                    LocalGet(2),
                    LocalGet(6),
                    LocalGet(8),
                    call!(DEFAULT, "setDot", STEP),
                    Else,
                    LocalGet(2),
                    LocalGet(7),
                    LocalGet(9),
                    call!(DEFAULT, "setDot", STEP),
                    LocalGet(2),
                    LocalGet(6),
                    LocalGet(8),
                    call!(DEFAULT, "moveDot", STEP),
                    End,
                ]);
            }
            (DEFAULT, "mouseClicked" | "mouseMoved" | "mouseEntered" | "mouseExited") => {}
            (DEFAULT, _) => return visual::bind(l, class, m, c),
            _ => bail!("unsupported caret operation {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
