//! Resolve component-specific overrides before the Nimbus palette.
use super::*;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    ops!(l, class, m, n, c);
    macro_rules! property {
        ($key:expr) => {
            c.extend([
                LocalGet(1),
                call!(s::CONTEXT, "getComponent", s::GET_COMPONENT),
                lit!($key),
                call!(COMPONENT, CLIENT, READ),
            ])
        };
    }
    macro_rules! value {
        ($key:expr) => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                lit!($key),
                call!(n, "get", s::READ),
            ])
        };
    }
    macro_rules! chars {
        () => {
            c.extend([
                call!(STRING, "toCharArray", "()[C"),
                cast(l.classes.load("[C")?),
            ])
        };
    }
    match k {
        "installDefaults" => c.extend([
            LocalGet(0),
            LocalGet(1),
            Call(
                l.special_call(class, &method(s::STYLE, k, &m.descriptor), false)?
                    .0,
            ),
        ]),
        "get" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(2),
                call!("java/lang/Object", "toString", laf::GET_TEXT),
                LocalTee(3),
                LocalGet(3),
                I32Const(46),
                call!(STRING, "indexOf", "(I)I"),
                I32Const(1),
                I32Add,
                call!(STRING, "substring", "(I)Ljava/lang/String;"),
                LocalSet(4),
                LocalGet(0),
                LocalGet(1),
                LocalGet(4),
                Call(
                    l.special_call(class, &method(n, "lookupOverride", nb::OVERRIDE), false)?
                        .0,
                ),
                LocalTee(5),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(5),
                Return,
                End,
            ]);
            property!("Nimbus.Overrides");
            c.extend([
                RefTestNonNull(HeapType::Concrete(l.classes.load(laf::DEFAULTS)?)),
                If(EMPTY),
            ]);
            property!("Nimbus.Overrides.InheritDefaults");
            c.extend([
                LocalTee(5),
                RefTestNonNull(HeapType::Concrete(l.classes.load(BOOLEAN)?)),
                If(EMPTY),
                LocalGet(5),
                call!(BOOLEAN, "booleanValue", "()Z"),
                I32Eqz,
                If(EMPTY),
                LocalGet(3),
                static_call!(laf::MANAGER, "get", READ),
                Return,
                End,
                End,
                End,
            ]);
            get!("prefix", s::STR);
            chars!();
            c.push(RefNull(HeapType::Concrete(l.classes.load("[C")?)));
            property!("Nimbus.State");
            c.extend([
                LocalTee(5),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                LocalGet(5),
            ]);
            chars!();
            c.extend([
                End,
                RefCastNullable(HeapType::Concrete(l.classes.load("[C")?)),
                LocalGet(1),
                call!(s::CONTEXT, "getComponentState", "()I"),
                LocalGet(4),
            ]);
            chars!();
            c.extend([
                I32Const(-3),
                RefNull(NULL_REF),
                RefFunc(l.call(class, &method(n, "synthValue", s::EMIT), false)?),
                Call(l.import(Import::SwingSynthValue)),
                LocalTee(5),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(5),
                Return,
                End,
                LocalGet(3),
                static_call!(laf::MANAGER, "get", READ),
            ]);
        }
        "isOpaque" => {
            locals.push(PAYLOAD);
            c.extend([
                lit!("Table.cellRenderer"),
                LocalGet(1),
                call!(s::CONTEXT, "getComponent", s::GET_COMPONENT),
                call!("java/awt/Component", "getName", laf::GET_TEXT),
                call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                If(EMPTY),
                I32Const(1),
                Return,
                End,
            ]);
            value!("opaque");
            c.extend([
                LocalTee(2),
                RefIsNull,
                If(BlockType::Result(I)),
                I32Const(0),
                Else,
                LocalGet(2),
                call!(BOOLEAN, "booleanValue", "()Z"),
                End,
            ]);
        }
        "getInsets" => {
            locals.extend([PAYLOAD, PAYLOAD, ValType::F64]);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                Call(
                    l.special_call(class, &method(s::STYLE, k, &m.descriptor), false)?
                        .0,
                ),
                LocalSet(2),
            ]);
            value!("contentMargins");
            c.extend([LocalTee(3), RefIsNull, If(EMPTY), LocalGet(2), Return, End]);
            property!("JComponent.sizeVariant");
            c.extend([LocalSet(4), F64Const(1.0.into()), LocalSet(5)]);
            for (name, scale) in [("large", 1.15), ("small", 0.857), ("mini", 0.714)] {
                c.extend([
                    lit!(name),
                    LocalGet(4),
                    call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                    F64Const(scale.into()),
                    LocalSet(5),
                    End,
                ]);
            }
            let id = l.classes.load(INSETS)?;
            for key in resources::SIDES {
                c.extend([LocalGet(2), cast(id)]);
                field(id, read_slot(l, class, m, INSETS, key, "I")?, 3, &mut c);
                c.extend([
                    F64ConvertI32S,
                    LocalGet(5),
                    F64Mul,
                    I32TruncSatF64S,
                    store(id, slot(l, class, m, INSETS, key, "I")?),
                ]);
            }
            c.push(LocalGet(2));
        }
        "getColorForState" => {
            for (idx, key) in [
                "textForeground",
                "background",
                "textForeground",
                "textBackground",
                "focus",
            ]
            .into_iter()
            .enumerate()
            {
                c.extend([
                    LocalGet(2),
                    call!(s::COLOR, "getID", "()I"),
                    I32Const(idx as i32),
                    I32Eq,
                    If(EMPTY),
                ]);
                value!(key);
                c.extend([Return, End]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                call!(s::COLOR, "toString", laf::GET_TEXT),
                call!(n, "get", s::READ),
            ]);
        }
        "<clinit>" => {
            for (key, scale) in [
                ("LARGE_SCALE", 1.15),
                ("SMALL_SCALE", 0.857),
                ("MINI_SCALE", 0.714),
            ] {
                c.extend([F64Const(scale.into()), GlobalSet(global!(key, "D"))]);
            }
        }
        "getPainter" => {
            const PAINTER_REF: &str = "Ljavax/swing/plaf/synth/SynthPainter;";
            locals.push(PAYLOAD);
            let id = l.allocate(class, nb::PAINTER_IMPL)?;
            let init = l
                .construct(
                    class,
                    &method(nb::PAINTER_IMPL, "<init>", nb::PAINT_INIT),
                    id,
                    id,
                )?
                .context("Nimbus painter")?;
            get!("painter", PAINTER_REF);
            c.extend([
                RefIsNull,
                If(EMPTY),
                l.new_object(id),
                LocalTee(2),
                LocalGet(0),
                Call(init),
            ]);
            put!("painter", PAINTER_REF, LocalGet(2));
            c.push(End);
            get!("painter", PAINTER_REF);
        }
        "getBackgroundPainter" => value!("backgroundPainter"),
        "getForegroundPainter" => value!("foregroundPainter"),
        "getBorderPainter" => value!("borderPainter"),
        _ => bail!("unknown Nimbus style {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
