//! Basic and Metal toolbar UI lifecycle.
use super::*;
use unjw_swing::api::{
    UTILITIES, button_ui as ui,
    component::{ABSTRACT_BUTTON as BUTTON, COMPONENT as JC},
    laf::{LAF, MANAGER},
    metal_toolbar as tb,
    toolbar::{BAR, BASIC, METAL},
};
const AWT: &str = "java/awt/Component";
const CT: &str = "java/awt/Container";
const STR: &str = "java/lang/String";
const POINT: &str = "java/awt/Point";
const BOOL: &str = "java/lang/Boolean";
const INT: &str = "java/lang/Integer";
const MENUBAR: &str = "javax/swing/JMenuBar";
const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
const BOX: &str = "(Z)Ljava/lang/Boolean;";
const PROP: &str = "JToolBar.focusedCompIndex";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const HEADLESS: Builtin =
    Builtin::Desktop(crate::wasm::bytecode::desktop::Class::HeadlessException);

fn global<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    key: &str,
    d: &str,
) -> Result<u32> {
    Ok(l.field(
        class,
        m,
        &FieldRef {
            class: METAL.into(),
            name: key.into(),
            descriptor: d.into(),
        },
        true,
        true,
    )?
    .index)
}
mod borders;
mod docking;
mod keys;
mod listeners;
mod registry;
mod window;

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if matches!(
        k,
        "register"
            | "unregister"
            | "findRegisteredComponentOfType"
            | "doesMenuBarBorderToolBar"
            | "borders"
            | "gradientPartner"
            | "setLastMenuBar"
    ) {
        return registry::bind(l, class, m);
    }
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    if matches!(n, tb::WINDOW | tb::FRAME)
        || matches!(
            k,
            "createDragWindow" | "createFrameListener" | "paintDragWindow"
        )
    {
        return window::bind(l, class, m, c);
    }
    if n == tb::ACTION
        || matches!(
            k,
            "installKeyboardActions" | "uninstallKeyboardActions" | "navigateFocusedComp"
        )
    {
        return keys::bind(l, class, m, c);
    }
    if matches!(n, tb::MD | tb::DOCK)
        || matches!(
            k,
            "setDragOffset"
                | "canDock"
                | "setFloating"
                | "dragTo"
                | "floatAt"
                | "createFloatingFrame"
                | "createFloatingWindow"
        )
    {
        return docking::bind(l, class, m, c);
    }
    if tb::binding(n)
        || matches!(k, "installListeners" | "uninstallListeners")
        || k.ends_with("Listener")
    {
        return listeners::bind(l, class, m, c);
    }
    if k.contains("Border") || k.ends_with("Defaults") {
        return borders::bind(l, class, m, c);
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
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $key, $d)?),
            ])
        };
    }
    match k {
        "createUI" => {
            let t = l.allocate(class, n)?;
            let init = l
                .construct(class, &method(n, "<init>", "()V"), t, t)?
                .context("toolbar UI")?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(t), LocalTee(1), Call(init), LocalGet(1)]);
        }
        "<init>" if n == METAL => {
            let base = l.classes.load(BASIC)?;
            let init = l
                .construct(class, &method(BASIC, "<init>", "()V"), base, class)?
                .context("BasicToolBarUI")?;
            c.extend([LocalGet(0), Call(init)]);
        }
        "<init>" => {
            put!("focusedCompIndex", "I", I32Const(-1));
            put!(
                "constraintBeforeFloating",
                "Ljava/lang/String;",
                lit!("North")
            );
            locals.push(PAYLOAD);
            let map = l.allocate(class, "java/util/HashMap")?;
            let init = l
                .construct(
                    class,
                    &method("java/util/HashMap", "<init>", "()V"),
                    map,
                    map,
                )?
                .context("toolbar component maps")?;
            for key in ["borderTable", "rolloverTable"] {
                c.extend([l.new_object(map), LocalTee(1), Call(init)]);
                put!(key, tb::MAP, LocalGet(1));
            }
        }
        "installUI" | "uninstallUI" if n == METAL => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(BASIC, k, ui::UI_ARG), false)?
                        .0,
                ),
            ]);
            if k == "uninstallUI" {
                c.extend([
                    RefNull(NULL_REF),
                    GlobalSet(global(l, class, m, "nonRolloverBorder", tb::BORDER)?),
                ]);
            }
            c.extend([
                LocalGet(1),
                stat!(
                    METAL,
                    if k == "installUI" {
                        "register"
                    } else {
                        "unregister"
                    },
                    ui::UI_ARG
                ),
            ]);
        }
        "installUI" | "uninstallUI" => {
            let install = k == "installUI";
            let prefix = if install { "install" } else { "uninstall" };
            if install {
                put!("toolBar", tb::BAR, LocalGet(1));
            }
            for suffix in ["Defaults", "Components", "Listeners", "KeyboardActions"] {
                c.extend([
                    LocalGet(0),
                    call!(BASIC, &format!("{prefix}{suffix}"), "()V"),
                ]);
            }
            if install {
                locals.push(PAYLOAD);
                for (key, d) in [("floating", "Z"), ("floatingX", "I"), ("floatingY", "I")] {
                    put!(key, d, I32Const(0));
                }
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(BAR, "getOrientation", "()I"),
                    call!(BASIC, "setOrientation", "(I)V"),
                    LocalGet(1),
                    lit!("opaque"),
                    I32Const(1),
                    stat!(BOOL, "valueOf", BOX),
                    stat!(
                        LAF,
                        "installProperty",
                        "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
                    ),
                    LocalGet(1),
                    lit!(PROP),
                    call!(JC, "getClientProperty", GET),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    cast(class),
                    LocalGet(2),
                    call!(INT, "intValue", "()I"),
                    store(class, slot(l, class, m, n, "focusedCompIndex", "I")?),
                    End,
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    call!(BASIC, "isFloating", "()Z"),
                    If(E),
                    LocalGet(0),
                    I32Const(0),
                    RefNull(NULL_REF),
                    call!(BASIC, "setFloating", "(ZLjava/awt/Point;)V"),
                    End,
                    LocalGet(1),
                    lit!(PROP),
                ]);
                get!("focusedCompIndex", "I");
                c.extend([
                    stat!(INT, "valueOf", "(I)Ljava/lang/Integer;"),
                    call!(JC, "putClientProperty", PUT),
                ]);
            }
        }
        "installComponents" | "uninstallComponents" => {}
        "getDockingColor" | "getFloatingColor" => get!(
            if k == "getDockingColor" {
                "dockingColor"
            } else {
                "floatingColor"
            },
            tb::COLOR
        ),
        "setDockingColor" | "setFloatingColor" => put!(
            if k == "setDockingColor" {
                "dockingColor"
            } else {
                "floatingColor"
            },
            tb::COLOR,
            LocalGet(1)
        ),
        "setOrientation" => {
            get!("toolBar", tb::BAR);
            c.extend([LocalGet(1), call!(BAR, k, "(I)V")]);
        }
        "setFloatingLocation" => {
            put!("floatingX", "I", LocalGet(1));
            put!("floatingY", "I", LocalGet(2));
        }
        "isFloating" => get!("floating", "Z"),
        "update" => return super::metal_buttons::gradient::bind(l, class, m, c),
        _ => bail!("unknown toolbar UI method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
