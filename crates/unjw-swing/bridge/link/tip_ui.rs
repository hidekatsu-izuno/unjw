//! Tooltip delegates keep application fonts, graphics and input maps live.
use super::*;
use unjw_swing::api::{
    action::STROKE,
    component::{ABSTRACT_BUTTON, COMPONENT, TIP},
    laf::{LAF, MANAGER},
    tip_ui::*,
};
const AWT: &str = "java/awt/Component";
const FONT: &str = "()Ljava/awt/Font;";
const METRICS: &str = "java/awt/FontMetrics";
const G: &str = "java/awt/Graphics";
const STR: &str = "java/lang/String";
const TEXT: &str = "()Ljava/lang/String;";
const EMPTY: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut locals = vec![];
    let mut c = vec![];
    let key = m.name.as_str();
    let owner = m.class.as_str();
    if key != "createUI" {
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
    macro_rules! inset {
        ($i:expr,$k:expr) => {
            field(
                l.classes.load("java/awt/Insets")?,
                read_slot(l, class, m, "java/awt/Insets", $k, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! tip {
        ($e:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $e,
                store(class, slot(l, class, m, METAL, "tip", TIP_TYPE)?),
            ])
        };
    }
    match key {
        "<init>" => {
            let parent = if owner == BASIC { UI } else { BASIC };
            let ty = l.classes.load(parent)?;
            let init = l
                .construct(class, &method(parent, key, "()V"), ty, class)?
                .context("tooltip UI base")?;
            c.extend([LocalGet(0), Call(init)]);
        }
        "createUI" => {
            let id = l.allocate(class, owner)?;
            let init = l
                .construct(class, &method(owner, "<init>", "()V"), id, id)?
                .context("tooltip UI")?;
            locals.push(PAYLOAD);
            if owner == SYNTH {
                c.extend([l.new_object(id), LocalTee(1), Call(init), LocalGet(1)]);
            } else {
                let global = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: owner.into(),
                            name: "sharedInstance".into(),
                            descriptor: format!("L{owner};"),
                        },
                        true,
                        true,
                    )?
                    .index;
                c.extend([
                    GlobalGet(global),
                    RefIsNull,
                    If(EMPTY),
                    l.new_object(id),
                    LocalTee(1),
                    Call(init),
                    LocalGet(1),
                    GlobalSet(global),
                    End,
                    GlobalGet(global),
                ]);
            }
        }
        "installUI" | "uninstallUI" => {
            let add = key == "installUI";
            if owner == METAL {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    Call(
                        l.special_call(class, &method(BASIC, key, INSTALL), false)?
                            .0,
                    ),
                ]);
                tip!(if add { LocalGet(1) } else { RefNull(NULL_REF) });
            } else {
                for suffix in ["Defaults", "Components", "Listeners"] {
                    if suffix == "Components" {
                        c.push(LocalGet(1));
                        if add {
                            c.extend([LocalGet(1), call!(TIP, "getTipText", TEXT)]);
                        } else {
                            c.push(lit!(""));
                        }
                        c.push(stat!(
                            unjw_swing::api::basic_html::HTML,
                            "updateRenderer",
                            "(Ljavax/swing/JComponent;Ljava/lang/String;)V"
                        ));
                        continue;
                    }
                    let prefix = if add { "install" } else { "uninstall" };
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        call!(BASIC, &format!("{prefix}{suffix}"), INSTALL),
                    ]);
                }
            }
        }
        "installDefaults" => {
            c.extend([LocalGet(1),lit!("ToolTip.background"),lit!("ToolTip.foreground"),lit!("ToolTip.font"),
 stat!(LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),
 LocalGet(1),lit!("ToolTip.border"),stat!(LAF,"installBorder","(Ljavax/swing/JComponent;Ljava/lang/String;)V")]);
        }
        "uninstallDefaults" => c.extend([LocalGet(1), stat!(LAF, "uninstallBorder", INSTALL)]),
        "installListeners" | "uninstallListeners" => {
            let op = if key == "installListeners" {
                "addPropertyChangeListener"
            } else {
                "removePropertyChangeListener"
            };
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(AWT, op, "(Ljava/beans/PropertyChangeListener;)V"),
            ]);
        }
        "propertyChange" => {
            let evt = "java/beans/PropertyChangeEvent";
            locals.extend([PAYLOAD; 2]);
            c.extend([
                LocalGet(1),
                call!(evt, "getPropertyName", TEXT),
                LocalSet(2),
            ]);
            for (i, prop) in ["tiptext", "foreground", "font", "graphicsConfiguration"]
                .into_iter()
                .enumerate()
            {
                c.extend([
                    lit!(prop),
                    LocalGet(2),
                    call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                ]);
                if i != 0 {
                    c.push(I32Or);
                }
            }
            c.extend([
                If(EMPTY),
                LocalGet(1),
                call!(evt, "getSource", "()Ljava/lang/Object;"),
                LocalTee(3),
                LocalGet(3),
                call!(TIP, "getTipText", TEXT),
                stat!(
                    unjw_swing::api::basic_html::HTML,
                    "updateRenderer",
                    "(Ljavax/swing/JComponent;Ljava/lang/String;)V"
                ),
                Return,
                End,
            ]);
            c.extend([
                lit!("component"),
                LocalGet(1),
                call!(evt, "getPropertyName", TEXT),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                call!(evt, "getSource", "()Ljava/lang/Object;"),
                call!(BASIC, "installDefaults", INSTALL),
                End,
            ]);
        }
        "isAcceleratorHidden" => c.extend([
            lit!("ToolTip.hideAccelerator"),
            stat!(MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
        ]),
        "getAcceleratorString" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.push(Block(EMPTY));
            field(
                class,
                read_slot(l, class, m, METAL, "tip", TIP_TYPE)?,
                0,
                &mut c,
            );
            c.extend([
                LocalTee(1),
                RefIsNull,
                BrIf(0),
                LocalGet(0),
                call!(METAL, "isAcceleratorHidden", "()Z"),
                BrIf(0),
                LocalGet(1),
                call!(TIP, "getComponent", "()Ljavax/swing/JComponent;"),
                LocalTee(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(ABSTRACT_BUTTON)?)),
                I32Eqz,
                BrIf(0),
                LocalGet(1),
                I32Const(2),
                call!(COMPONENT, "getInputMap", "(I)Ljavax/swing/InputMap;"),
                call!("javax/swing/InputMap", "keys", "()[Ljavax/swing/KeyStroke;"),
                LocalTee(1),
                RefIsNull,
                BrIf(0),
                LocalGet(1),
                stat!(
                    "java/lang/reflect/Array",
                    "getLength",
                    "(Ljava/lang/Object;)I"
                ),
                I32Eqz,
                BrIf(0),
                LocalGet(1),
                I32Const(0),
                stat!(
                    "java/lang/reflect/Array",
                    "get",
                    "(Ljava/lang/Object;I)Ljava/lang/Object;"
                ),
                LocalTee(1),
                call!(STROKE, "getModifiers", "()I"),
                stat!(
                    "java/awt/event/KeyEvent",
                    "getKeyModifiersText",
                    "(I)Ljava/lang/String;"
                ),
                lit!("MenuItem.acceleratorDelimiter"),
                stat!(
                    MANAGER,
                    "getString",
                    "(Ljava/lang/Object;)Ljava/lang/String;"
                ),
                LocalTee(2),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                lit!("-"),
                Else,
                LocalGet(2),
                End,
                call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                LocalGet(1),
                call!(STROKE, "getKeyCode", "()I"),
                stat!(
                    "java/awt/event/KeyEvent",
                    "getKeyText",
                    "(I)Ljava/lang/String;"
                ),
                call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                Return,
                End,
                lit!(""),
            ]);
        }
        "getMinimumSize" | "getMaximumSize" => c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(BASIC, "getPreferredSize", SIZE),
        ]),
        "getPreferredSize" | "paint" => {
            let paint = key == "paint";
            let widget = if paint { 2 } else { 1 };
            if !paint {
                locals.push(PAYLOAD);
            }
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(widget),
                call!(COMPONENT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(3),
                LocalGet(widget),
                call!(TIP, "getTipText", TEXT),
                LocalSet(4),
                LocalGet(widget),
                LocalGet(widget),
                call!(AWT, "getFont", FONT),
                call!(
                    AWT,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
                LocalSet(5),
            ]);
            let pad = 3;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(widget),
                lit!("html"),
                call!(
                    COMPONENT,
                    "getClientProperty",
                    "(Ljava/lang/Object;)Ljava/lang/Object;"
                ),
                LocalSet(7),
            ]);
            if paint {
                c.extend([
                    LocalGet(4),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    LocalGet(1),
                    LocalGet(2),
                    call!(AWT, "getForeground", "()Ljava/awt/Color;"),
                    call!(G, "setColor", "(Ljava/awt/Color;)V"),
                    LocalGet(1),
                    LocalGet(2),
                    call!(AWT, "getFont", FONT),
                    call!(G, "setFont", "(Ljava/awt/Font;)V"),
                    LocalGet(7),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                ]);
                let rect = "java/awt/Rectangle";
                let id = l.allocate(class, rect)?;
                let ctor = l
                    .construct(class, &method(rect, "<init>", "(IIII)V"), id, id)?
                    .context("tooltip html bounds")?;
                c.extend([l.new_object(id), LocalTee(6)]);
                inset!(3, "left");
                c.extend([I32Const(pad), I32Add]);
                inset!(3, "top");
                for (a, b, op) in [
                    ("left", "right", "getWidth"),
                    ("top", "bottom", "getHeight"),
                ] {
                    c.extend([LocalGet(widget), call!(AWT, op, "()I")]);
                    inset!(3, a);
                    inset!(3, b);
                    c.extend([I32Add, I32Sub]);
                    if a == "left" {
                        c.extend([I32Const(2 * pad), I32Sub]);
                    }
                }
                c.extend([
                    Call(ctor),
                    LocalGet(7),
                    LocalGet(1),
                    LocalGet(6),
                    call!(
                        unjw_swing::api::highlighter::VIEW,
                        "paint",
                        unjw_swing::api::text_views::PAINT
                    ),
                    Return,
                    End,
                    LocalGet(1),
                    LocalGet(4),
                ]);
                inset!(3, "left");
                c.extend([I32Const(pad), I32Add]);
                inset!(3, "top");
                c.extend([
                    LocalGet(5),
                    call!(METRICS, "getAscent", "()I"),
                    I32Add,
                    call!(G, "drawString", "(Ljava/lang/String;II)V"),
                ]);
            } else {
                let dim = "java/awt/Dimension";
                let ty = l.allocate(class, dim)?;
                let init = l
                    .construct(class, &method(dim, "<init>", "(II)V"), ty, ty)?
                    .context("tooltip size")?;
                c.extend([l.new_object(ty), LocalTee(6)]);
                for (first, second) in [("left", "right"), ("top", "bottom")] {
                    inset!(3, first);
                    inset!(3, second);
                    c.extend([
                        I32Add,
                        LocalGet(4),
                        RefIsNull,
                        If(BlockType::Result(ValType::I32)),
                        I32Const(0),
                        Else,
                        LocalGet(7),
                        RefIsNull,
                        If(BlockType::Result(ValType::I32)),
                        LocalGet(5),
                    ]);
                    if first == "left" {
                        c.extend([
                            LocalGet(4),
                            call!(METRICS, "stringWidth", "(Ljava/lang/String;)I"),
                            I32Const(2 * pad),
                            I32Add,
                        ]);
                    } else {
                        c.push(call!(METRICS, "getHeight", "()I"));
                    }
                    c.extend([
                        Else,
                        LocalGet(7),
                        I32Const(if first == "left" { 0 } else { 1 }),
                        call!(
                            unjw_swing::api::highlighter::VIEW,
                            "getPreferredSpan",
                            "(I)F"
                        ),
                        I32TruncSatF32S,
                    ]);
                    if first == "left" {
                        c.extend([I32Const(2 * pad), I32Add]);
                    }
                    c.extend([End, End, I32Add]);
                }
                c.extend([Call(init), LocalGet(6)]);
            }
        }
        _ => bail!("unknown tooltip UI method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
