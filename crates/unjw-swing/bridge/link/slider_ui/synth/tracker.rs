use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let k = m.name.as_str();
    const TYPE: &str = "Ljavax/swing/plaf/synth/SynthSliderUI;";
    let tr = l.classes.load(u::TRACK)?;
    if k == "<init>" {
        let ctor = l
            .construct(class, &method(u::TRACK, k, u::INIT), tr, class)?
            .context("Synth slider track")?;
        c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(ctor),
            LocalGet(0),
            cast(class),
            LocalGet(1),
            store(
                class,
                slot(l, class, m, spec::TRACK_LISTENER, "synthOwner", TYPE)?,
            ),
            End,
        ]);
        return Ok(Body::new(vec![], c));
    }
    if k != "mouseExited" {
        c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(class, &method(u::TRACK, k, b::MOUSE), false)?
                    .0,
            ),
        ]);
    }
    field(
        class,
        read_slot(l, class, m, spec::TRACK_LISTENER, "synthOwner", TYPE)?,
        0,
        &mut c,
    );
    let op = match k {
        "mousePressed" => 1,
        "mouseReleased" => 2,
        "mouseExited" => -1,
        _ => 0,
    };
    c.extend([
        LocalGet(1),
        I32Const(op),
        Call(
            l.virtual_call(
                class,
                &method(SYN, "updateThumb", "(Ljava/awt/event/MouseEvent;I)V"),
                false,
            )?
            .0,
        ),
        End,
    ]);
    Ok(Body::new(vec![], c))
}
