//! Shared text UI hooks also exposed by the deprecated DefaultTextUI.
use super::*;
use tv::delegates as ui;
use unjw_swing::api::{
    caret, editor_kit as ek, highlighter as hl,
    text::{GET_ROOT, TEXT_COMPONENT},
};
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! make {
        ($name:expr,$id:expr) => {{
            let ty = l.allocate(class, $name)?;
            let init = l
                .construct(class, &method($name, "<init>", "()V"), ty, ty)?
                .context("text UI resource")?;
            locals.push(PAYLOAD);
            c.extend([
                Call(l.initialize(ty)),
                l.new_object(ty),
                LocalTee($id),
                Call(init),
                LocalGet($id),
            ]);
        }};
    }
    match k {
        "<init>" => {
            if n == f::DEFAULT_UI {
                let base = l.classes.load(f::BASIC_UI)?;
                let ctor = l
                    .construct(class, &method(f::BASIC_UI, k, "()V"), base, class)?
                    .context("text UI superclass")?;
                c.extend([LocalGet(0), Call(ctor)]);
            } else {
                locals.push(PAYLOAD);
                let ty = l.allocate(class, ui::ROOT)?;
                let init = l
                    .construct(class, &method(ui::ROOT, "<init>", ui::ROOT_INIT), ty, ty)?
                    .context("UI root")?;
                c.extend([l.new_object(ty), LocalTee(1), LocalGet(0), Call(init)]);
                put!("root", v::VIEW_TYPE, LocalGet(1));
            }
        }
        "createCaret" => make!(caret::BASIC, 1),
        "createHighlighter" => make!(hl::RESOURCE, 1),
        "getKeymapName" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!("java/lang/Object", "getClass", "()Ljava/lang/Class;"),
                call!("java/lang/Class", "getName", f::STRING),
                LocalTee(1),
                LocalGet(1),
                I32Const(46),
                call!(STRING, "lastIndexOf", "(I)I"),
                I32Const(1),
                I32Add,
                call!(STRING, "substring", "(I)Ljava/lang/String;"),
            ]);
        }
        "getEditorKit" => {
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: n.into(),
                        name: "defaultKit".into(),
                        descriptor: f::KIT_TYPE.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([GlobalGet(idx), RefIsNull, If(EMPTY)]);
            make!(ek::DEFAULT, 2);
            c.extend([GlobalSet(idx), End, GlobalGet(idx)]);
        }
        "create" => c.push(RefNull(NULL_REF)),
        "getComponent" => get!("editor", hl::EDITOR),
        "getRootView" => get!("root", v::VIEW_TYPE),
        "setView" => {
            get!("root", v::VIEW_TYPE);
            c.extend([LocalGet(1), call!(ui::ROOT, "setView", v::SET_PARENT)]);
        }
        "installUI" => {
            put!("painted", "Z", I32Const(0));
            put!("caretMargin", "I", I32Const(1));
            put!("editor", hl::EDITOR, LocalGet(1));
            c.extend([
                LocalGet(0),
                call!(n, "installDefaults", "()V"),
                LocalGet(0),
                direct!(n, "attachHandler", "()V"),
                LocalGet(0),
                call!(n, "modelChanged", "()V"),
                LocalGet(0),
                call!(n, "installListeners", "()V"),
                LocalGet(0),
                call!(n, "installKeyboardActions", "()V"),
            ]);
        }
        "uninstallUI" => {
            c.extend([
                LocalGet(0),
                direct!(n, "detachHandler", "()V"),
                LocalGet(0),
                call!(n, "uninstallDefaults", "()V"),
                LocalGet(0),
                call!(n, "uninstallKeyboardActions", "()V"),
                LocalGet(0),
                call!(n, "uninstallListeners", "()V"),
            ]);
            c.extend([
                LocalGet(0),
                RefNull(NULL_REF),
                call!(n, "setView", v::SET_PARENT),
            ]);
            put!("editor", hl::EDITOR, RefNull(NULL_REF));
        }
        "modelChanged" => {
            c.push(LocalGet(0));
            get!("root", v::VIEW_TYPE);
            c.push(call!(VIEW, "getViewFactory", ek::FACTORY));
            get!("editor", hl::EDITOR);
            c.extend([
                call!(TEXT_COMPONENT, "getDocument", GET_DOC),
                call!(DOC, "getDefaultRootElement", GET_ROOT),
                call!(v::FACTORY, "create", tv::CREATE),
                call!(n, "setView", v::SET_PARENT),
            ]);
        }
        _ => return super::super::delegates::display::bind(l, class, m, c),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
