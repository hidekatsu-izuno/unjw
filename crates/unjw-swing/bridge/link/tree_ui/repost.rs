use super::*;
use unjw_swing::{
    api::{
        UTILITIES, hierarchy,
        tree_ui::{mouse, repost as spec},
    },
    tree_view::ui::repost::{Repost, repost},
};
const MOUSE: &str = "java/awt/event/MouseEvent";
const POINT: &str = "java/awt/Point";
const HANDLER: &str = spec::HANDLER;
const COMP: &str = spec::COMPONENT;
const EVENT: &str = "(Ljava/awt/AWTEvent;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $key, $d), false)?.0)
        };
    }
    macro_rules! util {
        ($k:expr,$d:expr) => {
            Call(l.call(class, &method(UTILITIES, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, owner, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $key, $d)?),
            ])
        };
    }
    macro_rules! point {
        ($ix:expr) => {{
            for name in ["x", "y"] {
                field(
                    l.classes.load(POINT)?,
                    read_slot(l, class, m, POINT, name, "I")?,
                    $ix,
                    &mut c,
                );
            }
        }};
    }
    macro_rules! forward {
        ($i:expr) => {
            c.extend([
                LocalGet(0),
                LocalGet($i),
                Call(
                    l.special_call(
                        class,
                        &method(HANDLER, "forwardMouse", mouse::CALLBACK),
                        false,
                    )?
                    .0,
                ),
            ])
        };
    }
    macro_rules! detach {
        () => {
            c.extend([LocalGet(0), call!(HANDLER, "removeFromSource", "()V")])
        };
    }
    let listeners = [
        ("MouseListener", "(Ljava/awt/event/MouseListener;)V"),
        (
            "MouseMotionListener",
            "(Ljava/awt/event/MouseMotionListener;)V",
        ),
    ];
    match k {
        "forwardToEditor" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            get!("tree", TREE_TYPE);
            c.push(LocalTee(2));
            c.extend([
                call!(TREE, "$tree$activeEditorComponent", spec::EDITOR),
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(2),
                LocalGet(1),
                call!(MOUSE, "getPoint", "()Ljava/awt/Point;"),
                LocalGet(3),
                util!("convertPoint", hierarchy::CONVERT),
                LocalSet(4),
                LocalGet(3),
            ]);
            point!(4);
            c.extend([
                util!(
                    "getDeepestComponentAt",
                    "(Ljava/awt/Component;II)Ljava/awt/Component;"
                ),
                LocalTee(5),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
            ]);
            let ty = l.allocate(class, HANDLER)?;
            let ctor = l
                .construct(class, &method(HANDLER, "<init>", spec::FOCUSED), ty, ty)?
                .context("tree edit relay")?;
            c.extend([
                l.new_object(ty),
                LocalGet(0),
                LocalGet(2),
                LocalGet(5),
                LocalGet(1),
                LocalGet(3),
                Call(ctor),
            ]);
        }
        "<init>" => {
            nonnull(1, l, &mut c);
            put!("this$0", mouse::OWNER, LocalGet(1));
            put!("source", COMP, LocalGet(2));
            put!("destination", COMP, LocalGet(3));
            for (key, d) in listeners {
                c.extend([
                    LocalGet(2),
                    LocalGet(0),
                    call!(AWT, &format!("add{key}"), d),
                ]);
            }
            forward!(4);
            if m.descriptor == spec::FOCUSED {
                put!("focusComponent", COMP, LocalGet(5));
            }
        }
        "removeFromSource" => {
            get!("source", COMP);
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            for (key, d) in listeners {
                get!("source", COMP);
                c.extend([LocalGet(0), call!(AWT, &format!("remove{key}"), d)]);
            }
            let text = "javax/swing/JTextField";
            get!("focusComponent", COMP);
            get!("destination", COMP);
            c.push(RefEq);
            get!("dispatchedEvent", "Z");
            c.extend([I32Eqz, I32And]);
            get!("focusComponent", COMP);
            let ty = l.classes.load(text)?;
            l.type_test(ty, &mut c);
            c.extend([I32And, If(EMPTY)]);
            get!("focusComponent", COMP);
            c.extend([call!(text, "selectAll", "()V"), End, End]);
            put!("source", COMP, RefNull(NULL_REF));
            put!("destination", COMP, RefNull(NULL_REF));
        }
        "forwardMouse" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            get!("destination", COMP);
            c.extend([LocalTee(2), RefIsNull, If(EMPTY), Return, End]);
            get!("source", COMP);
            c.extend([
                LocalGet(1),
                call!(MOUSE, "getPoint", "()Ljava/awt/Point;"),
                LocalGet(2),
                util!("convertPoint", hierarchy::CONVERT),
                LocalSet(3),
            ]);
            let ty = l.allocate(class, MOUSE)?;
            let ctor = l
                .construct(
                    class,
                    &method(MOUSE, "<init>", "(Ljava/awt/Component;IJIIIIIIZI)V"),
                    ty,
                    ty,
                )?
                .context("tree forwarded mouse")?;
            c.extend([
                l.new_object(ty),
                LocalTee(4),
                LocalGet(2),
                LocalGet(1),
                call!(MOUSE, "getID", "()I"),
                LocalGet(1),
                call!(MOUSE, "getWhen", "()J"),
                LocalGet(1),
                call!(MOUSE, "getModifiersEx", "()I"),
            ]);
            point!(3);
            for name in ["getXOnScreen", "getYOnScreen", "getClickCount"] {
                c.extend([LocalGet(1), call!(MOUSE, name, "()I")]);
            }
            c.extend([
                LocalGet(1),
                call!(MOUSE, "isPopupTrigger", "()Z"),
                LocalGet(1),
                call!(MOUSE, "getButton", "()I"),
                Call(ctor),
                LocalGet(2),
                LocalGet(4),
                call!(AWT, "dispatchEvent", EVENT),
            ]);
        }
        _ => match repost(k) {
            Repost::Track => {
                put!("dispatchedEvent", "Z", I32Const(1));
                forward!(1);
            }
            Repost::Release => {
                forward!(1);
                detach!();
            }
            Repost::Leave => {
                c.extend([
                    LocalGet(1),
                    util!("isLeftMouseButton", mouse::TEST),
                    I32Eqz,
                    If(EMPTY),
                ]);
                detach!();
                c.push(End);
            }
            Repost::Detach => detach!(),
            Repost::Ignore => {}
            Repost::Press => unreachable!(),
        },
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
