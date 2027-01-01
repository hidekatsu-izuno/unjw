use super::*;
use unjw_swing::{
    api::resources::{FACTORY, RESOURCE},
    controls::toolbar::ROLLOVER,
};
const HASH: &str = "java/util/HashMap";
const READ: &str = "()Ljavax/swing/border/Border;";
const WRITE: &str = "(Ljavax/swing/border/Border;)V";
const INSERT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let resource = l.classes.load(RESOURCE)?;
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
    macro_rules! toolbar {
        () => {
            get!("toolBar", tb::BAR)
        };
    }
    macro_rules! replace {
        () => {{
            c.push(LocalTee(2));
            l.type_test(resource, &mut c);
            c.extend([LocalGet(2), RefIsNull, I32Or, If(E)]);
        }};
    }
    match k {
        "installDefaults" | "uninstallDefaults" => {
            let add = k == "installDefaults";
            locals.extend([PAYLOAD, PAYLOAD]);
            toolbar!();
            c.push(LocalSet(1));
            if add {
                c.extend([LocalGet(1),lit!("ToolBar.border"),stat!(LAF,"installBorder","(Ljavax/swing/JComponent;Ljava/lang/String;)V"),LocalGet(1),lit!("ToolBar.background"),lit!("ToolBar.foreground"),lit!("ToolBar.font"),stat!(LAF,"installColorsAndFont","(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V")]);
            } else {
                c.extend([LocalGet(1), stat!(LAF, "uninstallBorder", ui::UI_ARG)]);
            }
            for (key, attr) in [
                ("dockingColor", "dockingBackground"),
                ("dockingBorderColor", "dockingForeground"),
                ("floatingColor", "floatingBackground"),
                ("floatingBorderColor", "floatingForeground"),
            ] {
                if add {
                    get!(key, tb::COLOR);
                    replace!();
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        lit!(format!("ToolBar.{attr}")),
                        stat!(MANAGER, "getColor", "(Ljava/lang/Object;)Ljava/awt/Color;"),
                        store(class, slot(l, class, m, n, key, tb::COLOR)?),
                        End,
                    ]);
                } else {
                    put!(key, tb::COLOR, RefNull(NULL_REF));
                }
            }
            if add {
                c.extend([
                    LocalGet(1),
                    lit!(ROLLOVER),
                    call!(JC, "getClientProperty", GET),
                    LocalTee(2),
                    RefIsNull,
                    If(E),
                    lit!("ToolBar.isRollover"),
                    stat!(MANAGER, "get", GET),
                    LocalSet(2),
                    End,
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(0),
                    cast(class),
                    LocalGet(2),
                    call!(BOOL, "booleanValue", "()Z"),
                    store(class, slot(l, class, m, n, "rolloverBorders", "Z")?),
                    End,
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(BASIC, "installNormalBorders", ui::UI_ARG),
                ]);
            }
            for (key, create) in [
                ("rolloverBorder", "createRolloverBorder"),
                ("nonRolloverBorder", "createNonRolloverBorder"),
            ] {
                if add {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(0),
                        call!(BASIC, create, READ),
                        store(class, slot(l, class, m, n, key, tb::BORDER)?),
                    ]);
                } else {
                    put!(key, tb::BORDER, RefNull(NULL_REF));
                }
            }
            if add {
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    call!(BASIC, "isRolloverBorders", "()Z"),
                    call!(BASIC, "setRolloverBorders", "(Z)V"),
                ]);
            }
        }
        "isRolloverBorders" => get!("rolloverBorders", "Z"),
        "setRolloverBorders" => {
            put!("rolloverBorders", "Z", LocalGet(1));
            c.extend([LocalGet(1), If(E), LocalGet(0)]);
            toolbar!();
            c.extend([
                call!(BASIC, "installRolloverBorders", ui::UI_ARG),
                Else,
                LocalGet(0),
            ]);
            toolbar!();
            c.extend([call!(BASIC, "installNonRolloverBorders", ui::UI_ARG), End]);
        }
        "createRolloverBorder" | "createNonRolloverBorder" if n == METAL => c.extend([
            LocalGet(0),
            Call(l.special_call(class, &method(BASIC, k, READ), false)?.0),
        ]),
        "createRolloverBorder" | "createNonRolloverBorder" => {
            locals.push(PAYLOAD);
            let key = if k == "createRolloverBorder" {
                "ToolBar.rolloverBorder"
            } else {
                "ToolBar.nonrolloverBorder"
            };
            c.extend([
                lit!(key),
                stat!(MANAGER, "get", GET),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                Return,
                End,
            ]);
            // Reserve the outer 2px stroke and default 3px toolbar margin when no
            // theme-specific border is available.
            for width in [2, 3] {
                c.extend([
                    I32Const(width),
                    I32Const(width),
                    I32Const(width),
                    I32Const(width),
                    stat!(
                        FACTORY,
                        "createEmptyBorder",
                        "(IIII)Ljavax/swing/border/Border;"
                    ),
                ]);
            }
            c.push(stat!(FACTORY,"createCompoundBorder","(Ljavax/swing/border/Border;Ljavax/swing/border/Border;)Ljavax/swing/border/CompoundBorder;"));
        }
        "getNonRolloverBorder" | "getRolloverBorder" => get!(
            if k == "getRolloverBorder" {
                "rolloverBorder"
            } else {
                "nonRolloverBorder"
            },
            tb::BORDER
        ),
        "installRolloverBorders" | "installNonRolloverBorders" | "installNormalBorders" => {
            locals.extend([I, PAYLOAD]);
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(2),
                LocalGet(1),
                call!(CT, "getComponentCount", "()I"),
                I32GeU,
                BrIf(1),
                LocalGet(1),
                LocalGet(2),
                call!(CT, "getComponent", "(I)Ljava/awt/Component;"),
                LocalSet(3),
            ]);
            if k != "installNormalBorders" {
                c.extend([
                    LocalGet(3),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(JC)?)),
                    If(E),
                    LocalGet(3),
                    call!(JC, "updateUI", "()V"),
                ]);
            }
            let set = match k {
                "installNormalBorders" => "setBorderToNormal",
                "installRolloverBorders" => "setBorderToRollover",
                _ => "setBorderToNonRollover",
            };
            c.extend([LocalGet(0), LocalGet(3), call!(BASIC, set, tb::COMP)]);
            if k != "installNormalBorders" {
                c.push(End);
            }
            c.extend([
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
            ]);
        }
        "setBorderToNonRollover" if n == METAL => {
            let idx = global(l, class, m, "nonRolloverBorder", tb::BORDER)?;
            locals.push(I);
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(
                    l.classes.load("javax/swing/JToggleButton")?,
                )),
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load("javax/swing/JCheckBox")?)),
                I32Eqz,
                I32And,
                If(E),
                LocalGet(1),
                call!(JC, "getBorder", READ),
            ]);
            l.type_test(resource, &mut c);
            c.extend([
                LocalSet(2),
                End,
                LocalGet(0),
                LocalGet(1),
                Call(l.special_call(class, &method(BASIC, k, tb::COMP), false)?.0),
                LocalGet(2),
                If(E),
                GlobalGet(idx),
                RefIsNull,
                If(E),
                LocalGet(0),
                call!(BASIC, "createNonRolloverBorder", READ),
                GlobalSet(idx),
                End,
                LocalGet(1),
                GlobalGet(idx),
                call!(JC, "setBorder", WRITE),
                End,
            ]);
        }
        "setBorderToRollover" | "setBorderToNonRollover" | "setBorderToNormal" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BUTTON)?)),
                If(E),
            ]);
            if k == "setBorderToNormal" {
                c.push(LocalGet(1));
                get!("borderTable", tb::MAP);
                c.extend([
                    LocalGet(1),
                    call!(HASH, "remove", GET),
                    call!(JC, "setBorder", WRITE),
                ]);
                get!("rolloverTable", tb::MAP);
                c.extend([
                    LocalGet(1),
                    call!(HASH, "remove", GET),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(1),
                    LocalGet(2),
                    call!(BOOL, "booleanValue", "()Z"),
                    call!(BUTTON, "setRolloverEnabled", "(Z)V"),
                    End,
                ]);
            } else {
                let roll = k == "setBorderToRollover";
                get!("borderTable", tb::MAP);
                c.extend([LocalGet(1), call!(HASH, "get", GET)]);
                replace!();
                get!("borderTable", tb::MAP);
                c.extend([
                    LocalGet(1),
                    LocalGet(1),
                    call!(JC, "getBorder", READ),
                    call!(HASH, "put", INSERT),
                    Drop,
                    End,
                    LocalGet(1),
                    call!(JC, "getBorder", READ),
                ]);
                l.type_test(resource, &mut c);
                c.extend([
                    If(E),
                    LocalGet(1),
                    LocalGet(0),
                    LocalGet(1),
                    call!(
                        BASIC,
                        if roll {
                            "getRolloverBorder"
                        } else {
                            "getNonRolloverBorder"
                        },
                        tb::GET
                    ),
                    call!(JC, "setBorder", WRITE),
                    End,
                ]);
                get!("rolloverTable", tb::MAP);
                c.extend([
                    LocalGet(1),
                    LocalGet(1),
                    call!(BUTTON, "isRolloverEnabled", "()Z"),
                    stat!(BOOL, "valueOf", BOX),
                    call!(HASH, "put", INSERT),
                    Drop,
                    LocalGet(1),
                    I32Const(roll as i32),
                    call!(BUTTON, "setRolloverEnabled", "(Z)V"),
                ]);
            }
            c.push(End);
        }
        _ => bail!("unknown toolbar border method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
