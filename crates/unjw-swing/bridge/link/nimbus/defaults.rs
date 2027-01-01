//! Materialize the Nimbus palette once, into this look-and-feel's UIDefaults.
use super::*;
const INSERT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    if n == laf::NIMBUS {
        locals.push(PAYLOAD);
        get!("uiDefaults", "Ljavax/swing/UIDefaults;");
        c.extend([
            LocalTee(1),
            RefIsNull,
            If(EMPTY),
            LocalGet(0),
            Call(
                l.special_call(
                    class,
                    &method(laf::SYNTH, "getDefaults", laf::GET_DEFAULTS),
                    false,
                )?
                .0,
            ),
            LocalSet(1),
        ]);
        put!("uiDefaults", "Ljavax/swing/UIDefaults;", LocalGet(1));
        // Synth supplies the backing table. Install Nimbus's lowered border
        // and title resources before applying the component palette.
        super::super::laf::title_defaults(l, class, &mut locals, &mut c)?;
        c.extend([
            LocalGet(1),
            lit!("TitledBorder.titlePosition"),
            I32Const(1), // TitledBorder.ABOVE_TOP
            static_call!("java/lang/Integer", "valueOf", "(I)Ljava/lang/Integer;"),
            call!(laf::DEFAULTS, "put", INSERT),
            Drop,
        ]);
        for (key, _, class_name) in laf::UI_CLASSES {
            c.extend([
                LocalGet(1),
                lit!(key),
                lit!(class_name.replace('/', ".")),
                call!(laf::DEFAULTS, "put", INSERT),
                Drop,
            ]);
        }
        c.extend([
            LocalGet(1),
            static_call!(nb::STYLE, "installPalette", nb::INSTALL),
            End,
            LocalGet(1),
        ]);
    } else {
        let arr = l.classes.load("[C")?;
        c.extend([
            I32Const(0),
            l.new_array(arr),
            RefNull(HeapType::Concrete(arr)),
            RefNull(HeapType::Concrete(arr)),
            I32Const(0),
            RefNull(HeapType::Concrete(arr)),
            I32Const(-4),
            LocalGet(0),
            RefFunc(l.call(class, &method(n, "synthValue", s::EMIT), false)?),
            Call(l.import(Import::SwingSynthValue)),
            Drop,
        ]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
pub(in super::super) fn palette_entry<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let ty = l.allocate(class, resources::COLOR)?;
    let init = l
        .construct(
            class,
            &method(resources::COLOR, "<init>", "(Ljava/awt/Color;)V"),
            ty,
            ty,
        )?
        .context("Nimbus palette resource")?;
    c.extend([
        LocalGet(0),
        I32Const(9),
        I32Eq,
        If(EMPTY),
        LocalGet(7),
        RefTestNonNull(HeapType::Concrete(l.classes.load(COLOR)?)),
        If(EMPTY),
        l.new_object(ty),
        LocalTee(8),
        LocalGet(7),
        Call(init),
        LocalGet(8),
        LocalSet(7),
        End,
        LocalGet(6),
        LocalGet(1),
        Call(l.call(
            class,
            &method(STRING, "valueOf", "([C)Ljava/lang/String;"),
            false,
        )?),
        LocalGet(7),
        Call(
            l.virtual_call(class, &method(laf::DEFAULTS, "put", INSERT), false)?
                .0,
        ),
        Return,
        End,
    ]);
    Ok(())
}
