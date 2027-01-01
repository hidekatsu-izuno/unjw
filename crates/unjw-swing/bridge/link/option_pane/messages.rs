//! Materialize wrapped text and blank lines with the current UI's controls.
use super::*;
use spec::{BASIC, messages::Line};
use unjw_swing::api::component::{LABEL, PANEL};
const STR: &str = "java/lang/String";
const LABEL_NAME: &str = "(Ljava/lang/String;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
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
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, BASIC, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! init{($t:expr,$d:expr,$i:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("option message dependency")?;
 c.extend([l.new_object(ty),LocalTee($i),$($v,)*Call(ctor)]);
 }}}
    macro_rules! named {
        ($s:expr) => {
            c.extend([LocalGet(5), lit!($s), call!(AWT, "setName", LABEL_NAME)])
        };
    }
    if m.name == "appendLine" {
        locals.extend([PAYLOAD, PAYLOAD]);
        c.extend([
            LocalGet(2),
            stat!(STR, "valueOf", "([C)Ljava/lang/String;"),
            LocalSet(2),
            LocalGet(3),
            I32Const(Line::Break as i32),
            I32Eq,
            If(E),
        ]);
        init!(PANEL, "()V", 5);
        named!("OptionPane.break");
        c.extend([
            Else,
            LocalGet(3),
            I32Const(Line::VerticalBox as i32),
            I32Eq,
            If(E),
            stat!(
                "javax/swing/Box",
                "createVerticalBox",
                "()Ljavax/swing/Box;"
            ),
            LocalSet(5),
        ]);
        named!("OptionPane.verticalBox");
        c.extend([
            LocalGet(0),
            LocalGet(5),
            LocalGet(2),
            LocalGet(4),
            call!(BASIC, "burstStringInto", spec::BURST),
            Else,
            LocalGet(3),
            I32Const(Line::WrappedLabel as i32),
            I32Eq,
            If(E),
        ]);
        init!(LABEL, "(Ljava/lang/String;I)V", 5, LocalGet(2), I32Const(2));
        c.push(Else);
        init!(LABEL, "()V", 5);
        get!("optionPane", spec::OWNER);
        c.extend([
            lit!("html.disable"),
            call!(
                COMPONENT,
                "getClientProperty",
                "(Ljava/lang/Object;)Ljava/lang/Object;"
            ),
            LocalTee(6),
            I32Const(1),
            stat!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
            RefEq,
            If(E),
            LocalGet(5),
            lit!("html.disable"),
            LocalGet(6),
            call!(
                COMPONENT,
                "putClientProperty",
                "(Ljava/lang/Object;Ljava/lang/Object;)V"
            ),
            End,
            LocalGet(5),
            LocalGet(2),
            call!(LABEL, "setText", LABEL_NAME),
        ]);
        get!("inputComponent", spec::COMP);
        c.extend([LocalTee(6), RefIsNull, I32Eqz, If(E), LocalGet(2)]);
        get!("optionPane", spec::OWNER);
        c.extend([
            call!(PANE, "getMessage", "()Ljava/lang/Object;"),
            call!(STR, "equals", "(Ljava/lang/Object;)Z"),
            If(E),
            LocalGet(5),
            LocalGet(6),
            call!(LABEL, "setLabelFor", "(Ljava/awt/Component;)V"),
            End,
            End,
            End,
        ]);
        named!("OptionPane.label");
        c.extend([
            End,
            End,
            LocalGet(1),
            LocalGet(5),
            call!(CONT, "add", "(Ljava/awt/Component;)Ljava/awt/Component;"),
            Drop,
        ]);
    } else {
        let chars = l.classes.load("[C")?;
        c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            call!(STR, "toCharArray", "()[C"),
            cast(chars),
            LocalGet(3),
            I32Const(i32::from(m.name == "burstStringInto")),
            RefFunc(
                l.virtual_call(class, &method(BASIC, "appendLine", spec::LINE), false)?
                    .0,
            ),
            Call(l.import(Import::SwingOptionPaneText)),
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
