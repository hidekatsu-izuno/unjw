//! HTML form tags attach Swing models to the element attributes. Options and
//! text area contents are consumed by the enclosing control.
use super::*;
use unjw_swing::api::{
    button::{BUTTON, GROUP, TOGGLE},
    list::{COMBO, LIST},
};
pub(super) fn emit<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    reader: u32,
    r: u32,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(
                l.virtual_call(class, &method($t, $k, $d), matches!($t, ATTR | MUT))?
                    .0,
            )
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(reader, read_slot(l, class, m, READER, $k, $d)?, r, c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(r),
                cast(reader),
                $v,
                store(reader, slot(l, class, m, READER, $k, $d)?),
            ])
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! key {
        ($t:expr,$k:expr) => {
            key(l, class, m, $t, $k, c)?
        };
    }
    macro_rules! is {
        ($k:expr) => {{
            c.push(LocalGet(1));
            key!(h::TAG, $k);
            c.extend([RefEq, If(E)]);
        }};
    }
    macro_rules! attr {
        ($k:expr) => {{
            c.push(LocalGet(2));
            key!(h::ATTRIBUTE, $k);
            c.push(call!(ATTR, "getAttribute", GET));
        }};
    }
    macro_rules! kind {
        ($s:expr) => {
            c.extend([
                LocalGet(5),
                lit!($s),
                call!(STR, "equals", "(Ljava/lang/Object;)Z"),
            ])
        };
    }
    if m.name == "end" {
        for (tag, name, d) in [
            (
                "TEXTAREA",
                "textAreaDocument",
                "Ljavax/swing/text/PlainDocument;",
            ),
            ("SELECT", "selectModel", VALUE),
            ("OPTION", "option", action::OPTION),
        ] {
            is!(tag);
            if tag == "TEXTAREA" {
                get!(name, d);
                c.push(call!(action::AREA, "storeInitialText", "()V"));
            }
            put!(name, d, RefNull(NULL_REF));
            c.push(End);
        }
        return Ok(());
    }
    is!("INPUT");
    attr!("TYPE");
    c.extend([LocalTee(5), RefIsNull, If(E), LocalGet(2)]);
    key!(h::ATTRIBUTE, "TYPE");
    c.extend([
        lit!("text"),
        LocalTee(5),
        call!(MUT, "addAttribute", ADD),
        End,
    ]);
    kind!("submit");
    kind!("reset");
    kind!("image");
    c.extend([I32Or, I32Or, If(E)]);
    new(l, class, BUTTON, 4, c)?;
    c.push(End);
    kind!("text");
    kind!("password");
    c.extend([I32Or, If(E)]);
    c.push(LocalGet(2));
    key!(h::ATTRIBUTE, "MAXLENGTH");
    let fixed = l.allocate(class, action::FIXED)?;
    let ctor = l
        .construct(
            class,
            &method(action::FIXED, "<init>", "(I)V"),
            fixed,
            fixed,
        )?
        .context("bounded HTML input")?;
    c.extend([
        I32Const(-1),
        Call(l.call(
            class,
            &method(h::HTML, "getIntegerAttributeValue", h::INTEGER),
            false,
        )?),
        LocalTee(9),
        I32Const(0),
        I32GtS,
        If(E),
        l.new_object(fixed),
        LocalTee(4),
        LocalGet(9),
        Call(ctor),
        Else,
    ]);
    new(l, class, text::PLAIN, 4, c)?;
    c.push(End);
    attr!("VALUE");
    c.extend([
        LocalTee(6),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(4),
        I32Const(0),
        LocalGet(6),
        RefNull(NULL_REF),
        call!(text::PLAIN, "insertString", text::INSERT_TEXT),
        End,
        End,
    ]);
    kind!("file");
    c.push(If(E));
    new(l, class, text::PLAIN, 4, c)?;
    c.push(End);
    kind!("checkbox");
    kind!("radio");
    c.extend([I32Or, If(E)]);
    new(l, class, TOGGLE, 4, c)?;
    kind!("radio");
    c.push(If(E));
    attr!("NAME");
    c.extend([LocalTee(6), RefIsNull, If(E), lit!(""), LocalSet(6), End]);
    get!("radioGroups", action::TABLE);
    c.extend([LocalTee(7), RefIsNull, If(E)]);
    new(l, class, TABLE, 7, c)?;
    put!("radioGroups", action::TABLE, LocalGet(7));
    c.extend([
        End,
        LocalGet(7),
        LocalGet(6),
        call!(TABLE, "get", GET),
        LocalTee(8),
        RefIsNull,
        If(E),
    ]);
    new(l, class, GROUP, 8, c)?;
    c.extend([
        LocalGet(7),
        LocalGet(6),
        LocalGet(8),
        call!(TABLE, "put", PUT),
        Drop,
        End,
        LocalGet(4),
        LocalGet(8),
        call!(TOGGLE, "setGroup", "(Ljavax/swing/ButtonGroup;)V"),
        End,
        LocalGet(4),
    ]);
    attr!("CHECKED");
    c.extend([
        RefIsNull,
        I32Eqz,
        call!(TOGGLE, "setSelected", "(Z)V"),
        End,
        End,
    ]);
    is!("TEXTAREA");
    new(l, class, action::AREA, 4, c)?;
    put!(
        "textAreaDocument",
        "Ljavax/swing/text/PlainDocument;",
        LocalGet(4)
    );
    c.push(End);
    is!("SELECT");
    c.push(LocalGet(2));
    key!(h::ATTRIBUTE, "SIZE");
    c.extend([
        I32Const(1),
        Call(l.call(
            class,
            &method(h::HTML, "getIntegerAttributeValue", h::INTEGER),
            false,
        )?),
        I32Const(1),
        I32GtS,
    ]);
    attr!("MULTIPLE");
    c.extend([RefIsNull, I32Eqz, I32Or, If(E)]);
    new(l, class, LIST, 4, c)?;
    c.push(Else);
    new(l, class, COMBO, 4, c)?;
    c.push(End);
    put!("selectModel", VALUE, LocalGet(4));
    c.push(End);
    is!("OPTION");
    let id = l.allocate(class, OPTION)?;
    let ctor = l
        .construct(class, &method(OPTION, "<init>", ALL), id, id)?
        .context("HTML choice")?;
    c.extend([l.new_object(id), LocalTee(4), LocalGet(2), Call(ctor)]);
    put!("option", action::OPTION, LocalGet(4));
    get!("selectModel", VALUE);
    c.push(LocalSet(5));
    for ty in [LIST, COMBO] {
        c.extend([
            LocalGet(5),
            RefTestNonNull(HeapType::Concrete(l.classes.load(ty)?)),
            If(E),
            LocalGet(5),
            LocalGet(4),
            call!(ty, "addElement", ADD_ELEMENT),
        ]);
        if ty == COMBO {
            c.extend([
                LocalGet(4),
                call!(OPTION, "isSelected", "()Z"),
                If(E),
                LocalGet(5),
                LocalGet(4),
                call!(COMBO, "setSelectedItem", ADD_ELEMENT),
                End,
            ]);
        }
        c.push(End);
    }
    c.extend([
        Return,
        End,
        LocalGet(4),
        RefIsNull,
        I32Eqz,
        If(E),
        LocalGet(2),
    ]);
    key!(STYLE, "ModelAttribute");
    c.extend([
        LocalGet(4),
        call!(MUT, "addAttribute", ADD),
        End,
        LocalGet(r),
        LocalGet(1),
        LocalGet(2),
        call!(READER, "addSpecialElement", action::START),
    ]);
    Ok(())
}

