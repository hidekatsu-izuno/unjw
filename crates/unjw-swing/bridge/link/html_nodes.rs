//! Accessible text uses document offsets, except the character count which
//! describes only the element. Icon dimensions are expressed in CSS pixels.
use super::*;
use unjw_swing::api::{
    attributes as at,
    editor_kit::access as a,
    element_cursor, html, html_nodes as h,
    text::{self, ELEMENT},
};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let parent = l.classes.load(a::CHILD)?;
    macro_rules! element {
        () => {
            field(
                parent,
                read_slot(l, class, m, a::CHILD, "element", element_cursor::NODE)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! call {
        ($t:expr,$name:expr,$ty:expr) => {
            Call(
                l.virtual_call(class, &method($t, $name, $ty), $t == ELEMENT)?
                    .0,
            )
        };
    }
    match k {
        "<init>" => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            Call(
                l.construct(class, &method(a::CHILD, k, d), parent, class)?
                    .context("accessible element")?,
            ),
        ]),
        "getCharCount" => {
            element!();
            c.push(call!(ELEMENT, "getEndOffset", "()I"));
            element!();
            c.extend([call!(ELEMENT, "getStartOffset", "()I"), I32Sub]);
        }
        "getAccessibleIcon" => {
            c.extend([
                LocalGet(0),
                ArrayNewFixed {
                    array_type_index: l.classes.load("[Ljavax/accessibility/AccessibleIcon;")?,
                    array_size: 1,
                },
            ]);
        }
        "getAccessibleIconWidth" | "getAccessibleIconHeight" => {
            let key = if k.ends_with("Width") {
                "WIDTH"
            } else {
                "HEIGHT"
            };
            let id = l.classes.load(html::ATTRIBUTE)?;
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: html::ATTRIBUTE.into(),
                        name: key.into(),
                        descriptor: html::ATTRIBUTE_TYPE.into(),
                    },
                    true,
                    false,
                )?
                .index;
            element!();
            c.extend([
                call!(ELEMENT, "getAttributes", at::PARENT),
                Call(l.initialize(id)),
                GlobalGet(idx),
                I32Const(0),
                Call(l.call(
                    class,
                    &method(html::HTML, "getIntegerAttributeValue", html::INTEGER),
                    false,
                )?),
            ]);
        }
        "getAccessibleIconDescription" => c.extend([
            LocalGet(0),
            Call(
                l.special_call(class, &method(a::CHILD, "getAccessibleName", d), false)?
                    .0,
            ),
        ]),
        "setAccessibleIconDescription" => {}
        "getAccessibleName" if n == h::ICON => c.extend([
            LocalGet(0),
            call!(h::ICON, "getAccessibleIconDescription", d),
        ]),
        "getSelectionStart" | "getSelectionEnd" | "getSelectedText" => {
            field(
                parent,
                read_slot(l, class, m, a::CHILD, "pane", a::OWNER)?,
                0,
                &mut c,
            );
            c.push(call!(text::TEXT_COMPONENT, k, d));
        }
        "getIndexAtPoint"
        | "getCharacterBounds"
        | "getCaretPosition"
        | "getAtIndex"
        | "getAfterIndex"
        | "getBeforeIndex"
        | "getCharacterAttribute" => {
            // The text provider operates on document offsets. The element
            // context itself has no JTextComponent state.
            field(
                parent,
                read_slot(l, class, m, a::CHILD, "pane", a::OWNER)?,
                0,
                &mut c,
            );
            c.extend([
                call!(
                    "javax/swing/JEditorPane",
                    "getAccessibleContext",
                    "()Ljavax/accessibility/AccessibleContext;"
                ),
                call!(
                    "javax/accessibility/AccessibleContext",
                    "getAccessibleText",
                    a::GET_TEXT
                ),
            ]);
            c.extend((1..=l.signature(d)?.params.len() as u32).map(LocalGet));
            c.push(Call(
                l.virtual_call(
                    class,
                    &method("javax/accessibility/AccessibleText", k, d),
                    true,
                )?
                .0,
            ));
        }
        _ => {
            c.extend((0..=l.signature(d)?.params.len() as u32).map(LocalGet));
            c.push(Call(
                l.special_call(class, &method(a::CHILD, k, d), false)?.0,
            ));
        }
    }
    c.push(End);
    Ok(Body::new(vec![], c))
}
