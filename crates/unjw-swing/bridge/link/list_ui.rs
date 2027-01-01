//! Measurement callbacks for the list UI and public renderer.
use super::*;
mod delegate;
pub(super) mod events;
pub(super) mod input;
mod layout;
mod paint;
use unjw_swing::api::{
    component::{COMPONENT, LABEL},
    jlist::{self as jl, MODEL_API, READ_MODEL, RENDER, WIDGET},
    viewport::VIEW,
};
const EMPTY: BlockType = BlockType::Empty;
const AWT: &str = "java/awt/Component";
const INSETS: &str = "java/awt/Insets";
const DIM: &str = "java/awt/Dimension";
const RECT: &str = "java/awt/Rectangle";
const POINT: &str = "java/awt/Point";
const RENDERER_TYPE: &str = "Ljavax/swing/ListCellRenderer;";
pub(super) fn scroll<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    if jl::delegate::handles(&m.class, &m.name)
        && !matches!(m.name.as_str(), "installDefaults" | "uninstallDefaults")
    {
        return delegate::bind(l, class, m);
    }
    if jl::input::events::handles(&m.class, &m.name) {
        return events::bind(l, class, m);
    }
    if jl::input::handles(&m.class, &m.name) {
        return input::bind(l, class, m);
    }
    let name = m.name.as_str();
    let ui = m.class == jl::BASIC;
    let list = if ui { 1 } else { 0 };
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let locals = vec![
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        ValType::I32,
    ];
    let data = next;
    let temp = next + 1;
    let model = next + 2;
    let renderer = next + 3;
    let x = next + 4;
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(
                class,
                &method($t, $k, $d),
                matches!($t, MODEL_API | "javax/swing/ListCellRenderer"),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    if ui {
        nonnull(0, l, &mut c);
    }

    if m.class == jl::HANDLER {
        field(
            class,
            slot(l, class, m, jl::HANDLER, "list", jl::LTYPE)?,
            0,
            &mut c,
        );
        c.extend([LocalTee(temp), RefIsNull, If(EMPTY), Return, End]);
        if name == "propertyChange" {
            let event = "java/beans/PropertyChangeEvent";
            c.extend([
                Call(
                    l.string_literal(&"componentOrientation".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                LocalGet(1),
                call!(event, "getPropertyName", "()Ljava/lang/String;"),
                call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
                LocalGet(temp),
                I32Const(0),
                LocalGet(temp),
                call!(WIDGET, "getUI", jl::READ_UI),
                I32Const(0),
                call!(jl::BASIC, "getInputMap", jl::input::INPUT_MAP),
                Call(l.call(
                    class,
                    &method(
                        unjw_swing::api::UTILITIES,
                        unjw_swing::api::maps::UI_METHODS[2].0,
                        unjw_swing::api::maps::UI_METHODS[2].1,
                    ),
                    false,
                )?),
                Return,
                End,
            ]);
        } else if name != "contentsChanged" {
            let event = "javax/swing/event/ListDataEvent";
            c.extend([
                LocalGet(temp),
                call!(WIDGET, "getSelectionModel", jl::READ_SEL),
                LocalSet(model),
            ]);
            for (i, k) in ["getIndex0", "getIndex1"].into_iter().enumerate() {
                c.extend([LocalGet(1), call!(event, k, "()I"), LocalSet(x + i as u32)]);
            }
            c.push(LocalGet(model));
            if name == "intervalAdded" {
                c.extend([
                    LocalGet(x),
                    LocalGet(x + 1),
                    I32GtS,
                    If(EMPTY),
                    LocalGet(x),
                    LocalGet(x + 1),
                    LocalSet(x),
                    LocalSet(x + 1),
                    End,
                    LocalGet(x),
                    LocalGet(x + 1),
                    LocalGet(x),
                    I32Sub,
                    I32Const(1),
                    I32Add,
                    I32Const(1),
                    Call(
                        l.virtual_call(
                            class,
                            &method(jl::SEL, "insertIndexInterval", "(IIZ)V"),
                            true,
                        )?
                        .0,
                    ),
                ]);
            } else {
                c.extend([
                    LocalGet(x),
                    LocalGet(x + 1),
                    Call(
                        l.virtual_call(
                            class,
                            &method(jl::SEL, "removeIndexInterval", "(II)V"),
                            true,
                        )?
                        .0,
                    ),
                ]);
            }
        }
        c.extend([
            LocalGet(temp),
            call!(COMPONENT, "revalidate", "()V"),
            LocalGet(temp),
            call!(AWT, "repaint", "()V"),
            End,
        ]);
        return Ok(Body::new(locals, c));
    }
    if matches!(name, "installUI" | "uninstallUI") {
        let add = name == "installUI";
        if add {
            c.extend([
                LocalGet(0),
                cast(class),
                I32Const(1),
                store(class, slot(l, class, m, jl::BASIC, "columnCount", "I")?),
            ]);
        }
        use unjw_swing::api::transfer::basic::{LIST_HANDLER, LIST_INSTALL};
        c.extend([
            LocalGet(1),
            I32Const(i32::from(add)),
            Call(l.call(class, &method(LIST_HANDLER, "install", LIST_INSTALL), false)?),
        ]);

        let id = l.allocate(class, jl::HANDLER)?;
        let list_slot = slot(l, class, m, jl::BASIC, "list", jl::LTYPE)?;
        if add {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, list_slot),
            ]);
        }
        let handler = slot(l, class, m, jl::BASIC, "handler", jl::HANDLER_TYPE)?;
        let target = slot(l, class, m, jl::HANDLER, "list", jl::LTYPE)?;
        if add {
            c.extend([
                LocalGet(0),
                cast(class),
                l.new_object(id),
                LocalTee(temp),
                store(class, handler),
                LocalGet(temp),
                cast(id),
                LocalGet(1),
                store(id, target),
            ]);
        } else {
            field(class, handler, 0, &mut c);
            c.push(LocalSet(temp));
        }

        use unjw_swing::api::renderer::{CONTAINER, PANE};
        let pane = slot(l, class, m, jl::BASIC, "rendererPane", jl::delegate::PANE)?;
        if add {
            let pane_class = l.allocate(class, PANE)?;
            let ctor = l
                .construct(
                    class,
                    &method(PANE, "<init>", "()V"),
                    pane_class,
                    pane_class,
                )?
                .context("list renderer pane")?;
            c.extend([
                l.new_object(pane_class),
                LocalTee(data),
                Call(ctor),
                LocalGet(0),
                cast(class),
                LocalGet(data),
                store(class, pane),
                LocalGet(1),
                LocalGet(data),
                call!(
                    CONTAINER,
                    "add",
                    "(Ljava/awt/Component;)Ljava/awt/Component;"
                ),
                Drop,
            ]);
            for (key, value) in [
                ("cellWidth", -1),
                ("cellHeight", -1),
                ("updateLayoutStateNeeded", 1),
            ] {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    I32Const(value),
                    store(class, slot(l, class, m, jl::BASIC, key, "I")?),
                ]);
            }
            c.extend([LocalGet(0), call!(jl::BASIC, "installDefaults", "()V")]);
        }
        c.extend([
            LocalGet(0),
            call!(
                jl::BASIC,
                if add {
                    "installListeners"
                } else {
                    "uninstallListeners"
                },
                "()V"
            ),
        ]);
        if !add {
            c.extend([LocalGet(0), call!(jl::BASIC, "uninstallDefaults", "()V")]);
            c.extend([
                LocalGet(temp),
                cast(id),
                RefNull(NULL_REF),
                store(id, target),
                LocalGet(0),
                cast(class),
                RefNull(NULL_REF),
                store(class, handler),
            ]);
        }
        c.extend([
            LocalGet(0),
            call!(
                jl::BASIC,
                if add {
                    "installKeyboardActions"
                } else {
                    "uninstallKeyboardActions"
                },
                "()V"
            ),
        ]);
        if !add {
            for key in ["cellWidth", "cellHeight"] {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    I32Const(-1),
                    store(class, slot(l, class, m, jl::BASIC, key, "I")?),
                ]);
            }
            c.push(LocalGet(1));
            field(class, pane, 0, &mut c);
            c.extend([
                call!(CONTAINER, "remove", "(Ljava/awt/Component;)V"),
                LocalGet(0),
                cast(class),
                RefNull(NULL_REF),
                store(class, pane),
                LocalGet(0),
                cast(class),
                RefNull(NULL_REF),
                store(class, slot(l, class, m, jl::BASIC, "cellHeights", "[I")?),
            ]);
            c.extend([
                LocalGet(0),
                cast(class),
                RefNull(NULL_REF),
                store(class, list_slot),
            ]);
        }

        c.push(End);
        return Ok(Body::new(locals, c));
    }
    if matches!(name, "installDefaults" | "uninstallDefaults") {
        field(
            class,
            read_slot(l, class, m, jl::BASIC, "list", jl::LTYPE)?,
            0,
            &mut c,
        );
        c.push(LocalSet(1));
        let id = l.allocate(class, jl::RESOURCE)?;
        let init = l
            .construct(class, &method(jl::RESOURCE, "<init>", "()V"), id, id)?
            .context("list renderer")?;
        c.extend([
            LocalGet(1),
            call!(WIDGET, "getCellRenderer", &format!("(){RENDERER_TYPE}")),
            LocalTee(temp),
            RefTestNonNull(HeapType::Concrete(id)),
        ]);
        if name == "installDefaults" {
            c.extend([
                LocalGet(temp),
                RefIsNull,
                I32Or,
                If(EMPTY),
                l.new_object(id),
                LocalTee(temp),
                Call(init),
                LocalGet(1),
                LocalGet(temp),
            ]);
        } else {
            c.extend([If(EMPTY), LocalGet(1), RefNull(NULL_REF)]);
        }
        c.extend([
            call!(WIDGET, "setCellRenderer", &format!("({RENDERER_TYPE})V")),
            End,
        ]);
        if name == "installDefaults" {
            c.extend([
                LocalGet(1),
                I32Const(1),
                call!(COMPONENT, "setOpaque", "(Z)V"),
            ]);
            for (key, rgb) in [
                ("SelectionBackground", 0xb8cfe5),
                ("SelectionForeground", 0x333333),
                ("Background", 0xffffff),
                ("Foreground", 0x333333),
            ] {
                let color = "javax/swing/plaf/ColorUIResource";
                let id = l.allocate(class, color)?;
                let init = l
                    .construct(class, &method(color, "<init>", "(I)V"), id, id)?
                    .context("list color")?;
                c.extend([
                    LocalGet(1),
                    call!(WIDGET, &format!("get{key}"), "()Ljava/awt/Color;"),
                    RefIsNull,
                    If(EMPTY),
                    l.new_object(id),
                    LocalTee(temp),
                    I32Const(rgb),
                    Call(init),
                    LocalGet(1),
                    LocalGet(temp),
                    call!(WIDGET, &format!("set{key}"), "(Ljava/awt/Color;)V"),
                    End,
                ]);
            }
        }
        c.push(End);
        return Ok(Body::new(locals, c));
    }
    let op = match name {
        "getPreferredSize" => 0,
        "locationToIndex" => 1,
        "indexToLocation" => 2,
        "getCellBounds" => 3,
        "getPreferredScrollableViewportSize" => 4,
        "getFirstVisibleIndex" => 5,
        "getLastVisibleIndex" => 6,
        "getScrollableUnitIncrement" => 7,
        "getScrollableBlockIncrement" => 8,
        "getScrollableTracksViewportWidth" => 9,
        "getScrollableTracksViewportHeight" => 10,
        _ => bail!("unknown list geometry {name}"),
    };
    if ui {
        c.extend([
            LocalGet(0),
            call!(jl::BASIC, "maybeUpdateLayoutState", "()V"),
        ]);
    }
    let ints = l.classes.load("[I")?;
    macro_rules! num{($i:expr,$($v:expr),+)=>{c.extend([LocalGet(data),cast(ints),I32Const($i),$($v,)+ArraySet(ints)])};}
    macro_rules! fields {
        ($id:expr,$ty:expr,$i:expr,$fields:expr) => {{
            let ty = l.classes.load($ty)?;
            for (i, k) in $fields.into_iter().enumerate() {
                c.extend([LocalGet(data), cast(ints), I32Const($i + i as i32)]);
                field(ty, slot(l, class, m, $ty, k, "I")?, $id, &mut c);
                c.push(ArraySet(ints));
            }
        }};
    }
    c.extend([
        I32Const(24),
        l.new_array(ints),
        LocalSet(data),
        LocalGet(list),
        call!(WIDGET, "getModel", READ_MODEL),
        LocalSet(model),
        LocalGet(list),
        call!(WIDGET, "getCellRenderer", &format!("(){RENDERER_TYPE}")),
        LocalSet(renderer),
    ]);
    num!(0, I32Const(op));
    num!(1, LocalGet(model), call!(MODEL_API, "getSize", "()I"));
    for (i, k) in [
        "getLayoutOrientation",
        "getVisibleRowCount",
        "getFixedCellWidth",
        "getFixedCellHeight",
        "getWidth",
        "getHeight",
    ]
    .into_iter()
    .enumerate()
    {
        num!(i as i32 + 2, LocalGet(list), call!(WIDGET, k, "()I"));
    }
    if ui {
        for (index, key) in [(4, "cellWidth"), (5, "cellHeight")] {
            c.extend([LocalGet(data), cast(ints), I32Const(index)]);
            field(
                class,
                read_slot(l, class, m, jl::BASIC, key, "I")?,
                0,
                &mut c,
            );
            c.push(ArraySet(ints));
        }
        field(
            class,
            read_slot(l, class, m, jl::BASIC, "cellHeights", "[I")?,
            0,
            &mut c,
        );
        c.push(LocalSet(renderer));
    }
    num!(
        8,
        LocalGet(list),
        call!(
            AWT,
            "getComponentOrientation",
            "()Ljava/awt/ComponentOrientation;"
        ),
        call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
        I32Eqz
    );
    c.extend([
        LocalGet(list),
        call!(WIDGET, "getInsets", "()Ljava/awt/Insets;"),
        LocalSet(temp),
    ]);
    fields!(temp, INSETS, 9, ["top", "left", "bottom", "right"]);
    for (i, k) in ["width", "height"].into_iter().enumerate() {
        num!(
            13 + i as i32,
            I32Const(slot(l, class, m, DIM, k, "I")? as i32)
        );
    }
    match op {
        1 => {
            fields!(2, POINT, 15, ["x", "y"]);
        }
        2 | 3 => {
            num!(15, LocalGet(2));
            num!(16, LocalGet(if op == 2 { 2 } else { 3 }));
        }
        5 | 6 => {
            c.extend([
                LocalGet(0),
                call!(COMPONENT, "getVisibleRect", "()Ljava/awt/Rectangle;"),
                LocalSet(temp),
            ]);
            fields!(temp, RECT, 15, ["x", "y", "width", "height"]);
        }
        7 | 8 => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                LocalGet(2),
                I32Const(1),
                I32GtU,
                I32Or,
                If(EMPTY),
            ]);
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.push(End);
            fields!(1, RECT, 15, ["x", "y", "width", "height"]);
            num!(19, LocalGet(2));
            num!(20, LocalGet(3));
            c.extend([
                LocalGet(0),
                call!(AWT, "getFont", "()Ljava/awt/Font;"),
                LocalTee(temp),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
            ]);
            num!(23, LocalGet(temp), call!("java/awt/Font", "getSize", "()I"));
            c.push(End);
        }
        9 | 10 => {
            c.extend([
                LocalGet(0),
                call!(AWT, "getParent", "()Ljava/awt/Container;"),
                LocalTee(temp),
                RefTestNonNull(HeapType::Concrete(l.classes.load(VIEW)?)),
                If(EMPTY),
            ]);
            num!(21, LocalGet(temp), call!(AWT, "getWidth", "()I"));
            num!(22, LocalGet(temp), call!(AWT, "getHeight", "()I"));
            c.push(End);
        }
        _ => (),
    }
    c.extend([
        LocalGet(data),
        cast(ints),
        LocalGet(list),
        LocalGet(model),
        LocalGet(renderer),
        RefFunc(vf!(MODEL_API, "getElementAt", "(I)Ljava/lang/Object;")),
        RefFunc(vf!(
            "javax/swing/ListCellRenderer",
            "getListCellRendererComponent",
            RENDER
        )),
        RefFunc(vf!(AWT, "getPreferredSize", "()Ljava/awt/Dimension;")),
        Call(l.import(Import::SwingListGeometry)),
    ]);
    if ui {
        c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(data),
            cast(ints),
            I32Const(0),
            ArrayGet(ints),
            store(class, slot(l, class, m, jl::BASIC, "columnCount", "I")?),
        ]);
    }
    if matches!(op, 0 | 2 | 3 | 4) {
        c.extend((0..4).rev().map(|i| LocalSet(x + i)));
        if op == 2 || op == 3 {
            c.extend([
                LocalGet(x + 3),
                I32Const(0),
                I32LtS,
                If(EMPTY),
                RefNull(NULL_REF),
                Return,
                End,
            ]);
        }
        let ty = match op {
            2 => POINT,
            3 => RECT,
            _ => DIM,
        };
        let id = l.allocate(class, ty)?;
        let d = if op == 3 { "(IIII)V" } else { "(II)V" };
        let ctor = l
            .construct(class, &method(ty, "<init>", d), id, id)?
            .context("list bounds")?;
        c.extend([
            l.new_object(id),
            LocalTee(temp),
            LocalGet(x),
            LocalGet(x + 1),
        ]);
        if op == 3 {
            c.extend([LocalGet(x + 2), LocalGet(x + 3)]);
        }
        c.extend([Call(ctor), LocalGet(temp)]);
    } else {
        c.extend([Drop, Drop, Drop]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

pub(super) fn renderer<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let locals = vec![];
    let key = m.name.as_str();
    let d = m.descriptor.as_str();
    macro_rules! call {
        ($ty:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($ty, $k, $d), false)?.0)
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! direct {
        () => {
            Call(l.special_call(class, &method(LABEL, key, d), false)?.0)
        };
    }
    match key {
        "<init>" => {
            let res = m.class == jl::RESOURCE;
            let parent = if res { jl::RENDERER } else { LABEL };
            let id = l.classes.load(parent)?;
            let init = l
                .construct(class, &method(parent, key, d), id, class)?
                .context("renderer base")?;
            c.extend([LocalGet(0), Call(init)]);
            if !res {
                let factory = "javax/swing/BorderFactory";
                c.extend([
                    LocalGet(0),
                    I32Const(1),
                    call!(COMPONENT, "setOpaque", "(Z)V"),
                    LocalGet(0),
                    I32Const(1),
                    I32Const(1),
                    I32Const(1),
                    I32Const(1),
                    Call(l.call(
                        class,
                        &method(
                            factory,
                            "createEmptyBorder",
                            "(IIII)Ljavax/swing/border/Border;",
                        ),
                        false,
                    )?),
                    call!(COMPONENT, "setBorder", "(Ljavax/swing/border/Border;)V"),
                    LocalGet(0),
                    lit!("List.cellRenderer"),
                    call!(AWT, "setName", "(Ljava/lang/String;)V"),
                ]);
            }
        }
        "isOpaque" => {
            c.extend([LocalGet(0), direct!()]);
        }
        "setIcon" => c.extend([LocalGet(0), LocalGet(1), direct!()]),
        "firePropertyChange" if d.contains("Object") => {
            c.extend([
                lit!("text"),
                LocalGet(1),
                call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                direct!(),
                End,
            ]);
        }
        "getListCellRendererComponent" => {
            for (k, t) in [
                ("ComponentOrientation", "Ljava/awt/ComponentOrientation;"),
                ("Font", "Ljava/awt/Font;"),
                ("Enabled", "Z"),
            ] {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(
                        AWT,
                        &format!("{}{k}", if k == "Enabled" { "is" } else { "get" }),
                        &format!("(){t}")
                    ),
                    call!(AWT, &format!("set{k}"), &format!("({t})V")),
                ]);
            }
            for k in ["Background", "Foreground"] {
                c.extend([
                    LocalGet(0),
                    LocalGet(4),
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(1),
                    call!(WIDGET, &format!("getSelection{k}"), "()Ljava/awt/Color;"),
                    Else,
                    LocalGet(1),
                    call!(AWT, &format!("get{k}"), "()Ljava/awt/Color;"),
                    End,
                    call!(AWT, &format!("set{k}"), "(Ljava/awt/Color;)V"),
                ]);
            }
            let icon = l.classes.load("javax/swing/Icon")?;
            c.push(LocalGet(2));
            l.type_test(icon, &mut c);
            c.extend([
                If(EMPTY),
                LocalGet(0),
                LocalGet(2),
                call!(LABEL, "setIcon", "(Ljavax/swing/Icon;)V"),
                LocalGet(0),
                lit!(""),
                call!(LABEL, "setText", "(Ljava/lang/String;)V"),
                Else,
                LocalGet(0),
                RefNull(NULL_REF),
                call!(LABEL, "setIcon", "(Ljavax/swing/Icon;)V"),
                LocalGet(0),
                LocalGet(2),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                lit!(""),
                Else,
                LocalGet(2),
                call!("java/lang/Object", "toString", "()Ljava/lang/String;"),
                End,
                call!(LABEL, "setText", "(Ljava/lang/String;)V"),
                End,
                LocalGet(0),
            ]);
        }
        "validate" | "invalidate" | "repaint" | "revalidate" | "firePropertyChange" => (),
        _ => bail!("unknown renderer method {key}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
