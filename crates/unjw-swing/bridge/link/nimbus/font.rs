//! Nimbus size variants apply to style fonts. Application fonts in the
//! ordinary enabled state still follow SynthStyle's component precedence.
use super::*;
const FONT: &str = "java/awt/Font";
const FONT_FOR: &str = "(Ljava/lang/Object;)Ljava/awt/Font;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! component {
        () => {
            c.extend([
                LocalGet(1),
                call!(s::CONTEXT, "getComponent", s::GET_COMPONENT),
            ])
        };
    }
    macro_rules! is_tab {
        () => {
            c.extend([
                LocalGet(1),
                call!(s::CONTEXT, "getRegion", "()Ljavax/swing/plaf/synth/Region;"),
                call!(s::REGION, "getName", laf::GET_TEXT),
                lit!("TabbedPaneTab"),
                call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
            ])
        };
    }
    if m.name == "getFont" {
        is_tab!();
        component!();
        c.push(call!("java/awt/Component", "getFont", "()Ljava/awt/Font;"));
        let res = l.classes.load(resources::RESOURCE)?;
        l.type_test(res, &mut c);
        c.extend([
            I32And,
            If(EMPTY),
            LocalGet(0),
            LocalGet(1),
            call!(n, "getFontForState", s::GET_FONT),
            Return,
            End,
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(class, &method(s::STYLE, "getFont", s::GET_FONT), false)?
                    .0,
            ),
        ]);
    } else {
        locals.extend([PAYLOAD, PAYLOAD]);
        c.extend([
            LocalGet(0),
            LocalGet(1),
            lit!("font"),
            call!(n, "get", s::READ),
            LocalTee(2),
            RefIsNull,
        ]);
        is_tab!();
        c.extend([
            I32And,
            If(EMPTY),
            lit!("TabbedPane.font"),
            static_call!(laf::MANAGER, "getFont", FONT_FOR),
            LocalSet(2),
            End,
            LocalGet(2),
            RefIsNull,
            If(EMPTY),
            lit!("defaultFont"),
            static_call!(laf::MANAGER, "getFont", FONT_FOR),
            LocalSet(2),
            End,
            LocalGet(2),
            RefIsNull,
            If(EMPTY),
        ]);
        component!();
        c.extend([
            call!("java/awt/Component", "getFont", "()Ljava/awt/Font;"),
            LocalTee(2),
            RefIsNull,
            If(EMPTY),
            RefNull(NULL_REF),
            Return,
            End,
            End,
        ]);
        component!();
        c.extend([
            lit!("JComponent.sizeVariant"),
            call!(COMPONENT, CLIENT, READ),
            LocalSet(3),
        ]);
        for (key, scale) in [("large", 1.15), ("small", 0.857), ("mini", 0.714)] {
            c.extend([
                lit!(key),
                LocalGet(3),
                call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
                LocalGet(2),
                LocalGet(2),
                call!(FONT, "getSize2D", "()F"),
                F64PromoteF32,
                F64Const(scale.into()),
                F64Mul,
                F64Const(0.5.into()),
                F64Add,
                F64Floor,
                F32DemoteF64,
                call!(FONT, "deriveFont", "(F)Ljava/awt/Font;"),
                Return,
                End,
            ]);
        }
        c.push(LocalGet(2));
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
