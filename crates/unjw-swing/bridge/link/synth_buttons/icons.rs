use super::*;
const ICON: &str = "()Ljavax/swing/Icon;";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), $o == MODEL)?.0)
        };
    }
    macro_rules! model {
        ($k:expr) => {
            c.extend([LocalGet(2), call!(MODEL, $k, "()Z")])
        };
    }
    macro_rules! lookup {
        ($state:expr) => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const($state as i32),
                call!(UI, "getSynthIcon", sb::STATE_ICON),
            ])
        };
    }
    macro_rules! selected {
        ($getter:expr) => {
            c.extend([
                LocalGet(1),
                call!(B, $getter, ICON),
                LocalTee(4),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(4),
                Return,
                End,
            ])
        };
    }
    match k {
        "getDefaultIcon" | "getSynthIcon" => {
            let i = if k == "getDefaultIcon" { 2 } else { 3 };
            locals.push(PAYLOAD);
            c.extend([LocalGet(0), LocalGet(1)]);
            if i == 2 {
                c.push(call!(UI, "getContext", t::GET_CONTEXT));
            } else {
                c.extend([LocalGet(2), call!(UI, "getContext", p::CONTEXT)]);
            }
            c.extend([
                LocalTee(i),
                call!(sy::CONTEXT, "getStyle", sy::GET_STYLE),
                LocalGet(i),
                LocalGet(0),
                call!(BASIC, "getPropertyPrefix", b::PREFIX),
                lit(l, "icon"),
                call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                call!(
                    sy::STYLE,
                    "getIcon",
                    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;)Ljavax/swing/Icon;"
                ),
            ]);
        }
        "getSizingIcon" if n == sb::RADIO => {
            c.extend([LocalGet(0), LocalGet(1), call!(UI, "getIcon", sb::ICON)])
        }
        _ => {
            locals.extend([PAYLOAD; 3]);
            c.extend([
                LocalGet(1),
                call!(B, "getModel", GET_MODEL),
                LocalSet(2),
                LocalGet(1),
                call!(B, "getIcon", ICON),
                LocalSet(3),
            ]);
            let res = l.classes.load(RESOURCE)?;
            macro_rules! themed {
                ($v:expr) => {{
                    c.extend([LocalGet(3), RefIsNull, LocalGet(3)]);
                    l.type_test(res, &mut c);
                    c.extend([I32Or, If(E)]);
                    lookup!($v);
                    c.extend([
                        LocalTee(4),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(4),
                        LocalSet(3),
                        End,
                        End,
                    ]);
                }};
            }
            macro_rules! choose_selected {
                () => {{
                    c.extend([
                        LocalGet(1),
                        call!(B, "getSelectedIcon", ICON),
                        LocalTee(4),
                        RefIsNull,
                        If(E),
                    ]);
                    themed!(state::SELECTED);
                    c.extend([Else, LocalGet(4), LocalSet(3), End]);
                }};
            }
            macro_rules! specific {
                ($name:expr,$sel:expr,$flag:expr) => {{
                    model!("isSelected");
                    c.push(If(E));
                    selected!($sel);
                    selected!("getSelectedIcon");
                    c.push(End);
                    selected!($name);
                    c.extend([LocalGet(3), RefIsNull, LocalGet(3)]);
                    l.type_test(res, &mut c);
                    c.extend([I32Or, If(E)]);
                    model!("isSelected");
                    c.push(If(E));
                    lookup!($flag | state::SELECTED);
                    c.extend([
                        LocalTee(4),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(4),
                        Return,
                        End,
                    ]);
                    lookup!(state::SELECTED);
                    c.extend([
                        LocalTee(4),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(4),
                        Return,
                        End,
                        End,
                    ]);
                    lookup!($flag);
                    c.extend([
                        LocalTee(4),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(4),
                        Return,
                        End,
                        End,
                    ]);
                }};
            }
            if k == "getIcon" {
                model!("isEnabled");
                c.extend([I32Eqz, If(E)]);
                specific!(
                    "getDisabledIcon",
                    "getDisabledSelectedIcon",
                    state::DISABLED
                );
                c.push(Else);
                model!("isPressed");
                model!("isArmed");
                c.extend([I32And, If(E)]);
                choose_selected!();
                selected!("getPressedIcon");
                themed!(state::PRESSED);
                c.push(Else);
                model!("isRollover");
                c.extend([
                    LocalGet(1),
                    call!(B, "isRolloverEnabled", "()Z"),
                    I32And,
                    If(E),
                ]);
                choose_selected!();
                specific!(
                    "getRolloverIcon",
                    "getRolloverSelectedIcon",
                    state::MOUSE_OVER
                );
                c.push(Else);
                model!("isSelected");
                c.push(If(E));
                selected!("getSelectedIcon");
                themed!(state::SELECTED);
                c.push(Else);
            }
            c.extend([LocalGet(3), RefIsNull, If(E)]);
            lookup!(state::ENABLED);
            c.extend([LocalSet(3), End]);
            if k == "getIcon" {
                c.extend([End, End, End, End]);
            }
            c.extend([
                LocalGet(3),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                LocalGet(1),
                call!(UI, "getDefaultIcon", sb::ICON),
                Else,
                LocalGet(3),
                End,
            ]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
