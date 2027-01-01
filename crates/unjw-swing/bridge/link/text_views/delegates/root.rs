//! The root remains stable across document and editor kit changes.
use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = ui::ROOT;
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! owner {
        () => {
            get!("this$0", ui::UI_TYPE)
        };
    }
    macro_rules! child {
        () => {
            get!("view", v::VIEW_TYPE)
        };
    }
    macro_rules! editor {
        () => {{
            owner!();
            c.push(call!(f::BASIC_UI, "getComponent", f::COMPONENT));
        }};
    }
    match k {
        "<init>" => {
            let base = l.classes.load(VIEW)?;
            let ctor = l
                .construct(class, &method(VIEW, k, tv::INIT_VIEW), base, class)?
                .context("UI root view")?;
            c.extend([LocalGet(0), RefNull(NULL_REF), Call(ctor)]);
            put!("this$0", ui::UI_TYPE, LocalGet(1));
        }
        "setParent" => {
            exceptions::throw_new_with_message(
                l.exception(Builtin::Error),
                lit!("Can't set parent on root view"),
                &mut c,
            );
        }
        "setView" => {
            locals.push(PAYLOAD);
            child!();
            c.push(LocalSet(2));
            put!("view", v::VIEW_TYPE, RefNull(NULL_REF));
            c.extend([
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(2),
                RefNull(NULL_REF),
                call!(VIEW, "setParent", v::SET_PARENT),
                End,
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                LocalGet(0),
                call!(VIEW, "setParent", v::SET_PARENT),
                End,
            ]);
            put!("view", v::VIEW_TYPE, LocalGet(1));
        }
        "getAttributes" => c.push(RefNull(NULL_REF)),
        "getMaximumSpan" => c.push(F32Const((i32::MAX as f32).into())),
        "getViewCount" => c.push(I32Const(1)),
        "getView" => child!(),
        "getViewIndex" => c.push(I32Const(0)),
        "getChildAllocation" => c.push(LocalGet(2)),
        "getContainer" => editor!(),
        "getDocument" => {
            editor!();
            c.push(call!(text::TEXT_COMPONENT, "getDocument", GET_DOC));
        }
        "getViewFactory" => {
            locals.push(PAYLOAD);
            owner!();
            editor!();
            c.extend([
                call!(f::BASIC_UI, "getEditorKit", f::KIT),
                call!(ek::KIT, "getViewFactory", ek::FACTORY),
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
            ]);
            owner!();
            c.extend([Else, LocalGet(1), End]);
        }
        "preferenceChanged" => {
            editor!();
            c.push(call!("javax/swing/JComponent", "revalidate", "()V"));
        }
        _ => {
            child!();
            c.extend([RefIsNull, If(EMPTY)]);
            let args = match k {
                "getPreferredSpan" | "getMinimumSpan" => {
                    c.push(F32Const(10f32.into()));
                    1
                }
                "getAlignment" => {
                    c.push(F32Const(0f32.into()));
                    1
                }
                "getResizeWeight" => {
                    c.push(I32Const(0));
                    1
                }
                "getElement" => {
                    c.extend([
                        LocalGet(0),
                        call!(VIEW, "getDocument", GET_DOC),
                        call!(DOC, "getDefaultRootElement", text::GET_ROOT),
                    ]);
                    0
                }
                "getStartOffset" | "getEndOffset" => {
                    c.extend([
                        LocalGet(0),
                        call!(VIEW, "getElement", v::GET_ELEMENT),
                        call!(ELEMENT, k, d),
                    ]);
                    0
                }
                "paint" | "setSize" => 2,
                "insertUpdate" | "removeUpdate" | "changedUpdate" => 3,
                "getNextVisualPositionFrom" => {
                    c.push(LocalGet(1));
                    5
                }
                "modelToView" => {
                    c.push(RefNull(NULL_REF));
                    if d == ONE_VIEW { 3 } else { 5 }
                }
                "viewToModel" => {
                    c.push(I32Const(-1));
                    4
                }
                _ => bail!("text root {m:?}"),
            };
            c.extend([Return, End]);
            if k == "paint" {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(2),
                    call!(SHAPE, "getBounds", BOUNDS),
                    LocalSet(3),
                    LocalGet(0),
                ]);
                rect!(3, "width");
                c.push(F32ConvertI32S);
                rect!(3, "height");
                c.extend([F32ConvertI32S, call!(VIEW, "setSize", "(FF)V")]);
            }
            child!();
            for i in 1..=args {
                c.push(LocalGet(i));
            }
            c.push(call!(VIEW, k, d));
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
