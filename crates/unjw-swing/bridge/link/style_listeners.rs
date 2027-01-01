//! Observe StyleContext membership and individual Style edits separately.
//! Changes to multiple attributes share a single pending EDT notification.
use super::*;
use unjw_swing::api::{
    attributes::NAMES,
    style_context::{CONTEXT, CT, GET_STYLE, STYLE_API},
    style_listeners::*,
    styled::DOC,
    text::{BASE_DOC, CALLBACK, DOC_ARRAY, EVENT_IMPL, EVENT_INIT, EVENT_KIND},
};
const WEAK: &str = "java/lang/ref/WeakReference";
const VECTOR: &str = "java/util/Vector";
const ENUM: &str = "java/util/Enumeration";
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut locals = vec![];
    let mut c = vec![];
    let k = m.name.as_str();
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($n:expr,$d:expr) => {
            field(class, read_slot(l, class, m, &m.class, $n, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($n:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, &m.class, $n, $d)?),
            ])
        };
    }
    macro_rules! call {
        ($n:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($n, $k, $d), matches!($n, STYLE_API | ENUM))?
                    .0,
            )
        };
    }
    match k {
        "stateChanged" | "run" => {
            let tmp = if k == "run" { 1 } else { 2 };
            locals.push(PAYLOAD);
            get!("owner", WEAK_REF);
            c.extend([
                call!(WEAK, "get", "()Ljava/lang/Object;"),
                LocalTee(tmp),
                RefIsNull,
                If(E),
                Return,
                End,
            ]);
            if k == "run" {
                c.extend([LocalGet(tmp), call!(DOC, "dispatchStyleChange", "()V")]);
            } else {
                get!("context", "Z");
                c.extend([
                    If(E),
                    LocalGet(tmp),
                    I32Const(1),
                    call!(DOC, "observeStyles", "(Z)V"),
                    Else,
                    LocalGet(tmp),
                    LocalGet(1),
                    call!("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                    call!(DOC, "styleChanged", STYLE_CHANGED),
                    End,
                ]);
            }
        }
        "addDocumentListener" | "removeDocumentListener" => {
            let add = k == "addDocumentListener";
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(BASE_DOC, k, SUBSCRIBE), false)?
                        .0,
                ),
            ]);
            l.classes.load(DOC_ARRAY)?;
            let arr = l
                .classes
                .reference_array()
                .context("document event listeners")?;
            c.extend([
                LocalGet(0),
                call!(
                    BASE_DOC,
                    "getDocumentListeners",
                    "()[Ljavax/swing/event/DocumentListener;"
                ),
                cast(arr),
                ArrayLen,
                I32Const(i32::from(add)),
                I32Eq,
                If(E),
                LocalGet(0),
                I32Const(i32::from(add)),
                call!(DOC, "observeStyles", "(Z)V"),
                End,
            ]);
        }
        "observeStyles" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD, PAYLOAD]);
            get!("listeningStyles", VECTOR_REF);
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(E),
                LocalGet(1),
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
            let vector = l.allocate(class, VECTOR)?;
            let init = l
                .construct(class, &method(VECTOR, "<init>", "()V"), vector, vector)?
                .context("style list")?;
            c.extend([l.new_object(vector), LocalTee(2), Call(init)]);
            put!("listeningStyles", VECTOR_REF, LocalGet(2));
            c.push(End);
            // Remove styles that disappeared and keep the retained listeners
            // in their original registration order.
            get!("styleWatch", WATCH_REF);
            c.extend([
                LocalTee(3),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                call!(VECTOR, "size", "()I"),
                LocalSet(5),
                Block(E),
                Loop(E),
                LocalGet(5),
                I32Eqz,
                BrIf(1),
                LocalGet(2),
                LocalGet(5),
                I32Const(1),
                I32Sub,
                LocalTee(5),
                call!(VECTOR, "elementAt", "(I)Ljava/lang/Object;"),
                LocalSet(4),
                LocalGet(1),
                If(E),
            ]);
            get!("styles", CT);
            c.extend([
                LocalGet(4),
                call!(STYLE_API, "getName", "()Ljava/lang/String;"),
                call!(CONTEXT, "getStyle", GET_STYLE),
                LocalGet(4),
                RefEq,
                BrIf(1),
                End,
                LocalGet(4),
                LocalGet(3),
                call!(STYLE_API, "removeChangeListener", LISTEN),
                LocalGet(2),
                LocalGet(5),
                call!(VECTOR, "removeElementAt", "(I)V"),
                Br(0),
                End,
                End,
                End,
                LocalGet(1),
                I32Eqz,
                If(E),
            ]);
            get!("contextWatch", WATCH_REF);
            c.extend([RefIsNull, I32Eqz, If(E)]);
            get!("styles", CT);
            get!("contextWatch", WATCH_REF);
            c.extend([call!(CONTEXT, "removeChangeListener", LISTEN), End]);
            put!("contextWatch", WATCH_REF, RefNull(NULL_REF));
            c.extend([Return, End]);
            let watch = l.allocate(class, WATCH)?;
            let weak = l.allocate(class, WEAK)?;
            let init = l
                .construct(
                    class,
                    &method(WEAK, "<init>", "(Ljava/lang/Object;)V"),
                    weak,
                    weak,
                )?
                .context("style document reference")?;
            for (prop, context) in [("styleWatch", false), ("contextWatch", true)] {
                get!(prop, WATCH_REF);
                c.extend([
                    RefIsNull,
                    If(E),
                    l.new_object(weak),
                    LocalTee(4),
                    LocalGet(0),
                    Call(init),
                    l.new_object(watch),
                    LocalTee(6),
                    cast(watch),
                    LocalGet(4),
                    store(watch, slot(l, class, m, WATCH, "owner", WEAK_REF)?),
                    LocalGet(6),
                    cast(watch),
                    I32Const(i32::from(context)),
                    store(watch, slot(l, class, m, WATCH, "context", "Z")?),
                ]);
                put!(prop, WATCH_REF, LocalGet(6));
                if context {
                    get!("styles", CT);
                    c.extend([LocalGet(6), call!(CONTEXT, "addChangeListener", LISTEN)]);
                }
                c.push(End);
            }
            get!("styles", CT);
            c.extend([
                call!(CONTEXT, "getStyleNames", NAMES),
                LocalSet(7),
                Block(E),
                Loop(E),
                LocalGet(7),
                call!(ENUM, "hasMoreElements", "()Z"),
                I32Eqz,
                BrIf(1),
            ]);
            get!("styles", CT);
            c.extend([
                LocalGet(7),
                call!(ENUM, "nextElement", "()Ljava/lang/Object;"),
                call!(CONTEXT, "getStyle", GET_STYLE),
                LocalSet(4),
                LocalGet(2),
                LocalGet(4),
                call!(VECTOR, "contains", "(Ljava/lang/Object;)Z"),
                BrIf(0),
                LocalGet(2),
                LocalGet(4),
                call!(VECTOR, "addElement", "(Ljava/lang/Object;)V"),
                LocalGet(4),
            ]);
            get!("styleWatch", WATCH_REF);
            c.extend([
                call!(STYLE_API, "addChangeListener", LISTEN),
                Br(0),
                End,
                End,
            ]);
        }
        "styleChanged" => {
            c.extend([
                LocalGet(0),
                call!(DOC, "getLength", "()I"),
                I32Eqz,
                If(E),
                Return,
                End,
            ]);
            get!("stylePending", "Z");
            c.extend([If(E), Return, End]);
            get!("styleWatch", WATCH_REF);
            c.extend([
                RefIsNull,
                If(E),
                LocalGet(0),
                I32Const(1),
                call!(DOC, "observeStyles", "(Z)V"),
                LocalGet(0),
                I32Const(0),
                call!(DOC, "observeStyles", "(Z)V"),
                End,
            ]);
            put!("stylePending", "Z", I32Const(1));
            get!("styleWatch", WATCH_REF);
            c.push(Call(l.call(
                class,
                &method(
                    "java/awt/EventQueue",
                    "invokeLater",
                    "(Ljava/lang/Runnable;)V",
                ),
                false,
            )?));
        }
        "dispatchStyleChange" => {
            locals.push(PAYLOAD);
            put!("stylePending", "Z", I32Const(0));
            let event = l.allocate(class, EVENT_IMPL)?;
            let init = l
                .construct(
                    class,
                    &method(EVENT_IMPL, "<init>", EVENT_INIT),
                    event,
                    event,
                )?
                .context("style update event")?;
            let kind = l.classes.load(EVENT_KIND)?;
            let change = super::text::event_type(l, class, m, "CHANGE")?;
            c.extend([
                LocalGet(0),
                call!(BASE_DOC, "writeLock", "()V"),
                Block(E),
                Block(BlockType::Result(PAYLOAD)),
                TryTable(
                    E,
                    std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                        tag: exceptions::TAG,
                        label: 0,
                    }]),
                ),
                Call(l.initialize(kind)),
                l.new_object(event),
                LocalTee(1),
                LocalGet(0),
                I32Const(0),
                LocalGet(0),
                call!(DOC, "getLength", "()I"),
                GlobalGet(change),
                Call(init),
                LocalGet(1),
                call!(EVENT_IMPL, "end", "()V"),
                LocalGet(0),
                LocalGet(1),
                call!(BASE_DOC, "fireChangedUpdate", CALLBACK),
                Br(2),
                End,
                Unreachable,
                End,
                LocalGet(0),
                call!(BASE_DOC, "writeUnlock", "()V"),
                Throw(exceptions::TAG),
                End,
                LocalGet(0),
                call!(BASE_DOC, "writeUnlock", "()V"),
            ]);
        }
        _ => bail!("unexpected style listener {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
