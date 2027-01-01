//! Synth uses a UIResource layout and delegates colors, arrow sizes and
//! painting to the active style. Basic model actions remain installed.
use super::*;
use unjw_swing::api::{button_ui as b, panel_ui as p, synth as sy, text_views::themes as t};
const FOCUS_UI: &str = "Ljavax/swing/plaf/synth/SynthSpinnerUI;";
const FOCUS_ARG: &str = "(Ljava/awt/event/FocusListener;)V";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
const GET_KEY: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const STYLE_GET: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;)Ljava/lang/Object;";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! direct {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! sp {
        () => {
            field(
                class,
                read_slot(l, class, m, UI, "spinner", s::SPINNER_TYPE)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! get {
        ($key:expr,$desc:expr) => {
            field(class, read_slot(l, class, m, n, $key, $desc)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$desc:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $desc)?),
            ])
        };
    }
    macro_rules! init {
        ($o:expr) => {{
            let id = l.classes.load($o)?;
            let ctor = l
                .construct(class, &method($o, "<init>", "()V"), id, class)?
                .context("synth spinner superclass")?;
            c.extend([LocalGet(0), Call(ctor)]);
        }};
    }
    macro_rules! alloc{($o:expr,$idx:expr,$d:expr,$($v:expr),*)=>{{
let id=l.allocate(class,$o)?;
let ctor=l.construct(class,&method($o,"<init>",$d),id,id)?.context("synth spinner child")?;
c.extend([l.new_object(id),LocalTee($idx),$($v,)*Call(ctor)]);
}};}
    macro_rules! editor_focus {
        ($i:expr,$install:expr) => {{
            c.extend([
                LocalGet($i),
                RefTestNonNull(HeapType::Concrete(l.classes.load(s::DEFAULT_EDITOR)?)),
                If(E),
                LocalGet($i),
                call!(s::DEFAULT_EDITOR, "getTextField", s::GET_INPUT),
            ]);
            get!("editorFocusHandler", u::FOCUS_REF);
            c.extend([
                call!(
                    AWT,
                    if $install {
                        "addFocusListener"
                    } else {
                        "removeFocusListener"
                    },
                    FOCUS_ARG
                ),
                End,
            ]);
        }};
    }
    macro_rules! clear_style {
        ($idx:expr) => {{
            get!("style", sy::STYLE_REF);
            c.extend([RefIsNull, I32Eqz, If(E)]);
            get!("style", sy::STYLE_REF);
            c.extend([
                LocalGet(0),
                LocalGet($idx),
                I32Const(1),
                direct!(n, "getContext", p::CONTEXT),
                call!(
                    sy::STYLE,
                    "uninstallDefaults",
                    "(Ljavax/swing/plaf/synth/SynthContext;)V"
                ),
                End,
            ]);
            put!("style", sy::STYLE_REF, RefNull(NULL_REF));
        }};
    }
    match (n, k) {
        (u::SYNTH_LAYOUT, _) => return super::layout::bind(l, class, m, c),
        (u::FOCUS, "<init>") => put!("ui", FOCUS_UI, LocalGet(1)),
        (u::FOCUS, _) => {
            get!("ui", FOCUS_UI);
            c.push(call!(u::SYNTH, "repaintSpinner", "()V"));
        }
        (u::SYNTH, "repaintSpinner") => {
            sp!();
            c.push(call!(AWT, "repaint", "()V"));
        }
        (u::SYNTH, "<init>") => {
            init!(UI);
            locals.push(PAYLOAD);
            alloc!(u::FOCUS, 1, u::FOCUS_INIT, LocalGet(0));
            put!("editorFocusHandler", u::FOCUS_REF, LocalGet(1));
        }
        (u::SYNTH, "installListeners" | "uninstallListeners") => {
            let install = k == "installListeners";
            locals.push(PAYLOAD);
            c.extend([LocalGet(0), direct!(UI, k, d)]);
            sp!();
            c.extend([
                LocalGet(0),
                call!(
                    AWT,
                    if install {
                        "addPropertyChangeListener"
                    } else {
                        "removePropertyChangeListener"
                    },
                    PCL
                ),
            ]);
            sp!();
            c.extend([call!(SP, "getEditor", s::READ_EDITOR), LocalSet(1)]);
            editor_focus!(1, install);
        }
        (u::SYNTH, "installDefaults" | "uninstallDefaults") => {
            let install = k == "installDefaults";
            locals.extend([PAYLOAD; 2]);
            sp!();
            c.extend([LocalTee(1), call!(CON, "getLayout", u::LAYOUT), LocalTee(2)]);
            let resource = l.classes.load(RESOURCE)?;
            l.type_test(resource, &mut c);
            if install {
                c.extend([LocalGet(2), RefIsNull, I32Or]);
            }
            c.extend([If(E), LocalGet(1)]);
            if install {
                c.extend([LocalGet(0), call!(n, "createLayout", u::LAYOUT)]);
            } else {
                c.push(RefNull(NULL_REF));
            }
            c.extend([call!(CON, "setLayout", "(Ljava/awt/LayoutManager;)V"), End]);
            if install {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    direct!(n, "updateStyle", b::UI_ARG),
                ]);
            } else {
                clear_style!(1);
            }
        }
        (u::SYNTH, "createLayout") => {
            locals.push(PAYLOAD);
            alloc!(u::SYNTH_LAYOUT, 1, "()V",);
            c.push(LocalGet(1));
        }
        (u::SYNTH, "createNextButton" | "createPreviousButton") => {
            locals.push(PAYLOAD);
            let next = k == "createNextButton";
            alloc!(
                u::SYNTH_ARROW,
                1,
                "(I)V",
                I32Const(if next { 1 } else { 5 })
            );
            c.extend([
                LocalGet(1),
                lit(
                    l,
                    if next {
                        "Spinner.nextButton"
                    } else {
                        "Spinner.previousButton"
                    },
                ),
                call!(AWT, "setName", WRITE),
                LocalGet(0),
                LocalGet(1),
                call!(
                    UI,
                    if next {
                        "installNextButtonListeners"
                    } else {
                        "installPreviousButtonListeners"
                    },
                    u::NAME_ARG
                ),
                LocalGet(1),
            ]);
        }
        (u::SYNTH, "createEditor") => {
            locals.extend([PAYLOAD; 4]);
            sp!();
            c.extend([
                call!(SP, "getEditor", s::READ_EDITOR),
                LocalTee(1),
                lit(l, "Spinner.editor"),
                call!(AWT, "setName", WRITE),
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(s::DEFAULT_EDITOR)?)),
                If(E),
                LocalGet(1),
                call!(s::DEFAULT_EDITOR, "getTextField", s::GET_INPUT),
                LocalSet(2),
                LocalGet(0),
            ]);
            sp!();
            c.extend([
                call!(n, "getContext", t::GET_CONTEXT),
                LocalTee(3),
                call!(sy::CONTEXT, "getStyle", sy::GET_STYLE),
                LocalGet(3),
                lit(l, "Spinner.editorAlignment"),
                call!(sy::STYLE, "get", STYLE_GET),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(2),
                LocalGet(4),
                call!("java/lang/Integer", "intValue", "()I"),
                call!("javax/swing/JTextField", "setHorizontalAlignment", "(I)V"),
                End,
                LocalGet(2),
                lit(l, "JComponent.sizeVariant"),
            ]);
            sp!();
            c.extend([
                lit(l, "JComponent.sizeVariant"),
                call!(JC, "getClientProperty", GET_KEY),
                call!(JC, "putClientProperty", PUT),
                End,
                LocalGet(1),
            ]);
        }
        (u::SYNTH, "replaceEditor") => {
            sp!();
            c.extend([LocalGet(1), call!(CON, "remove", u::NAME_ARG)]);
            sp!();
            c.extend([LocalGet(2), lit(l, "Editor"), call!(CON, "add", u::ADD)]);
            editor_focus!(1, false);
            editor_focus!(2, true);
        }
        (u::SYNTH_ARROW, "<init>") => {
            init!(PUSH);
            c.extend([
                LocalGet(0),
                I32Const(0),
                direct!(AWT, "setFocusable", "(Z)V"),
                LocalGet(0),
                LocalGet(1),
                call!(n, "setDirection", "(I)V"),
                LocalGet(0),
                I32Const(0),
                call!(PUSH, "setDefaultCapable", "(Z)V"),
            ]);
        }
        (u::SYNTH_ARROW, "getUIClassID") => c.push(lit(l, "ArrowButtonUI")),
        (u::SYNTH_ARROW, "setFocusable") | (u::SYNTH_BUTTON, "<init>") => {}
        (u::SYNTH_ARROW, "updateUI") => {
            locals.push(PAYLOAD);
            alloc!(u::SYNTH_BUTTON, 1, "()V",);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(BUTTON, "setUI", "(Ljavax/swing/plaf/ButtonUI;)V"),
            ]);
        }
        (u::SYNTH_ARROW, "getDirection") => get!("direction", "I"),
        (u::SYNTH_ARROW, "setDirection") => {
            put!("direction", "I", LocalGet(1));
            c.extend([
                LocalGet(0),
                lit(l, "__arrow_direction__"),
                LocalGet(1),
                Call(l.call(
                    class,
                    &method("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
                    false,
                )?),
                call!(JC, "putClientProperty", PUT),
                LocalGet(0),
                call!(AWT, "repaint", "()V"),
            ]);
        }
        (u::SYNTH_BUTTON, "getMinimumSize" | "getMaximumSize") => {
            return super::arrow::bind(l, class, m, c);
        }
        (u::SYNTH_BUTTON, "getPreferredSize") => {
            locals.extend([PAYLOAD, I, PAYLOAD]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(n, "getContext", t::GET_CONTEXT),
                LocalTee(2),
                call!(sy::CONTEXT, "getStyle", sy::GET_STYLE),
                LocalGet(2),
                lit(l, "ArrowButton.size"),
                I32Const(16),
                call!(
                    sy::STYLE,
                    "getInt",
                    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;I)I"
                ),
                LocalSet(3),
                LocalGet(1),
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
                LocalTee(4),
                RefTestNonNull(HeapType::Concrete(l.classes.load(JC)?)),
                If(E),
                LocalGet(4),
                lit(l, "JComponent.sizeVariant"),
                call!(JC, "getClientProperty", GET_KEY),
                LocalSet(4),
            ]);
            for (key, factor) in [("large", 1.15f64), ("small", 0.857), ("mini", 0.714)] {
                c.extend([
                    lit(l, key),
                    LocalGet(4),
                    call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                    If(E),
                    LocalGet(3),
                    F64ConvertI32S,
                    F64Const(factor.into()),
                    F64Mul,
                    I32TruncSatF64S,
                    LocalSet(3),
                    End,
                ]);
            }
            c.push(End);
            alloc!(DIM, 4, "(II)V", LocalGet(3), LocalGet(3));
            c.push(LocalGet(4));
        }
        (u::SYNTH_BUTTON, "paintBorder" | "paintBackground") => {
            return super::super::synth_buttons::bind(l, class, m);
        }
        (u::SYNTH_BUTTON, "paint") if d == t::PAINT_CONTEXT => {
            locals.extend([PAYLOAD; 2]);
            c.extend([
                LocalGet(1),
                call!(sy::CONTEXT, "getComponent", sy::GET_COMPONENT),
                LocalSet(3),
                LocalGet(1),
                call!(sy::CONTEXT, "getStyle", sy::GET_STYLE),
                LocalGet(1),
                call!(sy::STYLE, "getPainter", sy::GET_PAINTER),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                LocalGet(1),
                LocalGet(2),
                I32Const(0),
                I32Const(0),
                LocalGet(3),
                call!(AWT, "getWidth", "()I"),
                LocalGet(3),
                call!(AWT, "getHeight", "()I"),
                LocalGet(3),
                call!(u::SYNTH_ARROW, "getDirection", "()I"),
                call!(sy::PAINTER, "paintArrowButtonForeground", sy::ORIENT),
                End,
            ]);
        }
        _ => return super::super::panel_ui::bind(l, class, m),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
