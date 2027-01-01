use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    let resource = l.classes.load("javax/swing/plaf/UIResource")?;
    macro_rules! component {
        () => {
            c.extend([
                LocalGet(1),
                call!(s::CONTEXT, "getComponent", s::GET_COMPONENT),
            ])
        };
    }
    macro_rules! constant {
        ($name:expr) => {{
            let ty = l.classes.load(s::COLOR)?;
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: s::COLOR.into(),
                        name: $name.into(),
                        descriptor: s::COLOR_REF.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(ty)), GlobalGet(idx)]);
        }};
    }
    macro_rules! subregion {
        () => {
            c.extend([
                LocalGet(1),
                call!(s::CONTEXT, "getRegion", "()Ljavax/swing/plaf/synth/Region;"),
                call!(s::REGION, "isSubregion", "()Z"),
            ])
        };
    }
    match k {
        "getGraphicsUtils" => {
            locals.push(PAYLOAD);
            make!(s::GRAPHICS, 2);
        }
        "getPainter" => c.push(RefNull(NULL_REF)),
        "isOpaque" => c.push(I32Const(1)),
        "get" => c.extend([
            LocalGet(2),
            static_call!(
                laf::MANAGER,
                "get",
                "(Ljava/lang/Object;)Ljava/lang/Object;"
            ),
        ]),
        "getInt" | "getBoolean" | "getIcon" | "getString" => {
            let id = if k == "getIcon" { 3 } else { 4 };
            locals.push(PAYLOAD);
            let ty = l.classes.load(match k {
                "getInt" => "java/lang/Number",
                "getBoolean" => "java/lang/Boolean",
                "getIcon" => "javax/swing/Icon",
                _ => STRING,
            })?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(s::STYLE, "get", s::READ),
                LocalTee(id),
            ]);
            let tested = ty;
            l.type_test(tested, &mut c);
            c.extend([If(EMPTY), LocalGet(id)]);
            match k {
                "getInt" => c.push(call!("java/lang/Number", "intValue", "()I")),
                "getBoolean" => c.push(call!("java/lang/Boolean", "booleanValue", "()Z")),
                _ => {}
            }
            c.extend([
                Return,
                End,
                if id == 3 {
                    RefNull(NULL_REF)
                } else {
                    LocalGet(3)
                },
            ]);
        }
        "getInsets" => {
            let ty = l.allocate(class, "java/awt/Insets")?;
            let ctor = l
                .construct(
                    class,
                    &method("java/awt/Insets", "<init>", "(IIII)V"),
                    ty,
                    ty,
                )?
                .context("synth style insets")?;
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(EMPTY),
                l.new_object(ty),
                LocalTee(2),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                I32Const(0),
                Call(ctor),
                Else,
            ]);
            for key in ["left", "top", "bottom", "right"] {
                c.extend([
                    LocalGet(2),
                    cast(ty),
                    I32Const(0),
                    store(ty, slot(l, class, m, "java/awt/Insets", key, "I")?),
                ]);
            }
            c.extend([End, LocalGet(2)]);
        }
        "getFontForState" | "getFont" => {
            locals.push(PAYLOAD);
            component!();
            c.extend([call!(AWT, "getFont", "()Ljava/awt/Font;"), LocalSet(2)]);
            if n == s::STYLE {
                c.extend([
                    LocalGet(1),
                    call!(s::CONTEXT, "getComponentState", "()I"),
                    I32Const(1),
                    I32Ne,
                    LocalGet(2),
                    RefIsNull,
                    LocalGet(2),
                ]);
                let tested = resource;
                l.type_test(tested, &mut c);
                c.extend([
                    I32Or,
                    I32And,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    call!(s::STYLE, "getFontForState", s::GET_FONT),
                    Return,
                    End,
                ]);
            }
            c.push(LocalGet(2));
        }
        "getColorForState" | "getColor" => {
            locals.extend([PAYLOAD, ValType::I32]);
            c.extend([LocalGet(2), call!(s::COLOR, "getID", "()I"), LocalSet(4)]);
            if n == s::STYLE {
                use unjw_swing::api::text::TEXT_COMPONENT;
                use unjw_swing::plaf::synth::SynthConstants;
                c.extend([
                    LocalGet(1),
                    call!(s::CONTEXT, "getComponentState", "()I"),
                    I32Const(SynthConstants::DISABLED as i32),
                    I32And,
                    If(EMPTY),
                ]);
                component!();
                let editor = l.classes.load(TEXT_COMPONENT)?;
                c.extend([RefTestNonNull(HeapType::Concrete(editor)), If(EMPTY)]);
                component!();
                c.extend([
                    call!(TEXT_COMPONENT, "getDisabledTextColor", "()Ljava/awt/Color;"),
                    LocalTee(3),
                    RefIsNull,
                    LocalGet(3),
                ]);
                l.type_test(resource, &mut c);
                c.extend([I32Or, LocalSet(4), RefNull(NULL_REF), LocalSet(3), Else]);
                component!();
                c.push(RefTestNonNull(HeapType::Concrete(
                    l.classes.load("javax/swing/JLabel")?,
                )));
                component!();
                c.extend([
                    RefTestNonNull(HeapType::Concrete(l.classes.load("javax/swing/JMenuItem")?)),
                    I32Or,
                    LocalGet(4),
                    I32Const(0),
                    I32Eq,
                    LocalGet(4),
                    I32Const(2),
                    I32Eq,
                    I32Or,
                    I32And,
                    LocalSet(4),
                    End,
                    LocalGet(4),
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    call!(n, "getColorForState", s::GET_COLOR),
                    Return,
                    End,
                    LocalGet(2),
                    call!(s::COLOR, "getID", "()I"),
                    LocalSet(4),
                    End,
                ]);
                subregion!();
                c.extend([I32Eqz, If(EMPTY)]);
            }
            for (id, key) in [
                (0, "getForeground"),
                (1, "getBackground"),
                (2, "getForeground"),
            ] {
                c.extend([LocalGet(4), I32Const(id), I32Eq, If(EMPTY)]);
                component!();
                c.extend([call!(AWT, key, "()Ljava/awt/Color;"), LocalSet(3), End]);
            }
            if n == s::STYLE {
                c.extend([End, LocalGet(3), RefIsNull, LocalGet(3)]);
                let tested = resource;
                l.type_test(tested, &mut c);
                c.extend([
                    I32Or,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    call!(n, "getColorForState", s::GET_COLOR),
                    LocalSet(3),
                    End,
                ]);
            }
            c.extend([
                LocalGet(3),
                RefIsNull,
                LocalGet(4),
                I32Const(4),
                I32LtU,
                I32And,
                If(EMPTY),
                LocalGet(4),
                I32Const(1),
                I32And,
                If(BlockType::Result(PAYLOAD)),
            ]);
            component!();
            c.extend([call!(AWT, "getBackground", "()Ljava/awt/Color;"), Else]);
            component!();
            c.extend([
                call!(AWT, "getForeground", "()Ljava/awt/Color;"),
                End,
                Return,
                End,
                LocalGet(3),
            ]);
        }
        "installDefaults" | "uninstallDefaults" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            subregion!();
            c.extend([If(EMPTY), Return, End]);
            component!();
            c.push(LocalSet(2));
            if k == "uninstallDefaults" {
                c.extend([
                    LocalGet(2),
                    call!(COMPONENT, "getBorder", "()Ljavax/swing/border/Border;"),
                ]);
                let tested = resource;
                l.type_test(tested, &mut c);
                c.extend([
                    If(EMPTY),
                    LocalGet(2),
                    RefNull(NULL_REF),
                    call!(COMPONENT, "setBorder", "(Ljavax/swing/border/Border;)V"),
                    End,
                ]);
            } else {
                for (prop, ty, color) in [
                    ("Font", "Ljava/awt/Font;", None),
                    ("Background", "Ljava/awt/Color;", Some("BACKGROUND")),
                    ("Foreground", "Ljava/awt/Color;", Some("FOREGROUND")),
                ] {
                    c.extend([
                        LocalGet(2),
                        call!(AWT, &format!("get{prop}"), &format!("(){ty}")),
                        LocalTee(3),
                        RefIsNull,
                        LocalGet(3),
                    ]);
                    let tested = resource;
                    l.type_test(tested, &mut c);
                    c.extend([I32Or, If(EMPTY), LocalGet(2), LocalGet(0), LocalGet(1)]);
                    if let Some(name) = color {
                        constant!(name);
                        c.push(call!(n, "getColorForState", s::GET_COLOR));
                    } else {
                        c.push(call!(n, "getFontForState", s::GET_FONT));
                    }
                    c.extend([call!(AWT, &format!("set{prop}"), &format!("({ty})V")), End]);
                }
                c.extend([
                    LocalGet(2),
                    lit!("opaque"),
                    LocalGet(0),
                    LocalGet(1),
                    call!(n, "isOpaque", "(Ljavax/swing/plaf/synth/SynthContext;)Z"),
                    static_call!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    static_call!(
                        laf::LAF,
                        "installProperty",
                        "(Ljavax/swing/JComponent;Ljava/lang/String;Ljava/lang/Object;)V"
                    ),
                ]);
            }
        }
        _ => bail!("unknown Synth style operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
