//! Synth regions and calls to the installed painter for split panes.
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
        ($key:expr,$component:expr,$region:expr,$ctx:expr,$drag:expr) => {{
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
            if $drag {
                c.extend([I32Const(state::PRESSED as i32), I32Or]);
            }
            c.push(ctor!(s::CONTEXT, s::CTOR, ty));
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
            context!("SPLIT_PANE", 1, 2, 3, false);
            c.push(LocalGet(3));
        }
        "installDefaults" | "uninstallDefaults" | "createDefaultNonContinuousLayoutDivider" => {
            c.extend([LocalGet(0), base!(BASIC, k, &m.descriptor)])
        }
        "installListeners" | "uninstallListeners" => {
            c.extend([
                LocalGet(0),
                base!(BASIC, k, "()V"),
                LocalGet(0),
                call!(BASIC, "getSplitPane", GET_PANE),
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
            c.extend([
                LocalGet(0),
                call!(BASIC, "getSplitPane", GET_PANE),
                call!(AWT, "repaint", "()V"),
            ]);
        }
        "paint" if m.descriptor == t::PAINT_CONTEXT => c.extend([
            LocalGet(0),
            LocalGet(2),
            LocalGet(0),
            call!(BASIC, "getSplitPane", GET_PANE),
            base!(BASIC, "paint", sp::PAINT),
        ]),
        "paint" | "update" => {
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
                    call!(s::PAINTER, "paintSplitPaneBackground", t::PAINT_BOUNDARY),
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
                call!(s::PAINTER, "paintSplitPaneBorder", t::PAINT_BOUNDARY),
                End,
            ]);
        }
        "finishedPaintingChildren" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, I, I]);
            c.extend([
                LocalGet(0),
                call!(BASIC, "getLastDragLocation", "()I"),
                LocalTee(6),
                I32Const(-1),
                I32Eq,
                LocalGet(0),
                call!(BASIC, "isContinuousLayout", "()Z"),
                I32Or,
                LocalGet(0),
                call!(BASIC, "getSplitPane", GET_PANE),
                LocalGet(1),
                RefEq,
                I32Eqz,
                I32Or,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                call!(PANE, "getOrientation", "()I"),
                LocalSet(7),
            ]);
            context!("SPLIT_PANE_DIVIDER", 1, 3, 4, true);
            painter!(4, 5);
            c.extend([
                LocalGet(2),
                LocalGet(6),
                I32Const(0),
                LocalGet(7),
                Select,
                I32Const(0),
                LocalGet(6),
                LocalGet(7),
                Select,
            ]);
            for (horizontal, key) in [(true, "getWidth"), (false, "getHeight")] {
                c.extend([
                    LocalGet(1),
                    call!(PANE, "getDividerSize", "()I"),
                    LocalGet(1),
                    call!(AWT, key, "()I"),
                    LocalGet(7),
                    I32Const(horizontal.into()),
                    I32Eq,
                    Select,
                    I32Const(1),
                    I32Sub,
                ]);
            }
            c.extend([
                LocalGet(7),
                call!(s::PAINTER, "paintSplitPaneDragDivider", s::ORIENT),
                End,
            ]);
        }
        _ => bail!("unsupported Synth split pane {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
