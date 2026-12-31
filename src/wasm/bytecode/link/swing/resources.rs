//! UI resources use public AWT constructors and delegate ordinary interface
//! calls back to the Java implementation supplied by the application.
use super::*;
use crate::java::classfile::swing::resources::*;
const AWT_INSETS: &str = "java/awt/Insets";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    let args = l.signature(&m.descriptor)?.params.len() as u32;
    let static_call = owner == FACTORY || key == "getInteriorRectangle" && args == 6;
    if !static_call {
        nonnull(0, l, &mut c);
    }
    if let Some(base) = parent(owner) {
        let id = l.classes.load(base)?;
        let copy_color = owner == COLOR && m.descriptor == "(Ljava/awt/Color;)V";
        let desc = if copy_color { "(IZ)V" } else { &m.descriptor };
        let init = l
            .construct(class, &method(base, "<init>", desc), id, class)?
            .context("UI resource parent")?;
        c.push(LocalGet(0));
        if copy_color {
            let rgb = l
                .virtual_call(class, &method(base, "getRGB", "()I"), false)?
                .0;
            c.extend([
                LocalGet(1),
                Call(rgb),
                LocalGet(1),
                Call(rgb),
                I32Const(24),
                I32ShrU,
                I32Const(255),
                I32Ne,
            ]);
        } else {
            c.extend((1..=args).map(LocalGet));
        }
        c.push(Call(init));
    } else if matches!(owner, ICON_UI | BORDER_UI) {
        let api = if owner == ICON_UI { ICON } else { BORDER };
        let delegate = slot(l, class, m, owner, "delegate", &format!("L{api};"))?;
        if key == "<init>" {
            c.extend([LocalGet(1), RefIsNull, If(BlockType::Empty)]);
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.extend([
                End,
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, delegate),
            ]);
        } else {
            field(class, delegate, 0, &mut c);
            c.extend((1..=args).map(LocalGet));
            c.push(Call(
                l.virtual_call(class, &method(api, key, &m.descriptor), true)?
                    .0,
            ));
        }
    } else if owner == FACTORY {
        let id = l.allocate(class, EMPTY_BORDER)?;
        let init = l
            .construct(class, &method(EMPTY_BORDER, "<init>", "(IIII)V"), id, id)?
            .context("empty border")?;
        locals.push(PAYLOAD);
        c.extend([l.new_object(id), LocalTee(args)]);
        for i in 0..4 {
            c.push(if args == 0 { I32Const(0) } else { LocalGet(i) });
        }
        c.extend([Call(init), LocalGet(args)]);
    } else {
        let insets = l.classes.load(AWT_INSETS)?;
        match key {
            "paintBorder" => {}
            "isBorderOpaque" => c.push(I32Const(0)),
            "getBaseline" => {
                c.extend([
                    LocalGet(2),
                    LocalGet(3),
                    I32Or,
                    I32Const(0),
                    I32LtS,
                    If(BlockType::Empty),
                ]);
                throw(Builtin::IllegalArgumentException, l, &mut c);
                c.extend([End, I32Const(-1)]);
            }
            "getInteriorRectangle" => {
                let (component, border) = if static_call { (0, 1) } else { (1, 0) };
                let get = l
                    .virtual_call(class, &method(BORDER, "getBorderInsets", GET_INSETS), true)?
                    .0;
                let rect = l.allocate(class, "java/awt/Rectangle")?;
                let init = l
                    .construct(
                        class,
                        &method("java/awt/Rectangle", "<init>", "(IIII)V"),
                        rect,
                        rect,
                    )?
                    .context("interior rectangle")?;
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(border),
                    RefIsNull,
                    I32Eqz,
                    If(BlockType::Empty),
                    LocalGet(border),
                    LocalGet(component),
                    Call(get),
                    LocalSet(6),
                    End,
                    l.new_object(rect),
                    LocalTee(7),
                ]);
                for (arg, sides) in [
                    (2, &["left"][..]),
                    (3, &["top"][..]),
                    (4, &["left", "right"][..]),
                    (5, &["top", "bottom"][..]),
                ] {
                    c.push(LocalGet(arg));
                    for side in sides {
                        let idx = slot(l, class, m, AWT_INSETS, side, "I")?;
                        c.extend([
                            LocalGet(6),
                            RefIsNull,
                            If(BlockType::Result(ValType::I32)),
                            I32Const(0),
                            Else,
                        ]);
                        field(insets, idx, 6, &mut c);
                        c.extend([End, if arg < 4 { I32Add } else { I32Sub }]);
                    }
                }
                c.extend([Call(init), LocalGet(7)]);
            }
            "<init>" if owner == EMPTY_BORDER => {
                if args == 1 {
                    nonnull(1, l, &mut c);
                }
                for (i, side) in SIDES.into_iter().enumerate() {
                    let dst = slot(l, class, m, owner, side, "I")?;
                    c.extend([LocalGet(0), cast(class)]);
                    if args == 1 {
                        let src = slot(l, class, m, AWT_INSETS, side, "I")?;
                        field(insets, src, 1, &mut c);
                    } else {
                        c.push(LocalGet(i as u32 + 1));
                    }
                    c.push(store(class, dst));
                }
            }
            "<init>" => {}
            "getBorderInsets" if args == 2 => {
                nonnull(2, l, &mut c);
                for side in SIDES {
                    let dst = slot(l, class, m, AWT_INSETS, side, "I")?;
                    c.extend([LocalGet(2), cast(insets)]);
                    if owner == EMPTY_BORDER {
                        let src = slot(l, class, m, owner, side, "I")?;
                        field(class, src, 0, &mut c);
                    } else {
                        c.push(I32Const(0));
                    }
                    c.push(store(insets, dst));
                }
                c.push(LocalGet(2));
            }
            "getBorderInsets" => {
                let id = l.allocate(class, AWT_INSETS)?;
                let init = l
                    .construct(class, &method(AWT_INSETS, "<init>", "(IIII)V"), id, id)?
                    .context("border insets")?;
                locals.push(PAYLOAD);
                c.extend([l.new_object(id), LocalTee(args + 1)]);
                for side in SIDES {
                    if args == 0 {
                        let src = slot(l, class, m, owner, side, "I")?;
                        field(class, src, 0, &mut c);
                    } else {
                        c.push(I32Const(0));
                    }
                }
                c.push(Call(init));
                if args == 0 {
                    c.push(LocalGet(1));
                } else {
                    let fill = l
                        .virtual_call(class, &method(ABSTRACT_BORDER, key, FILL_INSETS), false)?
                        .0;
                    c.extend([LocalGet(0), LocalGet(1), LocalGet(2), Call(fill)]);
                }
            }
            _ => bail!("unknown border operation"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
