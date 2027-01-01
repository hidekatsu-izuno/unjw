use super::*;
use unjw_swing::api::{synth as sy, text_views::themes as t};
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let (n, k) = (m.class.as_str(), m.name.as_str());
    if !matches!(
        k,
        "createDefaultChoosers"
            | "installDefaults"
            | "uninstallDefaults"
            | "installListeners"
            | "uninstallListeners"
    ) {
        return super::super::panel_ui::bind(l, class, m);
    }
    ops!(l, class, m, c, 0);
    let mut locals = vec![];
    macro_rules! style {
        () => {
            field(
                class,
                read_slot(l, class, m, n, "style", sy::STYLE_REF)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! inherit {
        () => {
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(u::BASIC, k, &m.descriptor), false)?
                        .0,
                ),
            ])
        };
    }
    match k {
        "createDefaultChoosers" => {
            locals.push(PAYLOAD);
            style!();
            c.push(LocalGet(0));
            chooser!();
            c.extend([
                call!(n, "getContext", t::GET_CONTEXT),
                lit!("ColorChooser.panels"),
                call!(sy::STYLE, "get", sy::READ),
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
            ]);
            inherit!();
            c.extend([Else, LocalGet(1), End]);
        }
        "installDefaults" => {
            inherit!();
            c.push(LocalGet(0));
            chooser!();
            c.push(Call(
                l.special_call(
                    class,
                    &method(n, "updateStyle", "(Ljavax/swing/JComponent;)V"),
                    false,
                )?
                .0,
            ));
        }
        "uninstallDefaults" => {
            style!();
            c.extend([RefIsNull, I32Eqz, If(E)]);
            style!();
            c.push(LocalGet(0));
            chooser!();
            c.extend([
                call!(n, "getContext", t::GET_CONTEXT),
                call!(
                    sy::STYLE,
                    "uninstallDefaults",
                    "(Ljavax/swing/plaf/synth/SynthContext;)V"
                ),
                LocalGet(0),
                cast(class),
                RefNull(NULL_REF),
                store(class, slot(l, class, m, n, "style", sy::STYLE_REF)?),
                End,
            ]);
            inherit!();
        }
        _ => {
            inherit!();
            chooser!();
            c.extend([
                LocalGet(0),
                call!(
                    AWT,
                    if k == "installListeners" {
                        "addPropertyChangeListener"
                    } else {
                        "removePropertyChangeListener"
                    },
                    PROP
                ),
            ]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
