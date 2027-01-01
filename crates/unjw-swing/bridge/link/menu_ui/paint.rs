//! Shared measurement and painting of the check, label, accelerator and arrow.
use super::*;
use unjw_swing::api::action::STROKE;
const G: &str = "java/awt/Graphics";
const FONT: &str = "java/awt/FontMetrics";
const ICON: &str = "javax/swing/Icon";
const RECT: &str = "java/awt/Rectangle";
const KEY: &str = "java/awt/event/KeyEvent";
const COLOR: &str = "()Ljava/awt/Color;";
const SET_COLOR: &str = "(Ljava/awt/Color;)V";
const SET_FONT: &str = "(Ljava/awt/Font;)V";
const GET_FONT: &str = "()Ljava/awt/Font;";
const GET_METRICS: &str = "(Ljava/awt/Font;)Ljava/awt/FontMetrics;";
const APPEND: &str = "(Ljava/lang/String;)Ljava/lang/String;";
const GET_TEXT: &str = "()Ljava/lang/String;";
const INSETS: &str = "java/awt/Insets";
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
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), $t == ICON)?.0)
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
            field(class, read_slot(l, class, m, BASE, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! read {
        ($t:expr,$i:expr,$k:expr) => {
            field(
                l.classes.load($t)?,
                read_slot(l, class, m, $t, $k, "I")?,
                $i,
                &mut c,
            )
        };
    }
    macro_rules! new{($t:expr,$i:expr,$d:expr $(,$v:expr)*)=>{{
    let ty=l.allocate(class,$t)?;let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("menu bounds")?;
    c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }}}
    macro_rules! selected {
        () => {
            c.extend([
                LocalGet(2),
                call!(ITEM, "isArmed", "()Z"),
                LocalGet(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(MENU)?)),
                LocalGet(2),
                call!(B, "isSelected", "()Z"),
                I32And,
                I32Or,
            ])
        };
    }
    match k {
        "update" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            call!(BASE, "paint", button::PAINT),
        ]),
        "getPreferredSize" | "paint" => {
            let paint = k == "paint";
            c.extend([LocalGet(0), LocalGet(1)]);
            if paint {
                c.push(LocalGet(2));
            }
            get!("checkIcon", ICON_TYPE);
            get!("arrowIcon", ICON_TYPE);
            if paint {
                get!("selectionBackground", ui::COLOR);
                get!("selectionForeground", ui::COLOR);
            }
            get!("defaultTextIconGap", "I");
            c.push(if paint {
                call!(BASE, "paintMenuItem", ui::DRAW)
            } else {
                call!(BASE, "getPreferredMenuItemSize", ui::MEASURE)
            });
        }
        "getMinimumSize" | "getMaximumSize" => {
            if n == ui::MENU {
                locals.push(PAYLOAD);
                get!("menuItem", ui::ITEM);
                c.extend([
                    call!(MENU, "isTopLevelMenu", "()Z"),
                    If(E),
                    LocalGet(1),
                    call!(JC, "getPreferredSize", "()Ljava/awt/Dimension;"),
                    LocalSet(2),
                ]);
                if k == "getMaximumSize" {
                    c.extend([
                        LocalGet(2),
                        cast(l.classes.load(DIM)?),
                        I32Const(32767),
                        store(l.classes.load(DIM)?, slot(l, class, m, DIM, "height", "I")?),
                    ]);
                }
                c.extend([LocalGet(2), Return, End]);
            }
            c.push(RefNull(NULL_REF));
        }
        "paintBackground" => {
            locals.extend([PAYLOAD, I]);
            selected!();
            c.extend([
                LocalTee(5),
                LocalGet(2),
                call!(JC, "isOpaque", "()Z"),
                I32Or,
                If(E),
                LocalGet(1),
                call!(G, "getColor", COLOR),
                LocalSet(4),
                LocalGet(1),
                LocalGet(5),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(3),
                Else,
                LocalGet(2),
                call!(AWT, "getBackground", COLOR),
                End,
                call!(G, "setColor", SET_COLOR),
                LocalGet(1),
                I32Const(0),
                I32Const(0),
                LocalGet(2),
                call!(AWT, "getWidth", "()I"),
                LocalGet(2),
                call!(AWT, "getHeight", "()I"),
                call!(G, "fillRect", "(IIII)V"),
                LocalGet(1),
                LocalGet(4),
                call!(G, "setColor", SET_COLOR),
                End,
            ]);
        }
        "paintText" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(2),
                call!(AWT, "isEnabled", "()Z"),
                I32Eqz,
                If(E),
                LocalGet(1),
            ]);
            get!("disabledForeground", ui::COLOR);
            c.extend([call!(G, "setColor", SET_COLOR), Else]);
            selected!();
            c.extend([If(E), LocalGet(1)]);
            get!("selectionForeground", ui::COLOR);
            c.extend([
                call!(G, "setColor", SET_COLOR),
                End,
                End,
                LocalGet(1),
                call!(G, "getFontMetrics", "()Ljava/awt/FontMetrics;"),
                LocalSet(5),
                LocalGet(1),
                LocalGet(4),
                LocalGet(5),
            ]);
            read!(RECT, 3, "x");
            read!(RECT, 3, "y");
            c.extend([
                LocalGet(5),
                call!(FONT, "getAscent", "()I"),
                I32Add,
                LocalGet(2),
                call!(B, "getDisplayedMnemonicIndex", "()I"),
                LocalGet(4),
                call!(STR, "length", "()I"),
            ]);
            for (t, name, d) in [
                (G, "drawString", "(Ljava/lang/String;II)V"),
                (STR, "substring", "(II)Ljava/lang/String;"),
                (STR, "charAt", "(I)C"),
                (FONT, "stringWidth", "(Ljava/lang/String;)I"),
                (FONT, "charWidth", "(C)I"),
                (G, "fillRect", "(IIII)V"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(t, name, d), false)?.0,
                ));
            }
            c.push(Call(l.import(Import::SwingUnderline)));
        }
        "getPreferredMenuItemSize" | "paintMenuItem" => {
            let paint = k == "paintMenuItem";
            let (item, check, arrow, gap, first) = if paint {
                (2, 3, 4, 7, 8)
            } else {
                (1, 2, 3, 4, 5)
            };
            let [
                insets,
                icon,
                text,
                fm,
                accel,
                afm,
                caption,
                hold_font,
                hold_color,
                temp,
                x,
                height,
                w,
                h,
                y,
            ] = std::array::from_fn::<_, 15, _>(|i| first + i as u32);
            locals.extend([PAYLOAD; 10]);
            locals.extend([I; 5]);
            c.extend([
                LocalGet(item),
                call!(JC, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(insets),
                LocalGet(item),
                call!(B, "getIcon", "()Ljavax/swing/Icon;"),
                LocalSet(icon),
                LocalGet(item),
                call!(B, "getText", GET_TEXT),
                LocalSet(text),
                LocalGet(item),
                LocalGet(item),
                call!(AWT, "getFont", GET_FONT),
                call!(AWT, "getFontMetrics", GET_METRICS),
                LocalSet(fm),
                LocalGet(item),
                RefTestNonNull(HeapType::Concrete(l.classes.load(MENU)?)),
                If(E),
                LocalGet(item),
                call!(MENU, "isTopLevelMenu", "()Z"),
                If(E),
                RefNull(NULL_REF),
                LocalSet(check),
                RefNull(NULL_REF),
                LocalSet(arrow),
                End,
                End,
            ]);
            if paint {
                c.extend([
                    LocalGet(1),
                    call!(G, "getFont", GET_FONT),
                    LocalSet(hold_font),
                    LocalGet(1),
                    call!(G, "getColor", COLOR),
                    LocalSet(hold_color),
                    LocalGet(1),
                    LocalGet(item),
                    call!(AWT, "getFont", GET_FONT),
                    call!(G, "setFont", SET_FONT),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(item),
                    LocalGet(5),
                    call!(BASE, "paintBackground", ui::BACK),
                    LocalGet(item),
                    call!(AWT, "getHeight", "()I"),
                    LocalSet(height),
                ]);
            }
            read!(INSETS, insets, "left");
            c.extend([LocalGet(gap), I32Add, LocalSet(x)]);
            c.extend([
                LocalGet(item),
                call!(ITEM, "getAccelerator", "()Ljavax/swing/KeyStroke;"),
                LocalTee(accel),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(item),
            ]);
            get!("acceleratorFont", ui::FONT);
            c.extend([
                LocalTee(temp),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(item),
                call!(AWT, "getFont", GET_FONT),
                Else,
                LocalGet(temp),
                End,
                call!(AWT, "getFontMetrics", GET_METRICS),
                LocalSet(afm),
                LocalGet(accel),
                call!(STROKE, "getModifiers", "()I"),
                LocalTee(w),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(w),
                stat!(KEY, "getKeyModifiersText", "(I)Ljava/lang/String;"),
            ]);
            get!("acceleratorDelimiter", ui::STR);
            c.extend([
                call!(STR, "concat", APPEND),
                Else,
                lit!(""),
                End,
                LocalGet(accel),
                call!(STROKE, "getKeyCode", "()I"),
                LocalTee(w),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(w),
                stat!(KEY, "getKeyText", "(I)Ljava/lang/String;"),
                Else,
                LocalGet(accel),
                call!(STROKE, "getKeyChar", "()C"),
                stat!(STR, "valueOf", "(C)Ljava/lang/String;"),
                End,
                call!(STR, "concat", APPEND),
                LocalSet(caption),
                End,
            ]);
            for part in [check, icon, text, caption, arrow] {
                c.extend([LocalGet(part), RefIsNull, I32Eqz, If(E)]);
                let label = part == text || part == caption;
                let metrics = if part == text { fm } else { afm };
                if label {
                    c.extend([
                        LocalGet(metrics),
                        LocalGet(part),
                        call!(FONT, "stringWidth", "(Ljava/lang/String;)I"),
                        LocalSet(w),
                        LocalGet(metrics),
                        call!(FONT, "getHeight", "()I"),
                        LocalSet(h),
                    ]);
                } else {
                    c.extend([
                        LocalGet(part),
                        call!(ICON, "getIconWidth", "()I"),
                        LocalSet(w),
                        LocalGet(part),
                        call!(ICON, "getIconHeight", "()I"),
                        LocalSet(h),
                    ]);
                }
                if paint {
                    c.extend([
                        LocalGet(height),
                        LocalGet(h),
                        I32Sub,
                        I32Const(2),
                        I32DivS,
                        LocalSet(y),
                    ]);
                    if part == text {
                        new!(
                            RECT,
                            temp,
                            "(IIII)V",
                            LocalGet(x),
                            LocalGet(y),
                            LocalGet(w),
                            LocalGet(h)
                        );
                        c.extend([
                            LocalGet(0),
                            LocalGet(1),
                            LocalGet(item),
                            LocalGet(temp),
                            LocalGet(text),
                            call!(BASE, "paintText", ui::TEXT),
                        ]);
                    } else if part == caption {
                        c.push(LocalGet(1));
                        get!("acceleratorFont", ui::FONT);
                        c.extend([
                            call!(G, "setFont", SET_FONT),
                            LocalGet(1),
                            LocalGet(caption),
                            LocalGet(x),
                            LocalGet(y),
                            LocalGet(afm),
                            call!(FONT, "getAscent", "()I"),
                            I32Add,
                            call!(G, "drawString", "(Ljava/lang/String;II)V"),
                        ]);
                    } else {
                        c.extend([LocalGet(part), LocalGet(item), LocalGet(1)]);
                        if part == arrow {
                            c.extend([
                                LocalGet(item),
                                call!(AWT, "getWidth", "()I"),
                                LocalGet(w),
                                I32Sub,
                            ]);
                            read!(INSETS, insets, "right");
                            c.push(I32Sub);
                        } else {
                            c.push(LocalGet(x));
                        }
                        c.extend([
                            LocalGet(y),
                            call!(
                                ICON,
                                "paintIcon",
                                "(Ljava/awt/Component;Ljava/awt/Graphics;II)V"
                            ),
                        ]);
                    }
                } else {
                    c.extend([
                        LocalGet(h),
                        LocalGet(height),
                        I32GtS,
                        If(E),
                        LocalGet(h),
                        LocalSet(height),
                        End,
                    ]);
                }
                c.extend([
                    LocalGet(w),
                    If(E),
                    LocalGet(x),
                    LocalGet(w),
                    I32Add,
                    LocalGet(gap),
                    I32Add,
                    LocalSet(x),
                    End,
                    End,
                ]);
            }
            if paint {
                c.extend([
                    LocalGet(1),
                    LocalGet(hold_color),
                    call!(G, "setColor", SET_COLOR),
                    LocalGet(1),
                    LocalGet(hold_font),
                    call!(G, "setFont", SET_FONT),
                ]);
            } else {
                read!(INSETS, insets, "right");
                c.extend([LocalGet(x), I32Add, I32Const(1), I32Or, LocalSet(x)]);
                read!(INSETS, insets, "top");
                read!(INSETS, insets, "bottom");
                c.extend([
                    I32Add,
                    LocalGet(height),
                    I32Add,
                    LocalSet(height),
                    LocalGet(0),
                    call!(BASE, "getPropertyPrefix", button::PREFIX),
                    lit!(".evenHeight"),
                    call!(STR, "concat", APPEND),
                    stat!(MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                    I32Eqz,
                    If(E),
                    LocalGet(height),
                    I32Const(1),
                    I32Or,
                    LocalSet(height),
                    End,
                ]);
                new!(DIM, temp, "(II)V", LocalGet(x), LocalGet(height));
                c.push(LocalGet(temp));
            }
        }
        _ => bail!("unknown menu painting method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
