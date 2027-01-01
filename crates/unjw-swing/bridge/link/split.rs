//! Guest container and layout callbacks for JSplitPane.
use super::*;
mod ui;
use unjw_swing::api::{component::COMPONENT, laf, split::*};
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const DIM: &str = "java/awt/Dimension";
const SIZE: &str = "()Ljava/awt/Dimension;";
const ADD: &str = "(Ljava/awt/Component;Ljava/lang/Object;)V";
const SET_LAYOUT: &str = "(Ljava/awt/LayoutManager;)V";
const BORDER: &str = "Ljavax/swing/border/Border;";
const ORIENT: &str = "java/awt/ComponentOrientation";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    if ui::handles(m) {
        return ui::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    let key = m.name.as_str();
    let owner = m.class.as_str();
    let d = m.descriptor.as_str();
    let args = l.signature(d)?.params.len() as u32;
    let next = args + 1;
    nonnull(0, l, &mut c);
    super::properties::mark(l, class, m, &mut c)?;
    macro_rules! vf {
        ($t:expr,$k:expr,$s:expr) => {
            l.virtual_call(class, &method($t, $k, $s), false)?.0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$s:expr) => {
            Call(vf!($t, $k, $s))
        };
    }
    macro_rules! direct {
        ($t:expr,$k:expr,$s:expr) => {
            Call(l.special_call(class, &method($t, $k, $s), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($k:expr,$s:expr) => {
            field(class, slot(l, class, m, owner, $k, $s)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$s:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $k, $s)?),
            ])
        };
    }
    macro_rules! init{($t:expr,$s:expr,$n:expr $(,$v:expr)*)=>{{
 let ty=l.allocate(class,$t)?;
 let ctor=l.construct(class,&method($t,"<init>",$s),ty,ty)?.context("split pane dependency")?;
 c.extend([l.new_object(ty),LocalTee($n),$($v,)*Call(ctor)]);
 }};}
    macro_rules! parent{($t:expr,$s:expr $(,$v:expr)*)=>{{
 let ty=l.classes.load($t)?;
 let init=l.construct(class,&method($t,"<init>",$s),ty,class)?.context("split pane parent")?;
 c.extend([LocalGet(0),$($v,)*Call(init)]);
 }};}
    macro_rules! reject {
        ($msg:expr) => {{
            c.push(If(EMPTY));
            let msg = lit!($msg);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                msg,
                &mut c,
            );
            c.push(End);
        }};
    }
    if owner == FRAME {
        match key {
            "<init>" => {
                put!("highlight", COLOR_TYPE, LocalGet(1));
                put!("shadow", COLOR_TYPE, LocalGet(2));
            }
            "isBorderOpaque" => c.push(I32Const(1)),
            "getBorderInsets" => {
                locals.push(PAYLOAD);
                init!(
                    "java/awt/Insets",
                    "(IIII)V",
                    2,
                    I32Const(1),
                    I32Const(1),
                    I32Const(1),
                    I32Const(1)
                );
                c.push(LocalGet(2));
            }
            "paintBorder" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                let ints = l.classes.load("[I")?;
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(PANE)?)),
                    If(EMPTY),
                    I32Const(15),
                    l.new_array(ints),
                    LocalSet(7),
                ]);
                for i in 0..5 {
                    c.extend([LocalGet(7), cast(ints), I32Const(i)]);
                    if i == 4 {
                        c.extend([LocalGet(1), call!(PANE, "getOrientation", "()I")]);
                    } else {
                        c.push(LocalGet(3 + i as u32));
                    }
                    c.push(ArraySet(ints));
                }
                for (i, op) in [(5, "getLeftComponent"), (10, "getRightComponent")] {
                    c.extend([
                        LocalGet(1),
                        call!(PANE, op, GET),
                        LocalTee(8),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(7),
                        cast(ints),
                        I32Const(i),
                        I32Const(1),
                        ArraySet(ints),
                    ]);
                    for (j, k) in ["getX", "getY", "getWidth", "getHeight"]
                        .into_iter()
                        .enumerate()
                    {
                        c.extend([
                            LocalGet(7),
                            cast(ints),
                            I32Const(i + 1 + j as i32),
                            LocalGet(8),
                            call!(AWT, k, "()I"),
                            ArraySet(ints),
                        ]);
                    }
                    c.push(End);
                }
                c.extend([
                    LocalGet(2),
                    LocalGet(7),
                    cast(ints),
                    LocalGet(1),
                    call!(AWT, "getBackground", "()Ljava/awt/Color;"),
                ]);
                get!("highlight", COLOR_TYPE);
                get!("shadow", COLOR_TYPE);
                for (k, d) in [
                    ("setColor", "(Ljava/awt/Color;)V"),
                    ("drawRect", "(IIII)V"),
                    ("drawLine", "(IIII)V"),
                ] {
                    c.push(RefFunc(vf!("java/awt/Graphics", k, d)));
                }
                c.extend([Call(l.import(Import::SwingSplitBorder)), End]);
            }
            _ => unreachable!(),
        }
    } else if matches!(owner, METAL_DIVIDER | SYNTH_DIVIDER) {
        parent!(DIVIDER, SET_BASIC, LocalGet(1));
    } else if owner == DIVIDER {
        match key {
            "<init>" => {
                parent!(CONT, "()V");
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(DIVIDER, "setBasicSplitPaneUI", SET_BASIC),
                ]);
            }
            "getBasicSplitPaneUI" => get!("splitPaneUI", BASIC_TYPE),
            "getDividerSize" => get!("dividerSize", "I"),
            "setDividerSize" => put!("dividerSize", "I", LocalGet(1)),
            "getBorder" => get!("border", BORDER),
            "setBorder" => put!("border", BORDER, LocalGet(1)),
            "getPreferredSize" | "getMinimumSize" => {
                locals.extend([PAYLOAD, ValType::I32, ValType::I32]);
                get!("splitPane", PANE_TYPE);
                c.extend([
                    call!(PANE, "getOrientation", "()I"),
                    If(EMPTY),
                    LocalGet(0),
                    call!(DIVIDER, "getDividerSize", "()I"),
                    LocalSet(2),
                    I32Const(1),
                    LocalSet(3),
                    Else,
                    I32Const(1),
                    LocalSet(2),
                    LocalGet(0),
                    call!(DIVIDER, "getDividerSize", "()I"),
                    LocalSet(3),
                    End,
                ]);
                init!(DIM, "(II)V", 1, LocalGet(2), LocalGet(3));
                c.push(LocalGet(1));
            }
            _ => unreachable!(),
        }
    } else if matches!(owner, BASIC | METAL | SYNTH | LAYOUT) {
        match key {
            "createDefaultDivider" => {
                locals.push(PAYLOAD);
                let ty = match owner {
                    METAL => METAL_DIVIDER,
                    SYNTH => SYNTH_DIVIDER,
                    _ => DIVIDER,
                };
                init!(ty, SET_BASIC, 1, LocalGet(0));
                c.push(LocalGet(1));
            }
            "getSplitPane" => get!("splitPane", PANE_TYPE),
            "getDivider" => get!("divider", DIV_TYPE),
            "installUI" | "uninstallUI" => {
                let install = key == "installUI";
                if install {
                    put!("splitPane", PANE_TYPE, LocalGet(1));
                }
                let hooks = if install {
                    [
                        "installDefaults",
                        "installListeners",
                        "installKeyboardActions",
                    ]
                } else {
                    [
                        "uninstallKeyboardActions",
                        "uninstallListeners",
                        "uninstallDefaults",
                    ]
                };
                for hook in hooks {
                    c.extend([LocalGet(0), call!(BASIC, hook, "()V")]);
                }
                put!("dividerKeyboardResize", "Z", I32Const(0));
                put!("painted", "Z", I32Const(0));
                if install {
                    c.extend([
                        LocalGet(0),
                        I32Const(-1),
                        call!(BASIC, "setLastDragLocation", "(I)V"),
                    ]);
                } else {
                    put!("splitPane", PANE_TYPE, RefNull(NULL_REF));
                }
            }
            "installDefaults" => {
                locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
                get!("splitPane", PANE_TYPE);
                c.extend([
                    LocalSet(1),
                    LocalGet(0),
                    call!(BASIC, "createDefaultDivider", GET_DIVIDER),
                    LocalSet(3),
                ]);
                put!("divider", DIV_TYPE, LocalGet(3));
                c.extend([
                    LocalGet(3),
                    LocalGet(1),
                    call!(PANE, "getDividerSize", "()I"),
                    call!(DIVIDER, "setDividerSize", "(I)V"),
                    LocalGet(1),
                    LocalGet(3),
                    lit!("divider"),
                    call!(CONT, "add", ADD),
                    LocalGet(0),
                    call!(BASIC, "syncDefaults", "()V"),
                    LocalGet(0),
                    call!(BASIC, "resetLayoutManager", "()V"),
                    LocalGet(0),
                    LocalGet(0),
                    call!(BASIC, "createDefaultNonContinuousLayoutDivider", GET),
                    call!(BASIC, "setNonContinuousLayoutDivider", PUT),
                ]);
                use unjw_swing::plaf::metal::OCEAN_THEME;
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(SYNTH)?)),
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    call!(COMPONENT, "getBorder", "()Ljavax/swing/border/Border;"),
                    RefIsNull,
                    If(EMPTY),
                ]);
                init!(
                    "java/awt/Color",
                    "(I)V",
                    2,
                    I32Const(OCEAN_THEME.white as i32)
                );
                init!(
                    "java/awt/Color",
                    "(I)V",
                    3,
                    I32Const(OCEAN_THEME.secondary[0] as i32)
                );
                init!(FRAME, FRAME_INIT, 4, LocalGet(2), LocalGet(3));
                c.extend([
                    LocalGet(1),
                    LocalGet(4),
                    call!(COMPONENT, "setBorder", "(Ljavax/swing/border/Border;)V"),
                    End,
                    End,
                ]);
            }
            "uninstallDefaults" => {
                locals.push(PAYLOAD);
                get!("splitPane", PANE_TYPE);
                c.push(LocalSet(1));
                c.extend([
                    LocalGet(1),
                    call!(COMPONENT, "getBorder", "()Ljavax/swing/border/Border;"),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(FRAME)?)),
                    If(EMPTY),
                    LocalGet(1),
                    RefNull(NULL_REF),
                    call!(COMPONENT, "setBorder", "(Ljavax/swing/border/Border;)V"),
                    End,
                ]);
                get!("divider", DIV_TYPE);
                c.extend([
                    RefNull(NULL_REF),
                    call!(DIVIDER, "setBasicSplitPaneUI", SET_BASIC),
                    LocalGet(1),
                ]);
                get!("divider", DIV_TYPE);
                c.extend([
                    call!(CONT, "remove", PUT),
                    LocalGet(1),
                    RefNull(NULL_REF),
                    call!(CONT, "setLayout", SET_LAYOUT),
                ]);
                put!("divider", DIV_TYPE, RefNull(NULL_REF));
                put!(
                    "layoutManager",
                    unjw_swing::api::split::ui::MANAGER,
                    RefNull(NULL_REF)
                );
                c.extend([
                    LocalGet(0),
                    RefNull(NULL_REF),
                    call!(BASIC, "setNonContinuousLayoutDivider", PUT),
                ]);
            }
            "resetToPreferredSizes" => {
                put!("reset", "Z", I32Const(1));
                c.extend([
                    LocalGet(1),
                    call!(AWT, "revalidate", "()V"),
                    LocalGet(1),
                    call!(AWT, "repaint", "()V"),
                ]);
            }
            "setDividerLocation" => {
                put!("reset", "Z", I32Const(0));
                c.extend([
                    LocalGet(1),
                    call!(AWT, "revalidate", "()V"),
                    LocalGet(1),
                    call!(AWT, "repaint", "()V"),
                ]);
            }
            "getDividerLocation" => {
                c.extend([
                    LocalGet(1),
                    call!(PANE, "getOrientation", "()I"),
                    If(BlockType::Result(ValType::I32)),
                    LocalGet(0),
                    call!(BASIC, "getDivider", GET_DIVIDER),
                    call!(AWT, "getX", "()I"),
                    Else,
                    LocalGet(0),
                    call!(BASIC, "getDivider", GET_DIVIDER),
                    call!(AWT, "getY", "()I"),
                    End,
                ]);
            }
            "getMaximumSize" => {
                locals.push(PAYLOAD);
                init!(DIM, "(II)V", 2, I32Const(i32::MAX), I32Const(i32::MAX));
                c.push(LocalGet(2));
            }
            "addLayoutComponent" | "removeLayoutComponent" => {
                c.extend([LocalGet(0), call!(LAYOUT, "updateComponents", "()V")]);
            }
            _ => {
                let op = match key {
                    "getMinimumSize" | "minimumLayoutSize" => 0,
                    "getPreferredSize" | "preferredLayoutSize" => 1,
                    "layoutContainer" => 2,
                    "getMinimumDividerLocation" | "getMaximumDividerLocation" => 3,
                    _ => bail!("unexpected split method {key}"),
                };
                locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32, ValType::I32]);
                if owner == LAYOUT {
                    get!("ui", BASIC_TYPE);
                } else {
                    c.push(LocalGet(0));
                }
                let ints = l.classes.load("[I")?;
                let inset = "java/awt/Insets";
                c.extend([
                    LocalSet(2),
                    LocalGet(1),
                    call!(CONT, "getInsets", "()Ljava/awt/Insets;"),
                    LocalSet(3),
                    I32Const(11),
                    l.new_array(ints),
                    LocalSet(4),
                ]);
                for i in 0..11 {
                    c.extend([LocalGet(4), cast(ints), I32Const(i)]);
                    match i {
                        0 => c.extend([LocalGet(1), call!(PANE, "getOrientation", "()I")]),
                        1 | 2 => c.extend([
                            LocalGet(1),
                            call!(AWT, if i == 1 { "getWidth" } else { "getHeight" }, "()I"),
                        ]),
                        3..=6 => field(
                            l.classes.load(inset)?,
                            slot(
                                l,
                                class,
                                m,
                                inset,
                                ["top", "left", "bottom", "right"][(i - 3) as usize],
                                "I",
                            )?,
                            3,
                            &mut c,
                        ),
                        7 => {
                            let basic = l.classes.load(BASIC)?;
                            let reset = slot(l, class, m, BASIC, "reset", "Z")?;
                            field(basic, reset, 2, &mut c);
                            c.extend([
                                If(BlockType::Result(ValType::I32)),
                                I32Const(-1),
                                Else,
                                LocalGet(1),
                                call!(PANE, "getDividerLocation", "()I"),
                                End,
                            ]);
                            if op == 2 {
                                c.extend([
                                    LocalGet(2),
                                    cast(basic),
                                    I32Const(0),
                                    store(basic, reset),
                                ]);
                            }
                        }
                        8 => c.extend([LocalGet(1), call!(PANE, "getDividerSize", "()I")]),
                        _ => c.push(I32Const(slot(
                            l,
                            class,
                            m,
                            DIM,
                            if i == 9 { "width" } else { "height" },
                            "I",
                        )? as i32)),
                    }
                    c.push(ArraySet(ints));
                }
                c.extend([
                    I32Const(op),
                    LocalGet(4),
                    cast(ints),
                    LocalGet(1),
                    call!(PANE, "getResizeWeight", "()D"),
                    LocalGet(1),
                    call!(PANE, "getLeftComponent", GET),
                    LocalGet(1),
                    call!(PANE, "getRightComponent", GET),
                    LocalGet(2),
                    call!(BASIC, "getDivider", GET_DIVIDER),
                    RefFunc(vf!(AWT, "isVisible", "()Z")),
                    RefFunc(vf!(AWT, "getMinimumSize", SIZE)),
                    RefFunc(vf!(AWT, "getPreferredSize", SIZE)),
                    RefFunc(vf!(AWT, "setBounds", "(IIII)V")),
                    Call(l.import(Import::SwingSplitLayout)),
                    LocalSet(6),
                    LocalSet(5),
                ]);
                if op == 2 {
                    c.extend([LocalGet(0), call!(LAYOUT, "syncSizes", "()V")]);
                }
                if op < 2 {
                    init!(DIM, "(II)V", 2, LocalGet(5), LocalGet(6));
                    c.push(LocalGet(2));
                } else if op == 3 {
                    c.push(LocalGet(if key.starts_with("getMin") { 5 } else { 6 }));
                }
            }
        }
    } else if let Some(&(prop, name, ty, _)) = PROPS.iter().find(|(prop, _, _, _)| {
        key.strip_prefix("set")
            .or_else(|| key.strip_prefix("get"))
            .or_else(|| key.strip_prefix("is"))
            == Some(*prop)
            && !(key == "setDividerLocation" && d == "(D)V")
    }) {
        if !key.starts_with("set") {
            get!(name, ty);
        } else {
            let double = ty == "D";
            locals.push(if double { ValType::F64 } else { ValType::I32 });
            match prop {
                "Orientation" => {
                    c.extend([LocalGet(1), I32Const(1), I32GtU]);
                    reject!(
                        "JSplitPane: orientation must be one of JSplitPane.VERTICAL_SPLIT or JSplitPane.HORIZONTAL_SPLIT"
                    );
                }
                "ResizeWeight" => {
                    c.extend([
                        LocalGet(1),
                        F64Const(0.0.into()),
                        F64Lt,
                        LocalGet(1),
                        F64Const(1.0.into()),
                        F64Gt,
                        I32Or,
                    ]);
                    reject!("JSplitPane weight must be between 0 and 1");
                }
                "DividerSize" => {
                    c.extend([LocalGet(1), I32Const(0), I32LtS, If(EMPTY), Return, End]);
                }
                _ => {}
            }
            get!(name, ty);
            c.push(LocalSet(2));
            put!(name, ty, LocalGet(1));
            if prop == "DividerLocation" {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(PANE, "getUI", READ_UI),
                    LocalTee(3),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(3),
                    LocalGet(0),
                    LocalGet(1),
                    call!(UI, key, "(Ljavax/swing/JSplitPane;I)V"),
                    End,
                ]);
            }
            c.extend([LocalGet(0), lit!(name), LocalGet(2)]);
            if double {
                let boxed = l.call(
                    class,
                    &method("java/lang/Double", "valueOf", "(D)Ljava/lang/Double;"),
                    false,
                )?;
                c.extend([
                    Call(boxed),
                    LocalGet(1),
                    Call(boxed),
                    call!(
                        COMPONENT,
                        "firePropertyChange",
                        "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                ]);
            } else {
                c.extend([
                    LocalGet(1),
                    call!(
                        COMPONENT,
                        "firePropertyChange",
                        &format!("(Ljava/lang/String;{ty}{ty})V")
                    ),
                ]);
            }
            if prop == "DividerLocation" {
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    call!(PANE, "setLastDividerLocation", "(I)V"),
                ]);
            }
            if prop == "OneTouchExpandable" {
                c.extend([LocalGet(0), call!(AWT, "repaint", "()V")]);
            }
        }
    } else {
        match key {
            "<init>" => {
                parent!(COMPONENT, "()V");
                put!("dividerLocation", "I", I32Const(-1));
                // Metal and Nimbus both start with a ten-pixel divider.
                put!("dividerSize", "I", I32Const(10));
                c.extend([
                    LocalGet(0),
                    RefNull(NULL_REF),
                    call!(CONT, "setLayout", SET_LAYOUT),
                    LocalGet(0),
                    I32Const(1),
                    call!(COMPONENT, "setOpaque", "(Z)V"),
                ]);
                super::properties::release(l, class, m, &mut c, COMPONENT, "setOpaque", "(Z)V")?;
                if args != 0 {
                    c.extend([LocalGet(1), I32Const(1), I32GtU]);
                    reject!(
                        "cannot create JSplitPane, orientation must be one of JSplitPane.HORIZONTAL_SPLIT or JSplitPane.VERTICAL_SPLIT"
                    );
                }
                put!(
                    "orientation",
                    "I",
                    if args == 0 { I32Const(1) } else { LocalGet(1) }
                );
                if d.starts_with("(IZ") {
                    put!("continuousLayout", "Z", LocalGet(2));
                } else {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        Call(l.call(
                            class,
                            &method(laf::MANAGER, "getLookAndFeel", laf::GET_LAF),
                            false,
                        )?),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(laf::SYNTH)?)),
                        store(class, slot(l, class, m, PANE, "continuousLayout", "Z")?),
                    ]);
                }
                if args == 0 {
                    locals.push(PAYLOAD);
                }
                if args == 0 || args >= 3 {
                    for (i, k) in ["setLeftComponent", "setRightComponent"]
                        .into_iter()
                        .enumerate()
                    {
                        let n = if args == 0 { 1 } else { args - 1 + i as u32 };
                        if args == 0 {
                            let label = lit!(if i == 0 {
                                "left button"
                            } else {
                                "right button"
                            });
                            init!("javax/swing/JButton", "(Ljava/lang/String;)V", 1, label);
                        }
                        c.extend([
                            LocalGet(n),
                            RefIsNull,
                            I32Eqz,
                            If(EMPTY),
                            LocalGet(0),
                            LocalGet(n),
                            call!(PANE, k, PUT),
                            End,
                        ]);
                    }
                }
                c.extend([LocalGet(0), call!(PANE, "updateUI", "()V")]);
            }
            "getUIClassID" => c.push(lit!("SplitPaneUI")),
            "getUI" if d == READ_UI => field(
                class,
                slot(
                    l,
                    class,
                    m,
                    COMPONENT,
                    "ui",
                    "Ljavax/swing/plaf/ComponentUI;",
                )?,
                0,
                &mut c,
            ),
            "getUI" => c.extend([LocalGet(0), call!(PANE, key, READ_UI)]),
            "setUI" => c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(COMPONENT, key, "(Ljavax/swing/plaf/ComponentUI;)V"),
            ]),
            "updateUI" => c.extend([
                LocalGet(0),
                LocalGet(0),
                Call(l.call(class, &method(laf::MANAGER, "getUI", laf::GET_UI), false)?),
                call!(PANE, "setUI", WRITE_UI),
            ]),
            "isValidateRoot" => c.push(I32Const(1)),
            "getLeftComponent" | "getRightComponent" => get!(
                if key == "getLeftComponent" {
                    "leftComponent"
                } else {
                    "rightComponent"
                },
                COMPONENT_TYPE
            ),
            "getTopComponent" | "getBottomComponent" => c.extend([
                LocalGet(0),
                call!(
                    PANE,
                    if key == "getTopComponent" {
                        "getLeftComponent"
                    } else {
                        "getRightComponent"
                    },
                    GET
                ),
            ]),
            "setTopComponent" | "setBottomComponent" => c.extend([
                LocalGet(0),
                LocalGet(1),
                call!(
                    PANE,
                    if key == "setTopComponent" {
                        "setLeftComponent"
                    } else {
                        "setRightComponent"
                    },
                    PUT
                ),
            ]),
            "setLeftComponent" | "setRightComponent" => {
                locals.push(PAYLOAD);
                let first = key == "setLeftComponent";
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    call!(
                        PANE,
                        if first {
                            "getLeftComponent"
                        } else {
                            "getRightComponent"
                        },
                        GET
                    ),
                    LocalTee(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(2),
                    call!(PANE, "remove", PUT),
                    End,
                    Else,
                    LocalGet(0),
                    LocalGet(1),
                    lit!(if first { "left" } else { "right" }),
                    call!(CONT, "add", ADD),
                    End,
                ]);
            }
            "setEnabled" => {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    direct!(COMPONENT, key, d),
                    LocalGet(0),
                    call!(PANE, "getUI", READ_UI),
                    LocalTee(2),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(BASIC)?)),
                    If(EMPTY),
                    LocalGet(2),
                    call!(BASIC, "getDivider", GET_DIVIDER),
                    LocalGet(1),
                    call!(AWT, key, d),
                    End,
                ]);
            }
            "setComponentOrientation" => {
                locals.extend([ValType::I32, PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(0),
                    call!(
                        AWT,
                        "getComponentOrientation",
                        "()Ljava/awt/ComponentOrientation;"
                    ),
                    call!(ORIENT, "isLeftToRight", "()Z"),
                    LocalSet(2),
                    LocalGet(0),
                    LocalGet(1),
                    direct!(AWT, key, d),
                    LocalGet(0),
                    call!(PANE, "getOrientation", "()I"),
                    If(EMPTY),
                    LocalGet(1),
                    call!(ORIENT, "isLeftToRight", "()Z"),
                    LocalGet(2),
                    I32Ne,
                    If(EMPTY),
                ]);
                for (i, side) in ["Left", "Right"].into_iter().enumerate() {
                    c.extend([
                        LocalGet(0),
                        call!(PANE, &format!("get{side}Component"), GET),
                        LocalSet(3 + i as u32),
                    ]);
                }
                for side in ["Left", "Right"] {
                    c.extend([
                        LocalGet(0),
                        RefNull(NULL_REF),
                        call!(PANE, &format!("set{side}Component"), PUT),
                    ]);
                }
                c.extend([
                    LocalGet(0),
                    LocalGet(4),
                    call!(PANE, "setLeftComponent", PUT),
                    LocalGet(0),
                    LocalGet(3),
                    call!(PANE, "setRightComponent", PUT),
                    End,
                    End,
                ]);
            }
            "setDividerLocation" => {
                locals.push(ValType::I32);
                c.extend([
                    LocalGet(0),
                    call!(PANE, "getOrientation", "()I"),
                    If(BlockType::Result(ValType::I32)),
                    LocalGet(0),
                    call!(AWT, "getWidth", "()I"),
                    Else,
                    LocalGet(0),
                    call!(AWT, "getHeight", "()I"),
                    End,
                    LocalGet(0),
                    call!(PANE, "getDividerSize", "()I"),
                    LocalGet(1),
                    Call(l.import(Import::SwingSplitFraction)),
                ]);
                reject!("proportional location must be between 0.0 and 1.0.");
                c.extend([
                    LocalSet(2),
                    LocalGet(0),
                    LocalGet(2),
                    call!(PANE, key, "(I)V"),
                ]);
            }
            "resetToPreferredSizes"
            | "getMinimumDividerLocation"
            | "getMaximumDividerLocation"
            | "paintChildren" => {
                if key == "paintChildren" {
                    c.extend([LocalGet(0), LocalGet(1), direct!(COMPONENT, key, d)]);
                }
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(PANE, "getUI", READ_UI),
                    LocalTee(next),
                    RefIsNull,
                    If(EMPTY),
                ]);
                if key.starts_with("get") {
                    c.push(I32Const(-1));
                }
                c.extend([Return, End, LocalGet(next), LocalGet(0)]);
                if key == "paintChildren" {
                    c.extend([
                        LocalGet(1),
                        call!(
                            UI,
                            "finishedPaintingChildren",
                            "(Ljavax/swing/JSplitPane;Ljava/awt/Graphics;)V"
                        ),
                    ]);
                } else {
                    c.push(call!(
                        UI,
                        key,
                        if key.starts_with("get") {
                            "(Ljavax/swing/JSplitPane;)I"
                        } else {
                            "(Ljavax/swing/JSplitPane;)V"
                        }
                    ));
                }
            }
            "remove" | "removeAll" => {
                if key == "remove" {
                    locals.push(PAYLOAD);
                    if d == "(I)V" {
                        c.extend([
                            LocalGet(0),
                            LocalGet(1),
                            call!(CONT, "getComponent", "(I)Ljava/awt/Component;"),
                            LocalSet(2),
                        ]);
                    } else {
                        c.extend([LocalGet(1), LocalSet(2)]);
                    }
                }
                for name in ["leftComponent", "rightComponent"] {
                    if key == "remove" {
                        get!(name, COMPONENT_TYPE);
                        c.extend([LocalGet(2), RefEq, If(EMPTY)]);
                    }
                    put!(name, COMPONENT_TYPE, RefNull(NULL_REF));
                    if key == "remove" {
                        c.push(End);
                    }
                }
                c.push(LocalGet(0));
                if key == "remove" {
                    c.push(LocalGet(1));
                }
                c.extend([
                    direct!(CONT, key, d),
                    LocalGet(0),
                    call!(AWT, "revalidate", "()V"),
                    LocalGet(0),
                    call!(AWT, "repaint", "()V"),
                ]);
            }
            "addImpl" => {
                let string = "java/lang/String";
                locals.push(PAYLOAD);
                c.extend([LocalGet(2), RefIsNull, If(EMPTY)]);
                get!("leftComponent", COMPONENT_TYPE);
                c.extend([RefIsNull, If(EMPTY), lit!("left"), LocalSet(2), Else]);
                get!("rightComponent", COMPONENT_TYPE);
                c.extend([
                    RefIsNull,
                    If(EMPTY),
                    lit!("right"),
                    LocalSet(2),
                    End,
                    End,
                    Else,
                    LocalGet(2),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(string)?)),
                    I32Eqz,
                ]);
                reject!("cannot add to layout: constraint must be a string (or null)");
                c.push(End);
                for (name, a, b) in [
                    ("leftComponent", "left", "top"),
                    ("rightComponent", "right", "bottom"),
                ] {
                    for text in [a, b] {
                        c.extend([
                            lit!(text),
                            LocalGet(2),
                            call!(string, "equals", "(Ljava/lang/Object;)Z"),
                        ]);
                    }
                    c.extend([I32Or, If(EMPTY)]);
                    get!(name, COMPONENT_TYPE);
                    c.extend([
                        LocalTee(4),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(0),
                        LocalGet(4),
                        call!(PANE, "remove", PUT),
                        End,
                    ]);
                    put!(name, COMPONENT_TYPE, LocalGet(1));
                    c.extend([I32Const(-1), LocalSet(3), End]);
                }
                c.extend([
                    lit!("divider"),
                    LocalGet(2),
                    call!(string, "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                    I32Const(-1),
                    LocalSet(3),
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    direct!(CONT, key, d),
                    LocalGet(0),
                    call!(AWT, "revalidate", "()V"),
                    LocalGet(0),
                    call!(AWT, "repaint", "()V"),
                ]);
            }
            _ => bail!("unknown split pane operation {key}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