pub(super) fn document<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    match k {
        "<init>" => {
            let plain = l.classes.load(text::PLAIN)?;
            let ctor = l
                .construct(class, &method(text::PLAIN, k, "()V"), plain, class)?
                .context("HTML form document")?;
            c.extend([LocalGet(0), Call(ctor)]);
            if n == action::FIXED {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(1),
                    store(class, slot(l, class, m, n, "maxLength", "I")?),
                ]);
            }
        }
        "insertString" => {
            c.extend([
                LocalGet(2),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(2),
                call!(STR, "length", "()I"),
                LocalGet(0),
                call!(text::PLAIN, "getLength", "()I"),
                I32Add,
            ]);
            field(
                class,
                read_slot(l, class, m, n, "maxLength", "I")?,
                0,
                &mut c,
            );
            c.extend([
                I32LeS,
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                Call(
                    l.special_call(class, &method(text::PLAIN, k, text::INSERT_TEXT), false)?
                        .0,
                ),
                End,
            ]);
        }
        "storeInitialText" => {
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(0),
                I32Const(0),
                LocalGet(0),
                call!(text::PLAIN, "getLength", "()I"),
                call!(text::PLAIN, "getText", "(II)Ljava/lang/String;"),
                store(
                    class,
                    slot(l, class, m, n, "initialText", "Ljava/lang/String;")?,
                ),
            ]);
        }
        "reset" => {
            c.extend([
                LocalGet(0),
                I32Const(0),
                LocalGet(0),
                call!(text::PLAIN, "getLength", "()I"),
                call!(text::PLAIN, "remove", "(II)V"),
            ]);
            let initial = read_slot(l, class, m, n, "initialText", "Ljava/lang/String;")?;
            field(class, initial, 0, &mut c);
            c.extend([RefIsNull, I32Eqz, If(E), LocalGet(0), I32Const(0)]);
            field(class, initial, 0, &mut c);
            c.extend([
                RefNull(NULL_REF),
                call!(text::PLAIN, "insertString", text::INSERT_TEXT),
                End,
            ]);
        }
        _ => bail!("unknown HTML form model {m:?}"),
    }
    c.push(End);
    Ok(Body::new(vec![], c))
}
