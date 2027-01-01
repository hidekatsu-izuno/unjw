//! Java references live in a per-pane state array. Tab order can differ
//! from AWT child order, especially for null pages and inserted tabs.
use super::*;
pub(super) mod ui;
use unjw_swing::api::{
    component::COMPONENT,
    laf,
    tabbed::{MODEL as TAB_MODEL, *},
};
use unjw_swing::choice::tabs::{Field as PageField, Operation};
const EMPTY: BlockType = BlockType::Empty;
const CONT: &str = "java/awt/Container";
const CHANGE: &str = "(Ljava/lang/String;II)V";
const PROPERTY: &str = "(Ljava/lang/String;Ljava/lang/Object;Ljava/lang/Object;)V";
const AWT: &str = "java/awt/Component";
const TITLE: &str = "()Ljava/lang/String;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let d = m.descriptor.as_str();
    let args = l.signature(d)?.params.len() as u32;
    let next = args + 1;
    nonnull(0, l, &mut c);
    macro_rules! register_tip {
        ($tip:expr) => {{
            use unjw_swing::api::tooltip::{MANAGER, SHARED};
            let done = slot(l, class, m, PANE, "haveRegistered", "Z")?;
            field(class, done, 0, &mut c);
            c.extend([
                LocalGet($tip),
                RefIsNull,
                I32Or,
                I32Eqz,
                If(EMPTY),
                Call(l.call(class, &method(MANAGER, "sharedInstance", SHARED), false)?),
                LocalGet(0),
                call!(MANAGER, "registerComponent", "(Ljavax/swing/JComponent;)V"),
                LocalGet(0),
                cast(class),
                I32Const(1),
                store(class, done),
                End,
            ]);
        }};
    }
    macro_rules! vf {
        ($t:expr,$k:expr,$s:expr) => {
            l.virtual_call(class, &method($t, $k, $s), $t == TAB_MODEL)?
                .0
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
            field(class, read_slot(l, class, m, owner, $k, $s)?, 0, &mut c)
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
    macro_rules! fail {
        ($ex:expr) => {{
            c.push(If(EMPTY));
            c.extend(exceptions::throw_new(l.exception($ex)));
            c.push(End);
        }};
    }
    let objects = l.classes.load(STATE)?;
    let ints = l.classes.load("[I")?;
    macro_rules! pages {
        () => {{
            get!("tabState", STATE);
            c.extend([cast(objects), I32Const(0), ArrayGet(objects), cast(objects)]);
        }};
    }
    macro_rules! check {
        () => {{
            c.extend([
                LocalGet(1),
                LocalGet(0),
                call!(PANE, "getTabCount", "()I"),
                I32GeU,
            ]);
            fail!(Builtin::IndexOutOfBoundsException);
        }};
    }
    macro_rules! edit {
        ($op:expr,$index:expr,$arg:expr,$component:expr) => {{
            c.push(LocalGet(0));
            get!("tabState", STATE);
            c.extend([
                cast(objects),
                I32Const($op as i32),
                $index,
                $arg,
                $component,
            ]);
            for (t, k, desc) in [
                ("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                (PANE, "attachTab", CHILD),
                (PANE, "detachTab", "(Ljava/awt/Component;)Z"),
                (PANE, "getSelectedIndex", "()I"),
                (PANE, "setSelectedIndex", "(I)V"),
                (PANE, "fireStateChanged", "()V"),
                (AWT, "setVisible", "(Z)V"),
                (COMPONENT, "firePropertyChange", CHANGE),
                (PANE, "refreshTabs", "()V"),
            ] {
                c.push(RefFunc(vf!(t, k, desc)));
            }
            c.push(Call(l.import(Import::SwingTabbedEdit)));
            if $op == Operation::Header {
                c.extend([I32Const(-3), I32Eq]);
                fail!(Builtin::IllegalArgumentException);
            } else if $op != Operation::Find {
                c.extend([I32Const(-2), I32Eq]);
                fail!(Builtin::IndexOutOfBoundsException);
            }
        }};
    }
    if owner == RELAY {
        if key == "<init>" {
            put!("pane", OWNER, LocalGet(1));
        } else {
            get!("pane", OWNER);
            c.push(call!(PANE, "fireStateChanged", "()V"));
        }
    } else {
        match key {
            "<init>" => {
                let base = l.classes.load(COMPONENT)?;
                let ctor = l
                    .construct(class, &method(COMPONENT, "<init>", "()V"), base, class)?
                    .context("tabbed component base")?;
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(0),
                    Call(ctor),
                    I32Const(5),
                    l.new_array(objects),
                    LocalSet(next),
                    LocalGet(next),
                    cast(objects),
                    I32Const(0),
                    I32Const(0),
                    l.new_array(objects),
                    ArraySet(objects),
                ]);
                for (i, property) in [
                    "indexForNullComponent",
                    "indexForRemovedNullComponent",
                    "indexForTabComponent",
                ]
                .into_iter()
                .enumerate()
                {
                    c.extend([
                        LocalGet(next),
                        cast(objects),
                        I32Const(i as i32 + 2),
                        lit!(property),
                        ArraySet(objects),
                    ]);
                }
                put!("tabState", STATE, LocalGet(next));
                put!("tabPlacement", "I", I32Const(1));
                c.extend([
                    LocalGet(0),
                    if args >= 1 { LocalGet(1) } else { I32Const(1) },
                    call!(PANE, "setTabPlacement", "(I)V"),
                    LocalGet(0),
                    if args == 2 { LocalGet(2) } else { I32Const(0) },
                    call!(PANE, "setTabLayoutPolicy", "(I)V"),
                ]);
                let model = l.allocate(class, "javax/swing/DefaultSingleSelectionModel")?;
                let init = l
                    .construct(
                        class,
                        &method("javax/swing/DefaultSingleSelectionModel", "<init>", "()V"),
                        model,
                        model,
                    )?
                    .context("tab model")?;
                c.extend([
                    l.new_object(model),
                    LocalTee(next + 1),
                    Call(init),
                    LocalGet(0),
                    LocalGet(next + 1),
                    call!(PANE, "setModel", WRITE_MODEL),
                    LocalGet(0),
                    call!(PANE, "updateUI", "()V"),
                ]);
            }
            "getUIClassID" => c.push(lit!("TabbedPaneUI")),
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
            "getModel" => get!("model", MD),
            "setModel" => {
                locals.push(PAYLOAD);
                get!("model", MD);
                c.extend([LocalTee(2), RefIsNull, I32Eqz, If(EMPTY), LocalGet(2)]);
                get!("changeListener", CH);
                c.extend([call!(TAB_MODEL, "removeChangeListener", LISTEN), End]);
                put!("changeListener", CH, RefNull(NULL_REF));
                put!("model", MD, LocalGet(1));
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    cast(class),
                    LocalGet(0),
                    call!(
                        PANE,
                        "createChangeListener",
                        "()Ljavax/swing/event/ChangeListener;"
                    ),
                    store(class, slot(l, class, m, PANE, "changeListener", CH)?),
                    LocalGet(1),
                ]);
                get!("changeListener", CH);
                c.extend([
                    call!(TAB_MODEL, "addChangeListener", LISTEN),
                    End,
                    LocalGet(0),
                    lit!("model"),
                    LocalGet(2),
                    LocalGet(1),
                    call!(COMPONENT, "firePropertyChange", PROPERTY),
                    LocalGet(0),
                    call!(COMPONENT, "repaint", "()V"),
                ]);
            }
            "createChangeListener" => {
                let relay = l.allocate(class, RELAY)?;
                let init = l
                    .construct(class, &method(RELAY, "<init>", RELAY_INIT), relay, relay)?
                    .context("tab model listener")?;
                locals.push(PAYLOAD);
                c.extend([
                    l.new_object(relay),
                    LocalTee(1),
                    LocalGet(0),
                    Call(init),
                    LocalGet(1),
                ]);
            }
            "addChangeListener" | "removeChangeListener" | "getChangeListeners" => {
                return super::listeners(l, class, m, c);
            }
            "fireStateChanged" => {
                edit!(
                    Operation::Sync,
                    I32Const(0),
                    RefNull(NULL_REF),
                    RefNull(NULL_REF)
                );
                return super::listeners(l, class, m, c);
            }
            "accessiblePageAt" => {
                // Cache the accessible object on the tab record so reordering
                // or inserting another tab does not change its identity.
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    call!(PANE, "getTabCount", "()I"),
                    I32GeU,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
                pages!();
                let ty = l.allocate(class, PAGE)?;
                let init = l
                    .construct(class, &method(PAGE, "<init>", PAGE_INIT), ty, ty)?
                    .context("accessible tab")?;
                c.extend([
                    LocalGet(1),
                    ArrayGet(objects),
                    LocalTee(2),
                    cast(objects),
                    I32Const(9),
                    ArrayGet(objects),
                    LocalTee(3),
                    RefIsNull,
                    If(EMPTY),
                    l.new_object(ty),
                    LocalTee(3),
                    LocalGet(0),
                    LocalGet(2),
                    Call(init),
                    LocalGet(2),
                    cast(objects),
                    I32Const(9),
                    LocalGet(3),
                    ArraySet(objects),
                    End,
                    LocalGet(3),
                ]);
            }
            "getTabCount" => {
                pages!();
                c.push(ArrayLen);
            }
            "getSelectedIndex" => {
                get!("model", MD);
                c.push(call!(TAB_MODEL, key, d));
            }
            "setSelectedIndex" => {
                c.extend([LocalGet(1), I32Const(-1), I32Ne, If(EMPTY)]);
                check!();
                c.push(End);
                get!("model", MD);
                c.extend([LocalGet(1), call!(TAB_MODEL, key, d)]);
            }
            "getSelectedComponent" => {
                locals.push(ValType::I32);
                c.extend([
                    LocalGet(0),
                    call!(PANE, "getSelectedIndex", "()I"),
                    LocalTee(1),
                    I32Const(-1),
                    I32Eq,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(0),
                    LocalGet(1),
                    call!(PANE, "getComponentAt", "(I)Ljava/awt/Component;"),
                ]);
            }
            "setSelectedComponent" => {
                locals.push(ValType::I32);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(PANE, "indexOfComponent", "(Ljava/awt/Component;)I"),
                    LocalTee(2),
                    I32Const(0),
                    I32LtS,
                ]);
                fail!(Builtin::IllegalArgumentException);
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    call!(PANE, "setSelectedIndex", "(I)V"),
                ]);
            }
            "getTabPlacement" | "getTabLayoutPolicy" => get!(
                if key == "getTabPlacement" {
                    "tabPlacement"
                } else {
                    "tabLayoutPolicy"
                },
                "I"
            ),
            "setTabPlacement" | "setTabLayoutPolicy" => {
                let placement = key == "setTabPlacement";
                let name = if placement {
                    "tabPlacement"
                } else {
                    "tabLayoutPolicy"
                };
                locals.push(ValType::I32);
                c.extend([
                    LocalGet(1),
                    I32Const(i32::from(placement)),
                    I32Sub,
                    I32Const(if placement { 3 } else { 1 }),
                    I32GtU,
                ]);
                fail!(Builtin::IllegalArgumentException);
                get!(name, "I");
                c.extend([LocalTee(2), LocalGet(1), I32Ne, If(EMPTY)]);
                put!(name, "I", LocalGet(1));
                c.extend([
                    LocalGet(0),
                    lit!(name),
                    LocalGet(2),
                    LocalGet(1),
                    call!(COMPONENT, "firePropertyChange", CHANGE),
                    LocalGet(0),
                    call!(PANE, "refreshTabs", "()V"),
                    End,
                ]);
            }
            "attachTab" => c.extend([
                LocalGet(0),
                LocalGet(1),
                RefNull(NULL_REF),
                I32Const(-1),
                call!(
                    PANE,
                    "addImpl",
                    "(Ljava/awt/Component;Ljava/lang/Object;I)V"
                ),
            ]),
            "detachTab" => {
                locals.push(ValType::I32);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(CONT, "getComponentZOrder", "(Ljava/awt/Component;)I"),
                    LocalTee(2),
                    I32Const(0),
                    I32LtS,
                    If(EMPTY),
                    I32Const(0),
                    Return,
                    End,
                    LocalGet(0),
                    LocalGet(2),
                    direct!(COMPONENT, "remove", "(I)V"),
                    I32Const(1),
                ]);
            }
            "refreshTabs" => c.extend([
                LocalGet(0),
                call!(COMPONENT, "revalidate", "()V"),
                LocalGet(0),
                call!(COMPONENT, "repaint", "()V"),
            ]),
            "indexOfTab" | "indexOfComponent" | "indexOfTabComponent" => {
                let f = match key {
                    "indexOfComponent" => PageField::Component,
                    "indexOfTabComponent" => PageField::TabComponent,
                    _ if d.contains("String") => PageField::Title,
                    _ => PageField::Icon,
                };
                if f == PageField::Title {
                    c.extend([
                        LocalGet(1),
                        RefIsNull,
                        If(EMPTY),
                        lit!(""),
                        LocalSet(1),
                        End,
                    ]);
                }
                edit!(
                    Operation::Find,
                    I32Const(f as i32),
                    LocalGet(1),
                    RefNull(NULL_REF)
                );
            }
            "insertTab" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(EMPTY),
                    lit!(""),
                    LocalSet(1),
                    End,
                    I32Const(10),
                    l.new_array(objects),
                    LocalSet(6),
                    I32Const(3),
                    l.new_array(ints),
                    LocalSet(7),
                ]);
                for (i, n) in [(0, 1), (1, 2), (2, 3), (3, 4), (8, 7)] {
                    c.extend([
                        LocalGet(6),
                        cast(objects),
                        I32Const(i),
                        LocalGet(n),
                        ArraySet(objects),
                    ]);
                }
                for (i, v) in [(0, 1), (2, -1)] {
                    c.extend([
                        LocalGet(7),
                        cast(ints),
                        I32Const(i),
                        I32Const(v),
                        ArraySet(ints),
                    ]);
                }
                edit!(Operation::Insert, LocalGet(5), LocalGet(6), LocalGet(3));
                register_tip!(4);
            }
            "addTab" => {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    if args == 2 {
                        RefNull(NULL_REF)
                    } else {
                        LocalGet(2)
                    },
                    LocalGet(args.min(3)),
                    if args == 4 {
                        LocalGet(4)
                    } else {
                        RefNull(NULL_REF)
                    },
                    LocalGet(0),
                    call!(PANE, "getTabCount", "()I"),
                    call!(PANE, "insertTab", INSERT),
                ]);
            }
            "add" => {
                let named = d.starts_with("(Ljava/lang/String;");
                let constraints = d.contains("Ljava/lang/Object;");
                let indexed = d.contains(";I)");
                let child = if named { 2 } else { 1 };
                let resource = l.classes.load("javax/swing/plaf/UIResource")?;
                c.push(LocalGet(child));
                l.type_test(resource, &mut c);
                c.push(If(EMPTY));
                for n in 0..=args {
                    c.push(LocalGet(n));
                }
                c.extend([direct!(COMPONENT, key, d), Return, End]);
                locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
                if named {
                    c.extend([LocalGet(1), LocalSet(next)]);
                } else if constraints {
                    let icon = l.classes.load("javax/swing/Icon")?;
                    c.extend([
                        LocalGet(2),
                        RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/String")?)),
                        If(EMPTY),
                        LocalGet(2),
                        LocalSet(next),
                        Else,
                        LocalGet(2),
                    ]);
                    l.type_test(icon, &mut c);
                    c.extend([If(EMPTY), LocalGet(2), LocalSet(next + 1)]);
                    if !indexed {
                        c.extend([
                            Else,
                            LocalGet(1),
                            call!(AWT, "getName", TITLE),
                            LocalSet(next),
                        ]);
                    }
                    c.extend([End, End]);
                } else {
                    c.extend([LocalGet(1), call!(AWT, "getName", TITLE), LocalSet(next)]);
                }
                c.extend([
                    if indexed {
                        LocalGet(args)
                    } else {
                        I32Const(-1)
                    },
                    LocalTee(next + 2),
                    I32Const(-1),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                    call!(PANE, "getTabCount", "()I"),
                    LocalSet(next + 2),
                    End,
                    LocalGet(0),
                    LocalGet(next),
                    LocalGet(next + 1),
                    LocalGet(child),
                    RefNull(NULL_REF),
                    LocalGet(next + 2),
                    call!(PANE, "insertTab", INSERT),
                ]);
                if !d.ends_with('V') {
                    c.push(LocalGet(child));
                }
            }
            "remove" if d == CHILD => edit!(
                Operation::RemoveChild,
                I32Const(0),
                LocalGet(1),
                RefNull(NULL_REF)
            ),
            "remove" => c.extend([LocalGet(0), LocalGet(1), call!(PANE, "removeTabAt", "(I)V")]),
            "removeTabAt" => edit!(
                Operation::Remove,
                LocalGet(1),
                RefNull(NULL_REF),
                RefNull(NULL_REF)
            ),
            "removeAll" => edit!(
                Operation::RemoveAll,
                I32Const(0),
                RefNull(NULL_REF),
                RefNull(NULL_REF)
            ),
            "setComponentAt" => edit!(
                Operation::Replace,
                LocalGet(1),
                LocalGet(2),
                RefNull(NULL_REF)
            ),
            "setTabComponentAt" => edit!(
                Operation::Header,
                LocalGet(1),
                LocalGet(2),
                RefNull(NULL_REF)
            ),
            "getToolTipText" => {
                c.push(LocalGet(0));
                field(
                    class,
                    read_slot(
                        l,
                        class,
                        m,
                        COMPONENT,
                        "ui",
                        "Ljavax/swing/plaf/ComponentUI;",
                    )?,
                    0,
                    &mut c,
                );
                c.push(LocalGet(1));
                get!("tabState", STATE);
                c.extend([
                    cast(objects),
                    RefFunc(vf!(
                        UI,
                        "tabForCoordinate",
                        "(Ljavax/swing/JTabbedPane;II)I"
                    )),
                    RefFunc(vf!("java/awt/event/MouseEvent", "getX", "()I")),
                    RefFunc(vf!("java/awt/event/MouseEvent", "getY", "()I")),
                    RefFunc(vf!(COMPONENT, "getToolTipText", TITLE)),
                    Call(l.import(Import::SwingTabTip)),
                ]);
            }
            "getBoundsAt" | "indexAtLocation" | "getTabRunCount" => {
                if key == "getBoundsAt" {
                    check!();
                }
                c.extend([LocalGet(0), call!(PANE, "getUI", READ_UI), LocalGet(0)]);
                for i in 1..=args {
                    c.push(LocalGet(i));
                }
                let (k, s) = match key {
                    "getBoundsAt" => (
                        "getTabBounds",
                        "(Ljavax/swing/JTabbedPane;I)Ljava/awt/Rectangle;",
                    ),
                    "indexAtLocation" => ("tabForCoordinate", "(Ljavax/swing/JTabbedPane;II)I"),
                    _ => ("getTabRunCount", "(Ljavax/swing/JTabbedPane;)I"),
                };
                c.push(call!(UI, k, s));
            }
            _ if key.ends_with("At") => {
                let write = key.starts_with("set");
                let property = &key[if key.starts_with("is") { 2 } else { 3 }..key.len() - 2];
                check!();
                locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]);
                let (page, numbers, old, n) = (next, next + 1, next + 2, next + 3);
                pages!();
                c.extend([
                    LocalGet(1),
                    ArrayGet(objects),
                    LocalTee(page),
                    cast(objects),
                    I32Const(8),
                    ArrayGet(objects),
                    LocalSet(numbers),
                ]);
                if let Some((i, _)) = PAGE_INTS.iter().enumerate().find(|(_, p)| p.0 == property) {
                    c.extend([
                        LocalGet(numbers),
                        cast(ints),
                        I32Const(i as i32),
                        ArrayGet(ints),
                    ]);
                    if write {
                        c.extend([LocalGet(2), I32Eq, If(EMPTY), Return, End]);
                        if i == 2 {
                            c.extend([
                                LocalGet(2),
                                I32Const(-1),
                                I32Ne,
                                If(EMPTY),
                                LocalGet(page),
                                cast(objects),
                                I32Const(0),
                                ArrayGet(objects),
                                LocalTee(old),
                                RefIsNull,
                            ]);
                            fail!(Builtin::IllegalArgumentException);
                            c.extend([
                                LocalGet(2),
                                LocalGet(old),
                                call!("java/lang/String", "length", "()I"),
                                I32GeU,
                            ]);
                            fail!(Builtin::IllegalArgumentException);
                            c.push(End);
                        }
                        c.extend([
                            LocalGet(numbers),
                            cast(ints),
                            I32Const(i as i32),
                            LocalGet(2),
                            ArraySet(ints),
                        ]);
                        if i == 0 {
                            c.extend([LocalGet(0), call!(PANE, "refreshTabs", "()V")]);
                        } else if i == 2 {
                            c.extend([
                                LocalGet(0),
                                lit!("displayedMnemonicIndexAt"),
                                RefNull(NULL_REF),
                                RefNull(NULL_REF),
                                call!(COMPONENT, "firePropertyChange", PROPERTY),
                            ]);
                        }
                    }
                } else {
                    let f = PageField::ALL
                        .into_iter()
                        .find(|f| f.name() == property)
                        .context("tab field")?;
                    c.extend([
                        LocalGet(page),
                        cast(objects),
                        I32Const(f as i32),
                        ArrayGet(objects),
                        LocalSet(old),
                    ]);
                    if write {
                        c.extend([
                            LocalGet(old),
                            LocalGet(2),
                            RefEq,
                            If(EMPTY),
                            Return,
                            End,
                            LocalGet(page),
                            cast(objects),
                            I32Const(f as i32),
                            LocalGet(2),
                            ArraySet(objects),
                        ]);
                        match f {
                            PageField::Title => c.extend([
                                LocalGet(0),
                                lit!("indexForTitle"),
                                I32Const(-1),
                                LocalGet(1),
                                call!(COMPONENT, "firePropertyChange", CHANGE),
                            ]),
                            PageField::Icon | PageField::DisabledIcon => {
                                if f == PageField::Icon {
                                    c.extend([
                                        LocalGet(page),
                                        cast(objects),
                                        I32Const(4),
                                        ArrayGet(objects),
                                    ]);
                                    let ui = l.classes.load("javax/swing/plaf/UIResource")?;
                                    l.type_test(ui, &mut c);
                                    c.extend([
                                        If(EMPTY),
                                        LocalGet(page),
                                        cast(objects),
                                        I32Const(4),
                                        RefNull(NULL_REF),
                                        ArraySet(objects),
                                        End,
                                    ]);
                                }
                                let prop = if f == PageField::Icon {
                                    "iconAt"
                                } else {
                                    "disabledIconAt"
                                };
                                c.extend([
                                    LocalGet(0),
                                    lit!(prop),
                                    LocalGet(old),
                                    LocalGet(2),
                                    call!(COMPONENT, "firePropertyChange", PROPERTY),
                                ]);
                            }
                            _ => {}
                        }
                        if f == PageField::ToolTipText {
                            register_tip!(2);
                        } else {
                            c.extend([LocalGet(0), call!(PANE, "refreshTabs", "()V")]);
                        }
                    } else {
                        match f {
                            PageField::Background | PageField::Foreground => {
                                c.extend([
                                    LocalGet(old),
                                    RefIsNull,
                                    If(EMPTY),
                                    LocalGet(0),
                                    call!(
                                        COMPONENT,
                                        &format!("get{property}"),
                                        "()Ljava/awt/Color;"
                                    ),
                                    Return,
                                    End,
                                ]);
                            }
                            PageField::DisabledIcon => {
                                c.extend([
                                    LocalGet(old),
                                    RefIsNull,
                                    If(EMPTY),
                                    LocalGet(page),
                                    cast(objects),
                                    I32Const(4),
                                    Call(l.call(
                                        class,
                                        &method(laf::MANAGER, "getLookAndFeel", laf::GET_LAF),
                                        false,
                                    )?),
                                    LocalGet(0),
                                    LocalGet(page),
                                    cast(objects),
                                    I32Const(1),
                                    ArrayGet(objects),
                                    call!(laf::LAF, "getDisabledIcon", laf::DISABLED_ICON),
                                    LocalTee(old),
                                    ArraySet(objects),
                                    End,
                                ]);
                            }
                            _ => {}
                        }
                        c.push(LocalGet(old));
                    }
                }
                if matches!(key, "setTitleAt" | "setMnemonicAt") {
                    c.extend([
                        LocalGet(page),
                        cast(objects),
                        I32Const(0),
                        ArrayGet(objects),
                        LocalTee(old),
                        RefIsNull,
                        If(BlockType::Result(ValType::I32)),
                        I32Const(-1),
                        Else,
                        LocalGet(old),
                        call!("java/lang/String", "toCharArray", "()[C"),
                        cast(l.classes.load("[C")?),
                        LocalGet(numbers),
                        cast(ints),
                        I32Const(1),
                        ArrayGet(ints),
                        Call(l.import(Import::SwingTabbedMnemonic)),
                        End,
                        LocalSet(n),
                        LocalGet(0),
                        LocalGet(1),
                        LocalGet(n),
                        call!(PANE, "setDisplayedMnemonicIndexAt", "(II)V"),
                    ]);
                    if key == "setMnemonicAt" {
                        c.extend([
                            LocalGet(0),
                            lit!("mnemonicAt"),
                            RefNull(NULL_REF),
                            RefNull(NULL_REF),
                            call!(COMPONENT, "firePropertyChange", PROPERTY),
                        ]);
                    }
                }
            }
            _ => bail!("unknown tabbed pane method {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) fn layout<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! init{($t:expr,$d:expr,$n:expr $(,$v:expr)*)=>{{
        let ty=l.allocate(class,$t)?;
        let ctor=l.construct(class,&method($t,"<init>",$d),ty,ty)?.context("tab layout dependency")?;
        c.extend([l.new_object(ty),LocalTee($n),$($v,)*Call(ctor),LocalGet($n)]);
    }};}
    let manager = "()Ljava/awt/LayoutManager;";
    match key {
        "<init>" => c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(class, slot(l, class, m, owner, "delegate", BASIC_TYPE)?),
        ]),
        "addLayoutComponent" | "removeLayoutComponent" => {}
        "installUI" | "uninstallUI" => {
            let installing = key == "installUI";
            if !installing {
                for k in [
                    "uninstallKeyboardActions",
                    "uninstallListeners",
                    "uninstallDefaults",
                    "uninstallComponents",
                ] {
                    c.extend([LocalGet(0), call!(BASIC, k, "()V")]);
                }
            }
            c.extend([
                LocalGet(0),
                cast(class),
                if installing {
                    LocalGet(1)
                } else {
                    RefNull(NULL_REF)
                },
                store(class, slot(l, class, m, BASIC, "tabPane", OWNER)?),
                LocalGet(1),
            ]);
            if installing {
                c.extend([LocalGet(0), call!(BASIC, "createLayoutManager", manager)]);
            } else {
                c.push(RefNull(NULL_REF));
            }
            c.push(call!(CONT, "setLayout", "(Ljava/awt/LayoutManager;)V"));
            if installing {
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(1),
                    call!(AWT, "getFont", "()Ljava/awt/Font;"),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(1),
                ]);
                let dialog = Call(
                    l.string_literal(&"Dialog".encode_utf16().collect::<Vec<_>>())
                        .1,
                );
                init!(
                    "javax/swing/plaf/FontUIResource",
                    "(Ljava/lang/String;II)V",
                    2,
                    dialog,
                    I32Const(1),
                    I32Const(12)
                );
                c.extend([call!(AWT, "setFont", "(Ljava/awt/Font;)V"), End]);
                for k in [
                    "installComponents",
                    "installDefaults",
                    "installListeners",
                    "installKeyboardActions",
                ] {
                    c.extend([LocalGet(0), call!(BASIC, k, "()V")]);
                }
            }
        }
        "createLayoutManager" => {
            locals.push(PAYLOAD);
            init!(LAYOUT, LAYOUT_INIT, 1, LocalGet(0));
        }
        _ => {
            let op = match key {
                "getTabRunCount" => 0,
                "tabForCoordinate" => 1,
                "getTabBounds" => 2,
                "layoutContainer" => 3,
                "preferredLayoutSize" => 4,
                "minimumLayoutSize" => 5,
                _ => bail!("unsupported tab layout {m:?}"),
            };
            let (data, insets, metrics, ui, out, start) =
                (next, next + 1, next + 2, next + 3, next + 4, next + 5);
            locals.extend([
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
            ]);
            let ints = l.classes.load("[I")?;
            let dim = "java/awt/Dimension";
            let ins = "java/awt/Insets";
            let fm = "java/awt/FontMetrics";
            if owner == LAYOUT {
                field(
                    class,
                    read_slot(l, class, m, owner, "delegate", BASIC_TYPE)?,
                    0,
                    &mut c,
                );
            } else {
                c.push(LocalGet(0));
            }
            c.extend([
                LocalSet(ui),
                I32Const(33),
                LocalGet(1),
                call!(PANE, "getTabCount", "()I"),
                I32Const(if op <= 3 { 5 } else { 1 }),
                I32Mul,
                I32Add,
                l.new_array(ints),
                LocalSet(data),
                LocalGet(1),
                call!(CONT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(insets),
                LocalGet(ui),
                call!(BASIC, "getFontMetrics", unjw_swing::api::tabbed::ui::FONT),
                LocalSet(metrics),
            ]);
            macro_rules! num{($n:expr,$($v:expr),+)=>{c.extend([LocalGet(data),cast(ints),I32Const($n),$($v,)+ArraySet(ints)])};}
            num!(0, I32Const(op));
            if op == 1 || op == 2 {
                num!(1, LocalGet(2));
            }
            if op == 1 {
                num!(2, LocalGet(3));
            }
            num!(
                3,
                LocalGet(ui),
                RefTestNonNull(HeapType::Concrete(l.classes.load(METAL)?)),
                LocalGet(ui),
                RefTestNonNull(HeapType::Concrete(l.classes.load(SYNTH)?)),
                I32Const(1),
                I32Shl,
                I32Or
            );
            for (i, k) in [
                (4, "getTabPlacement"),
                (5, "getTabLayoutPolicy"),
                (7, "getSelectedIndex"),
                (8, "getWidth"),
                (9, "getHeight"),
                (15, "getTabCount"),
            ] {
                num!(i, LocalGet(1), call!(PANE, k, "()I"));
            }
            num!(
                6,
                LocalGet(1),
                call!(
                    AWT,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                I32Eqz
            );
            for (i, k) in ["top", "left", "bottom", "right"].into_iter().enumerate() {
                c.extend([LocalGet(data), cast(ints), I32Const(i as i32 + 10)]);
                field(
                    l.classes.load(ins)?,
                    read_slot(l, class, m, ins, k, "I")?,
                    insets,
                    &mut c,
                );
                c.push(ArraySet(ints));
            }
            num!(14, LocalGet(metrics), call!(fm, "getHeight", "()I"));
            for (i, k) in [(16, "width"), (17, "height")] {
                num!(i, I32Const(read_slot(l, class, m, dim, k, "I")? as i32));
            }
            c.extend([
                LocalGet(ui),
                LocalGet(data),
                LocalGet(metrics),
                call!(BASIC, "measureLayout", "([ILjava/awt/FontMetrics;)V"),
            ]);
            c.extend([LocalGet(1), LocalGet(metrics), LocalGet(data), cast(ints)]);
            let icon = "javax/swing/Icon";
            for (t, k, d) in [
                (PANE, "getTitleAt", "(I)Ljava/lang/String;"),
                (PANE, "getIconAt", "(I)Ljavax/swing/Icon;"),
                (PANE, "getTabComponentAt", "(I)Ljava/awt/Component;"),
                (PANE, "getComponentAt", "(I)Ljava/awt/Component;"),
                (fm, "stringWidth", "(Ljava/lang/String;)I"),
                (icon, "getIconWidth", "()I"),
                (icon, "getIconHeight", "()I"),
                (AWT, "getPreferredSize", "()Ljava/awt/Dimension;"),
                (AWT, "getMinimumSize", "()Ljava/awt/Dimension;"),
                (AWT, "setBounds", "(IIII)V"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(t, k, d), t == icon)?.0,
                ));
            }
            c.extend([
                Call(l.import(Import::SwingTabbedLayout)),
                LocalSet(start + 3),
                LocalSet(start + 2),
                LocalSet(start + 1),
                LocalSet(start),
            ]);
            if op <= 3 {
                c.extend([
                    LocalGet(ui),
                    LocalGet(data),
                    call!(BASIC, "applyLayout", "([I)V"),
                ]);
            }
            match op {
                0 | 1 => c.push(LocalGet(start)),
                2 => init!(
                    "java/awt/Rectangle",
                    "(IIII)V",
                    out,
                    LocalGet(start),
                    LocalGet(start + 1),
                    LocalGet(start + 2),
                    LocalGet(start + 3)
                ),
                3 => {}
                _ => init!(dim, "(II)V", out, LocalGet(start), LocalGet(start + 1)),
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
