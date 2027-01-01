//! The same BasicHTML caption lifecycle is used by menu items and buttons.
use super::*;
use unjw_swing::api::{
    basic_html as html,
    highlighter::{VIEW, view::AXIS},
    menu_layout as ml, painting,
};
const DIM: &str = "java/awt/Dimension";
const RECT: &str = "java/awt/Rectangle";
const PROP: &str = "java/beans/PropertyChangeEvent";
fn lit<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
pub(in super::super) fn refresh<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
    button: u32,
    install: bool,
) -> Result<()> {
    c.push(LocalGet(button));
    if install {
        c.extend([
            LocalGet(button),
            Call(
                l.virtual_call(class, &method(B, "getText", ui::PREFIX), false)?
                    .0,
            ),
        ]);
    } else {
        c.push(lit(l, ""));
    }
    c.push(Call(l.call(
        class,
        &method(
            html::HTML,
            "updateRenderer",
            "(Ljavax/swing/JComponent;Ljava/lang/String;)V",
        ),
        false,
    )?));
    Ok(())
}
pub(in super::super) fn property<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
    menu: bool,
) -> Result<()> {
    for (i, key) in ["text", "font", "foreground"].into_iter().enumerate() {
        c.extend([
            lit(l, key),
            LocalGet(3),
            Call(
                l.virtual_call(
                    class,
                    &method(STR, "equals", "(Ljava/lang/Object;)Z"),
                    false,
                )?
                .0,
            ),
        ]);
        if i != 0 {
            c.push(I32Or);
        }
    }
    c.extend([
        LocalGet(1),
        Call(l.call(
            class,
            &method(
                painting::UTILS,
                "isScaleChanged",
                "(Ljava/beans/PropertyChangeEvent;)Z",
            ),
            false,
        )?),
    ]);
    if menu {
        c.extend([
            If(BlockType::Result(I)),
            LocalGet(1),
            Call(
                l.virtual_call(class, &method(PROP, "getSource", SOURCE), false)?
                    .0,
            ),
            Call(l.call(
                class,
                &method(
                    ml::HELPER,
                    "clearUsedParentClientProperties",
                    "(Ljavax/swing/JMenuItem;)V",
                ),
                false,
            )?),
            I32Const(1),
            Else,
            I32Const(0),
            End,
        ]);
    }
    c.extend([I32Or, If(E)]);
    if menu {
        c.extend([
            LocalGet(1),
            Call(
                l.virtual_call(class, &method(PROP, "getSource", SOURCE), false)?
                    .0,
            ),
            LocalSet(2),
        ]);
    }
    refresh(l, class, c, 2, true)?;
    c.extend([Return, End]);
    Ok(())
}
pub(in super::super) fn view<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
    button: u32,
) -> Result<()> {
    c.extend([
        LocalGet(button),
        lit(l, "html"),
        Call(
            l.virtual_call(class, &method(JC, "getClientProperty", GET), false)?
                .0,
        ),
    ]);
    Ok(())
}
pub(in super::super) fn size<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<W<'static>>,
    menu: bool,
) -> Result<()> {
    let ty = l.classes.load(DIM)?;
    view(l, class, c, 1)?;
    c.push(LocalSet(2));
    if menu {
        c.extend([
            LocalGet(2),
            RefIsNull,
            If(E),
            RefNull(NULL_REF),
            Return,
            End,
        ]);
    }
    c.extend([
        LocalGet(0),
        LocalGet(1),
        Call(
            l.virtual_call(
                class,
                &method(&m.class, "getPreferredSize", ui::SIZE),
                false,
            )?
            .0,
        ),
        LocalSet(3),
        LocalGet(2),
        RefIsNull,
        I32Eqz,
        LocalGet(3),
        RefIsNull,
        I32Eqz,
        I32And,
        If(E),
        LocalGet(3),
        cast(ty),
    ]);
    field(ty, read_slot(l, class, m, DIM, "width", "I")?, 3, c);
    c.push(F32ConvertI32S);
    let min = m.name == "getMinimumSize";
    let spans = if min {
        ["getPreferredSpan", "getMinimumSpan"]
    } else {
        ["getMaximumSpan", "getPreferredSpan"]
    };
    for key in spans {
        c.extend([
            LocalGet(2),
            I32Const(0),
            Call(l.virtual_call(class, &method(VIEW, key, AXIS), false)?.0),
        ]);
    }
    c.extend([
        F32Sub,
        if min { F32Sub } else { F32Add },
        I32TruncSatF32S,
        store(ty, slot(l, class, m, DIM, "width", "I")?),
        End,
        LocalGet(3),
    ]);
    Ok(())
}
pub(in super::super) fn paint<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
    button: u32,
    rect: u32,
    temp: u32,
) -> Result<()> {
    view(l, class, c, button)?;
    c.extend([
        LocalTee(temp),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(temp),
        LocalGet(1),
        LocalGet(rect),
        Call(
            l.virtual_call(
                class,
                &method(VIEW, "paint", "(Ljava/awt/Graphics;Ljava/awt/Shape;)V"),
                false,
            )?
            .0,
        ),
        Else,
    ]);
    Ok(())
}
pub(super) fn baseline<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<W<'static>>,
    rect: u32,
    temp: u32,
    offset: u32,
) -> Result<()> {
    view(l, class, c, 1)?;
    c.extend([LocalTee(temp), RefIsNull, I32Eqz, If(E), LocalGet(temp)]);
    let rt = l.classes.load(RECT)?;
    for key in ["width", "height"] {
        field(rt, read_slot(l, class, m, RECT, key, "I")?, rect, c);
    }
    c.extend([
        Call(l.call(
            class,
            &method(html::HTML, "getHTMLBaseline", html::BASELINE),
            false,
        )?),
        LocalTee(offset),
        I32Const(0),
        I32LtS,
        If(E),
        LocalGet(offset),
        Return,
        End,
    ]);
    field(rt, read_slot(l, class, m, RECT, "y", "I")?, rect, c);
    c.extend([LocalGet(offset), I32Add, Return, End]);
    Ok(())
}
