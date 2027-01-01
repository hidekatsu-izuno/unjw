//! Item defaults and accelerated label painting. The Basic layout code
//! supplies sibling column alignment and component orientation.
use super::*;
const INT: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;I)I";
const STRING: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;Ljava/lang/String;)Ljava/lang/String;";
const ICON: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;)Ljavax/swing/Icon;";
const GET: &str = "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;)Ljava/lang/Object;";
const GRAPHICS: &str =
    "(Ljavax/swing/plaf/synth/SynthContext;)Ljavax/swing/plaf/synth/SynthGraphicsUtils;";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let base = l.classes.load(BASE)?;
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! put {
        ($key:expr,$d:expr) => {
            c.extend([
                LocalSet(4),
                LocalGet(0),
                cast(base),
                LocalGet(4),
                store(base, slot(l, class, m, BASE, $key, $d)?),
            ])
        };
    }
    macro_rules! get {
        ($key:expr,$d:expr) => {
            field(base, read_slot(l, class, m, BASE, $key, $d)?, 0, &mut c)
        };
    }
    macro_rules! style {
        ($i:expr) => {
            c.extend([
                LocalGet($i),
                call!(sy::CONTEXT, "getStyle", sy::GET_STYLE),
                LocalGet($i),
            ])
        };
    }
    macro_rules! lookup {
        ($ctx:expr,$key:expr) => {{
            style!($ctx);
            c.extend([
                LocalGet(0),
                call!(BASE, "getPropertyPrefix", b::PREFIX),
                lit(l, concat!(".", $key)),
                call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;"),
            ]);
        }};
    }
    macro_rules! constant {
        ($ty:expr,$name:expr,$d:expr) => {{
            let id = l.classes.load($ty)?;
            let index = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $ty.into(),
                        name: $name.into(),
                        descriptor: $d.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(id)), GlobalGet(index)]);
        }};
    }
    macro_rules! region {
        () => {
            constant!(sy::REGION, "MENU_ITEM_ACCELERATOR", sy::REGION_REF)
        };
    }
    macro_rules! foreground {
        ($ctx:expr) => {{
            style!($ctx);
            constant!(sy::COLOR, "TEXT_FOREGROUND", sy::COLOR_REF);
            c.push(call!(sy::STYLE, "getColor", sy::GET_COLOR));
        }};
    }
    match k {
        "acceleratorContext" => {
            locals.push(PAYLOAD);
            let id = l.allocate(class, sy::CONTEXT)?;
            let init = l
                .construct(class, &method(sy::CONTEXT, "<init>", sy::CTOR), id, id)?
                .context("menu accelerator context")?;
            c.extend([l.new_object(id), LocalTee(3), LocalGet(1)]);
            region!();
            field(
                class,
                read_slot(l, class, m, n, "accStyle", sy::STYLE_REF)?,
                0,
                &mut c,
            );
            c.extend([LocalGet(2), Call(init), LocalGet(3)]);
        }
        "installItemStyle" => {
            locals.extend([PAYLOAD; 4]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(1),
                call!(n, "getContext", p::CONTEXT),
                LocalSet(2),
            ]);
            if n == sm::MENU {
                c.extend([LocalGet(0), cast(base)]);
                lookup!(2, "textIconGap");
                c.extend([
                    I32Const(4),
                    call!(sy::STYLE, "getInt", INT),
                    store(base, slot(l, class, m, BASE, "defaultTextIconGap", "I")?),
                    LocalGet(1),
                ]);
                lookup!(2, "delay");
                c.extend([
                    I32Const(200),
                    call!(sy::STYLE, "getInt", INT),
                    call!(menu_api::SUBMENU, "setDelay", "(I)V"),
                ]);
            } else {
                lookup!(2, "textIconGap");
                c.extend([
                    call!(sy::STYLE, "get", GET),
                    LocalTee(4),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(1),
                    lit(l, "iconTextGap"),
                    LocalGet(4),
                    Call(l.call(class, &method(LAF, "installProperty", INSTALL), false)?),
                    End,
                    LocalGet(0),
                    cast(base),
                    LocalGet(1),
                    call!(B, "getIconTextGap", "()I"),
                    store(base, slot(l, class, m, BASE, "defaultTextIconGap", "I")?),
                ]);
            }
            c.extend([
                LocalGet(1),
                call!(B, "getMargin", "()Ljava/awt/Insets;"),
                LocalTee(4),
                RefIsNull,
                LocalGet(4),
            ]);
            let res = l.classes.load(RESOURCE)?;
            l.type_test(res, &mut c);
            c.extend([I32Or, If(E)]);
            lookup!(2, "margin");
            let insets = "javax/swing/plaf/InsetsUIResource";
            let id = l.allocate(class, insets)?;
            let init = l
                .construct(class, &method(insets, "<init>", "(IIII)V"), id, id)?
                .context("menu margin")?;
            c.extend([
                call!(sy::STYLE, "get", GET),
                LocalTee(4),
                RefIsNull,
                If(E),
                l.new_object(id),
                LocalTee(4),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                Call(init),
                End,
                LocalGet(1),
                LocalGet(4),
                call!(B, "setMargin", "(Ljava/awt/Insets;)V"),
                End,
            ]);
            lookup!(2, "acceleratorDelimiter");
            c.extend([lit(l, "+"), call!(sy::STYLE, "getString", STRING)]);
            put!("acceleratorDelimiter", ui::STR);
            if n == sm::MENU {
                c.extend([
                    LocalGet(1),
                    call!(menu_api::SUBMENU, "isTopLevelMenu", "()Z"),
                    If(E),
                    RefNull(NULL_REF),
                ]);
                put!("checkIcon", ICON_TYPE);
                c.push(RefNull(NULL_REF));
                put!("arrowIcon", ICON_TYPE);
                c.push(Else);
            }
            lookup!(2, "arrowIcon");
            c.push(call!(sy::STYLE, "getIcon", ICON));
            put!("arrowIcon", ICON_TYPE);
            lookup!(2, "checkIcon");
            c.push(call!(sy::STYLE, "getIcon", ICON));
            put!("checkIcon", ICON_TYPE);
            if n == sm::MENU {
                c.push(End);
            }
            c.push(LocalGet(1));
            region!();
            c.extend([
                Call(l.call(class, &method(laf::SYNTH, "getStyle", sy::STYLE_FOR), false)?),
                LocalSet(3),
            ]);
            field(
                class,
                read_slot(l, class, m, n, "accStyle", sy::STYLE_REF)?,
                0,
                &mut c,
            );
            c.extend([
                LocalTee(5),
                LocalGet(3),
                RefEq,
                I32Eqz,
                If(E),
                LocalGet(5),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(5),
                LocalGet(0),
                LocalGet(1),
                I32Const(1),
                call!(n, "acceleratorContext", p::CONTEXT),
                call!(sy::STYLE, "uninstallDefaults", STYLE_DEFAULTS),
                End,
                LocalGet(0),
                cast(class),
                LocalGet(3),
                store(class, slot(l, class, m, n, "accStyle", sy::STYLE_REF)?),
                LocalGet(3),
                LocalGet(0),
                LocalGet(1),
                I32Const(1),
                call!(n, "acceleratorContext", p::CONTEXT),
                LocalTee(5),
                call!(sy::STYLE, "installDefaults", STYLE_DEFAULTS),
            ]);
            style!(5);
            c.push(call!(sy::STYLE, "getFont", sy::GET_FONT));
            put!("acceleratorFont", ui::FONT);
            c.push(End);
        }
        "getPreferredMenuItemSize" => {
            c.extend((0..=4).map(LocalGet));
            c.push(Call(
                l.special_call(class, &method(BASE, k, ui::MEASURE), false)?
                    .0,
            ));
        }
        "paint" => {
            locals.extend([PAYLOAD; 3]);
            c.extend([
                LocalGet(1),
                call!(sy::CONTEXT, "getComponent", sy::GET_COMPONENT),
                LocalSet(3),
                LocalGet(0),
                LocalGet(3),
                LocalGet(1),
                call!(sy::CONTEXT, "getComponentState", "()I"),
                call!(n, "acceleratorContext", p::CONTEXT),
                LocalSet(5),
            ]);
            style!(5);
            c.push(call!(sy::STYLE, "getFont", sy::GET_FONT));
            put!("acceleratorFont", ui::FONT);
            foreground!(5);
            put!("acceleratorForeground", ui::COLOR);
            foreground!(5);
            put!("acceleratorSelectionForeground", ui::COLOR);
            c.extend([LocalGet(0), LocalGet(2), LocalGet(3)]);
            lookup!(1, "checkIcon");
            c.push(call!(sy::STYLE, "getIcon", ICON));
            lookup!(1, "arrowIcon");
            c.push(call!(sy::STYLE, "getIcon", ICON));
            c.push(RefNull(NULL_REF));
            foreground!(1);
            get!("defaultTextIconGap", "I");
            c.push(call!(BASE, "paintMenuItem", ui::DRAW));
        }
        "paintText" => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(2),
                call!(n, "getContext", t::GET_CONTEXT),
                LocalSet(5),
                LocalGet(1),
            ]);
            foreground!(5);
            c.push(call!(G, "setColor", "(Ljava/awt/Color;)V"));
            c.push(LocalGet(1));
            style!(5);
            c.extend([
                call!(sy::STYLE, "getFont", sy::GET_FONT),
                call!(G, "setFont", "(Ljava/awt/Font;)V"),
            ]);
            style!(5);
            c.extend([
                call!(sy::STYLE, "getGraphicsUtils", GRAPHICS),
                LocalGet(5),
                LocalGet(1),
                LocalGet(4),
                LocalGet(3),
                LocalGet(2),
                call!(B, "getDisplayedMnemonicIndex", "()I"),
                call!(sy::GRAPHICS, "paintText", sy::graphics::BOUNDS),
            ]);
        }
        // update() has already painted the Synth background.
        "paintBackground" => {}
        _ => bail!("Unexpected Synth menu item method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
