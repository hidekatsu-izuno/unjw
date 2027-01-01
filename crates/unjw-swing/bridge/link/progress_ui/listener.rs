use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let owner_slot = read_slot(l, class, m, &m.class, "owner", p::OWNER)?;
    if m.name == "<init>" {
        c.extend([
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(class, slot(l, class, m, &m.class, "owner", p::OWNER)?),
            End,
        ]);
        return Ok(Body::new(vec![], c));
    }
    field(class, owner_slot, 0, &mut c);
    c.push(LocalSet(2));
    let ui = l.classes.load(UI)?;
    field(
        ui,
        read_slot(l, class, m, UI, "progressBar", p::BAR_REF)?,
        2,
        &mut c,
    );
    c.push(LocalSet(3));
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), $o == BOUNDED)?.0)
        };
    }
    macro_rules! dispatch {
        ($k:expr) => {
            c.extend([LocalGet(2), call!(UI, $k, "()V")])
        };
    }
    macro_rules! repaint {
        () => {
            c.extend([LocalGet(3), call!(AWT, "repaint", "()V")])
        };
    }
    match m.name.as_str() {
        "stateChanged" => {
            c.extend([
                LocalGet(3),
                call!(BAR, "getModel", READ_RANGE),
                LocalTee(4),
                call!(BOUNDED, "getMaximum", "()I"),
                LocalGet(4),
                call!(BOUNDED, "getMinimum", "()I"),
                I32Sub,
                LocalTee(5),
                I32Const(0),
                I32GtS,
                If(BlockType::Result(I)),
                LocalGet(4),
                call!(BOUNDED, "getValue", "()I"),
                I64ExtendI32S,
                I64Const(100),
                I64Mul,
                LocalGet(5),
                I64ExtendI32S,
                I64DivS,
                I32WrapI64,
                Else,
                I32Const(0),
                End,
                LocalTee(5),
            ]);
            field(
                ui,
                read_slot(l, class, m, UI, "cachedPercent", "I")?,
                2,
                &mut c,
            );
            c.extend([
                I32Ne,
                If(E),
                LocalGet(2),
                cast(ui),
                LocalGet(5),
                store(ui, slot(l, class, m, UI, "cachedPercent", "I")?),
            ]);
            repaint!();
            c.push(End);
        }
        "propertyChange" => {
            c.extend([
                lit(l, "indeterminate"),
                LocalGet(1),
                call!(
                    "java/beans/PropertyChangeEvent",
                    "getPropertyName",
                    GET_TEXT
                ),
                call!("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                If(E),
                LocalGet(3),
                call!(BAR, "isIndeterminate", "()Z"),
                If(E),
            ]);
            dispatch!("initIndeterminateValues");
            c.push(Else);
            dispatch!("cleanUpIndeterminateValues");
            c.push(End);
            repaint!();
            c.push(End);
        }
        "hierarchyChanged" => {
            c.extend([
                LocalGet(1),
                call!("java/awt/event/HierarchyEvent", "getChangeFlags", "()J"),
                I32WrapI64,
                I32Const(2),
                I32And,
                If(E),
                LocalGet(3),
                call!(BAR, "isIndeterminate", "()Z"),
                If(E),
                LocalGet(3),
                call!(AWT, "isDisplayable", "()Z"),
                If(E),
            ]);
            dispatch!("startAnimationTimer");
            c.push(Else);
            dispatch!("stopAnimationTimer");
            c.extend([End, End, End]);
        }
        "actionPerformed" => dispatch!("incrementAnimationIndex"),
        _ => bail!("unsupported progress bar event {m:?}"),
    }
    c.push(End);
    Ok(Body::new(vec![PAYLOAD, PAYLOAD, PAYLOAD, I], c))
}
