use super::*;
use unjw_swing::api::{focus as policy, root};
const COMP: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const PANE: &str = "Ljavax/swing/JRootPane;";
const OWNER: &str = "Ljava/awt/Component;";
const GET_OWNER: &str = "()Ljava/awt/Component;";
const GET_CONT: &str = "()Ljava/awt/Container;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, FRAME, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$i:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet($i),
                store(class, slot(l, class, m, FRAME, $k, $d)?),
            ])
        };
    }
    match key {
        "createRootPane" => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, root::ROOT)?;
            let init = l
                .construct(class, &method(root::ROOT, "<init>", "()V"), id, id)?
                .context("internal frame root")?;
            c.extend([l.new_object(id), LocalTee(1), Call(init), LocalGet(1)]);
        }
        "getRootPane" => get!("rootPane", PANE),
        "setRootPane" => {
            locals.push(PAYLOAD);
            get!("rootPane", PANE);
            c.extend([
                LocalTee(2),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                call!(CONT, "remove", "(Ljava/awt/Component;)V"),
                End,
            ]);
            put!("rootPane", PANE, 1);
            locals.push(ValType::I32);
            c.extend([
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                call!(FRAME, "isRootPaneCheckingEnabled", "()Z"),
                LocalSet(3),
                LocalGet(0),
                I32Const(0),
                call!(FRAME, "setRootPaneCheckingEnabled", "(Z)V"),
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.string_literal(&"Center".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                call!(CONT, "add", "(Ljava/awt/Component;Ljava/lang/Object;)V"),
                LocalGet(0),
                LocalGet(3),
                call!(FRAME, "setRootPaneCheckingEnabled", "(Z)V"),
                End,
                LocalGet(0),
                Call(
                    l.string_literal(&"rootPane".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                LocalGet(2),
                LocalGet(1),
                call!(
                    COMP,
                    "firePropertyChange",
                    "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
            ]);
        }
        "setFocusCycleRoot" => {}
        "isFocusCycleRoot" => c.push(I32Const(1)),
        "getFocusCycleRootAncestor" => c.push(RefNull(NULL_REF)),
        "getFocusOwner" => {
            c.extend([LocalGet(0), call!(FRAME, "isSelected", "()Z"), If(EMPTY)]);
            get!("lastFocusOwner", OWNER);
            c.extend([Return, End, RefNull(NULL_REF)]);
        }
        "getMostRecentFocusOwner" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(FRAME, "isSelected", "()Z"),
                If(EMPTY),
                LocalGet(0),
                call!(FRAME, "getFocusOwner", GET_OWNER),
                Return,
                End,
            ]);
            get!("lastFocusOwner", OWNER);
            c.extend([
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                Return,
                End,
                LocalGet(0),
                call!(CONT, "getFocusTraversalPolicy", policy::READ_POLICY),
                LocalTee(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(policy::INTERNAL)?)),
                If(EMPTY),
                LocalGet(1),
                LocalGet(0),
                call!(
                    policy::INTERNAL,
                    "getInitialComponent",
                    "(Ljavax/swing/JInternalFrame;)Ljava/awt/Component;"
                ),
                Return,
                End,
                LocalGet(1),
                LocalGet(0),
                call!(policy::POLICY, "getDefaultComponent", policy::EDGE),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                call!(FRAME, "getContentPane", GET_CONT),
                Return,
                End,
                LocalGet(1),
            ]);
        }
        "restoreSubcomponentFocus" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(FRAME, "isIcon", "()Z"),
                If(EMPTY),
                LocalGet(0),
                call!(FRAME, "getDesktopIcon", desk::GET_ICON),
                call!(COMP, "requestFocus", "()V"),
                Return,
                End,
                Call(l.call(
                    class,
                    &method(
                        policy::AWT,
                        "getCurrentKeyboardFocusManager",
                        policy::READ_AWT,
                    ),
                    false,
                )?),
                call!(policy::AWT, "getPermanentFocusOwner", GET_OWNER),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(1),
                LocalGet(0),
                Call(l.call(
                    class,
                    &method(
                        "javax/swing/SwingUtilities",
                        "isDescendingFrom",
                        "(Ljava/awt/Component;Ljava/awt/Component;)Z",
                    ),
                    false,
                )?),
                If(EMPTY),
                Return,
                End,
                End,
                LocalGet(0),
                call!(FRAME, "getMostRecentFocusOwner", GET_OWNER),
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                call!(FRAME, "getContentPane", GET_CONT),
                LocalSet(1),
                End,
            ]);
            put!("lastFocusOwner", OWNER, 1);
            c.extend([LocalGet(1), call!(COMP, "requestFocus", "()V")]);
        }
        _ => {
            c.extend([LocalGet(0), call!(FRAME, "getRootPane", root::GET_ROOT)]);
            if key.starts_with("set") {
                c.push(LocalGet(1));
            }
            c.push(call!(root::ROOT, key, &m.descriptor));
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
