use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let _n = hv::FACTORY;
    ops!(l, class, m, _n, c);
    // 2 attrs, 3 explicit name, 4 tag, 5 result, 6 frameset axis
    let locals = vec![PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD, I];
    macro_rules! make {
        ($name:expr) => {{
            let view = $name;
            let ty = l.allocate(class, view)?;
            let axis = hv::axis(view);
            let ctor = l
                .construct(
                    class,
                    &method(
                        view,
                        "<init>",
                        if axis { tv::AXIS_INIT } else { tv::INIT_VIEW },
                    ),
                    ty,
                    ty,
                )?
                .context("HTMLFactory.create")?;
            c.extend([l.new_object(ty), LocalTee(5), LocalGet(1)]);
            if axis {
                c.push(if view == hv::FRAMESET {
                    LocalGet(6)
                } else {
                    I32Const(1)
                });
            }
            c.extend([Call(ctor), LocalGet(5), Return]);
        }};
    }
    macro_rules! tag {
        ($field:expr) => {{
            c.push(LocalGet(4));
            key!(h::TAG, $field, h::TAG_TYPE);
            c.push(RefEq);
        }};
    }
    c.extend([
        LocalGet(1),
        call!(ELEMENT, "getAttributes", tv::ATTR),
        LocalTee(2),
        lit!("$ename"),
        call!(a::ATTR, "getAttribute", a::GET),
        LocalTee(3),
        RefIsNull,
        If(E),
        LocalGet(2),
    ]);
    key!(a::STYLE, "NameAttribute", a::VALUE);
    let tag_class = l.classes.load(h::TAG)?;
    c.extend([
        call!(a::ATTR, "getAttribute", a::GET),
        LocalTee(4),
        RefTestNonNull(HeapType::Concrete(tag_class)),
        If(E),
    ]);
    for &(keys, view) in hv::MAP {
        for (i, field) in keys.split_ascii_whitespace().enumerate() {
            tag!(field);
            if i != 0 {
                c.push(I32Or);
            }
        }
        c.push(If(E));
        make!(view);
        c.push(End);
    }
    tag!("IMPLIED");
    c.extend([If(E), lit!("pre"), LocalGet(2)]);
    key!(css::KEY, "WHITE_SPACE", css::KEY_TYPE);
    c.extend([
        call!(a::ATTR, "getAttribute", a::GET),
        call!(STR, "equals", a::BOOL),
        If(E),
    ]);
    make!(hv::LINE);
    c.push(End);
    make!(hv::PARA);
    c.push(End);
    tag!("FRAMESET");
    c.extend([If(E), LocalGet(2)]);
    key!(h::ATTRIBUTE, "ROWS", h::ATTRIBUTE_TYPE);
    c.extend([
        call!(a::ATTR, "isDefined", a::BOOL),
        LocalTee(6),
        I32Eqz,
        If(E),
        LocalGet(2),
    ]);
    key!(h::ATTRIBUTE, "COLS", h::ATTRIBUTE_TYPE);
    c.extend([call!(a::ATTR, "isDefined", a::BOOL), I32Eqz, If(E)]);
    throw(Builtin::RuntimeException, l, &mut c);
    c.extend([End, End]);
    make!(hv::FRAMESET);
    c.push(End);
    let unknown = l.classes.load(h::UNKNOWN)?;
    c.extend([
        LocalGet(4),
        RefTestNonNull(HeapType::Concrete(unknown)),
        If(E),
    ]);
    make!(hv::HIDDEN);
    c.extend([
        End,
        End,
        LocalGet(1),
        call!(ELEMENT, "getName", "()Ljava/lang/String;"),
        LocalSet(3),
        End,
    ]);
    for (name, view) in [
        ("paragraph", hv::PARA),
        ("section", tv::BOX_VIEW),
        ("component", tv::COMPONENT),
        ("icon", tv::ICON),
    ] {
        c.extend([
            lit!(name),
            LocalGet(3),
            call!(STR, "equals", a::BOOL),
            If(E),
        ]);
        make!(view);
        c.push(End);
    }
    make!(tv::LABEL);
    c.push(End);
    Ok(Body::new(locals, c))
}
