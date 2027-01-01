//! Map guest fields and virtual formatter callbacks to the native editor.
use super::*;
mod edit;
use unjw_swing::api::{
    formatter::*,
    text::{INPUT, TEXT_COMPONENT},
};
const EMPTY: BlockType = BlockType::Empty;
const VALUE: &str = "Ljava/lang/Object;";
const READ: &str = "()Ljava/lang/String;";
const WRITE: &str = "(Ljava/lang/String;)V";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let name = m.class.as_str();
    let key = m.name.as_str();
    let desc = m.descriptor.as_str();
    let args = l.signature(desc)?.params.len() as u32;
    let mut c = Vec::new();
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    if unjw_swing::api::formatter::edit::handles(name, key) {
        return edit::bind(l, class, m, c);
    }
    macro_rules! index {
        ($prop:expr,$ty:expr) => {
            slot(l, class, m, name, $prop, $ty)?
        };
    }
    macro_rules! get {
        ($prop:expr,$ty:expr) => {
            field(class, index!($prop, $ty), 0, &mut c)
        };
    }
    macro_rules! put {
        ($prop:expr,$ty:expr,$arg:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $arg,
                store(class, index!($prop, $ty)),
            ])
        };
    }
    macro_rules! function {
        ($ty:expr,$key:expr,$desc:expr) => {
            l.virtual_call(class, &method($ty, $key, $desc), false)?.0
        };
    }
    macro_rules! invoke {
        ($ty:expr,$key:expr,$desc:expr) => {
            Call(function!($ty, $key, $desc))
        };
    }
    macro_rules! callbacks {($(($ty:expr,$key:expr,$desc:expr)),+ $(,)?)=>{$(c.push(RefFunc(function!($ty,$key,$desc)));)+};}
    macro_rules! property {
        ($ty:expr) => {{
            let prop = &key[3..];
            if key.starts_with("get") {
                get!(prop, $ty)
            } else {
                put!(prop, $ty, LocalGet(1))
            }
        }};
    }
    match (name, key) {
        (FACTORY | FORMATTER, "<init>") => {}
        (DEFAULT_FACTORY, "<init>") => {
            for (i, &key) in FORMATS[..args as usize].iter().enumerate() {
                put!(key, FORMAT_TYPE, LocalGet(i as u32 + 1));
            }
        }
        (DEFAULT_FACTORY, "getFormatter") => {
            c.extend([LocalGet(0), LocalGet(1)]);
            callbacks!(
                (FORMATTED, "getValue", "()Ljava/lang/Object;"),
                ("java/awt/Component", "hasFocus", "()Z")
            );
            for kind in FORMATS {
                c.push(RefFunc(function!(name, &format!("get{kind}"), GET_FORMAT)))
            }
            c.push(Call(l.import(Import::SwingFormatterChoice)));
        }
        (DEFAULT_FACTORY, _) => property!(FORMAT_TYPE),
        (DEFAULT_FORMAT, "getValueClass" | "setValueClass") => property!("Ljava/lang/Class;"),
        (INTERNATIONAL | NUMERIC | CALENDAR_FMT, "<init>") => {
            let base = if name == INTERNATIONAL {
                DEFAULT_FORMAT
            } else {
                INTERNATIONAL
            };
            let parent = l.classes.load(base)?;
            let init = l
                .construct(
                    class,
                    &method(
                        base,
                        "<init>",
                        if name == INTERNATIONAL {
                            "()V"
                        } else {
                            FORMAT_ARG
                        },
                    ),
                    parent,
                    class,
                )?
                .context("formatter base")?;
            c.push(LocalGet(0));
            if name == INTERNATIONAL {
                c.extend([
                    Call(init),
                    LocalGet(0),
                    I32Const(0),
                    invoke!(DEFAULT_FORMAT, "setOverwriteMode", "(Z)V"),
                ]);
                if args != 0 {
                    put!("Format", "Ljava/text/Format;", LocalGet(1));
                }
            } else {
                if args != 0 {
                    c.push(LocalGet(1));
                } else {
                    let factory = if name == NUMERIC {
                        method(
                            "java/text/NumberFormat",
                            "getNumberInstance",
                            "()Ljava/text/NumberFormat;",
                        )
                    } else {
                        method(
                            "java/text/DateFormat",
                            "getDateInstance",
                            "()Ljava/text/DateFormat;",
                        )
                    };
                    c.push(Call(l.call(class, &factory, false)?));
                }
                c.push(Call(init));
            }
        }
        (NUMERIC | CALENDAR_FMT, "setFormat") => {
            let setter = l
                .special_call(
                    class,
                    &method(INTERNATIONAL, "setFormat", FORMAT_ARG),
                    false,
                )?
                .0;
            c.extend([LocalGet(0), LocalGet(1), Call(setter)]);
        }
        (INTERNATIONAL, "getFormat" | "setFormat") => property!("Ljava/text/Format;"),
        (INTERNATIONAL, "getMinimum" | "getMaximum" | "setMinimum" | "setMaximum") => {
            if key.starts_with("set") {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    I32Eqz,
                    If(EMPTY),
                    LocalGet(0),
                    invoke!(DEFAULT_FORMAT, "getValueClass", READ_CLASS),
                    RefIsNull,
                    If(EMPTY),
                    LocalGet(0),
                    LocalGet(1),
                    invoke!("java/lang/Object", "getClass", READ_CLASS),
                    invoke!(DEFAULT_FORMAT, "setValueClass", CLASS_ARG),
                    End,
                    End,
                ]);
            }
            property!("Ljava/lang/Comparable;")
        }
        (INTERNATIONAL, "valueToString") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(EMPTY),
                Call(l.string_literal(&[]).1),
                Return,
                End,
                LocalGet(0),
                invoke!(INTERNATIONAL, "getFormat", READ_FORMAT),
                LocalTee(2),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(1),
                invoke!("java/lang/Object", "toString", READ),
                Else,
                LocalGet(2),
                LocalGet(1),
                invoke!(FORMAT, "format", DISPLAY),
                End,
            ]);
        }
        (NUMERIC, "convertValue") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(1),
                RefTestNonNull(HeapType::Concrete(l.classes.load("java/lang/Number")?)),
                If(EMPTY),
                LocalGet(0),
                invoke!(DEFAULT_FORMAT, "getValueClass", READ_CLASS),
                LocalSet(2),
            ]);
            for (i, (ty, primitive)) in super::spinner::WRAPPERS.iter().enumerate() {
                let id = l.classes.load(ty)?;
                let getter = [
                    "byteValue",
                    "shortValue",
                    "intValue",
                    "longValue",
                    "floatValue",
                    "doubleValue",
                ][i];
                c.extend([
                    LocalGet(2),
                    Call(l.class_mirror(id).1),
                    RefEq,
                    If(EMPTY),
                    LocalGet(1),
                    invoke!("java/lang/Number", getter, &format!("(){primitive}")),
                    Call(l.call(class, &super::spinner::box_method(i), false)?),
                    Return,
                    End,
                ]);
            }
            c.extend([End, LocalGet(1)]);
        }
        (INTERNATIONAL | CALENDAR_FMT, "convertValue") => c.push(LocalGet(1)),
        (INTERNATIONAL, "stringToValue") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(0),
                invoke!(INTERNATIONAL, "getFormat", READ_FORMAT),
            ]);
            callbacks!(
                (FORMAT, "parseObject", PARSE),
                (INTERNATIONAL, "convertValue", CONVERT_VALUE),
                (INTERNATIONAL, "getMinimum", GET_LIMIT),
                (INTERNATIONAL, "getMaximum", GET_LIMIT)
            );
            c.push(RefFunc(
                l.virtual_call(
                    class,
                    &method("java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I"),
                    true,
                )?
                .0,
            ));
            let ex = "java/text/ParseException";
            let id = l.allocate(class, ex)?;
            let init = l
                .construct(
                    class,
                    &method(ex, "<init>", "(Ljava/lang/String;I)V"),
                    id,
                    id,
                )?
                .context("parse error")?;
            c.extend([
                Call(l.import(Import::SwingReadFormat)),
                I32Eqz,
                If(EMPTY),
                l.new_object(id),
                LocalTee(2),
                Call(
                    l.string_literal(
                        &"Value not within min/max range"
                            .encode_utf16()
                            .collect::<Vec<_>>(),
                    )
                    .1,
                ),
                I32Const(0),
                Call(init),
                LocalGet(2),
                Throw(TAG),
                End,
            ]);
        }
        (MASK, "<init>") => {
            let parent = l.classes.load(DEFAULT_FORMAT)?;
            let init = l
                .construct(
                    class,
                    &method(DEFAULT_FORMAT, "<init>", "()V"),
                    parent,
                    class,
                )?
                .context("mask formatter")?;
            c.extend([
                LocalGet(0),
                Call(init),
                LocalGet(0),
                I32Const(0),
                invoke!(DEFAULT_FORMAT, "setAllowsInvalid", "(Z)V"),
            ]);
            put!("ValueContainsLiteralCharacters", "Z", I32Const(1));
            put!("PlaceholderCharacter", "C", I32Const(32));
            if args == 1 {
                c.extend([LocalGet(0), LocalGet(1), invoke!(MASK, "setMask", WRITE)]);
            }
        }
        (MASK, "valueToString" | "stringToValue") => {
            let display = key == "valueToString";
            let chars = l.classes.load("[C")?;
            locals.extend([PAYLOAD, ValType::I32, PAYLOAD]);
            c.push(I32Const(i32::from(display)));
            if display {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    Call(l.string_literal(&[]).1),
                    Else,
                    LocalGet(1),
                    invoke!("java/lang/Object", "toString", READ),
                    End,
                ]);
            } else {
                c.push(LocalGet(1));
            }
            c.extend([
                invoke!("java/lang/String", "toCharArray", "()[C"),
                cast(chars),
            ]);
            for getter in [
                "getMask",
                "getValidCharacters",
                "getInvalidCharacters",
                "getPlaceholder",
            ] {
                c.extend([
                    LocalGet(0),
                    invoke!(MASK, getter, READ),
                    LocalTee(2),
                    RefIsNull,
                    If(BlockType::Result(PAYLOAD)),
                    RefNull(NULL_REF),
                    Else,
                    LocalGet(2),
                    invoke!("java/lang/String", "toCharArray", "()[C"),
                    End,
                    RefCastNullable(HeapType::Concrete(chars)),
                ]);
            }
            let ex = "java/text/ParseException";
            let id = l.allocate(class, ex)?;
            let init = l
                .construct(
                    class,
                    &method(ex, "<init>", "(Ljava/lang/String;I)V"),
                    id,
                    id,
                )?
                .context("mask parse error")?;
            c.extend([
                LocalGet(0),
                invoke!(MASK, "getPlaceholderCharacter", "()C"),
                LocalGet(0),
                invoke!(MASK, "getValueContainsLiteralCharacters", "()Z"),
                Call(l.import(Import::SwingMask)),
                LocalSet(3),
                Call(l.call(
                    class,
                    &method("java/lang/String", "valueOf", "([C)Ljava/lang/String;"),
                    false,
                )?),
                LocalSet(2),
                LocalGet(3),
                I32Const(0),
                I32GeS,
                If(EMPTY),
                l.new_object(id),
                LocalTee(4),
                LocalGet(2),
                LocalGet(3),
                Call(init),
                LocalGet(4),
                Throw(TAG),
                End,
                LocalGet(2),
            ]);
        }
        (MASK, _) => property!(match &key[3..] {
            "PlaceholderCharacter" => "C",
            "ValueContainsLiteralCharacters" => "Z",
            _ => "Ljava/lang/String;",
        }),
        (DEFAULT_FORMAT, "<init>") => {
            put!("AllowsInvalid", "Z", I32Const(1));
            put!("OverwriteMode", "Z", I32Const(1));
        }
        (DEFAULT_FORMAT, "valueToString") => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                Call(l.string_literal(&[]).1),
                Else,
                LocalGet(1),
                invoke!("java/lang/Object", "toString", READ),
                End,
            ]);
        }
        (DEFAULT_FORMAT, "stringToValue") => c.push(LocalGet(1)),
        (DEFAULT_FORMAT, _) => property!("Z"),
        (FORMATTER, "getFormattedTextField") => get!("field", FIELD_TYPE),
        (FORMATTER, "setEditValid") => {
            get!("field", FIELD_TYPE);
            c.extend([RefIsNull, I32Eqz, If(EMPTY)]);
            get!("field", FIELD_TYPE);
            c.extend([LocalGet(1), invoke!(FORMATTED, "setEditValid", "(Z)V"), End]);
        }
        (FORMATTER, "install") => {
            get!("field", FIELD_TYPE);
            c.extend([
                RefIsNull,
                I32Eqz,
                If(EMPTY),
                LocalGet(0),
                invoke!(FORMATTER, "uninstall", "()V"),
                End,
            ]);
            put!("field", FIELD_TYPE, LocalGet(1));
            locals.push(PAYLOAD);
            edit::start(&mut c);
            c.extend([LocalGet(0), LocalGet(1)]);
            callbacks!(
                (FORMATTED, "getValue", "()Ljava/lang/Object;"),
                (FORMATTER, "valueToString", DISPLAY),
                (TEXT_COMPONENT, "getText", READ),
                ("java/lang/String", "equals", "(Ljava/lang/Object;)Z"),
                (TEXT_COMPONENT, "setText", WRITE)
            );
            c.push(Call(l.import(Import::SwingFormatValue)));
            edit::parse_error(l, 2, &mut c)?;
            c.extend([
                LocalGet(1),
                Call(l.string_literal(&[]).1),
                invoke!(TEXT_COMPONENT, "setText", WRITE),
                LocalGet(0),
                I32Const(0),
                invoke!(FORMATTER, "setEditValid", "(Z)V"),
                End,
                LocalGet(0),
                I32Const(1),
                invoke!(FORMATTER, "configureField", "(Z)V"),
            ]);
        }
        (FORMATTED, "<init>") => {
            let parent = l.classes.load(INPUT)?;
            let init = l
                .construct(class, &method(INPUT, "<init>", "()V"), parent, class)?
                .context("formatted text field")?;
            c.extend([LocalGet(0), Call(init)]);
            put!("FocusLostBehavior", "I", I32Const(1));
            if desc == SET_FACTORY || args == 2 {
                if args == 2 {
                    put!("Value", VALUE, LocalGet(2));
                }
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    invoke!(FORMATTED, "setFormatterFactory", SET_FACTORY),
                ]);
            } else if desc == SET_FORMAT || desc == FORMAT_ARG {
                let factory = l.allocate(class, DEFAULT_FACTORY)?;
                let init = l
                    .construct(
                        class,
                        &method(DEFAULT_FACTORY, "<init>", SET_FORMAT),
                        factory,
                        factory,
                    )?
                    .context("formatter factory")?;
                locals.push(PAYLOAD);
                if desc == FORMAT_ARG {
                    for (ty, fmt, arg) in [
                        ("java/text/NumberFormat", NUMERIC, NUMERIC_ARG),
                        ("java/text/DateFormat", CALENDAR_FMT, DATE_ARG),
                        (FORMAT, INTERNATIONAL, FORMAT_ARG),
                    ] {
                        let id = l.allocate(class, fmt)?;
                        let init = l
                            .construct(class, &method(fmt, "<init>", arg), id, id)?
                            .context("format adapter")?;
                        c.extend([
                            LocalGet(1),
                            RefTestNonNull(HeapType::Concrete(l.classes.load(ty)?)),
                            If(EMPTY),
                            l.new_object(id),
                            LocalTee(2),
                            LocalGet(1),
                            Call(init),
                            LocalGet(2),
                            LocalSet(1),
                            End,
                        ]);
                    }
                }
                c.extend([
                    l.new_object(factory),
                    LocalTee(2),
                    LocalGet(1),
                    Call(init),
                    LocalGet(0),
                    LocalGet(2),
                    invoke!(FORMATTED, "setFormatterFactory", SET_FACTORY),
                ]);
            } else if args == 1 {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    invoke!(FORMATTED, "setValue", "(Ljava/lang/Object;)V"),
                ]);
            }
        }
        (FORMATTED, "getUIClassID") => c.push(Call(
            l.string_literal(&"FormattedTextFieldUI".encode_utf16().collect::<Vec<_>>())
                .1,
        )),
        (FORMATTED, "isEditValid") => get!("valid", "Z"),
        (FORMATTED, "setEditValid") => put!("valid", "Z", LocalGet(1)),
        (FORMATTED, "getFocusLostBehavior") => get!("FocusLostBehavior", "I"),
        (FORMATTED, "setFocusLostBehavior") => {
            c.extend([
                LocalGet(1),
                Call(l.import(Import::SwingFocusBehavior)),
                I32Eqz,
                If(EMPTY),
            ]);
            let msg=l.string_literal(&"setFocusLostBehavior must be one of: JFormattedTextField.COMMIT, JFormattedTextField.COMMIT_OR_REVERT, JFormattedTextField.PERSIST or JFormattedTextField.REVERT".encode_utf16().collect::<Vec<_>>()).1;
            exceptions::throw_new_with_message(
                l.exception(Builtin::IllegalArgumentException),
                Call(msg),
                &mut c,
            );
            c.push(End);
            put!("FocusLostBehavior", "I", LocalGet(1));
        }
        (FORMATTED, "getValue") => get!("Value", VALUE),
        (FORMATTED, "getFormatterFactory") => get!("FormatterFactory", FACTORY_TYPE),
        (FORMATTED, "getFormatter") => get!("Formatter", FORMAT_TYPE),
        (FORMATTED, "setFormatter") => {
            c.push(LocalGet(0));
            get!("Formatter", FORMAT_TYPE);
            c.extend([
                LocalGet(1),
                I32Const(index!("Formatter", FORMAT_TYPE) as i32),
                I32Const(index!("valid", "Z") as i32),
            ]);
            callbacks!(
                (FORMATTER, "uninstall", "()V"),
                (FORMATTER, "install", INSTALL)
            );
            c.push(Call(l.import(Import::SwingSetFormat)));
        }
        (FORMATTED, "setValue" | "setFormatterFactory") => {
            if key == "setValue" {
                get!("FormatterFactory", FACTORY_TYPE);
                c.extend([RefIsNull, LocalGet(1), RefIsNull, I32Eqz, I32And, If(EMPTY)]);
                let ft = l.allocate(class, DEFAULT_FORMAT)?;
                let fac = l.allocate(class, DEFAULT_FACTORY)?;
                let fi = l
                    .construct(class, &method(DEFAULT_FORMAT, "<init>", "()V"), ft, ft)?
                    .context("default format")?;
                let fc = l
                    .construct(
                        class,
                        &method(DEFAULT_FACTORY, "<init>", SET_FORMAT),
                        fac,
                        fac,
                    )?
                    .context("default factory")?;
                locals.extend([PAYLOAD, PAYLOAD]);
                for (ty, fmt) in [
                    ("java/lang/Number", NUMERIC),
                    ("java/util/Date", CALENDAR_FMT),
                ] {
                    let id = l.allocate(class, fmt)?;
                    let init = l
                        .construct(class, &method(fmt, "<init>", "()V"), id, id)?
                        .context("default value format")?;
                    c.extend([
                        LocalGet(1),
                        RefTestNonNull(HeapType::Concrete(l.classes.load(ty)?)),
                        If(EMPTY),
                        l.new_object(id),
                        LocalTee(2),
                        Call(init),
                    ]);
                    if fmt == NUMERIC {
                        c.extend([
                            LocalGet(2),
                            LocalGet(1),
                            invoke!("java/lang/Object", "getClass", READ_CLASS),
                            invoke!(DEFAULT_FORMAT, "setValueClass", CLASS_ARG),
                        ]);
                    }
                    c.push(Else);
                }
                c.extend([
                    l.new_object(ft),
                    LocalTee(2),
                    Call(fi),
                    End,
                    End,
                    l.new_object(fac),
                    LocalTee(3),
                    LocalGet(2),
                    Call(fc),
                ]);
                put!("FormatterFactory", FACTORY_TYPE, LocalGet(3));
                c.push(End);
                locals.push(PAYLOAD);
                get!("Value", VALUE);
                c.push(LocalSet(4));
                put!("Value", VALUE, LocalGet(1));
            } else {
                put!("FormatterFactory", FACTORY_TYPE, LocalGet(1));
            }
            c.extend([
                LocalGet(0),
                LocalGet(0),
                invoke!(FORMATTED, "getFormatterFactory", GET_FACTORY),
            ]);
            callbacks!(
                (FACTORY, "getFormatter", FOR_FIELD),
                (FORMATTED, "setFormatter", SET_FORMAT)
            );
            c.push(Call(l.import(Import::SwingRefreshFormat)));
            put!("edited", "Z", I32Const(0));
            if key == "setValue" {
                c.extend([
                    LocalGet(0),
                    Call(
                        l.string_literal(&"value".encode_utf16().collect::<Vec<_>>())
                            .1,
                    ),
                    LocalGet(4),
                    LocalGet(1),
                    invoke!(
                        "java/awt/Component",
                        "firePropertyChange",
                        unjw_swing::api::action::FIRE
                    ),
                ]);
            }
        }
        (FORMATTED, "commitEdit") => {
            locals.push(PAYLOAD);
            get!("Value", VALUE);
            c.push(LocalSet(1));
            c.extend([
                LocalGet(0),
                LocalGet(0),
                invoke!(FORMATTED, "getFormatter", GET_FORMAT),
                I32Const(index!("Value", VALUE) as i32),
                I32Const(index!("valid", "Z") as i32),
            ]);
            callbacks!(
                (TEXT_COMPONENT, "getText", READ),
                (FORMATTER, "stringToValue", PARSE)
            );
            c.push(Call(l.import(Import::SwingCommitFormat)));
            put!("edited", "Z", I32Const(0));
            c.extend([
                LocalGet(0),
                Call(
                    l.string_literal(&"value".encode_utf16().collect::<Vec<_>>())
                        .1,
                ),
                LocalGet(1),
            ]);
            get!("Value", VALUE);
            c.push(invoke!(
                "java/awt/Component",
                "firePropertyChange",
                unjw_swing::api::action::FIRE
            ));
        }
        _ => bail!("unknown formatted input method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
