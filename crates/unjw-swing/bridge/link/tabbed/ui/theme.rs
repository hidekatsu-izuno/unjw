//! Synth regions and calls to the installed painter for tabs, the tab area and content.
use super::*;
use unjw_swing::{
    api::{synth as s, text_views::themes as t},
    plaf::synth::SynthConstants as state,
};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    nonnull(0, l, &mut c);
    macro_rules! context {
        ($key:expr,$component:expr,$region:expr,$ctx:expr,$tab:expr) => {{
            let ty = l.allocate(class, s::CONTEXT)?;
            let id = l.classes.load(s::REGION)?;
            let slot = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: s::REGION.into(),
                        name: $key.into(),
                        descriptor: s::REGION_REF.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([
                Call(l.initialize(id)),
                GlobalGet(slot),
                LocalSet($region),
                l.new_object(ty),
                LocalTee($ctx),
                LocalGet($component),
                LocalGet($region),
                LocalGet($component),
                LocalGet($region),
                static_call!(laf::SYNTH, "getStyle", s::STYLE_FOR),
            ]);
            if $tab {
                c.extend([
                    LocalGet($component),
                    call!(AWT, "isEnabled", "()Z"),
                    LocalGet($component),
                    LocalGet(3),
                    call!(PANE, "isEnabledAt", "(I)Z"),
                    I32And,
                    If(INT),
                    I32Const(state::ENABLED as i32),
                    LocalGet(0),
                    call!(BASIC, "getRolloverTab", "()I"),
                    LocalGet(3),
                    I32Eq,
                    LocalGet(8),
                    I32Eqz,
                    lit!("TabbedPane.isTabRollover"),
                    static_call!(laf::MANAGER, "getBoolean", "(Ljava/lang/Object;)Z"),
                    I32Or,
                    I32And,
                    If(INT),
                    I32Const(state::MOUSE_OVER as i32),
                    Else,
                    I32Const(0),
                    End,
                    I32Or,
                    Else,
                    I32Const(state::DISABLED as i32),
                    End,
                    LocalGet(8),
                    If(INT),
                    I32Const(state::SELECTED as i32),
                ]);
                fetch!("selectedTabIsPressed", "Z");
                c.extend([
                    If(INT),
                    I32Const(state::PRESSED as i32),
                    Else,
                    I32Const(0),
                    End,
                    I32Or,
                    Else,
                    I32Const(0),
                    End,
                    I32Or,
                    LocalGet($component),
                    call!(AWT, "isFocusOwner", "()Z"),
                    LocalGet(0),
                    call!(BASIC, "getFocusIndex", "()I"),
                    LocalGet(3),
                    I32Eq,
                    I32And,
                    If(INT),
                    I32Const(state::FOCUSED as i32),
                    Else,
                    I32Const(0),
                    End,
                    I32Or,
                ]);
            } else {
                c.extend([
                    LocalGet($component),
                    call!(AWT, "isEnabled", "()Z"),
                    If(INT),
                    I32Const((state::ENABLED | state::FOCUSED) as i32),
                    I32Const(state::ENABLED as i32),
                    LocalGet($component),
                    call!(AWT, "isFocusOwner", "()Z"),
                    Select,
                    Else,
                    I32Const(state::DISABLED as i32),
                    End,
                ]);
            }
            c.push(ctor!(s::CONTEXT, s::CTOR));
        }};
    }
    macro_rules! painter {
        ($ctx:expr,$p:expr) => {
            c.extend([
                LocalGet($ctx),
                call!(s::CONTEXT, "getStyle", s::GET_STYLE),
                LocalGet($ctx),
                call!(s::STYLE, "getPainter", s::GET_PAINTER),
                LocalTee($p),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet($p),
                LocalGet($ctx),
            ])
        };
    }
    match k {
        "getContext" => {
            locals.extend([PAYLOAD; 2]);
            context!("TABBED_PANE", 1, 2, 3, false);
            c.push(LocalGet(3));
        }
        "paint" | "update" if m.descriptor == spec::DRAW => {
            locals.extend([PAYLOAD; 2]);
            c.extend([
                LocalGet(0),
                LocalGet(2),
                call!(n, "getContext", t::GET_CONTEXT),
                LocalSet(3),
            ]);
            if k == "update" {
                painter!(3, 4);
                c.extend([
                    LocalGet(1),
                    I32Const(0),
                    I32Const(0),
                    LocalGet(2),
                    call!(AWT, "getWidth", "()I"),
                    LocalGet(2),
                    call!(AWT, "getHeight", "()I"),
                    call!(s::PAINTER, "paintTabbedPaneBackground", t::PAINT_BOUNDARY),
                    End,
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(3),
                LocalGet(1),
                call!(n, "paint", t::PAINT_CONTEXT),
            ]);
        }
        "paintBorder" => {
            locals.push(PAYLOAD);
            painter!(1, 7);
            c.extend((2..=6).map(LocalGet));
            c.extend([
                call!(s::PAINTER, "paintTabbedPaneBorder", t::PAINT_BOUNDARY),
                End,
            ]);
        }
        "installListeners" | "uninstallListeners" => {
            c.extend([LocalGet(0), base!(k, "()V")]);
            pane!();
            c.extend([
                LocalGet(0),
                call!(
                    AWT,
                    if k == "installListeners" {
                        "addPropertyChangeListener"
                    } else {
                        "removePropertyChangeListener"
                    },
                    "(Ljava/beans/PropertyChangeListener;)V"
                ),
            ]);
        }
        "propertyChange" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                call!(
                    "java/beans/PropertyChangeEvent",
                    "getPropertyName",
                    "()Ljava/lang/String;"
                ),
                LocalSet(2),
            ]);
            for prop in [
                "name",
                "ancestor",
                "Nimbus.Overrides",
                "Nimbus.Overrides.InheritDefaults",
                "JComponent.sizeVariant",
            ] {
                c.extend([
                    lit!(prop),
                    LocalGet(2),
                    call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                    LocalGet(0),
                    call!(n, "installDefaults", "()V"),
                ]);
                pane!();
                c.extend([call!(COMPONENT, "revalidate", "()V"), Return, End]);
            }
        }
        "installDefaults" => {
            locals.extend([PAYLOAD; 4]);
            c.extend([LocalGet(0), base!(k, "()V")]);
            pane!();
            c.push(LocalSet(1));
            context!("TABBED_PANE", 1, 2, 3, false);
            let basic = l.classes.load(BASIC)?;
            for key in [
                "textIconGap",
                "tabRunOverlay",
                "tabOverlap",
                "nudgeSelectedLabel",
            ] {
                let flag = key == "nudgeSelectedLabel";
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(3),
                    call!(s::CONTEXT, "getStyle", s::GET_STYLE),
                    LocalGet(3),
                    lit!(&format!("TabbedPane.{key}")),
                    I32Const(flag as i32),
                ]);
                if flag {
                    c.extend([
                        call!(
                            s::STYLE,
                            "getBoolean",
                            "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;Z)Z"
                        ),
                        set!(key, "Z"),
                    ]);
                } else {
                    c.extend([
                        call!(
                            s::STYLE,
                            "getInt",
                            "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;I)I"
                        ),
                        store(basic, slot(l, class, m, BASIC, key, "I")?),
                    ]);
                }
            }
            let ins = l.allocate(class, INS)?;
            c.extend([
                LocalGet(3),
                call!(s::CONTEXT, "getStyle", s::GET_STYLE),
                LocalGet(3),
                lit!("TabbedPane.selectedTabPadInsets"),
                call!(s::STYLE, "get", s::READ),
                LocalTee(4),
                RefIsNull,
                If(EMPTY),
                l.new_object(ins),
                LocalTee(4),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                ctor!(INS, "(IIII)V"),
                End,
                LocalGet(0),
                cast(basic),
                LocalGet(4),
                store(
                    basic,
                    slot(l, class, m, BASIC, "selectedTabPadInsets", spec::INSETS)?,
                ),
            ]);
            for (key, region) in [
                ("tabInsets", "TABBED_PANE_TAB"),
                ("tabAreaInsets", "TABBED_PANE_TAB_AREA"),
                ("contentBorderInsets", "TABBED_PANE_CONTENT"),
            ] {
                context!(region, 1, 2, 3, false);
                c.extend([
                    LocalGet(0),
                    cast(basic),
                    LocalGet(3),
                    call!(s::CONTEXT, "getStyle", s::GET_STYLE),
                    LocalGet(3),
                    RefNull(NULL_REF),
                    call!(
                        s::STYLE,
                        "getInsets",
                        "(Ljavax/swing/plaf/synth/SynthContext;Ljava/awt/Insets;)Ljava/awt/Insets;"
                    ),
                    store(basic, slot(l, class, m, BASIC, key, spec::INSETS)?),
                ]);
            }
        }
        "getFontMetrics" => {
            locals.extend([PAYLOAD; 3]);
            pane!();
            c.push(LocalSet(1));
            context!("TABBED_PANE_TAB", 1, 2, 3, false);
            c.extend([
                LocalGet(1),
                LocalGet(3),
                call!(s::CONTEXT, "getStyle", s::GET_STYLE),
                LocalGet(3),
                call!(s::STYLE, "getFont", s::GET_FONT),
                call!(
                    AWT,
                    "getFontMetrics",
                    "(Ljava/awt/Font;)Ljava/awt/FontMetrics;"
                ),
            ]);
        }
        "setRolloverTab" => {
            c.extend([
                LocalGet(0),
                call!(BASIC, "getRolloverTab", "()I"),
                LocalGet(1),
                I32Ne,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                base!(k, "(I)V"),
            ]);
            pane!();
            c.extend([call!(AWT, "repaint", "()V"), End]);
        }
        "getTabLabelShiftX" | "getTabLabelShiftY" => {
            get!("nudgeSelectedLabel", "Z");
            c.extend([
                If(INT),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                base!(k, spec::SHIFT),
                Else,
                I32Const(0),
                End,
            ]);
        }
        "paint" => {
            c.extend([LocalGet(0), LocalGet(2)]);
            pane!();
            c.push(base!("paint", spec::DRAW));
        }
        "paintTabBackground" | "paintTabBorder" => {
            locals.extend([PAYLOAD; 4]);
            pane!();
            c.push(LocalSet(9));
            context!("TABBED_PANE_TAB", 9, 10, 11, true);
            painter!(11, 12);
            c.extend([
                LocalGet(1),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                LocalGet(7),
                LocalGet(3),
                LocalGet(2),
                call!(
                    s::PAINTER,
                    if k == "paintTabBackground" {
                        "paintTabbedPaneTabBackground"
                    } else {
                        "paintTabbedPaneTabBorder"
                    },
                    s::TAB
                ),
                End,
            ]);
        }
        "paintTabArea" | "paintContentBorder" => {
            let area = k == "paintTabArea";
            locals.extend([
                ValType::I32,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
                ValType::I32,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
                PAYLOAD,
            ]);
            pane!();
            c.extend([
                LocalTee(10),
                call!(CONT, "getInsets", "()Ljava/awt/Insets;"),
                LocalSet(8),
            ]);
            context!(
                if area {
                    "TABBED_PANE_TAB_AREA"
                } else {
                    "TABBED_PANE_CONTENT"
                },
                10,
                11,
                12,
                false
            );
            for (a, b, get, pos, len, side, axis) in [
                ("left", "right", "getWidth", 4, 6, 2, "Width"),
                ("top", "bottom", "getHeight", 5, 7, 1, "Height"),
            ] {
                read!(INS, 8, a);
                c.extend([
                    LocalSet(pos),
                    LocalGet(10),
                    call!(AWT, get, "()I"),
                    LocalGet(pos),
                    I32Sub,
                ]);
                read!(INS, 8, b);
                c.extend([
                    I32Sub,
                    LocalSet(len),
                    LocalGet(2),
                    I32Const(1),
                    I32And,
                    I32Const(side % 2),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(2),
                ]);
                fetch!("runCount", "I");
                fetch!(&format!("maxTab{axis}"), "I");
                c.extend([
                    call!(BASIC, &format!("calculateTabArea{axis}"), "(III)I"),
                    LocalSet(9),
                    LocalGet(len),
                    LocalGet(9),
                    I32Sub,
                    LocalSet(len),
                    LocalGet(2),
                    I32Const(side),
                    if area { I32Ne } else { I32Eq },
                    If(EMPTY),
                    LocalGet(pos),
                    LocalGet(if area { len } else { 9 }),
                    I32Add,
                    LocalSet(pos),
                    End,
                ]);
                if area {
                    c.extend([LocalGet(9), LocalSet(len)]);
                }
                c.push(End);
            }
            for part in ["Background", "Border"] {
                painter!(12, 13);
                c.extend([
                    LocalGet(1),
                    LocalGet(4),
                    LocalGet(5),
                    LocalGet(6),
                    LocalGet(7),
                ]);
                if area {
                    c.extend([
                        LocalGet(2),
                        call!(
                            s::PAINTER,
                            &format!("paintTabbedPaneTabArea{part}"),
                            s::ORIENT
                        ),
                    ]);
                } else {
                    c.push(call!(
                        s::PAINTER,
                        &format!("paintTabbedPaneContent{part}"),
                        t::PAINT_BOUNDARY
                    ));
                }
                c.push(End);
            }
            if area {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    base!(k, spec::AREA),
                ]);
            }
        }
        _ => {
            let args = l.signature(&m.descriptor)?.params.len() as u32;
            c.extend((0..=args).map(LocalGet));
            c.push(base!(k, &m.descriptor));
            if k == "calculateTabWidth" {
                c.extend([I32Const(3), I32Sub]);
            }
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
