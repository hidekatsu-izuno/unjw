use super::*;
pub(super) use unjw_swing::api::component::SEPARATOR as SEP;
use unjw_swing::api::toolbar;
pub(super) fn size_default<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    let ty = l.allocate(class, r::DIMENSION)?;
    let ctor = l
        .construct(class, &method(r::DIMENSION, "<init>", "(II)V"), ty, ty)?
        .context("Synth toolbar separator size")?;
    let resource = l.classes.load(r::RESOURCE)?;
    c.extend([
        LocalGet(1),
        RefTestNonNull(HeapType::Concrete(l.classes.load(toolbar::SEP)?)),
        If(E),
        LocalGet(1),
        call!(toolbar::SEP, "getSeparatorSize", toolbar::SIZE),
        LocalTee(3),
    ]);
    l.type_test(resource, c);
    c.extend([
        LocalGet(3),
        RefIsNull,
        I32Or,
        If(E),
        LocalGet(2),
        LocalGet(0),
        LocalGet(1),
        I32Const(state::ENABLED as i32),
        Call(
            l.special_call(class, &method(p::SEP, "getContext", p::CONTEXT), false)?
                .0,
        ),
        Call(
            l.string_literal(&"ToolBar.separatorSize".encode_utf16().collect::<Vec<_>>())
                .1,
        ),
        call!(s::STYLE, "get", s::READ),
        LocalTee(3),
        RefIsNull,
        If(E),
        l.new_object(ty),
        LocalTee(3),
        I32Const(10),
        I32Const(10),
        Call(ctor),
        End,
        LocalGet(1),
        LocalGet(3),
        call!(toolbar::SEP, "setSeparatorSize", toolbar::SET_SIZE),
        End,
        End,
    ]);
    Ok(())
}
pub(super) fn size<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let mut locals = vec![PAYLOAD];
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    if m.name == "getMinimumSize" {
        c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(p::SEP, "getPreferredSize", ui::SIZE),
            End,
        ]);
        return Ok(Body::new(vec![], c));
    }
    let ty = l.allocate(class, "java/awt/Dimension")?;
    let init = l
        .construct(
            class,
            &method("java/awt/Dimension", "<init>", "(II)V"),
            ty,
            ty,
        )?
        .context("Synth separator size")?;
    if m.name == "getMaximumSize" {
        c.extend([
            l.new_object(ty),
            LocalTee(2),
            I32Const(32767),
            I32Const(32767),
        ]);
    } else {
        locals.extend([PAYLOAD, I, I]);
        c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(p::SEP, "getContext", t::GET_CONTEXT),
            LocalTee(3),
            call!(s::CONTEXT, "getStyle", s::GET_STYLE),
            LocalGet(3),
            Call(
                l.string_literal(&"Separator.thickness".encode_utf16().collect::<Vec<_>>())
                    .1,
            ),
            I32Const(2),
            call!(
                s::STYLE,
                "getInt",
                "(Ljavax/swing/plaf/synth/SynthContext;Ljava/lang/Object;I)I"
            ),
            LocalSet(4),
            LocalGet(1),
            call!(JC, "getInsets", "()Ljava/awt/Insets;"),
            LocalSet(3),
            LocalGet(1),
            call!(SEP, "getOrientation", "()I"),
            LocalSet(5),
            l.new_object(ty),
            LocalTee(2),
        ]);
        let insets = l.classes.load("java/awt/Insets")?;
        for (a, z) in [("left", "right"), ("top", "bottom")] {
            for key in [a, z] {
                field(
                    insets,
                    read_slot(l, class, m, "java/awt/Insets", key, "I")?,
                    3,
                    &mut c,
                );
            }
            c.extend([I32Add, LocalGet(4), I32Const(0), LocalGet(5)]);
            if a == "top" {
                c.push(I32Eqz);
            }
            c.extend([Select, I32Add]);
        }
    }
    c.extend([Call(init), LocalGet(2), End]);
    Ok(Body::new(locals, c))
}
