//! Basic border factories and the BasicGraphicsUtils public entry points.
use super::*;
use unjw_swing::api::{
    basic_borders as b,
    basic_borders::strokes as op,
    button::BUTTON_API as MODEL,
    component::{ABSTRACT_BUTTON as BUTTON, GET_MODEL, PUSH},
    laf::{DEFAULTS, GET_DEFAULTS, MANAGER},
    metal_borders::MARGIN,
    resources as r, split as split_ui,
    text::TEXT_COMPONENT,
};
const AWT: &str = "java/awt/Component";
const G: &str = "java/awt/Graphics";
const INSETS: &str = "java/awt/Insets";
const COLOR: &str = "Ljava/awt/Color;";
const STR: &str = "java/lang/String";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
mod divider;
mod paint;
mod text;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let k = m.name.as_str();
    let n = m.class.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if !matches!(n, b::FACTORY | b::GRAPHICS) || k == "<init>" {
        nonnull(0, l, &mut c);
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! new{($t:expr,$i:expr,$d:expr $(,$v:expr)*)=>{{
 let id=l.allocate(class,$t)?;
 let init=l.construct(class,&method($t,"<init>",$d),id,id)?.context("basic border constructor")?;
 c.extend([l.new_object(id),LocalTee($i),$($v,)* Call(init)]);
 }}}
    macro_rules! color {
        ($key:expr) => {
            c.extend([
                LocalGet(0),
                lit!($key),
                call!(DEFAULTS, "getColor", "(Ljava/lang/Object;)Ljava/awt/Color;"),
            ])
        };
    }
    match (n, k) {
        (b::FACTORY | b::GRAPHICS, "<init>") => {}
        (b::FACTORY, _) => {
            locals.extend([PAYLOAD; 4]);
            c.extend([
                Call(l.call(
                    class,
                    &method(MANAGER, "getLookAndFeelDefaults", GET_DEFAULTS),
                    false,
                )?),
                LocalSet(0),
            ]);
            let compound = matches!(
                k,
                "getButtonBorder"
                    | "getToggleButtonBorder"
                    | "getRadioButtonBorder"
                    | "getInternalFrameBorder"
            );
            match k {
                "getProgressBarBorder" => {
                    new!("java/awt/Color", 2, "(I)V", I32Const(0x00ff00));
                    new!(r::LINE_UI, 1, r::LINE_ARGS[1], LocalGet(2), I32Const(2));
                }
                "getInternalFrameBorder" => {
                    let t = l.allocate(class, r::BEVEL)?;
                    let init = l
                        .construct(class, &method(r::BEVEL, "<init>", r::BEVEL_CTORS[2]), t, t)?
                        .context("internal frame bevel")?;
                    c.extend([l.new_object(t), LocalTee(1), I32Const(0)]);
                    for key in ["Light", "Highlight", "DarkShadow", "Shadow"] {
                        color!(format!("InternalFrame.border{key}"));
                    }
                    c.push(Call(init));
                    color!("InternalFrame.borderColor");
                    c.push(LocalSet(3));
                    new!(r::LINE, 2, r::LINE_ARGS[1], LocalGet(3), I32Const(1));
                }
                _ => {
                    let name = match k {
                        "getButtonBorder" => b::BUTTON,
                        "getToggleButtonBorder" => b::TOGGLE,
                        "getRadioButtonBorder" => b::RADIO,
                        "getTextFieldBorder" => b::FIELD,
                        "getMenuBarBorder" => b::BAR,
                        "getSplitPaneBorder" => split_ui::FRAME,
                        "getSplitPaneDividerBorder" => b::DIVIDER,
                        _ => bail!("unknown Basic border factory {m:?}"),
                    };
                    let prefix = if name == b::DIVIDER {
                        "SplitPane"
                    } else {
                        &k[3..k.len() - 6]
                    };
                    let keys: &[&str] = match name {
                        b::BAR => &b::TWO,
                        split_ui::FRAME | b::DIVIDER => &["highlight", "darkShadow"],
                        _ => &["shadow", "darkShadow", "light", "highlight"],
                    };
                    let d = if keys.len() == 2 {
                        split_ui::FRAME_INIT
                    } else {
                        b::INIT
                    };
                    let ty = l.allocate(class, name)?;
                    let init = l
                        .construct(class, &method(name, "<init>", d), ty, ty)?
                        .context("basic border")?;
                    c.extend([l.new_object(ty), LocalTee(1)]);
                    for key in keys {
                        color!(format!("{prefix}.{key}"));
                    }
                    c.push(Call(init));
                    if compound {
                        new!(MARGIN, 2, "()V");
                    }
                }
            }
            if compound {
                new!(r::COMPOUND_UI, 3, r::BORDER_PAIR, LocalGet(1), LocalGet(2));
                c.push(LocalGet(3));
            } else {
                c.push(LocalGet(1));
            }
        }
        (b::GRAPHICS, "getGrooveInsets" | "getEtchedInsets") => {
            locals.push(PAYLOAD);
            let key = if k == "getGrooveInsets" {
                "GROOVE_INSETS"
            } else {
                "ETCHED_INSETS"
            };
            let index = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: n.into(),
                        name: key.into(),
                        descriptor: "Ljava/awt/Insets;".into(),
                    },
                    true,
                    true,
                )?
                .index;
            c.extend([GlobalGet(index), RefIsNull, If(E)]);
            new!(
                INSETS,
                0,
                "(IIII)V",
                I32Const(2),
                I32Const(2),
                I32Const(2),
                I32Const(2)
            );
            c.extend([LocalGet(0), GlobalSet(index), End, GlobalGet(index)]);
        }
        (
            b::GRAPHICS,
            "drawString"
            | "drawStringUnderlineCharAt"
            | "getClippedString"
            | "getStringWidth"
            | "getPreferredButtonSize"
            | "drawDashedRect",
        ) => return text::bind(l, class, m, c),
        (b::GRAPHICS, _) => return paint::bind(l, class, m, c),
        (b::TOGGLE | b::RADIO | b::ROLLOVER, "<init>") => {
            let parent = l.classes.load(b::BUTTON)?;
            let init = l
                .construct(class, &method(b::BUTTON, k, b::INIT), parent, class)?
                .context("basic button border")?;
            c.extend((0..=4).map(LocalGet));
            c.push(Call(init));
        }
        (_, "<init>") => {
            let keys: &[&str] = match n {
                b::BAR => &b::TWO,
                b::DIVIDER => &["highlight", "shadow"],
                _ => &b::COLORS,
            };
            for (i, key) in keys.iter().enumerate() {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(i as u32 + 1),
                    store(class, slot(l, class, m, n, key, COLOR)?),
                ]);
            }
        }
        (b::DIVIDER, _) => return divider::bind(l, class, m, c),
        (_, "getBorderInsets") => {
            let sides = match n {
                b::BAR => [0, 0, 2, 0],
                b::BUTTON => [2, 3, 3, 3],
                _ => [2; 4],
            };
            if n == b::FIELD {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(TEXT_COMPONENT)?)),
                    If(E),
                    LocalGet(1),
                    call!(TEXT_COMPONENT, "getMargin", "()Ljava/awt/Insets;"),
                    LocalSet(3),
                    End,
                ]);
            }
            let ty = l.classes.load(INSETS)?;
            for (key, value) in r::SIDES.into_iter().zip(sides) {
                c.extend([LocalGet(2), cast(ty), I32Const(value)]);
                if n == b::FIELD {
                    c.extend([
                        LocalGet(3),
                        RefIsNull,
                        If(BlockType::Result(I)),
                        I32Const(0),
                        Else,
                    ]);
                    field(ty, read_slot(l, class, m, INSETS, key, "I")?, 3, &mut c);
                    c.extend([End, I32Add]);
                }
                c.push(store(ty, slot(l, class, m, INSETS, key, "I")?));
            }
            c.push(LocalGet(2));
        }
        (_, "paintBorder") => return paint::bind(l, class, m, c),
        _ => bail!("unknown Basic border method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
