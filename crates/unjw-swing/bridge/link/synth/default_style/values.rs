//! State-specific values, default state fallback and UIResource overrides.
use super::*;
use unjw_swing::api::defaults::{CREATE, LAZY};
pub(in super::super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
    mut locals: Vec<ValType>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    ops!(l, class, m, n, c);
    let first = l.signature(d)?.params.len() as u32 + 1;
    locals.resize(3, PAYLOAD);
    macro_rules! parent {
        ($key:expr,$d:expr) => {
            Call(l.special_call(class, &method(s::STYLE, $key, $d), false)?.0)
        };
    }
    macro_rules! iface {
        ($ty:expr,$key:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($ty, $key, $d), true)?.0)
        };
    }
    macro_rules! found {
        ($idx:expr) => {
            c.extend([
                LocalTee($idx),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet($idx),
                Return,
                End,
            ])
        };
    }
    match k {
        "getGraphicsUtils" => {
            get!("synthGraphics", api::GRAPHICS_REF);
            found!(first);
            c.extend([LocalGet(0), LocalGet(1), parent!(k, d)]);
        }
        "getInsets" => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                parent!(k, d),
                LocalSet(2),
            ]);
            get!("insets", api::INSETS);
            c.extend([LocalTee(first), RefIsNull, I32Eqz, If(E)]);
            let ty = l.classes.load(INSETS)?;
            for key in ["top", "left", "bottom", "right"] {
                c.extend([LocalGet(2), cast(ty)]);
                field(ty, read_slot(l, class, m, INSETS, key, "I")?, first, &mut c);
                c.push(store(ty, slot(l, class, m, INSETS, key, "I")?));
            }
            c.extend([End, LocalGet(2)]);
        }
        "isOpaque" => get!("opaque", "Z"),
        "getDefaultValue" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            parent!("get", s::READ),
        ]),
        "get" => {
            let (state, map, value) = (first, first + 1, first + 2);
            let lazy = l.classes.load(LAZY)?;
            for target in 0..3 {
                if target < 2 {
                    c.push(LocalGet(0));
                    if target == 0 {
                        c.extend([LocalGet(1), call!(s::CONTEXT, "getComponentState", "()I")]);
                    } else {
                        c.push(I32Const(0));
                    }
                    c.extend([
                        call!(STYLE, "getStateInfo", api::MATCH),
                        LocalTee(state),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(state),
                        call!(INFO, "getData", api::GET_DATA),
                    ]);
                } else {
                    get!("data", api::DATA);
                }
                c.extend([
                    LocalTee(map),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(map),
                    LocalGet(2),
                    iface!(MAP, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                    LocalTee(value),
                ]);
                l.type_test(lazy, &mut c);
                c.extend([
                    If(E),
                    LocalGet(map),
                    LocalGet(2),
                    LocalGet(value),
                    RefNull(NULL_REF),
                    iface!(LAZY, "createValue", CREATE),
                    LocalTee(value),
                    iface!(MAP, "put", PUT),
                    W::Drop,
                    End,
                    LocalGet(value),
                ]);
                found!(value);
                c.push(End);
                if target < 2 {
                    c.push(End);
                }
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(STYLE, "getDefaultValue", s::READ),
            ]);
        }
        "getFont" | "getColor" | "getFontForState" | "getColorForState"
            if matches!(d, s::GET_COLOR | s::GET_FONT) =>
        {
            let color = d == s::GET_COLOR;
            if !k.ends_with("ForState") {
                get!("xml", "[C");
                c.extend([RefIsNull, I32Eqz, If(E), LocalGet(0), LocalGet(1)]);
                if color {
                    c.push(LocalGet(2));
                }
                c.extend([parent!(k, d), Return, End]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(s::CONTEXT, "getComponent", s::GET_COMPONENT),
                LocalGet(1),
                call!(s::CONTEXT, "getRegion", "()Ljavax/swing/plaf/synth/Region;"),
                LocalGet(1),
                call!(s::CONTEXT, "getComponentState", "()I"),
            ]);
            if color {
                c.push(LocalGet(2));
            }
            c.push(call!(
                STYLE,
                k,
                if color { api::COLOR_FOR } else { api::FONT_FOR }
            ));
        }
        "getColor" | "getFont" => {
            let resource = l.classes.load("javax/swing/plaf/UIResource")?;
            c.extend([
                LocalGet(2),
                call!(s::REGION, "isSubregion", "()Z"),
                I32Eqz,
                LocalGet(3),
                I32Const(1),
                I32Eq,
                I32And,
                If(E),
            ]);
            if k == "getFont" {
                c.extend([
                    LocalGet(1),
                    call!(AWT, k, "()Ljava/awt/Font;"),
                    Return,
                    End,
                    LocalGet(1),
                    call!(AWT, k, "()Ljava/awt/Font;"),
                    LocalTee(first),
                    RefIsNull,
                    I32Eqz,
                    LocalGet(first),
                ]);
                l.type_test(resource, &mut c);
                c.extend([
                    I32Eqz,
                    I32And,
                    If(E),
                    LocalGet(first),
                    Return,
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    call!(STYLE, "getFontForState", api::FONT_FOR),
                ]);
            } else {
                for pass in 0..2 {
                    for (name, getter) in [
                        ("BACKGROUND", "getBackground"),
                        ("FOREGROUND", "getForeground"),
                        ("TEXT_FOREGROUND", "getForeground"),
                        ("TEXT_BACKGROUND", "getBackground"),
                    ] {
                        if pass == 0 && name == "TEXT_BACKGROUND" {
                            continue;
                        }
                        let color = l.classes.load(s::COLOR)?;
                        let idx = l
                            .field(
                                class,
                                m,
                                &FieldRef {
                                    class: s::COLOR.into(),
                                    name: name.into(),
                                    descriptor: s::COLOR_REF.into(),
                                },
                                true,
                                false,
                            )?
                            .index;
                        c.extend([
                            Call(l.initialize(color)),
                            LocalGet(4),
                            GlobalGet(idx),
                            RefEq,
                            If(E),
                            LocalGet(1),
                            call!(AWT, getter, "()Ljava/awt/Color;"),
                        ]);
                        if name == "TEXT_FOREGROUND" && pass == 0 {
                            c.push(LocalTee(first));
                            l.type_test(resource, &mut c);
                            c.extend([I32Eqz, If(E), LocalGet(first), Return, End]);
                        } else {
                            c.push(Return);
                        }
                        c.push(End);
                    }
                    if pass == 0 {
                        c.extend([
                            End,
                            LocalGet(0),
                            LocalGet(1),
                            LocalGet(2),
                            LocalGet(3),
                            LocalGet(4),
                            call!(STYLE, "getColorForState", api::COLOR_FOR),
                        ]);
                        found!(first);
                    }
                }
                c.push(RefNull(NULL_REF));
            }
        }
        "getFontForState" | "getColorForState" => {
            let font = k == "getFontForState";
            if font {
                c.extend([LocalGet(1), RefIsNull, If(E)]);
                get!("font", api::FONT);
                c.extend([Return, End]);
            }
            for requested in [true, false] {
                c.extend([
                    LocalGet(0),
                    if requested { LocalGet(3) } else { I32Const(0) },
                    call!(STYLE, "getStateInfo", api::MATCH),
                    LocalTee(first),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(first),
                ]);
                if font {
                    c.push(call!(INFO, "getFont", "()Ljava/awt/Font;"));
                } else {
                    c.extend([LocalGet(4), call!(INFO, "getColor", api::READ_COLOR)]);
                }
                found!(first + 1);
                c.push(End);
            }
            if font {
                get!("font", api::FONT);
            } else {
                c.push(RefNull(NULL_REF));
            }
        }
        _ => bail!("unknown Synth style value {k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
