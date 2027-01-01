use super::*;
use unjw_swing::api::{
    action::ACTION,
    component::GET_MODEL,
    timer::{TIMER, TIMER_TYPE},
};
const BUTTON_TYPE: &str = "Ljavax/swing/JButton;";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let mut locals = vec![];
    macro_rules! get {
        ($k:expr,$t:expr) => {
            field(class, read_slot(l, class, m, u::ACTION, $k, $t)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$t:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, u::ACTION, $k, $t)?),
            ])
        };
    }
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), $o == MODEL)?.0)
        };
    }
    macro_rules! timer {
        ($op:expr) => {{
            get!("autoRepeatTimer", TIMER_TYPE);
            c.push(call!(TIMER, $op, "()V"));
        }};
    }
    macro_rules! clear {
        () => {{
            timer!("stop");
            put!("spinner", s::SPINNER_TYPE, RefNull(NULL_REF));
            put!("arrowButton", BUTTON_TYPE, RefNull(NULL_REF));
        }};
    }
    match k {
        "getCalendarField" | "select" | "fixedField" => return super::date::bind(l, class, m, c),
        "<init>" => {
            let base = l.classes.load(ACTION)?;
            let init = l
                .construct(class, &method(ACTION, "<init>", WRITE), base, class)?
                .context("spinner action")?;
            c.extend([LocalGet(0), LocalGet(1), Call(init)]);
            put!("isNext", "Z", LocalGet(2));
            let id = l.allocate(class, TIMER)?;
            let init = l
                .construct(
                    class,
                    &method(TIMER, "<init>", "(ILjava/awt/event/ActionListener;)V"),
                    id,
                    id,
                )?
                .context("spinner timer")?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(id),
                LocalTee(3),
                I32Const(60),
                LocalGet(0),
                Call(init),
                LocalGet(3),
                I32Const(300),
                call!(TIMER, "setInitialDelay", "(I)V"),
            ]);
            put!("autoRepeatTimer", TIMER_TYPE, LocalGet(3));
        }
        "mouseClicked" | "focusGained" => {}
        "mouseReleased" => clear!(),
        "mouseExited" => timer!("stop"),
        _ => {
            locals.extend([PAYLOAD; 3]);
            let widget = l.classes.load(SP)?;
            c.extend([
                LocalGet(1),
                call!("java/util/EventObject", "getSource", GET),
                LocalTee(2),
                LocalSet(3),
                Block(E),
                Loop(E),
                LocalGet(3),
                RefTestNonNull(HeapType::Concrete(widget)),
                BrIf(1),
                LocalGet(3),
                RefTestNonNull(HeapType::Concrete(l.classes.load(AWT)?)),
                I32Eqz,
                If(E),
                RefNull(NULL_REF),
                LocalSet(3),
                Br(2),
                End,
                LocalGet(3),
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
                LocalSet(3),
                Br(0),
                End,
                End,
            ]);
            match k {
                "mousePressed" => {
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
                        LocalGet(2),
                        call!(AWT, "isEnabled", "()Z"),
                        I32And,
                        LocalGet(3),
                        RefIsNull,
                        I32Eqz,
                        I32And,
                        If(E),
                    ]);
                    put!("spinner", s::SPINNER_TYPE, LocalGet(3));
                    timer!("start");
                    c.extend([
                        LocalGet(3),
                        call!(JC, "isRequestFocusEnabled", "()Z"),
                        If(E),
                        LocalGet(3),
                        call!(SP, "getEditor", s::READ_EDITOR),
                        LocalTee(4),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(s::DEFAULT_EDITOR)?)),
                        If(E),
                        LocalGet(4),
                        call!(s::DEFAULT_EDITOR, "getTextField", s::GET_INPUT),
                        call!(AWT, "requestFocus", "()V"),
                        End,
                        End,
                        End,
                    ]);
                }
                "mouseEntered" => {
                    get!("spinner", s::SPINNER_TYPE);
                    c.extend([
                        LocalGet(3),
                        RefEq,
                        LocalGet(3),
                        RefIsNull,
                        I32Eqz,
                        I32And,
                        If(E),
                    ]);
                    timer!("start");
                    c.push(End);
                }
                "focusLost" => {
                    get!("spinner", s::SPINNER_TYPE);
                    c.extend([LocalGet(3), RefEq, If(E)]);
                    get!("arrowButton", BUTTON_TYPE);
                    c.extend([LocalTee(4), RefIsNull, I32Eqz, If(E)]);
                    for k in ["setPressed", "setArmed"] {
                        c.extend([
                            LocalGet(4),
                            call!(BUTTON, "getModel", GET_MODEL),
                            I32Const(0),
                            call!(MODEL, k, "(Z)V"),
                        ]);
                    }
                    c.push(End);
                    clear!();
                    c.push(End);
                }
                "actionPerformed" => {
                    locals.push(I);
                    c.extend([
                        LocalGet(2),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(TIMER)?)),
                        If(E),
                    ]);
                    get!("spinner", s::SPINNER_TYPE);
                    c.push(LocalSet(3));
                    get!("arrowButton", BUTTON_TYPE);
                    c.extend([
                        LocalTee(4),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(4),
                        call!(BUTTON, "getModel", GET_MODEL),
                        call!(MODEL, "isPressed", "()Z"),
                        I32Eqz,
                        If(E),
                    ]);
                    clear!();
                    c.extend([
                        Return,
                        End,
                        End,
                        Else,
                        LocalGet(2),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(PUSH)?)),
                        If(E),
                    ]);
                    put!("arrowButton", BUTTON_TYPE, LocalGet(2));
                    c.extend([
                        End,
                        End,
                        LocalGet(3),
                        RefIsNull,
                        If(E),
                        Return,
                        End,
                        Block(BlockType::Result(PAYLOAD)),
                        TryTable(
                            E,
                            std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                                tag: exceptions::TAG,
                                label: 0,
                            }]),
                        ),
                        LocalGet(0),
                        LocalGet(3),
                        call!(u::ACTION, "getCalendarField", "(Ljavax/swing/JSpinner;)I"),
                        LocalSet(5),
                        LocalGet(3),
                        call!(SP, "commitEdit", "()V"),
                        LocalGet(5),
                        I32Const(-1),
                        I32Ne,
                        If(E),
                        LocalGet(3),
                        call!(SP, "getModel", s::READ_MODEL),
                        LocalGet(5),
                        call!(s::SPINNER_DATE, "setCalendarField", "(I)V"),
                        End,
                    ]);
                    get!("isNext", "Z");
                    c.extend([
                        If(BlockType::Result(PAYLOAD)),
                        LocalGet(3),
                        call!(SP, "getNextValue", GET),
                        Else,
                        LocalGet(3),
                        call!(SP, "getPreviousValue", GET),
                        End,
                        LocalTee(4),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(3),
                        LocalGet(4),
                        call!(SP, "setValue", "(Ljava/lang/Object;)V"),
                        LocalGet(0),
                        LocalGet(3),
                        call!(u::ACTION, "select", s::WIDGET_ARG),
                        End,
                        Return,
                        End,
                        Unreachable,
                        End,
                        LocalSet(4),
                    ]);
                    for error in [
                        "java/lang/IllegalArgumentException",
                        "java/text/ParseException",
                    ] {
                        let id = l.classes.load(error)?;
                        c.push(LocalGet(4));
                        l.type_test(id, &mut c);
                    }
                    c.extend([
                        I32Or,
                        If(E),
                        Call(l.call(
                            class,
                            &method(MANAGER, "getLookAndFeel", laf::GET_LAF),
                            false,
                        )?),
                        LocalGet(3),
                        call!(LAF, "provideErrorFeedback", u::NAME_ARG),
                        Else,
                        LocalGet(4),
                        Throw(exceptions::TAG),
                        End,
                    ]);
                }
                _ => bail!("unknown spinner action {m:?}"),
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
