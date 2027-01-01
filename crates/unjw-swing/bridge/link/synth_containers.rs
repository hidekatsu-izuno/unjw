//! Root panes and toolbars share Synth style and keyboard refresh logic.
use super::*;
use unjw_swing::api::{
    button_ui as b,
    component::{COMPONENT as JC, ICON_TYPE},
    laf::{self, LAF, MANAGER},
    metal_toolbar as mt, panel_ui as p,
    root::ROOT,
    synth as sy, synth_containers as sc,
    text_views::themes as t,
    toolbar as tb,
};
mod layout;
mod root;
mod toolbar;
const AWT: &str = "java/awt/Component";
const CONT: &str = "java/awt/Container";
const STR: &str = "java/lang/String";
const RECT: &str = "java/awt/Rectangle";
const G: &str = "java/awt/Graphics";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const TOOL: &str = tb::SYNTH;
const BASIC: &str = sc::BASIC;
const BAR: &str = tb::BAR;
const STYLE_DEFAULTS: &str = "(Ljavax/swing/plaf/synth/SynthContext;)V";
fn lit<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> W<'static> {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    if k != "createUI" {
        nonnull(0, l, &mut c);
    }
    if matches!(n, BASIC | sc::METAL | sc::ACTION) {
        return root::bind(l, class, m, c);
    }
    if n == sc::LAYOUT {
        return layout::bind(l, class, m, c);
    }
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($o, $k, $d), false)?)
        };
    }
    macro_rules! direct {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.special_call(class, &method($o, $k, $d), false)?.0)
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
    macro_rules! bar {
        () => {
            field(
                l.classes.load(tb::BASIC)?,
                read_slot(l, class, m, tb::BASIC, "toolBar", mt::BAR)?,
                0,
                &mut c,
            )
        };
    }
    macro_rules! region {
        ($r:expr) => {{
            let t = l.classes.load(sy::REGION)?;
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: sy::REGION.into(),
                        name: $r.into(),
                        descriptor: sy::REGION_REF.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(t)), GlobalGet(idx)]);
        }};
    }
    match k {
        "createUI" | "getContext" | "updateStyle" => return super::panel_ui::bind(l, class, m),
        "propertyChange" => {
            locals.push(PAYLOAD);
            c.extend([
                stat!(MANAGER, "getLookAndFeel", laf::GET_LAF),
                LocalTee(2),
                RefTestNonNull(HeapType::Concrete(l.classes.load(laf::SYNTH)?)),
                If(E),
                LocalGet(2),
                LocalGet(1),
                call!(
                    laf::SYNTH,
                    "shouldUpdateStyleOnEvent",
                    "(Ljava/beans/PropertyChangeEvent;)Z"
                ),
                If(E),
                LocalGet(0),
                LocalGet(1),
                call!(
                    "java/beans/PropertyChangeEvent",
                    "getSource",
                    "()Ljava/lang/Object;"
                ),
                direct!(n, "refreshStyle", b::UI_ARG),
                End,
                End,
            ]);
            if n == sc::ROOT {
                c.extend([LocalGet(0), LocalGet(1), direct!(BASIC, k, d)]);
            }
        }
        "installDefaults" => {
            if n == TOOL {
                locals.extend([PAYLOAD; 2]);
                let id = l.allocate(class, RECT)?;
                let ctor = l
                    .construct(class, &method(RECT, "<init>", "()V"), id, id)?
                    .context("toolbar area")?;
                c.extend([l.new_object(id), LocalTee(2), Call(ctor)]);
                put!("contentRect", sc::RECT, LocalGet(2));
                bar!();
                c.extend([
                    LocalTee(1),
                    LocalGet(0),
                    call!(TOOL, "createLayout", sc::CREATE_LAYOUT),
                    call!(CONT, "setLayout", tb::SET_LAYOUT),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                direct!(n, "refreshStyle", b::UI_ARG),
            ]);
        }
        "contentContext" | "dragContext" => {
            locals.push(PAYLOAD);
            let (key, r, _) = sc::REGIONS[usize::from(k == "dragContext")];
            let id = l.allocate(class, sy::CONTEXT)?;
            let ctor = l
                .construct(class, &method(sy::CONTEXT, "<init>", sy::CTOR), id, id)?
                .context("toolbar region")?;
            c.extend([l.new_object(id), LocalTee(3), LocalGet(1)]);
            region!(r);
            get!(key, sy::STYLE_REF);
            c.extend([LocalGet(2), Call(ctor), LocalGet(3)]);
        }
        "refreshStyle" => {
            locals.extend([PAYLOAD; 2]);
            if n == TOOL {
                for (key, r, getter) in sc::REGIONS {
                    c.push(LocalGet(1));
                    region!(r);
                    c.extend([stat!(laf::SYNTH, "getStyle", sy::STYLE_FOR), LocalSet(2)]);
                    get!(key, sy::STYLE_REF);
                    c.extend([
                        LocalTee(3),
                        LocalGet(2),
                        RefEq,
                        I32Eqz,
                        If(E),
                        LocalGet(3),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(3),
                        LocalGet(0),
                        LocalGet(1),
                        I32Const(1),
                        call!(TOOL, getter, p::CONTEXT),
                        call!(sy::STYLE, "uninstallDefaults", STYLE_DEFAULTS),
                        End,
                    ]);
                    put!(key, sy::STYLE_REF, LocalGet(2));
                    c.extend([
                        LocalGet(2),
                        LocalGet(0),
                        LocalGet(1),
                        I32Const(1),
                        call!(TOOL, getter, p::CONTEXT),
                        call!(sy::STYLE, "installDefaults", STYLE_DEFAULTS),
                        End,
                    ]);
                }
            }
            get!("style", sy::STYLE_REF);
            c.extend([
                LocalSet(2),
                LocalGet(0),
                LocalGet(1),
                direct!(n, "updateStyle", b::UI_ARG),
            ]);
            get!("style", sy::STYLE_REF);
            c.extend([LocalGet(2), RefEq, If(E), Return, End]);
            if n == TOOL {
                get!("style", sy::STYLE_REF);
                c.extend([LocalGet(0),LocalGet(1),I32Const(1),direct!(n,"getContext",p::CONTEXT),lit(l,"ToolBar.handleIcon"),call!(sy::STYLE,"getIcon","(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;)Ljavax/swing/Icon;"),LocalSet(3)]);
                put!("handleIcon", ICON_TYPE, LocalGet(3));
            }
            c.extend([LocalGet(2), RefIsNull, I32Eqz, If(E)]);
            for key in ["uninstallKeyboardActions", "installKeyboardActions"] {
                c.push(LocalGet(0));
                if n == TOOL {
                    c.push(call!(tb::BASIC, key, "()V"));
                } else {
                    c.extend([LocalGet(1), call!(BASIC, key, sc::ROOT_ARG)]);
                }
            }
            c.push(End);
        }
        "uninstallDefaults" => {
            if n == TOOL {
                locals.push(PAYLOAD);
                bar!();
                c.push(LocalSet(1));
            }
            for (key, _, getter) in std::iter::once(("style", "", "getContext")).chain(sc::REGIONS)
            {
                if n != TOOL && key != "style" {
                    break;
                }
                get!(key, sy::STYLE_REF);
                c.extend([RefIsNull, I32Eqz, If(E)]);
                get!(key, sy::STYLE_REF);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    I32Const(1),
                    direct!(n, getter, p::CONTEXT),
                    call!(sy::STYLE, "uninstallDefaults", STYLE_DEFAULTS),
                    End,
                ]);
                put!(key, sy::STYLE_REF, RefNull(NULL_REF));
            }
            if n == TOOL {
                put!("handleIcon", ICON_TYPE, RefNull(NULL_REF));
                c.extend([
                    LocalGet(1),
                    RefNull(NULL_REF),
                    call!(CONT, "setLayout", tb::SET_LAYOUT),
                ]);
            }
        }
        _ if n == sc::ROOT => return super::panel_ui::bind(l, class, m),
        _ => return toolbar::bind(l, class, m, c),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
