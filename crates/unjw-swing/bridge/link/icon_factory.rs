//! Instantiate and cache the Basic and Metal icon types, then paint through AWT.
use super::*;
use unjw_swing::api::{
    component::ABSTRACT_BUTTON, icon_factory as icons, laf::METAL, metal_borders as b,
    metal_theme as theme,
};
use unjw_swing::plaf::basic::BasicIconFactory as Basic;
const G: &str = "java/awt/Graphics";
const COMP: &str = "java/awt/Component";
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let (n, k, d) = (m.class.as_str(), m.name.as_str(), m.descriptor.as_str());
    let mut c = vec![];
    let mut locals = vec![];
    macro_rules! call {
        ($n:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($n, $k, $d), false)?.0)
        };
    }
    if matches!(n, icons::BASIC | icons::METAL) && k != "<init>" {
        if n == icons::METAL && k == "getMenuItemCheckIcon" {
            return Ok(Body::new([], vec![RefNull(NULL_REF), End]));
        }
        let name = k
            .strip_prefix("get")
            .or_else(|| k.strip_prefix("create"))
            .context("icon factory method")?;
        let ty = format!("{n}${name}");
        let id = l.allocate(class, &ty)?;
        let temp = u32::from(d != icons::GET);
        locals.push(PAYLOAD);
        let cache = if d == icons::GET && !matches!(ty.as_str(), icons::TREE_FOLDER | icons::LEAF) {
            Some(
                l.field(
                    class,
                    m,
                    &FieldRef {
                        class: n.into(),
                        name: name.into(),
                        descriptor: icons::ICON_REF.into(),
                    },
                    true,
                    true,
                )?
                .index,
            )
        } else {
            None
        };
        if let Some(idx) = cache {
            c.extend([GlobalGet(idx), LocalTee(temp), RefIsNull, If(E)]);
        }
        c.extend([l.new_object(id), LocalTee(temp)]);
        if temp == 1 {
            c.push(LocalGet(0));
        }
        let init = match d {
            icons::TOGGLE => "(Z)V",
            icons::SIZE => "(I)V",
            _ => "()V",
        };
        c.push(Call(
            l.construct(class, &method(&ty, "<init>", init), id, id)?
                .context("icon constructor")?,
        ));
        if let Some(idx) = cache {
            c.extend([LocalGet(temp), GlobalSet(idx), End]);
        }
        c.extend([LocalGet(temp), End]);
        return Ok(Body::new(locals, c));
    }
    nonnull(0, l, &mut c);
    let id = icons::tag(n).unwrap_or(-1);
    match k {
        "<init>" => {
            if matches!(d, "(I)V" | "(Z)V") {
                let (key, ty) = if d == "(I)V" {
                    ("size", "I")
                } else {
                    ("isLight", "Z")
                };
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, slot(l, class, m, n, key, ty)?),
                ]);
            }
        }
        "getShift" => c.push(I32Const(match n {
            icons::TREE_FOLDER => -1,
            icons::LEAF => 2,
            _ => 0,
        })),
        "getAdditionalHeight" => c.push(I32Const(match n {
            icons::TREE_FOLDER => 2,
            icons::LEAF => 4,
            _ => 0,
        })),
        "getControlSize" => c.push(I32Const(13)),
        "getIconWidth" | "getIconHeight" => {
            if icons::sized(id) {
                field(class, read_slot(l, class, m, n, "size", "I")?, 0, &mut c);
            } else if n == icons::CHECK {
                c.extend([LocalGet(0), call!(n, "getControlSize", "()I")]);
            } else {
                let (w, h) = icons::dimensions(id);
                c.push(I32Const(if k == "getIconWidth" { w } else { h }));
                if k == "getIconHeight" && matches!(n, icons::FOLDER | icons::FILE) {
                    c.extend([LocalGet(0), call!(n, "getAdditionalHeight", "()I"), I32Add]);
                }
            }
        }
        // Basic icons use the caller's current paint. Neither interpreting
        // the color as RGB nor changing Graphics state is necessary.
        "paintIcon" if id >= icons::OFFSET => match icons::basic(id).context("Basic icon")? {
            kind @ (Basic::CheckBoxMenuItem | Basic::RadioButtonMenuItem) => {
                nonnull(1, l, &mut c);
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(ABSTRACT_BUTTON)?)),
                    I32Eqz,
                    If(E),
                ]);
                throw(Builtin::ClassCastException, l, &mut c);
                c.extend([End, LocalGet(1)]);
                if kind == Basic::CheckBoxMenuItem {
                    c.extend([
                        call!(ABSTRACT_BUTTON, "getModel", "()Ljavax/swing/ButtonModel;"),
                        Call(
                            l.virtual_call(class, &method(BUTTON_API, "isSelected", "()Z"), true)?
                                .0,
                        ),
                        If(E),
                    ]);
                    for (dx, dy) in [(7, 1), (6, 2), (5, 3), (4, 4), (3, 5), (2, 4), (1, 3)] {
                        c.extend([
                            LocalGet(2),
                            LocalGet(3),
                            I32Const(dx),
                            I32Add,
                            LocalGet(4),
                            I32Const(dy),
                            I32Add,
                            LocalGet(3),
                            I32Const(dx),
                            I32Add,
                            LocalGet(4),
                            I32Const(dy + 2),
                            I32Add,
                            call!(G, "drawLine", "(IIII)V"),
                        ]);
                    }
                } else {
                    c.extend([
                        call!(ABSTRACT_BUTTON, "isSelected", "()Z"),
                        If(E),
                        LocalGet(2),
                        LocalGet(3),
                        I32Const(1),
                        I32Add,
                        LocalGet(4),
                        I32Const(1),
                        I32Add,
                        LocalGet(0),
                        call!(n, "getIconWidth", "()I"),
                        LocalGet(0),
                        call!(n, "getIconHeight", "()I"),
                        call!(G, "fillOval", "(IIII)V"),
                    ]);
                }
                c.push(End);
            }
            Basic::MenuArrow => {
                const POLYGON: &str = "java/awt/Polygon";
                let poly = l.allocate(class, POLYGON)?;
                let init = l
                    .construct(class, &method(POLYGON, "<init>", "()V"), poly, poly)?
                    .context("Basic menu arrow")?;
                locals.push(PAYLOAD);
                c.extend([
                    l.new_object(poly),
                    LocalTee(5),
                    Call(init),
                    LocalGet(5),
                    LocalGet(3),
                    LocalGet(4),
                    call!(POLYGON, "addPoint", "(II)V"),
                    LocalGet(5),
                    LocalGet(3),
                    LocalGet(0),
                    call!(n, "getIconWidth", "()I"),
                    I32Add,
                    LocalGet(4),
                    LocalGet(0),
                    call!(n, "getIconHeight", "()I"),
                    I32Const(2),
                    I32DivS,
                    I32Add,
                    call!(POLYGON, "addPoint", "(II)V"),
                    LocalGet(5),
                    LocalGet(3),
                    LocalGet(4),
                    LocalGet(0),
                    call!(n, "getIconHeight", "()I"),
                    I32Add,
                    call!(POLYGON, "addPoint", "(II)V"),
                    LocalGet(2),
                    LocalGet(5),
                    call!(G, "fillPolygon", "(Ljava/awt/Polygon;)V"),
                ]);
            }
            Basic::CheckBox
            | Basic::RadioButton
            | Basic::MenuItemArrow
            | Basic::MenuItemCheck
            | Basic::EmptyFrame => {}
        },
        "paintIcon" if n == icons::TREE => c.extend([
            LocalGet(0),
            LocalGet(1),
            LocalGet(2),
            LocalGet(3),
            LocalGet(4),
            call!(n, "paintMe", d),
        ]),
        "paintIcon" | "paintMe" | "drawCheck" => {
            nonnull(2, l, &mut c);
            locals.extend([ValType::I32, PAYLOAD]);
            macro_rules! flag {
                ($bit:expr) => {
                    c.extend([If(E), LocalGet(5), I32Const($bit), I32Or, LocalSet(5), End])
                };
            }
            c.extend([
                LocalGet(2),
                call!(G, "getColor", "()Ljava/awt/Color;"),
                LocalSet(6),
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(1),
                call!(COMP, "isEnabled", "()Z"),
            ]);
            flag!(b::ENABLED);
            c.extend([
                LocalGet(1),
                call!(
                    COMP,
                    "getComponentOrientation",
                    "()Ljava/awt/ComponentOrientation;"
                ),
                call!("java/awt/ComponentOrientation", "isLeftToRight", "()Z"),
                I32Eqz,
            ]);
            flag!(b::RTL);
            if matches!(id, 10 | 11 | 20 | 21) {
                c.extend([
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(ABSTRACT_BUTTON)?)),
                    If(E),
                ]);
                for (prop, bit) in [
                    ("isSelected", b::SELECTED),
                    ("isArmed", b::ARMED),
                    ("isPressed", b::PRESSED),
                    ("isRollover", b::HOVER),
                ] {
                    c.extend([
                        LocalGet(1),
                        call!(ABSTRACT_BUTTON, "getModel", "()Ljavax/swing/ButtonModel;"),
                        Call(
                            l.virtual_call(class, &method(BUTTON_API, prop, "()Z"), true)?
                                .0,
                        ),
                    ]);
                    flag!(bit);
                }
                c.push(End);
            }
            c.push(End);
            if id < icons::OFFSET {
                c.extend([
                    Call(l.call(
                        class,
                        &method(METAL, "getCurrentTheme", theme::CURRENT),
                        false,
                    )?),
                    RefTestNonNull(HeapType::Concrete(l.classes.load(theme::OCEAN)?)),
                    I32Eqz,
                ]);
                flag!(icons::STEEL);
            }
            c.extend([
                LocalGet(2),
                I32Const(if k == "drawCheck" {
                    icons::DRAW_CHECK
                } else {
                    id
                }),
                LocalGet(5),
                LocalGet(3),
                LocalGet(4),
            ]);
            if matches!(n, icons::FILE | icons::FOLDER) {
                c.extend([LocalGet(0), call!(n, "getShift", "()I"), I32Add]);
            }
            if n == icons::TREE {
                field(class, read_slot(l, class, m, n, "isLight", "Z")?, 0, &mut c);
            } else {
                c.extend([LocalGet(0), call!(n, "getIconWidth", "()I")]);
            }
            c.extend([
                LocalGet(6),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                I32Const(0xff000000u32 as i32),
                Else,
                LocalGet(6),
                call!("java/awt/Color", "getRGB", "()I"),
                End,
                RefFunc(l.call(class, &method(b::FACTORY, "color", b::RGB), false)?),
            ]);
            for (key, desc) in [
                ("setColor", "(Ljava/awt/Color;)V"),
                ("drawLine", "(IIII)V"),
                ("fillRect", "(IIII)V"),
                ("drawRect", "(IIII)V"),
            ] {
                c.push(RefFunc(
                    l.virtual_call(class, &method(G, key, desc), false)?.0,
                ));
            }
            c.extend([
                Call(l.import(Import::SwingFactoryIcon)),
                LocalGet(2),
                LocalGet(6),
                call!(G, "setColor", "(Ljava/awt/Color;)V"),
            ]);
        }
        _ => bail!("unsupported factory icon method {n}.{k}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
