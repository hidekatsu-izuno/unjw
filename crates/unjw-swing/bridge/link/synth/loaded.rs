//! Synth XML is stored with the look and feel, not in process-wide state.
use super::*;
const I: ValType = ValType::I32;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut locals = vec![];
    let mut c = vec![];
    ops!(l, class, m, n, c);
    macro_rules! callback {
        () => {
            c.extend([
                RefFunc(l.call(class, &method(n, "synthValue", s::EMIT), false)?),
                Call(l.import(Import::SwingSynthValue)),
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
        "createUI" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                call!(COMPONENT, "getUIClassID", laf::GET_TEXT),
                LocalSet(1),
            ]);
            for (id, _, ty) in laf::UI_CLASSES {
                c.extend([
                    lit!(id),
                    LocalGet(1),
                    call!(STRING, "equals", "(Ljava/lang/Object;)Z"),
                    If(EMPTY),
                ]);
                // These delegates take a component in the constructor.
                if matches!(id, "FileChooserUI" | "InternalFrameUI") {
                    c.extend([LocalGet(0), static_call!(ty, "createUI", laf::GET_UI)]);
                } else {
                    make!(ty, 2);
                }
                c.extend([Return, End]);
            }
            c.push(RefNull(NULL_REF));
        }
        "updateStyles" => {
            locals.extend([PAYLOAD, I]);
            c.extend([
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(COMPONENT)?)),
                If(EMPTY),
                LocalGet(0),
                call!(AWT, "getName", laf::GET_TEXT),
                LocalSet(1),
                LocalGet(0),
                RefNull(NULL_REF),
                call!(AWT, "setName", "(Ljava/lang/String;)V"),
                LocalGet(1),
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                LocalGet(1),
                call!(AWT, "setName", "(Ljava/lang/String;)V"),
                End,
                LocalGet(0),
                call!(COMPONENT, "revalidate", "()V"),
                End,
            ]);
            let arr = l.classes.load("[Ljava/awt/Component;")?;
            let menu = "javax/swing/JMenu";
            let container = "java/awt/Container";
            c.extend([
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(container)?)),
                If(EMPTY),
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(menu)?)),
                If(BlockType::Result(PAYLOAD)),
                LocalGet(0),
                call!(menu, "getMenuComponents", "()[Ljava/awt/Component;"),
                Else,
                LocalGet(0),
                call!(container, "getComponents", "()[Ljava/awt/Component;"),
                End,
                LocalSet(1),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(2),
                LocalGet(1),
                cast(arr),
                ArrayLen,
                I32GeS,
                BrIf(1),
                LocalGet(1),
                cast(arr),
                LocalGet(2),
                ArrayGet(arr),
                static_call!(n, k, s::UPDATE),
                LocalGet(2),
                I32Const(1),
                I32Add,
                LocalSet(2),
                Br(0),
                End,
                End,
                End,
                LocalGet(0),
                call!(AWT, "repaint", "()V"),
            ]);
        }
        "shouldUpdateStyleOnAncestorChanged" => c.push(I32Const(0)),
        "shouldUpdateStyleOnEvent" => {
            locals.push(PAYLOAD);
            let evt = "java/beans/PropertyChangeEvent";
            c.extend([
                LocalGet(1),
                call!(evt, "getPropertyName", laf::GET_TEXT),
                LocalSet(2),
            ]);
            for key in ["name", "componentOrientation"] {
                c.extend([
                    lit!(key),
                    LocalGet(2),
                    RefEq,
                    If(EMPTY),
                    I32Const(1),
                    Return,
                    End,
                ]);
            }
            c.extend([
                lit!("ancestor"),
                LocalGet(2),
                RefEq,
                LocalGet(1),
                call!(evt, "getNewValue", "()Ljava/lang/Object;"),
                RefIsNull,
                I32Eqz,
                I32And,
                If(BlockType::Result(I)),
                LocalGet(0),
                call!(n, "shouldUpdateStyleOnAncestorChanged", "()Z"),
                Else,
                I32Const(0),
                End,
            ]);
        }
        "load" => {
            locals.extend([PAYLOAD, I]);
            c.extend([LocalGet(2), RefIsNull, If(EMPTY)]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                lit!("You must supply a valid resource base Class"),
                &mut c,
            );
            c.push(End);
            let stream = "java/io/ByteArrayOutputStream";
            make!(stream, 3);
            c.extend([
                Drop,
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(1),
                call!("java/io/InputStream", "read", "()I"),
                LocalTee(4),
                I32Const(0),
                I32LtS,
                BrIf(1),
                LocalGet(3),
                LocalGet(4),
                call!(stream, "write", "(I)V"),
                Br(0),
                End,
                End,
                LocalGet(3),
                call!(stream, "toString", laf::GET_TEXT),
            ]);
            chars!();
            c.extend([
                LocalTee(3),
                cast(l.classes.load("[C")?),
                RefNull(HeapType::Concrete(l.classes.load("[C")?)),
                RefNull(HeapType::Concrete(l.classes.load("[C")?)),
                I32Const(0),
                RefNull(HeapType::Concrete(l.classes.load("[C")?)),
                I32Const(-1),
            ]);
            c.push(LocalGet(2));
            callback!();
            c.push(Drop);
            put!("xml", "[C", LocalGet(3));
            put!("resourceBase", s::image::CLASS, LocalGet(2));
        }
        "uninitialize" => c.extend([
            LocalGet(0),
            Call(l.special_call(class, &method(laf::LAF, k, "()V"), false)?.0),
        ]),
        "initialize" | "getStyle" => {
            let idx = if k == "initialize" { 1 } else { 3 };
            let name = if idx == 1 { s::LOADED } else { s::DEFAULT };
            let ty = l.allocate(class, name)?;
            let init = l
                .construct(class, &method(name, "<init>", s::XML), ty, ty)?
                .context("Synth style factory")?;
            locals.push(PAYLOAD);
            c.extend([l.new_object(ty), LocalTee(idx)]);
            get!("xml", "[C");
            get!("resourceBase", s::image::CLASS);
            c.extend([Call(init), LocalGet(idx)]);
            if idx == 1 {
                c.push(GlobalSet(global!("styleFactory", s::FACTORY_REF)));
                make!(unjw_swing::api::lookup::SYNTH, idx);
                c.push(static_call!(
                    unjw_swing::api::lookup::LOOKUP,
                    "setDefaultLookup",
                    unjw_swing::api::lookup::INSTALL
                ));
            }
        }
        "<init>" => {
            put!("xml", "[C", LocalGet(1));
            put!("resourceBase", s::image::CLASS, LocalGet(2));
        }
        "getPainter" => {
            locals.push(PAYLOAD);
            get!("xml", "[C");
            c.extend([RefIsNull, If(EMPTY)]);
            get!("painter", s::default_style::PAINTER_REF);
            c.extend([Return, End]);
            make!(s::image::DELEGATE, 2);
        }
        "getDefaults" => {
            // Nimbus installs its own cached colors, fonts and borders.
            c.extend([
                LocalGet(0),
                RefTestNonNull(HeapType::Concrete(l.classes.load(laf::NIMBUS)?)),
                If(EMPTY),
                LocalGet(0),
                Call(
                    l.special_call(class, &method(laf::LAF, k, laf::GET_DEFAULTS), false)?
                        .0,
                ),
                Return,
                End,
            ]);
            let arr = l.classes.load("[C")?;
            get!("xml", "[C");
            c.extend([
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                I32Const(0),
                l.new_array(arr),
                Else,
            ]);
            get!("xml", "[C");
            c.extend([
                End,
                cast(arr),
                RefNull(HeapType::Concrete(arr)),
                RefNull(HeapType::Concrete(arr)),
                I32Const(0),
                RefNull(HeapType::Concrete(arr)),
                I32Const(-2),
            ]);
            get!("resourceBase", s::image::CLASS);
            callback!();
        }
        "synthValue" => {
            locals.push(PAYLOAD);
            if n == unjw_swing::api::nimbus::STYLE {
                super::super::nimbus::palette_entry(l, class, &mut c)?;
                super::super::nimbus::emit(l, class, &mut c)?;
            }
            if n == laf::SYNTH || n == s::DEFAULT {
                super::image::emit(l, class, m, &mut c)?;
            }
            if n == laf::SYNTH {
                let insert = call!(
                    "java/util/Hashtable",
                    "put",
                    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;"
                );
                c.extend([LocalGet(0), I32Const(8), I32Eq, If(EMPTY)]);
                make!(laf::DEFAULTS, 8);
                c.push(Drop);
                for (key, _, class_name) in laf::UI_CLASSES {
                    c.extend([
                        LocalGet(8),
                        lit!(key),
                        lit!(class_name.replace('/', ".")),
                        insert.clone(),
                        Drop,
                    ]);
                }
                c.extend([
                    LocalGet(8),
                    lit!("TabbedPane.isTabRollover"),
                    I32Const(1),
                    static_call!("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    insert.clone(),
                    Drop,
                    LocalGet(8),
                    lit!("PasswordField.echoChar"),
                    I32Const(42),
                    static_call!("java/lang/Character", "valueOf", "(C)Ljava/lang/Character;"),
                    insert.clone(),
                    Drop,
                    LocalGet(8),
                    Return,
                    End,
                    LocalGet(0),
                    I32Const(9),
                    I32Eq,
                    If(EMPTY),
                    LocalGet(6),
                    LocalGet(1),
                    static_call!(STRING, "valueOf", "([C)Ljava/lang/String;"),
                    LocalGet(7),
                    insert,
                    Return,
                    End,
                ]);
            }
            for (tag, ty, sig, args) in [
                (-1, "java/text/ParseException", "(Ljava/lang/String;I)V", 1),
                (3, "java/awt/Color", "(IZ)V", 1),
                (4, "java/awt/Font", "(Ljava/lang/String;II)V", 2),
                (5, "java/awt/Insets", "(IIII)V", 4),
                (6, "java/awt/Dimension", "(II)V", 2),
            ] {
                let id = l.allocate(class, ty)?;
                let init = l
                    .construct(class, &method(ty, "<init>", sig), id, id)?
                    .context("Synth value")?;
                c.extend([
                    LocalGet(0),
                    I32Const(tag),
                    I32Eq,
                    If(EMPTY),
                    l.new_object(id),
                    LocalTee(8),
                ]);
                if tag == -1 || tag == 4 {
                    c.extend([
                        LocalGet(1),
                        static_call!(STRING, "valueOf", "([C)Ljava/lang/String;"),
                    ]);
                }
                c.extend((2..2 + args).map(LocalGet));
                if tag == 3 {
                    c.push(I32Const(1));
                }
                c.extend([
                    Call(init),
                    LocalGet(8),
                    if tag == -1 { Throw(TAG) } else { Return },
                    End,
                ]);
            }
            for (tag, ty, sig) in [
                (1, "java/lang/Integer", "(I)Ljava/lang/Integer;"),
                (2, "java/lang/Boolean", "(Z)Ljava/lang/Boolean;"),
                (7, "java/lang/Float", "(F)Ljava/lang/Float;"),
            ] {
                c.extend([LocalGet(0), I32Const(tag), I32Eq, If(EMPTY), LocalGet(2)]);
                if tag == 7 {
                    c.push(F32ReinterpretI32);
                }
                c.extend([static_call!(ty, "valueOf", sig), Return, End]);
            }
            c.extend([
                LocalGet(1),
                static_call!(STRING, "valueOf", "([C)Ljava/lang/String;"),
            ]);
        }
        "get" | "getFontForState" | "getColorForState" | "getInsets" | "isOpaque" => {
            let id = if matches!(k, "get" | "getColorForState" | "getInsets") {
                3
            } else {
                2
            };
            locals.push(PAYLOAD);
            let arr = l.classes.load("[C")?;
            get!("xml", "[C");
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            get!("xml", "[C");
            c.extend([
                cast(arr),
                LocalGet(1),
                call!(s::CONTEXT, "getComponent", s::GET_COMPONENT),
                call!(AWT, "getName", laf::GET_TEXT),
                LocalTee(id),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                RefNull(NULL_REF),
                Else,
                LocalGet(id),
            ]);
            chars!();
            c.extend([
                End,
                RefCastNullable(HeapType::Concrete(arr)),
                LocalGet(1),
                call!(s::CONTEXT, "getRegion", "()Ljavax/swing/plaf/synth/Region;"),
                call!(s::REGION, "getName", laf::GET_TEXT),
            ]);
            chars!();
            c.extend([LocalGet(1), call!(s::CONTEXT, "getComponentState", "()I")]);
            if k == "get" {
                c.extend([
                    LocalGet(2),
                    call!("java/lang/Object", "toString", laf::GET_TEXT),
                ]);
                chars!();
            } else {
                c.push(RefNull(HeapType::Concrete(arr)));
            }
            if k == "getColorForState" {
                c.extend([
                    LocalGet(2),
                    call!(s::COLOR, "getID", "()I"),
                    I32Const(4),
                    I32Add,
                ]);
            } else {
                c.push(I32Const(match k {
                    "get" => 0,
                    "getFontForState" => 1,
                    "getInsets" => 2,
                    _ => 3,
                }));
            }
            get!("resourceBase", s::image::CLASS);
            callback!();
            c.extend([LocalTee(id), RefIsNull, I32Eqz, If(EMPTY)]);
            if k == "getInsets" {
                let ty = l.classes.load("java/awt/Insets")?;
                c.extend([LocalGet(2), RefIsNull, I32Eqz, If(EMPTY)]);
                for key in ["top", "left", "bottom", "right"] {
                    c.extend([LocalGet(2), cast(ty)]);
                    field(
                        ty,
                        read_slot(l, class, m, "java/awt/Insets", key, "I")?,
                        id,
                        &mut c,
                    );
                    c.push(store(ty, slot(l, class, m, "java/awt/Insets", key, "I")?));
                }
                c.extend([LocalGet(2), Return, End]);
            }
            c.push(LocalGet(id));
            if k == "isOpaque" {
                c.push(call!("java/lang/Boolean", "booleanValue", "()Z"));
            }
            c.extend([Return, End]);
            if k == "getFontForState" {
                c.extend([
                    LocalGet(1),
                    call!(s::CONTEXT, "getComponent", s::GET_COMPONENT),
                    call!(AWT, "getFont", "()Ljava/awt/Font;"),
                ]);
            } else if k == "getColorForState" {
                c.push(RefNull(NULL_REF));
            } else {
                c.extend((0..id).map(LocalGet));
                c.push(Call(
                    l.special_call(class, &method(s::STYLE, k, &m.descriptor), false)?
                        .0,
                ));
            }
            c.extend([Return, End]);
            return super::default_style::values::bind(l, class, m, c, locals);
        }
        _ => bail!("unknown Synth style lookup {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
