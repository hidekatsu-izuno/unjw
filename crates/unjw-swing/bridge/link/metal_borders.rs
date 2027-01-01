//! Bind the Metal border factories, Insets overrides and Graphics callbacks.
use super::*;
use unjw_swing::api::{
    button::BUTTON_API as MODEL,
    component::{ABSTRACT_BUTTON as BUTTON, GET_MODEL, PUSH},
    frame::FRAME,
    metal_borders as b, resources as r,
    text::TEXT_COMPONENT,
    toolbar,
};
const AWT: &str = "java/awt/Component";
const INSETS: &str = "java/awt/Insets";
const EDGE: &str = "Ljava/awt/Insets;";
const G: &str = "java/awt/Graphics";
const BAR: &str = "javax/swing/JMenuBar";
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
mod state;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if k != "<clinit>" && (n != b::FACTORY || k == "<init>") {
        nonnull(0, l, &mut c);
    }
    macro_rules! new{($t:expr,$i:expr,$d:expr $(,$v:expr)*)=>{{
 let id=l.allocate(class,$t)?;
 let init=l.construct(class,&method($t,"<init>",$d),id,id)?.context("Metal border constructor")?;
 c.extend([l.new_object(id),LocalTee($i),$($v,)* Call(init)]);
 }}}
    macro_rules! global {
        ($key:expr,$d:expr) => {
            l.field(
                class,
                m,
                &FieldRef {
                    class: n.into(),
                    name: $key.into(),
                    descriptor: $d.into(),
                },
                true,
                true,
            )?
            .index
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    match k {
        "<clinit>" => {
            let [t, a, s, z] = b::border_insets(n).context("Metal border insets")?;
            locals.push(PAYLOAD);
            new!(
                INSETS,
                0,
                "(IIII)V",
                I32Const(t),
                I32Const(a),
                I32Const(s),
                I32Const(z)
            );
            c.extend([LocalGet(0), GlobalSet(global!("borderInsets", EDGE))]);
        }
        "<init>" if n == b::HEADER => {
            locals.push(PAYLOAD);
            new!(
                INSETS,
                1,
                "(IIII)V",
                I32Const(2),
                I32Const(2),
                I32Const(2),
                I32Const(0)
            );
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, n, "editorBorderInsets", EDGE)?),
            ]);
        }
        "<init>" if n == b::ROLL_MARGIN => {
            let base = l.classes.load(r::EMPTY_BORDER)?;
            let init = l
                .construct(
                    class,
                    &method(r::EMPTY_BORDER, "<init>", "(IIII)V"),
                    base,
                    class,
                )?
                .context("Metal margin")?;
            c.extend([
                LocalGet(0),
                I32Const(3),
                I32Const(3),
                I32Const(3),
                I32Const(3),
                Call(init),
            ]);
        }
        "<init>" => {}
        "color" => {
            locals.push(PAYLOAD);
            new!(r::COLOR, 1, "(I)V", LocalGet(0));
            c.push(LocalGet(1));
        }
        _ if n == b::FACTORY => {
            locals.extend([PAYLOAD; 3]);
            let compound = if k.starts_with("getToolBar") {
                r::COMPOUND_BORDER
            } else {
                r::COMPOUND_UI
            };
            let mut cache = None;
            if k == "getDesktopIconBorder" {
                let theme = unjw_swing::plaf::metal::OCEAN_THEME;
                new!(r::COLOR, 2, "(I)V", I32Const(theme.secondary[0] as i32));
                new!(r::LINE, 0, r::LINE_ARGS[1], LocalGet(2), I32Const(1));
                new!(r::COLOR, 2, "(I)V", I32Const(theme.secondary[2] as i32));
                new!(
                    r::MATTE,
                    1,
                    r::MATTE_ARGS[0],
                    I32Const(2),
                    I32Const(2),
                    I32Const(1),
                    I32Const(2),
                    LocalGet(2)
                );
            } else if k.starts_with("getToolBar") {
                new!(b::BUTTON, 0, "()V");
                new!(b::ROLL_MARGIN, 1, "()V");
            } else {
                let &(_, key, outer) = b::FACTORIES
                    .iter()
                    .find(|(f, _, _)| *f == k)
                    .context("Metal border factory")?;
                let idx = global!(key, r::EDGE);
                cache = Some(idx);
                c.extend([
                    GlobalGet(idx),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    GlobalGet(idx),
                    Return,
                    End,
                ]);
                new!(outer, 0, "()V");
                new!(b::MARGIN, 1, "()V");
            }
            new!(compound, 2, r::BORDER_PAIR, LocalGet(0), LocalGet(1));
            if let Some(idx) = cache {
                c.extend([LocalGet(2), GlobalSet(idx)]);
            }
            c.push(LocalGet(2));
        }
        "getBorderInsets" => {
            locals.extend([PAYLOAD, I, I, I, I, I]);
            if matches!(n, b::MARGIN | b::ROLL_MARGIN | b::TOOLBAR) {
                let targets: &[&str] = match n {
                    b::MARGIN => &[BUTTON, toolbar::BAR, TEXT_COMPONENT],
                    b::ROLL_MARGIN => &[BUTTON],
                    _ => &[toolbar::BAR],
                };
                for &target in targets {
                    c.extend([
                        LocalGet(1),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(target)?)),
                        If(E),
                        LocalGet(1),
                        call!(target, "getMargin", "()Ljava/awt/Insets;"),
                        LocalSet(3),
                        End,
                    ]);
                }
            }
            if n == b::ROLL_MARGIN {
                let resource = l.classes.load(r::RESOURCE)?;
                c.push(LocalGet(3));
                l.type_test(resource, &mut c);
                c.extend([
                    If(E),
                    RefNull(NULL_REF),
                    LocalSet(3),
                    End,
                    LocalGet(3),
                    RefIsNull,
                    If(E),
                ]);
                for i in 5..9 {
                    c.extend([I32Const(3), LocalSet(i)]);
                }
                c.push(End);
            } else if n != b::MARGIN {
                if n == b::TOOLBAR {
                    state::collect(l, class, n, 4, false, &mut c)?;
                }
                let id = b::KINDS
                    .iter()
                    .position(|v| *v == n)
                    .context("Metal insets kind")?;
                c.extend([
                    I32Const(id as i32),
                    LocalGet(4),
                    Call(l.import(Import::SwingMetalInsets)),
                    LocalSet(8),
                    LocalSet(7),
                    LocalSet(6),
                    LocalSet(5),
                ]);
            }
            let ty = l.classes.load(INSETS)?;
            for (i, key) in r::SIDES.into_iter().enumerate() {
                c.extend([LocalGet(2), cast(ty), LocalGet(5 + i as u32)]);
                if matches!(n, b::MARGIN | b::ROLL_MARGIN | b::TOOLBAR) {
                    c.extend([
                        LocalGet(3),
                        RefIsNull,
                        If(BlockType::Result(I)),
                        I32Const(0),
                        Else,
                    ]);
                    field(ty, read_slot(l, class, m, INSETS, key, "I")?, 3, &mut c);
                    c.extend([End, I32Add]);
                }
                c.push(store(ty, slot(l, class, m, INSETS, key, "I")?));
            }
            c.push(LocalGet(2));
        }
        "paintBorder" => {
            locals.push(I);
            if n == b::OPTION {
                locals.extend([PAYLOAD, PAYLOAD]);
            }
            state::collect(l, class, n, 7, true, &mut c)?;
            if matches!(n, b::BUTTON | b::ROLLOVER | b::TOGGLE) {
                use unjw_swing::api::{laf::METAL, metal_theme as theme};
                if n == b::ROLLOVER {
                    // RolloverButtonBorder delegates only while hovered and
                    // never during a press dragged outside the button.
                    c.extend([
                        LocalGet(7),
                        I32Const(b::HOVER),
                        I32And,
                        I32Eqz,
                        LocalGet(7),
                        I32Const(b::PRESSED | b::ARMED),
                        I32And,
                        I32Const(b::PRESSED),
                        I32Eq,
                        I32Or,
                        If(E),
                        Return,
                        End,
                    ]);
                }
                c.push(Call(l.call(
                    class,
                    &method(METAL, "getCurrentTheme", theme::CURRENT),
                    false,
                )?));
                let ocean = l.classes.load(theme::OCEAN)?;
                l.type_test(ocean, &mut c);
                c.push(If(E));
                if n == b::TOGGLE {
                    // An enabled, unarmed toggle paints at the current origin.
                    c.extend([
                        LocalGet(7),
                        I32Const(b::ENABLED | b::ARMED),
                        I32And,
                        I32Const(b::ENABLED),
                        I32Ne,
                        If(E),
                    ]);
                }
                // paintOceanBorder translates the caller's Graphics and leaves
                // that origin in place for subsequent painting on the same object.
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(4),
                    call!(G, "translate", "(II)V"),
                ]);
                if n == b::TOGGLE {
                    c.push(End);
                }
                c.extend([I32Const(0), LocalSet(3), I32Const(0), LocalSet(4), End]);
            }
            let id = b::KINDS
                .iter()
                .position(|v| *v == n)
                .context("Metal paint kind")?;
            c.extend([
                LocalGet(2),
                I32Const(id as i32),
                LocalGet(7),
                LocalGet(3),
                LocalGet(4),
                LocalGet(5),
                LocalGet(6),
                RefFunc(l.call(class, &method(b::FACTORY, "color", b::RGB), false)?),
            ]);
            for (key, d) in [
                ("setColor", "(Ljava/awt/Color;)V"),
                ("drawLine", "(IIII)V"),
                ("fillRect", "(IIII)V"),
                ("drawRect", "(IIII)V"),
            ] {
                c.push(RefFunc(l.virtual_call(class, &method(G, key, d), false)?.0));
            }
            c.push(Call(l.import(Import::SwingMetalBorder)));
        }
        _ => bail!("unknown Metal border operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

/// Called from the Metal branch of LookAndFeel.getDefaults. The destination
/// table and the two scratch references belong to the caller.
pub(super) fn defaults<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let metal = l.classes.load(unjw_swing::api::laf::METAL)?;
    let put = l
        .virtual_call(
            class,
            &method(
                "java/util/Hashtable",
                "put",
                "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
            ),
            false,
        )?
        .0;
    macro_rules! put {
        ($key:expr) => {
            c.extend([
                LocalGet(1),
                Call(l.string_literal(&$key.encode_utf16().collect::<Vec<_>>()).1),
                LocalGet(2),
                Call(put),
                Drop,
            ])
        };
    }
    let color = l.allocate(class, r::COLOR)?;
    let init = l
        .construct(class, &method(r::COLOR, "<init>", "(I)V"), color, color)?
        .context("Metal defaults")?;
    for (key, rgb) in [
        ("Button.toolBarBorderBackground", 0x999999),
        ("Button.disabledToolBarBorderBackground", 0xcccccc),
        ("ToolBar.borderColor", 0xcccccc),
        ("OptionPane.errorDialog.border.background", 0x993333),
        ("OptionPane.warningDialog.border.background", 0x996633),
        ("OptionPane.questionDialog.border.background", 0x336633),
    ] {
        c.extend([l.new_object(color), LocalTee(2), I32Const(rgb), Call(init)]);
        put!(key);
    }
    let dim = l.allocate(class, r::DIMENSION)?;
    let ctor = l
        .construct(class, &method(r::DIMENSION, "<init>", "(II)V"), dim, dim)?
        .context("toolbar separator size")?;
    c.extend([
        l.new_object(dim),
        LocalTee(2),
        I32Const(10),
        I32Const(10),
        Call(ctor),
    ]);
    put!("ToolBar.separatorSize");
    for (key, factory) in [
        ("Button.border", "getButtonBorder"),
        ("ToggleButton.border", "getToggleButtonBorder"),
        ("ToolBar.rolloverBorder", "getToolBarRolloverBorder"),
        ("ToolBar.nonrolloverBorder", "getToolBarNonrolloverBorder"),
    ] {
        c.extend([
            Call(l.call(metal, &method(b::FACTORY, factory, b::GET), false)?),
            LocalSet(2),
        ]);
        put!(key);
    }
    for (prefix, name) in [
        ("MenuBar", b::BAR),
        ("PopupMenu", b::POPUP),
        ("ToolBar", b::TOOLBAR),
        ("Menu", b::ITEM),
        ("MenuItem", b::ITEM),
        ("RadioButtonMenuItem", b::ITEM),
        ("CheckBoxMenuItem", b::ITEM),
    ] {
        let t = l.allocate(class, name)?;
        let init = l
            .construct(class, &method(name, "<init>", "()V"), t, t)?
            .context("Metal menu border")?;
        c.extend([
            Call(l.initialize(t)),
            l.new_object(t),
            LocalTee(2),
            Call(init),
        ]);
        put!(format!("{prefix}.border"));
        if name == b::ITEM {
            c.extend([
                I32Const(1),
                Call(l.call(
                    class,
                    &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    false,
                )?),
                LocalSet(2),
            ]);
            put!(format!("{prefix}.borderPainted"));
        }
    }
    Ok(())
}
