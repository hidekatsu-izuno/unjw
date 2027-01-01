//! Keep the default style of rich text panes in sync with their display font.
use super::*;
use tv::{delegates as ui, flow as f, themes as t};
use unjw_swing::api::{component::COMPONENT, text::TEXT_COMPONENT};
const HONOR: &str = "JEditorPane.honorDisplayProperties";
const W3C: &str = "JEditorPane.w3cLengthUnits";
const FONT_KEY: &str = "FONT_ATTRIBUTE_KEY";
const BOOL: &str = "java/lang/Boolean";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let parent = match n {
        ui::EDITOR => f::BASIC_UI,
        ui::RICH => ui::EDITOR,
        t::RICH => t::EDITOR,
        _ => bail!("unknown editor display {n}"),
    };
    ops!(l, class, m, n, c);
    if k != "uninstallUI" {
        c.extend([LocalGet(0), LocalGet(1), direct!(parent, k, d)]);
    }
    if n == ui::RICH {
        c.push(End);
        return Ok(Body::new(vec![], c));
    }
    let locals = vec![PAYLOAD; 5];
    if k == "propertyChange" {
        c.extend([
            LocalGet(1),
            call!(
                "java/beans/PropertyChangeEvent",
                "getPropertyName",
                "()Ljava/lang/String;"
            ),
            LocalSet(2),
        ]);
        for (i, key) in ["font", "foreground", "document", HONOR, W3C]
            .iter()
            .enumerate()
        {
            c.extend([
                lit!(*key),
                LocalGet(2),
                call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
            ]);
            if i > 0 {
                c.push(I32Or);
            }
        }
        c.extend([I32Eqz, If(EMPTY), Return, End]);
        for name in [HONOR, W3C] {
            c.extend([
                lit!(name),
                LocalGet(2),
                call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
                LocalGet(0),
                call!(f::BASIC_UI, "modelChanged", "()V"),
                End,
            ]);
        }
    }
    c.extend([
        LocalGet(0),
        call!(f::BASIC_UI, "getComponent", f::COMPONENT),
        LocalTee(2),
        RefIsNull,
        If(EMPTY),
        Return,
        End,
    ]);
    if k != "uninstallUI" && n == ui::EDITOR {
        c.extend([
            LocalGet(0),
            RefTestNonNull(HeapType::Concrete(l.classes.load(ui::RICH)?)),
            I32Eqz,
            If(EMPTY),
            I32Const(1),
            stat!(BOOL, "valueOf", "(Z)Ljava/lang/Boolean;"),
            LocalGet(2),
            lit!(HONOR),
            call!(COMPONENT, "getClientProperty", attrs::GET),
            call!(BOOL, "equals", "(Ljava/lang/Object;)Z"),
            I32Eqz,
            If(EMPTY),
            Return,
            End,
            End,
        ]);
    }
    c.extend([
        LocalGet(2),
        call!(TEXT_COMPONENT, "getDocument", GET_DOC),
        LocalTee(3),
    ]);
    let styled = l.classes.load(STYLED)?;
    l.type_test(styled, &mut c);
    c.extend([
        If(EMPTY),
        LocalGet(3),
        lit!("default"),
        call!(STYLED, "getStyle", styles::GET_STYLE),
        LocalTee(4),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
    ]);
    let remove = Call(
        l.virtual_call(
            class,
            &method(attrs::MUT, "removeAttribute", "(Ljava/lang/Object;)V"),
            true,
        )?
        .0,
    );
    if k == "uninstallUI" {
        c.extend([
            LocalGet(3),
            RefTestNonNull(HeapType::Concrete(
                l.classes.load("javax/swing/text/html/HTMLDocument")?,
            )),
            If(EMPTY),
            LocalGet(4),
            lit!(FONT_KEY),
            remove,
            End,
            End,
            End,
            LocalGet(0),
            LocalGet(1),
            direct!(parent, k, d),
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    c.extend([
        LocalGet(2),
        call!(AWT, "getFont", "()Ljava/awt/Font;"),
        LocalSet(5),
        LocalGet(2),
        call!(AWT, "getForeground", "()Ljava/awt/Color;"),
        LocalSet(6),
    ]);
    let owner = l.classes.load(attrs::STYLE)?;
    c.push(Call(l.initialize(owner)));
    for (key, getter, sig) in [
        ("FontFamily", "getFamily", attrs::STR),
        ("FontSize", "getSize", "I"),
        ("Bold", "isBold", "Z"),
        ("Italic", "isItalic", "Z"),
        ("Foreground", "", COLOR),
    ] {
        let idx = l
            .field(
                class,
                m,
                &FieldRef {
                    class: attrs::STYLE.into(),
                    name: key.into(),
                    descriptor: attrs::VALUE.into(),
                },
                true,
                false,
            )?
            .index;
        let value = if getter.is_empty() { 6 } else { 5 };
        c.extend([
            LocalGet(value),
            RefIsNull,
            If(EMPTY),
            LocalGet(4),
            GlobalGet(idx),
            remove.clone(),
            Else,
            LocalGet(4),
            LocalGet(value),
        ]);
        if !getter.is_empty() {
            c.push(call!("java/awt/Font", getter, &format!("(){sig}")));
        }
        c.extend([
            stat!(
                attrs::STYLE,
                &format!("set{key}"),
                &format!("(Ljavax/swing/text/MutableAttributeSet;{sig})V")
            ),
            End,
        ]);
    }
    if n == ui::EDITOR {
        c.extend([
            LocalGet(5),
            RefIsNull,
            If(EMPTY),
            LocalGet(4),
            lit!(FONT_KEY),
            remove,
            Else,
            LocalGet(4),
            lit!(FONT_KEY),
            LocalGet(5),
            Call(
                l.virtual_call(class, &method(attrs::MUT, "addAttribute", attrs::ADD), true)?
                    .0,
            ),
            End,
        ]);
    }
    c.extend([End, End, End]);
    Ok(Body::new(locals, c))
}
