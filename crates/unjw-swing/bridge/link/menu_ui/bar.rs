//! Track menu-model changes as top-level menus are added and removed.
use super::*;
use unjw_swing::api::size::BOX_LAYOUT;
const SELECTION: &str = "javax/swing/SingleSelectionModel";
const LAYOUT: &str = "(Ljava/awt/Container;I)V";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let owner = l.classes.load(ui::BAR)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, SELECTION | MODEL))?
                    .0,
            )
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
        ($i:expr,$k:expr,$d:expr) => {
            field(owner, read_slot(l, class, m, ui::BAR, $k, $d)?, $i, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, n, $k, $d)?),
            ])
        };
    }
    macro_rules! bar {
        () => {
            get!(0, "menuBar", ui::BAR_TYPE)
        };
    }
    macro_rules! begin {
        ($bar:expr,$index:expr,$menu:expr) => {
            c.extend([
                Block(E),
                Loop(E),
                LocalGet($index),
                LocalGet($bar),
                call!(BAR, "getMenuCount", "()I"),
                I32GeS,
                BrIf(1),
                LocalGet($bar),
                LocalGet($index),
                call!(BAR, "getMenu", GET_ITEM),
                LocalTee($menu),
                RefIsNull,
                I32Eqz,
                If(E),
            ])
        };
    }
    macro_rules! finish {
        ($index:expr) => {
            c.extend([
                End,
                LocalGet($index),
                I32Const(1),
                I32Add,
                LocalSet($index),
                Br(0),
                End,
                End,
            ])
        };
    }
    macro_rules! watch {
        ($i:expr,$menu:expr,$add:expr) => {{
            c.extend([LocalGet($menu), call!(B, "getModel", GET_MODEL)]);
            get!($i, "changeListener", ui::BAR_EVENTS[1].2);
            c.push(call!(
                MODEL,
                if $add {
                    "addChangeListener"
                } else {
                    "removeChangeListener"
                },
                BUTTON_CHANGE
            ));
        }};
    }
    match k {
        "<init>" if n == ui::LAYOUT => {
            let base = l.classes.load(BOX_LAYOUT)?;
            let init = l
                .construct(class, &method(BOX_LAYOUT, k, LAYOUT), base, class)?
                .context("menu layout")?;
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2), Call(init)]);
        }
        "preferredLayoutSize" => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, DIM)?;
            let init = l
                .construct(class, &method(DIM, "<init>", "(II)V"), id, id)?
                .context("menu dimension")?;
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load(POPUP)?)),
                If(E),
            ]);
            clear_columns(l, class, &mut c, 1)?;
            c.extend([
                LocalGet(1),
                call!(CONT, "getComponentCount", "()I"),
                I32Eqz,
                If(E),
                l.new_object(id),
                LocalTee(2),
                I32Const(0),
                I32Const(0),
                Call(init),
                LocalGet(2),
                Return,
                End,
                End,
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(
                        class,
                        &method(BOX_LAYOUT, "invalidateLayout", "(Ljava/awt/Container;)V"),
                        false,
                    )?
                    .0,
                ),
                LocalGet(0),
                LocalGet(1),
                Call(
                    l.special_call(class, &method(BOX_LAYOUT, k, &m.descriptor), false)?
                        .0,
                ),
            ]);
        }
        "<init>" => put!("owner", ui::BAR_UI, LocalGet(1)),
        "installUI" | "uninstallUI" => {
            let add = k == "installUI";
            if add {
                put!("menuBar", ui::BAR_TYPE, LocalGet(1));
            }
            let p = if add { "install" } else { "uninstall" };
            for what in ["Defaults", "Listeners", "KeyboardActions"] {
                c.extend([LocalGet(0), call!(ui::BAR, &format!("{p}{what}"), "()V")]);
            }
            if !add {
                put!("menuBar", ui::BAR_TYPE, RefNull(NULL_REF));
            }
        }
        "installDefaults" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            bar!();
            c.extend([
                LocalTee(1),
                call!(CONT, "getLayout", "()Ljava/awt/LayoutManager;"),
                LocalTee(2),
            ]);
            let resource = l.classes.load(RESOURCE)?;
            l.type_test(resource, &mut c);
            let id = l.allocate(class, ui::LAYOUT)?;
            let ctor = l
                .construct(class, &method(ui::LAYOUT, "<init>", LAYOUT), id, id)?
                .context("bar layout")?;
            c.extend([
                LocalGet(2),
                RefIsNull,
                I32Or,
                If(E),
                l.new_object(id),
                LocalTee(2),
                LocalGet(1),
                I32Const(2),
                Call(ctor),
                LocalGet(1),
                LocalGet(2),
                call!(CONT, "setLayout", "(Ljava/awt/LayoutManager;)V"),
                End,
                LocalGet(1),
                lit!("opaque"),
                I32Const(1),
                stat!(BOOL, "valueOf", TRUE),
                stat!(LAF, "installProperty", PROPERTY),
                LocalGet(1),
                lit!("MenuBar.border"),
                stat!(LAF, "installBorder", BORDER),
                LocalGet(1),
                lit!("MenuBar.background"),
                lit!("MenuBar.foreground"),
                lit!("MenuBar.font"),
                stat!(LAF, "installColorsAndFont", INSTALL),
            ]);
        }
        "uninstallDefaults" => {
            bar!();
            c.extend([RefIsNull, I32Eqz, If(E)]);
            bar!();
            c.extend([stat!(LAF, "uninstallBorder", button::UI_ARG), End]);
        }
        "createChangeListener" | "createContainerListener" => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, ui::BAR_HANDLER)?;
            let init = l
                .construct(
                    class,
                    &method(ui::BAR_HANDLER, "<init>", &format!("({})V", ui::BAR_UI)),
                    id,
                    id,
                )?
                .context("menu bar listener")?;
            get!(0, "handler", BAR_HANDLER_TYPE);
            c.extend([
                RefIsNull,
                If(E),
                l.new_object(id),
                LocalTee(1),
                LocalGet(0),
                Call(init),
            ]);
            put!("handler", BAR_HANDLER_TYPE, LocalGet(1));
            c.push(End);
            get!(0, "handler", BAR_HANDLER_TYPE);
        }
        "installListeners" | "uninstallListeners" => {
            locals.extend([PAYLOAD, I, PAYLOAD]);
            bar!();
            c.push(LocalSet(1));
            let add = k == "installListeners";
            if add {
                for &(field, event, d) in ui::BAR_EVENTS {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(0),
                        call!(
                            ui::BAR,
                            &format!("create{event}Listener"),
                            &format!("(){d}")
                        ),
                        store(class, slot(l, class, m, n, field, d)?),
                    ]);
                }
            }
            begin!(1, 2, 3);
            watch!(0, 3, add);
            finish!(2);
            c.push(LocalGet(1));
            get!(0, "containerListener", ui::BAR_EVENTS[0].2);
            c.push(call!(
                CONT,
                if add {
                    "addContainerListener"
                } else {
                    "removeContainerListener"
                },
                "(Ljava/awt/event/ContainerListener;)V"
            ));
            if !add {
                for &(key, _, d) in ui::BAR_EVENTS {
                    put!(key, d, RefNull(NULL_REF));
                }
                put!("handler", BAR_HANDLER_TYPE, RefNull(NULL_REF));
            }
        }
        "componentAdded" | "componentRemoved" | "stateChanged" => {
            locals.extend([PAYLOAD, PAYLOAD, I, PAYLOAD]);
            field(
                class,
                read_slot(l, class, m, n, "owner", ui::BAR_UI)?,
                0,
                &mut c,
            );
            c.push(LocalSet(2));
            if k == "stateChanged" {
                get!(2, "menuBar", ui::BAR_TYPE);
                c.push(LocalSet(3));
                begin!(3, 4, 5);
                c.extend([
                    LocalGet(5),
                    call!(B, "isSelected", "()Z"),
                    If(E),
                    LocalGet(3),
                    call!(
                        BAR,
                        "getSelectionModel",
                        "()Ljavax/swing/SingleSelectionModel;"
                    ),
                    LocalGet(4),
                    call!(SELECTION, "setSelectedIndex", "(I)V"),
                    Return,
                    End,
                ]);
                finish!(4);
            } else {
                c.extend([
                    LocalGet(1),
                    call!(
                        "java/awt/event/ContainerEvent",
                        "getChild",
                        "()Ljava/awt/Component;"
                    ),
                    LocalTee(3),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(MENU)?)),
                    If(E),
                ]);
                watch!(2, 3, k == "componentAdded");
                c.push(End);
            }
        }
        "getMinimumSize" | "getMaximumSize" => c.push(RefNull(NULL_REF)),
        _ => bail!("unknown menu bar method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
