use super::*;
use crate::java::classfile::swing::{
    component::COMPONENT,
    laf::{GET_UI, MANAGER},
    range_controls::SCROLL,
    scroll::*,
    viewport::{GET_RECT, GET_SIZE, GET_VIEW, VIEW},
};
use unjw_swing::panes::scroll::Part;
const AWT: &str = "java/awt/Component";
const CONTAINER: &str = "java/awt/Container";
const ORIENTATION: &str = "java/awt/ComponentOrientation";
const DIM: &str = "java/awt/Dimension";
const RECT: &str = "java/awt/Rectangle";
const STR: &str = "java/lang/String";
const SCROLLABLE: &str = "javax/swing/Scrollable";
const EMPTY: BlockType = BlockType::Empty;
const NOTIFY: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
const ADD: &str = "(Ljava/awt/Component;Ljava/lang/Object;)V";
const REMOVE: &str = "(Ljava/awt/Component;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let d = m.descriptor.as_str();
    let next = l.signature(d)?.params.len() as u32 + 1;
    let pane = owner == PANE;
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! vf {
        ($ty:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($ty, $k, $d),
                $ty == SCROLLABLE || $ty == "javax/swing/border/Border",
            )?
            .0
        };
    }
    macro_rules! call {
        ($ty:expr,$k:expr,$d:expr) => {
            Call(vf!($ty, $k, $d))
        };
    }
    macro_rules! direct {
        ($ty:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($ty, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! is {
        ($ty:expr) => {
            RefTestNonNull(HeapType::Concrete(l.classes.load($ty)?))
        };
    }
    macro_rules! read {
        ($k:expr,$d:expr) => {
            field(class, slot(l, class, m, owner, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! write {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $k, $d)?),
            ])
        };
    }
    macro_rules! create{($ty:expr,$sig:expr,$v:expr,$($args:expr),*)=>{{
        let id=l.allocate(class,$ty)?;
        let init=l.construct(class,&method($ty,"<init>",$sig),id,id)?.context("scroll pane child")?;
        c.extend([l.new_object(id),LocalTee($v),$($args,)* Call(init),LocalGet($v)]);
    }}}
    macro_rules! refresh {
        () => {
            c.extend([
                LocalGet(0),
                call!(COMPONENT, "revalidate", "()V"),
                LocalGet(0),
                call!(AWT, "repaint", "()V"),
            ])
        };
    }
    macro_rules! ltr {
        ($v:expr) => {
            c.extend([
                LocalGet($v),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!(ORIENTATION, "isLeftToRight", "()Z"),
            ])
        };
    }
    macro_rules! error {
        ($kind:expr,$msg:expr) => {{
            let msg = $msg;
            exceptions::throw_new_with_message(l.exception($kind), msg, &mut c);
        }};
    }
    if owner == BAR {
        let unit = key.contains("Unit");
        let flag = if unit {
            "unitIncrementSet"
        } else {
            "blockIncrementSet"
        };
        let property = "JScrollBar.fastWheelScrolling";
        if key == "<init>" {
            let id = l.classes.load(SCROLL)?;
            let init = l
                .construct(class, &method(SCROLL, "<init>", "(I)V"), id, class)?
                .context("scroll bar")?;
            c.extend([LocalGet(0), LocalGet(2), Call(init)]);
            write!("pane", PANE_TYPE, LocalGet(1));
            c.extend([
                LocalGet(0),
                lit!(property),
                I32Const(1),
                Call(l.call(
                    class,
                    &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    false,
                )?),
                call!(
                    COMPONENT,
                    "putClientProperty",
                    "(Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
            ]);
        } else if key.starts_with("set") {
            write!(flag, "Z", I32Const(1));
            c.extend([
                LocalGet(0),
                lit!(property),
                RefNull(NULL_REF),
                call!(
                    COMPONENT,
                    "putClientProperty",
                    "(Ljava/lang/Object;Ljava/lang/Object;)V"
                ),
                LocalGet(0),
                LocalGet(1),
                direct!(SCROLL, key, d),
            ]);
        } else {
            locals.extend([PAYLOAD, PAYLOAD]);
            read!("pane", PANE_TYPE);
            c.extend([
                call!(PANE, "getViewport", GET_VIEWPORT),
                LocalTee(2),
                RefIsNull,
            ]);
            read!(flag, "Z");
            c.extend([
                I32Or,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                direct!(SCROLL, key, d),
                Return,
                End,
                LocalGet(2),
                call!(VIEW, "getView", GET_VIEW),
                LocalSet(3),
                LocalGet(3),
            ]);
            let iface = l.classes.load(SCROLLABLE)?;
            l.type_test(iface, &mut c);
            c.extend([
                If(EMPTY),
                LocalGet(3),
                LocalGet(2),
                call!(VIEW, "getViewRect", GET_RECT),
                LocalGet(0),
                call!(SCROLL, "getOrientation", "()I"),
                LocalGet(1),
                call!(
                    SCROLLABLE,
                    if unit {
                        "getScrollableUnitIncrement"
                    } else {
                        "getScrollableBlockIncrement"
                    },
                    "(Ljava/awt/Rectangle;II)I"
                ),
                Return,
                End,
            ]);
            if unit {
                c.extend([LocalGet(0), LocalGet(1), direct!(SCROLL, key, d)]);
            } else {
                c.extend([
                    LocalGet(2),
                    call!(VIEW, "getExtentSize", GET_SIZE),
                    LocalSet(3),
                    LocalGet(0),
                    call!(SCROLL, "getOrientation", "()I"),
                    If(BlockType::Result(ValType::I32)),
                ]);
                for name in ["height", "width"] {
                    field(
                        l.classes.load(DIM)?,
                        slot(l, class, m, DIM, name, "I")?,
                        3,
                        &mut c,
                    );
                    c.push(if name == "height" { Else } else { End });
                }
            }
        }
    } else if owner == RESOURCE {
        let id = l.classes.load(LAYOUT)?;
        let init = l
            .construct(class, &method(LAYOUT, key, d), id, class)?
            .context("scroll pane layout")?;
        c.extend([LocalGet(0), Call(init)]);
    } else if key == "<init>" {
        if pane {
            let id = l.classes.load(COMPONENT)?;
            if let Some(init) = l.construct(class, &method(COMPONENT, key, "()V"), id, class)? {
                c.extend([LocalGet(0), Call(init)]);
            }
            write!("wheelScrollState", "Z", I32Const(1));
        }
        for (field, short, _, value) in POLICIES {
            write!(if pane { field } else { short }, "I", I32Const(value));
        }
        if pane {
            let child = d.starts_with("(Ljava/awt/Component;");
            locals.push(PAYLOAD);
            c.push(LocalGet(0));
            create!(RESOURCE, "()V", next,);
            c.push(call!(PANE, "setLayout", "(Ljava/awt/LayoutManager;)V"));
            for (i, (_, _, suffix, base)) in POLICIES.into_iter().enumerate() {
                c.extend([
                    LocalGet(0),
                    if d.contains("II") {
                        LocalGet(1 + u32::from(child) + i as u32)
                    } else {
                        I32Const(base)
                    },
                    call!(PANE, &format!("set{suffix}"), "(I)V"),
                ]);
            }
            for (_, _, name, ty) in FIELDS.into_iter().take(3) {
                c.extend([
                    LocalGet(0),
                    LocalGet(0),
                    call!(PANE, &format!("create{name}"), &format!("(){ty}")),
                    call!(PANE, &format!("set{name}"), &format!("({ty})V")),
                ]);
            }
            if child {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    call!(PANE, "setViewportView", REMOVE),
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                I32Const(1),
                call!(COMPONENT, "setOpaque", "(Z)V"),
            ]);
            super::properties::release(l, class, m, &mut c, COMPONENT, "setOpaque", "(Z)V")?;
            c.extend([LocalGet(0), call!(PANE, "updateUI", "()V")]);
        }
    } else if let Some((field, short, _, base)) = POLICIES.into_iter().find(|p| key.ends_with(p.2))
    {
        let name = if pane { field } else { short };
        if key.starts_with("get") {
            read!(name, "I");
        } else {
            let msg = format!("invalid {field}");
            c.extend([
                LocalGet(1),
                I32Const(base),
                I32Sub,
                I32Const(2),
                I32GtU,
                If(EMPTY),
            ]);
            error!(Builtin::IllegalArgumentException, lit!(msg));
            c.push(End);
            if pane {
                c.extend([LocalGet(0), lit!(field)]);
                read!(name, "I");
            }
            write!(name, "I", LocalGet(1));
            if pane {
                c.extend([
                    LocalGet(1),
                    call!(COMPONENT, "firePropertyChange", "(Ljava/lang/String;II)V"),
                ]);
                refresh!();
            }
        }
    } else if let Some((i, (field, short, suffix, ty))) = FIELDS
        .into_iter()
        .take(5)
        .enumerate()
        .find(|(_, p)| key.ends_with(p.2) && (key.starts_with("get") || key.starts_with("set")))
    {
        if key.starts_with("get") {
            read!(if pane { field } else { short }, ty);
        } else {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(PANE, &format!("get{suffix}"), &format!("(){ty}")),
                LocalSet(2),
            ]);
            write!(field, ty, LocalGet(1));
            if i != 1 {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(2),
                    call!(CONTAINER, "remove", REMOVE),
                    End,
                    Else,
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                lit!(Part::ALL[i].key()),
                call!(CONTAINER, "add", ADD),
            ]);
            if i != 1 {
                c.push(End);
            }
            c.extend([
                LocalGet(0),
                lit!(field),
                LocalGet(2),
                LocalGet(1),
                call!(COMPONENT, "firePropertyChange", NOTIFY),
            ]);
            if i == 0 {
                locals.push(PAYLOAD);
                super::field(
                    class,
                    slot(
                        l,
                        class,
                        m,
                        COMPONENT,
                        "accessibleContext",
                        "Ljavax/accessibility/AccessibleContext;",
                    )?,
                    0,
                    &mut c,
                );
                c.extend([
                    LocalTee(3),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(3),
                    call!(ACCESS, "resetViewPort", "()V"),
                    End,
                ]);
            }
            refresh!();
        }
    } else {
        match key {
            "getUIClassID" => c.push(lit!("ScrollPaneUI")),
            "getUI" if m.descriptor == "()Ljavax/swing/plaf/ComponentUI;" => c.extend([
                LocalGet(0),
                call!(PANE, "getUI", "()Ljavax/swing/plaf/ScrollPaneUI;"),
            ]),
            "getUI" => field(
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
            "setUI" => c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(COMPONENT, key, "(Ljavax/swing/plaf/ComponentUI;)V"),
            ]),
            "updateUI" => c.extend([
                LocalGet(0),
                LocalGet(0),
                Call(l.call(class, &method(MANAGER, "getUI", GET_UI), false)?),
                call!(PANE, "setUI", PANE_UI),
            ]),
            "setLayout" => {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    LocalGet(1),
                    is!(LAYOUT),
                    I32Or,
                    I32Eqz,
                    If(EMPTY),
                ]);
                error!(
                    Builtin::ClassCastException,
                    lit!("layout of JScrollPane must be a ScrollPaneLayout")
                );
                c.extend([
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    direct!(CONTAINER, key, d),
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(0),
                    call!(LAYOUT, "syncWithScrollPane", SYNC),
                    End,
                ]);
            }
            "isValidateRoot" => c.push(I32Const(1)),
            "createViewport" => {
                locals.push(PAYLOAD);
                create!(VIEW, "()V", 1,);
            }
            "createHorizontalScrollBar" | "createVerticalScrollBar" => {
                locals.push(PAYLOAD);
                create!(
                    BAR,
                    BAR_INIT,
                    1,
                    LocalGet(0),
                    I32Const(i32::from(key.contains("Vertical")))
                );
            }
            "isWheelScrollingEnabled" => read!("wheelScrollState", "Z"),
            "getViewportBorder" => read!("viewportBorder", BORDER),
            "setWheelScrollingEnabled" | "setViewportBorder" => {
                let wheel = key == "setWheelScrollingEnabled";
                let (name, ty, prop, notify) = if wheel {
                    (
                        "wheelScrollState",
                        "Z",
                        "wheelScrollingEnabled",
                        "(Ljava/lang/String;ZZ)V",
                    )
                } else {
                    ("viewportBorder", BORDER, "viewportBorder", NOTIFY)
                };
                c.extend([LocalGet(0), lit!(prop)]);
                read!(name, ty);
                write!(name, ty, LocalGet(1));
                c.extend([LocalGet(1), call!(COMPONENT, "firePropertyChange", notify)]);
            }
            "setComponentOrientation" => {
                c.extend([LocalGet(0), LocalGet(1), direct!(AWT, key, d)]);
                for (field, _, _, ty) in &FIELDS[1..3] {
                    read!(field, ty);
                    c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
                    read!(field, ty);
                    c.extend([LocalGet(1), call!(AWT, key, d), End]);
                }
            }
            "setViewportView" | "setRowHeaderView" | "setColumnHeaderView" => {
                let suffix = &key[3..key.len() - 4];
                let getter = format!("get{suffix}");
                c.extend([
                    LocalGet(0),
                    call!(PANE, &getter, GET_VIEWPORT),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(0),
                    call!(PANE, "createViewport", GET_VIEWPORT),
                    call!(PANE, &format!("set{suffix}"), "(Ljavax/swing/JViewport;)V"),
                    End,
                    LocalGet(0),
                    call!(PANE, &getter, GET_VIEWPORT),
                    LocalGet(1),
                    call!(VIEW, "setView", REMOVE),
                ]);
            }
            "syncWithScrollPane" => {
                for (i, (_, short, suffix, ty)) in FIELDS.into_iter().enumerate() {
                    c.extend([LocalGet(0), cast(class), LocalGet(1)]);
                    if i < 5 {
                        c.push(call!(PANE, &format!("get{suffix}"), &format!("(){ty}")));
                    } else {
                        c.extend([
                            lit!(Part::ALL[i].key()),
                            call!(PANE, "getCorner", GET_CORNER),
                        ]);
                    }
                    c.push(store(class, slot(l, class, m, owner, short, ty)?));
                }
                for (_, short, suffix, _) in POLICIES {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(1),
                        call!(PANE, &format!("get{suffix}"), "()I"),
                        store(class, slot(l, class, m, owner, short, "I")?),
                    ]);
                }
            }
            "addSingletonComponent" => {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    LocalGet(1),
                    LocalGet(2),
                    RefEq,
                    I32Eqz,
                    I32And,
                    If(EMPTY),
                    LocalGet(1),
                    call!(AWT, "getParent", "()Ljava/awt/Container;"),
                    LocalGet(1),
                    call!(CONTAINER, "remove", REMOVE),
                    End,
                    LocalGet(2),
                ]);
            }
            "removeLayoutComponent" => {
                for (_, short, _, ty) in FIELDS {
                    read!(short, ty);
                    c.extend([LocalGet(1), RefEq, If(EMPTY)]);
                    write!(short, ty, RefNull(NULL_REF));
                    c.extend([Return, End]);
                }
            }
            "getCorner" | "setCorner" | "addLayoutComponent" => {
                nonnull(1, l, &mut c);
                locals.extend([ValType::I32, PAYLOAD]);
                c.extend([
                    LocalGet(1),
                    call!(STR, "toCharArray", "()[C"),
                    cast(l.classes.load("[C")?),
                ]);
                if pane {
                    ltr!(0);
                } else {
                    c.push(I32Const(-1));
                }
                c.extend([Call(l.import(Import::SwingScrollPart)), LocalSet(next)]);
                for (i, (field, short, _, ty)) in FIELDS
                    .into_iter()
                    .enumerate()
                    .skip(if key == "addLayoutComponent" { 0 } else { 5 })
                {
                    let name = if pane { field } else { short };
                    let corner = Part::ALL[i].key();
                    c.extend([LocalGet(next), I32Const(i as i32), I32Eq, If(EMPTY)]);
                    read!(name, ty);
                    if key == "getCorner" {
                        c.extend([Return, End]);
                        continue;
                    }
                    c.push(LocalSet(next + 1));
                    if pane {
                        write!(name, ty, LocalGet(2));
                        c.extend([
                            LocalGet(next + 1),
                            RefIsNull,
                            I32Eqz,
                            If(EMPTY),
                            LocalGet(0),
                            LocalGet(next + 1),
                            call!(CONTAINER, "remove", REMOVE),
                            End,
                            LocalGet(2),
                            RefIsNull,
                            I32Eqz,
                            If(EMPTY),
                            LocalGet(0),
                            LocalGet(2),
                            lit!(corner),
                            call!(CONTAINER, "add", ADD),
                            End,
                            LocalGet(0),
                            lit!(corner),
                            LocalGet(next + 1),
                            LocalGet(2),
                            call!(COMPONENT, "firePropertyChange", NOTIFY),
                        ]);
                        refresh!();
                    } else {
                        c.extend([
                            LocalGet(0),
                            LocalGet(next + 1),
                            LocalGet(2),
                            call!(LAYOUT, "addSingletonComponent", SINGLETON),
                            LocalSet(next + 1),
                        ]);
                        if i < 5 {
                            let kind = if matches!(i, 1 | 2) { SCROLL } else { VIEW };
                            c.extend([
                                LocalGet(next + 1),
                                RefIsNull,
                                LocalGet(next + 1),
                                is!(kind),
                                I32Or,
                                I32Eqz,
                                If(EMPTY),
                            ]);
                            throw(Builtin::ClassCastException, l, &mut c);
                            c.push(End);
                        }
                        write!(name, ty, LocalGet(next + 1));
                    }
                    c.extend([Return, End]);
                }
                if key == "getCorner" {
                    c.push(RefNull(NULL_REF));
                } else if pane {
                    error!(
                        Builtin::IllegalArgumentException,
                        lit!("invalid corner key")
                    );
                } else {
                    c.extend([
                        lit!("invalid layout key "),
                        LocalGet(1),
                        call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
                        LocalSet(next + 1),
                    ]);
                    error!(Builtin::IllegalArgumentException, LocalGet(next + 1));
                }
            }
            "getViewportBorderBounds" if !pane => {
                c.extend([LocalGet(1), call!(PANE, key, GET_RECT)])
            }
            _ => {
                let op = match key {
                    "minimumLayoutSize" => 0,
                    "preferredLayoutSize" => 1,
                    "layoutContainer" => 2,
                    "getViewportBorderBounds" => 3,
                    _ => unreachable!(),
                };
                let target = if pane { 0 } else { 1 };
                let info = next;
                let children = next + 1;
                let temp = next + 2;
                let view = next + 3;
                locals.extend([PAYLOAD; 4]);
                locals.extend([ValType::I32; 4]);
                let ints = l.classes.load("[I")?;
                let objects = l.classes.load("[Ljava/lang/Object;")?;
                c.extend([
                    I32Const(15),
                    l.new_array(ints),
                    LocalSet(info),
                    I32Const(9),
                    l.new_array(objects),
                    LocalSet(children),
                ]);
                macro_rules! start {
                    ($i:expr) => {
                        c.extend([LocalGet(info), cast(ints), I32Const($i)])
                    };
                }
                for (i, (field, short, _, ty)) in FIELDS.into_iter().enumerate() {
                    c.extend([LocalGet(children), cast(objects), I32Const(i as i32)]);
                    read!(if pane { field } else { short }, ty);
                    c.push(ArraySet(objects));
                }
                if !pane {
                    for (i, (_, short, suffix, _)) in POLICIES.into_iter().enumerate() {
                        c.extend([
                            LocalGet(0),
                            cast(class),
                            LocalGet(1),
                            call!(PANE, &format!("get{suffix}"), "()I"),
                            store(class, slot(l, class, m, owner, short, "I")?),
                        ]);
                        start!(10 + i as i32);
                        read!(short, "I");
                        c.push(ArraySet(ints));
                    }
                }
                if op >= 2 {
                    for (i, k) in ["getWidth", "getHeight"].into_iter().enumerate() {
                        start!(i as i32);
                        c.extend([LocalGet(target), call!(AWT, k, "()I"), ArraySet(ints)]);
                    }
                }
                for i in [2, 6] {
                    if i == 2 {
                        c.extend([
                            LocalGet(target),
                            call!(CONTAINER, "getInsets", "()Ljava/awt/Insets;"),
                            LocalSet(temp),
                        ]);
                    } else {
                        if pane {
                            break;
                        }
                        c.extend([
                            LocalGet(target),
                            call!(PANE, "getViewportBorder", GET_BORDER),
                            LocalTee(temp),
                            RefIsNull,
                            I32Eqz,
                            If(EMPTY),
                            LocalGet(temp),
                            LocalGet(target),
                            call!(
                                "javax/swing/border/Border",
                                "getBorderInsets",
                                "(Ljava/awt/Component;)Ljava/awt/Insets;"
                            ),
                            LocalSet(temp),
                        ]);
                    }
                    for (j, k) in ["left", "top", "right", "bottom"].into_iter().enumerate() {
                        start!(i + j as i32);
                        let ty = "java/awt/Insets";
                        field(
                            l.classes.load(ty)?,
                            slot(l, class, m, ty, k, "I")?,
                            temp,
                            &mut c,
                        );
                        c.push(ArraySet(ints));
                    }
                    if i == 6 {
                        c.push(End);
                    }
                }
                start!(12);
                ltr!(target);
                c.push(ArraySet(ints));
                for (i, k) in ["width", "height"].into_iter().enumerate() {
                    start!(13 + i as i32);
                    c.extend([
                        I32Const(slot(l, class, m, DIM, k, "I")? as i32),
                        ArraySet(ints),
                    ]);
                }
                if op == 1 || op == 2 {
                    read!("viewport", "Ljavax/swing/JViewport;");
                    c.extend([
                        LocalTee(temp),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        LocalGet(temp),
                        call!(VIEW, "getView", GET_VIEW),
                        LocalSet(view),
                        End,
                    ]);
                }
                let interface = l.classes.load(SCROLLABLE)?;
                c.extend([
                    I32Const(op),
                    LocalGet(info),
                    cast(ints),
                    LocalGet(children),
                    cast(objects),
                    LocalGet(view),
                    LocalGet(view),
                ]);
                l.type_test(interface, &mut c);
                c.extend([
                    RefFunc(vf!(
                        AWT,
                        match op {
                            0 => "getMinimumSize",
                            3 => "getSize",
                            _ => "getPreferredSize",
                        },
                        GET_SIZE
                    )),
                    RefFunc(vf!(AWT, "getPreferredSize", GET_SIZE)),
                    RefFunc(vf!(AWT, "isVisible", "()Z")),
                    RefFunc(vf!(AWT, "setVisible", "(Z)V")),
                    RefFunc(vf!(AWT, "setBounds", "(IIII)V")),
                    RefFunc(vf!(SCROLLABLE, "getScrollableTracksViewportWidth", "()Z")),
                    RefFunc(vf!(SCROLLABLE, "getScrollableTracksViewportHeight", "()Z")),
                    Call(l.import(Import::SwingScrollLayout)),
                ]);
                for i in (4..8).rev() {
                    c.push(LocalSet(next + i));
                }
                if op == 3 {
                    create!(
                        RECT,
                        "(IIII)V",
                        temp,
                        LocalGet(next + 4),
                        LocalGet(next + 5),
                        LocalGet(next + 6),
                        LocalGet(next + 7)
                    );
                } else if op != 2 {
                    create!(DIM, "(II)V", temp, LocalGet(next + 6), LocalGet(next + 7));
                }
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
