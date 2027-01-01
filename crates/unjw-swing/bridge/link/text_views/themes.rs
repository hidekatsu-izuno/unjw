//! Text style contexts and callbacks into application-provided Synth painters.
use super::*;
use tv::{delegates as ui, flow as f, themes as t};
use unjw_swing::{
    api::{laf, synth as s},
    plaf::synth::SynthConstants as state,
};
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let &(_, parent, prefix, region) = t::CLASSES
        .iter()
        .find(|&&(ty, _, _, _)| n == ty)
        .context("text theme")?;
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    match k {
        "<init>" => {
            let base = l.classes.load(parent)?;
            let ctor = l
                .construct(class, &method(parent, k, d), base, class)?
                .context("text theme parent")?;
            c.extend([LocalGet(0), Call(ctor)]);
        }
        "propertyChange" => c.extend([LocalGet(0), LocalGet(1), direct!(parent, k, d)]),
        "createUI" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, n)?;
            let ctor = l
                .construct(class, &method(n, "<init>", "()V"), ty, ty)?
                .context("text theme delegate")?;
            c.extend([l.new_object(ty), LocalTee(1), Call(ctor), LocalGet(1)]);
        }
        "create" => {
            locals.push(PAYLOAD);
            let ty = l.allocate(class, tv::plain::PASSWORD_VIEW)?;
            let ctor = l
                .construct(
                    class,
                    &method(tv::plain::PASSWORD_VIEW, "<init>", tv::INIT_VIEW),
                    ty,
                    ty,
                )?
                .context("password echo view")?;
            c.extend([
                l.new_object(ty),
                LocalTee(2),
                LocalGet(1),
                Call(ctor),
                LocalGet(2),
            ]);
        }
        "getPropertyPrefix" => c.push(lit!(prefix)),
        "getContext" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let ty = l.allocate(class, s::CONTEXT)?;
            let ctor = l
                .construct(class, &method(s::CONTEXT, "<init>", s::CTOR), ty, ty)?
                .context("text Synth context")?;
            let regions = l.classes.load(s::REGION)?;
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: s::REGION.into(),
                        name: region.into(),
                        descriptor: s::REGION_REF.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([
                Call(l.initialize(regions)),
                GlobalGet(idx),
                LocalSet(2),
                l.new_object(ty),
                LocalTee(3),
                LocalGet(1),
                LocalGet(2),
                LocalGet(1),
                LocalGet(2),
                stat!(laf::SYNTH, "getStyle", s::STYLE_FOR),
                LocalGet(1),
                call!(AWT, "isEnabled", "()Z"),
                If(BlockType::Result(I)),
                I32Const((state::ENABLED | state::FOCUSED) as i32),
                I32Const(state::ENABLED as i32),
                LocalGet(1),
                call!(AWT, "isFocusOwner", "()Z"),
                Select,
                Else,
                I32Const(state::DISABLED as i32),
                End,
                Call(ctor),
                LocalGet(3),
            ]);
        }
        "paintBackground" => {}
        "paint" => c.extend([
            LocalGet(0),
            LocalGet(2),
            LocalGet(0),
            call!(f::BASIC_UI, "getComponent", f::COMPONENT),
            call!(f::BASIC_UI, "paint", ui::DRAW),
        ]),
        "paintBorder" | "update" => {
            let update = k == "update";
            let (context, painter) = if update {
                locals.extend([PAYLOAD, PAYLOAD]);
                c.extend([
                    LocalGet(0),
                    LocalGet(2),
                    call!(n, "getContext", t::GET_CONTEXT),
                    LocalSet(3),
                ]);
                (3, 4)
            } else {
                locals.push(PAYLOAD);
                (1, 7)
            };
            c.extend([
                LocalGet(context),
                call!(s::CONTEXT, "getStyle", s::GET_STYLE),
                LocalGet(context),
                call!(s::STYLE, "getPainter", s::GET_PAINTER),
                LocalTee(painter),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(painter),
                LocalGet(context),
            ]);
            if update {
                c.extend([
                    LocalGet(1),
                    I32Const(0),
                    I32Const(0),
                    LocalGet(2),
                    call!(AWT, "getWidth", "()I"),
                    LocalGet(2),
                    call!(AWT, "getHeight", "()I"),
                    call!(
                        s::PAINTER,
                        &format!("paint{prefix}Background"),
                        t::PAINT_BOUNDARY
                    ),
                    Else,
                    LocalGet(2),
                    call!("javax/swing/JComponent", "isOpaque", "()Z"),
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    direct!(f::BASIC_UI, "paintBackground", ui::GRAPHICS),
                    End,
                    End,
                    LocalGet(0),
                    LocalGet(context),
                    LocalGet(1),
                    call!(n, "paint", t::PAINT_CONTEXT),
                ]);
            } else {
                c.extend((2..=6).map(LocalGet));
                c.extend([
                    call!(
                        s::PAINTER,
                        &format!("paint{prefix}Border"),
                        t::PAINT_BOUNDARY
                    ),
                    End,
                ]);
            }
        }
        _ => bail!("unknown text theme {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
