//! Separator geometry is expressed in the component's current orientation.
use super::*;
use unjw_swing::api::{
    button_ui::SIZE,
    component::SEPARATOR,
    laf::{LAF, MANAGER},
    resources::RESOURCE,
    separator_ui::{ARG, BASIC, POPUP},
    toolbar::{BASIC_SEP, SEP, SET_SIZE, SIZE as DIMENSION},
};
const DIM: &str = "java/awt/Dimension";
const G: &str = "java/awt/Graphics";
const AWT: &str = "java/awt/Component";
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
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
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! read {
        ($i:expr,$key:expr) => {
            field(
                l.classes.load(DIM)?,
                read_slot(l, class, m, DIM, $key, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! dimension {
        ($i:expr) => {{
            let t = l.allocate(class, DIM)?;
            let init = l
                .construct(class, &method(DIM, "<init>", "(II)V"), t, t)?
                .context("separator dimension")?;
            c.extend([l.new_object(t), LocalTee($i)]);
            init
        }};
    }
    match k {
        "createUI" => {
            let t = l.allocate(class, n)?;
            let init = l
                .construct(class, &method(n, "<init>", "()V"), t, t)?
                .context("separator UI")?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(t), LocalTee(1), Call(init), LocalGet(1)]);
        }
        "installUI" | "uninstallUI" => {
            nonnull(1, l, &mut c);
            let prefix = if k == "installUI" {
                "install"
            } else {
                "uninstall"
            };
            for suffix in ["Defaults", "Listeners"] {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(BASIC, &format!("{prefix}{suffix}"), ARG),
                ]);
            }
        }
        "installDefaults" if n == BASIC_SEP => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let resource = l.classes.load(RESOURCE)?;
            c.extend([
                LocalGet(1),
                call!(SEP, "getSeparatorSize", DIMENSION),
                LocalTee(2),
            ]);
            l.type_test(resource, &mut c);
            c.extend([
                LocalGet(2),
                RefIsNull,
                I32Or,
                If(E),
                lit!("ToolBar.separatorSize"),
                stat!(MANAGER, "get", "(Ljava/lang/Object;)Ljava/lang/Object;"),
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                call!(SEPARATOR, "getOrientation", "()I"),
                I32Eqz,
                If(E),
            ]);
            let init = dimension!(3);
            read!(2, "height");
            read!(2, "width");
            c.extend([
                Call(init),
                LocalGet(3),
                LocalSet(2),
                End,
                LocalGet(1),
                LocalGet(2),
                call!(SEP, "setSeparatorSize", SET_SIZE),
                End,
                End,
            ]);
        }
        "installDefaults" => c.extend([
            LocalGet(1),
            lit!("Separator.background"),
            lit!("Separator.foreground"),
            stat!(
                LAF,
                "installColors",
                "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;)V"
            ),
            LocalGet(1),
            lit!("opaque"),
            I32Const(0),
            stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
            stat!(
                LAF,
                "installProperty",
                "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
            ),
        ]),
        "uninstallDefaults" | "installListeners" | "uninstallListeners" => {}
        "getMinimumSize" => c.push(RefNull(NULL_REF)),
        "getPreferredSize" if n == BASIC_SEP => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(SEP, "getSeparatorSize", DIMENSION),
                LocalTee(2),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                LocalGet(2),
                call!(DIM, "getSize", DIMENSION),
                End,
            ]);
        }
        "getPreferredSize" | "getMaximumSize" => {
            let max = k == "getMaximumSize";
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            if max {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(BASIC, "getPreferredSize", SIZE),
                    LocalSet(3),
                ]);
                nonnull(3, l, &mut c);
            }
            if n != POPUP {
                c.extend([
                    LocalGet(1),
                    call!(SEPARATOR, "getOrientation", "()I"),
                    LocalSet(4),
                ]);
            }
            let init = dimension!(2);
            for key in ["width", "height"] {
                if max {
                    read!(3, key);
                } else {
                    c.push(I32Const(2));
                }
                c.extend([I32Const(if max { 32767 } else { 0 }), LocalGet(4)]);
                if key == "height" {
                    c.push(I32Eqz);
                }
                c.push(Select);
            }
            c.extend([Call(init), LocalGet(2)]);
        }
        "paint" if n == BASIC_SEP => {}
        "paint" => {
            if n == BASIC {
                c.extend([
                    LocalGet(2),
                    call!(SEPARATOR, "getOrientation", "()I"),
                    If(E),
                ]);
            }
            for vertical in [true, false] {
                if n == POPUP && vertical {
                    continue;
                }
                for (i, key) in [(0, "getForeground"), (1, "getBackground")] {
                    c.extend([
                        LocalGet(1),
                        LocalGet(2),
                        call!(AWT, key, "()Ljava/awt/Color;"),
                        call!(G, "setColor", "(Ljava/awt/Color;)V"),
                        LocalGet(1),
                    ]);
                    if vertical {
                        c.extend([
                            I32Const(i),
                            I32Const(0),
                            I32Const(i),
                            LocalGet(2),
                            call!(AWT, "getHeight", "()I"),
                        ]);
                    } else {
                        c.extend([
                            I32Const(0),
                            I32Const(i),
                            LocalGet(2),
                            call!(AWT, "getWidth", "()I"),
                            I32Const(i),
                        ]);
                    }
                    c.push(call!(G, "drawLine", "(IIII)V"));
                }
                if n == BASIC {
                    c.push(if vertical { Else } else { End });
                }
            }
        }
        _ => bail!("unknown separator operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
