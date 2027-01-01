//! Install and detach tab listeners, mappings and look-and-feel properties.
use super::*;
mod defaults;
mod keys;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    if k.ends_with("Defaults") {
        return defaults::bind(l, class, m);
    }
    if n == spec::ACTIONS || k.ends_with("KeyboardActions") {
        return keys::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    let mouse = "java/awt/event/MouseEvent";
    match k {
        "<init>" => put!("this$0", BASIC_TYPE, LocalGet(1)),
        "createScrollButton" => {
            let arrow = unjw_swing::api::spinner_ui::ARROW;
            let ty = l.allocate(class, arrow)?;
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                I32Const(1),
                I32Sub,
                I32Const(6),
                I32GtU,
                LocalGet(1),
                I32Const(1),
                I32And,
                I32Eqz,
                I32Or,
                If(EMPTY),
            ]);
            c.extend(exceptions::throw_new(
                l.exception(Builtin::IllegalArgumentException),
            ));
            c.extend([
                End,
                l.new_object(ty),
                LocalTee(2),
                LocalGet(1),
                ctor!(arrow, "(I)V"),
                LocalGet(2),
            ]);
        }
        "installComponents" | "uninstallComponents" => {
            put!("rollover", "I", I32Const(-1));
            put!("focusIndex", "I", I32Const(-1));
            put!("visibleComponent", CONTENT, RefNull(NULL_REF));
            if k == "installComponents" {
                c.extend([LocalGet(0), call!(BASIC, "syncSelection", "()V")]);
            }
        }
        "installListeners" | "uninstallListeners" => {
            let add = k == "installListeners";
            let op = if add { "add" } else { "remove" };
            for (key, suffix, d, _) in spec::LISTENERS {
                if add {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(0),
                        call!(BASIC, &format!("create{suffix}Listener"), &format!("(){d}")),
                        set!(key, d),
                    ]);
                }
                get!(key, d);
                c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
                pane!();
                get!(key, d);
                c.push(call!(
                    PANE,
                    &format!("{op}{suffix}Listener"),
                    &format!("({d})V")
                ));
                if suffix == "Mouse" {
                    get!(key, d);
                    let motion = l.classes.load("java/awt/event/MouseMotionListener")?;
                    l.type_test(motion, &mut c);
                    c.push(If(EMPTY));
                    pane!();
                    get!(key, d);
                    c.extend([
                        call!(
                            AWT,
                            &format!("{op}MouseMotionListener"),
                            "(Ljava/awt/event/MouseMotionListener;)V"
                        ),
                        End,
                    ]);
                }
                c.push(End);
                if !add {
                    put!(key, d, RefNull(NULL_REF));
                }
            }
        }
        "syncSelection" => {
            locals.push(ValType::I32);
            pane!();
            c.extend([call!(PANE, "getSelectedIndex", "()I"), LocalSet(1)]);
            put!("focusIndex", "I", LocalGet(1));
            c.extend([LocalGet(1), I32Const(0), I32GeS, If(EMPTY), LocalGet(1)]);
            pane!();
            c.extend([
                call!(PANE, "getTabCount", "()I"),
                I32LtS,
                If(EMPTY),
                LocalGet(0),
            ]);
            pane!();
            c.extend([
                LocalGet(1),
                call!(PANE, "getComponentAt", "(I)Ljava/awt/Component;"),
                call!(BASIC, "setVisibleComponent", CHILD),
                Return,
                End,
                End,
            ]);
            put!("visibleComponent", CONTENT, RefNull(NULL_REF));
        }
        "propertyChange" => {
            c.extend([
                LocalGet(1),
                call!("java/beans/PropertyChangeEvent", "getPropertyName", TITLE),
                lit!("tabLayoutPolicy"),
                call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
            ]);
            get!("this$0", BASIC_TYPE);
            c.extend([I32Const(-1), call!(BASIC, "setRolloverTab", "(I)V"), End]);
        }
        "focusLost" | "mouseExited" => {
            get!("this$0", BASIC_TYPE);
            c.extend([I32Const(-1), call!(BASIC, "setRolloverTab", "(I)V")]);
        }
        "focusGained" | "stateChanged" => {
            get!("this$0", BASIC_TYPE);
            c.push(call!(BASIC, "syncSelection", "()V"));
        }
        "mousePressed" | "mouseEntered" | "mouseMoved" => {
            get!("this$0", BASIC_TYPE);
            c.extend([
                LocalGet(1),
                I32Const((k == "mousePressed").into()),
                call!(BASIC, "mouseTarget", "(Ljava/awt/event/MouseEvent;Z)V"),
            ]);
        }
        "mouseReleased" => {
            get!("this$0", BASIC_TYPE);
            c.extend([
                LocalGet(1),
                call!(BASIC, "releaseTab", "(Ljava/awt/event/MouseEvent;)V"),
            ]);
        }
        "releaseTab" => {
            c.extend([
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SYNTH)?)),
                If(EMPTY),
            ]);
            get!("selectedTabIsPressed", "Z");
            c.push(If(EMPTY));
            put!("selectedTabIsPressed", "Z", I32Const(0));
            pane!();
            c.extend([
                call!(AWT, "repaint", "()V"),
                End,
                LocalGet(0),
                LocalGet(1),
                I32Const(0),
                call!(BASIC, "mouseTarget", "(Ljava/awt/event/MouseEvent;Z)V"),
                End,
            ]);
        }
        "mouseTarget" => {
            locals.push(ValType::I32);
            pane!();
            c.extend([
                call!(AWT, "isEnabled", "()Z"),
                I32Eqz,
                If(EMPTY),
                Return,
                End,
                LocalGet(0),
            ]);
            pane!();
            c.extend([
                LocalGet(1),
                call!(mouse, "getX", "()I"),
                LocalGet(1),
                call!(mouse, "getY", "()I"),
                call!(BASIC, "tabForCoordinate", HIT),
                LocalSet(3),
                LocalGet(2),
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(3),
                call!(BASIC, "setRolloverTab", "(I)V"),
                Return,
                End,
                LocalGet(3),
                I32Const(0),
                I32GeS,
                If(EMPTY),
            ]);
            pane!();
            c.extend([LocalGet(3), call!(PANE, "isEnabledAt", "(I)Z"), If(EMPTY)]);
            pane!();
            c.extend([
                call!(PANE, "getSelectedIndex", "()I"),
                LocalGet(3),
                I32Ne,
                If(EMPTY),
            ]);
            pane!();
            c.extend([LocalGet(3), call!(PANE, "setSelectedIndex", "(I)V"), Else]);
            c.extend([
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SYNTH)?)),
                If(EMPTY),
            ]);
            put!("selectedTabIsPressed", "Z", I32Const(1));
            pane!();
            c.extend([call!(AWT, "repaint", "()V"), End]);
            pane!();
            c.extend([call!(COMPONENT, "isRequestFocusEnabled", "()Z"), If(EMPTY)]);
            pane!();
            c.extend([call!(AWT, "requestFocus", "()V"), End, End, End, End]);
        }
        _ => {
            let (_, _, _, handler) = spec::LISTENERS
                .iter()
                .find(|(_, s, _, _)| k == format!("create{s}Listener"))
                .context("tabbed pane listener")?;
            let ty = l.allocate(class, handler)?;
            locals.push(PAYLOAD);
            c.extend([
                l.new_object(ty),
                LocalTee(1),
                LocalGet(0),
                ctor!(handler, LAYOUT_INIT),
                LocalGet(1),
            ]);
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
