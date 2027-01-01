//! Protected document hooks. The event passed to the application is also the
//! event delivered to listeners, including its structural line change.
use super::*;
use unjw_swing::api::{element_buffer as b, styled};

pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let mut locals = vec![];
    let key = m.name.as_str();
    macro_rules! call {
        ($n:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($n, $k, $d), $n == ELEMENT)?.0)
        };
    }
    match (m.class.as_str(), key) {
        (PLAIN, "createDefaultRoot") => {
            locals.push(PAYLOAD);
            let array = l.classes.load(ELEMENT_ARRAY)?;
            c.extend([
                LocalGet(0),
                RefNull(NULL_REF),
                RefNull(NULL_REF),
                call!(BASE_DOC, "createBranchElement", b::MAKE_BRANCH),
                LocalTee(1),
                I32Const(0),
                I32Const(0),
                LocalGet(0),
                LocalGet(1),
                RefNull(NULL_REF),
                I32Const(0),
                I32Const(1),
                call!(BASE_DOC, "createLeafElement", b::MAKE_LEAF),
                ArrayNewFixed {
                    array_type_index: array,
                    array_size: 1,
                },
                call!(BRANCH, "replace", styled::CHANGED),
                LocalGet(1),
            ]);
        }
        (PLAIN, "getDefaultRootElement") => {
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(BASE_DOC, key, GET_ROOT), false)?
                        .0,
                ),
            ]);
        }
        (PLAIN, "getParagraphElement") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(PLAIN, "getDefaultRootElement", GET_ROOT),
                LocalTee(2),
                LocalGet(2),
                LocalGet(1),
                call!(ELEMENT, "getElementIndex", "(I)I"),
                call!(ELEMENT, "getElement", GET_LINE),
            ]);
        }
        (PLAIN, "insertUpdate" | "removeUpdate") => {
            c.extend([
                LocalGet(0),
                LocalGet(1),
                I32Const(i32::from(key == "insertUpdate")),
                call!(BASE_DOC, "updatePlainLines", UPDATE_LINES),
                LocalGet(0),
                LocalGet(1),
            ]);
            if key == "insertUpdate" {
                c.push(LocalGet(2));
            }
            c.push(Call(
                l.special_call(class, &method(BASE_DOC, key, &m.descriptor), false)?
                    .0,
            ));
        }
        (BASE_DOC, "updatePlainLines") => {
            let event = l.classes.load(EVENT_IMPL)?;
            // 'pendingUnits' holds the prospective text while removeUpdate
            // still sees the original Content. Insertions already have new text.
            locals.extend([PAYLOAD, ValType::I32, ValType::I32]);
            field(
                event,
                slot(l, class, m, EVENT_IMPL, "pendingUnits", "[C")?,
                1,
                &mut c,
            );
            c.extend([
                LocalTee(3),
                RefIsNull,
                If(EMPTY),
                Return,
                End,
                LocalGet(1),
                call!(EVENT_IMPL, "getLength", "()I"),
                LocalSet(4),
                LocalGet(1),
                call!(EVENT_IMPL, "getOffset", "()I"),
                LocalSet(5),
            ]);
            let lines = elements::edited(l, class, m, 3, true, &mut locals, &mut c)?;
            c.extend([
                LocalGet(1),
                cast(event),
                LocalGet(lines),
                store(event, slot(l, class, m, EVENT_IMPL, "lines", OBJ)?),
            ]);
        }
        (BASE_DOC, "removeUpdate") => {} // The base document has no line structure.
        (BASE_DOC, "insertUpdate" | "postRemoveUpdate") => {
            c.extend([LocalGet(0), call!(BASE_DOC, "refreshBidi", "()V")]);
            if key == "insertUpdate" {
                locals.extend([ValType::I32, ValType::I32]);
                let chars = l.classes.load("[C")?;
                c.extend([
                    LocalGet(1),
                    call!(EVENT_IMPL, "getOffset", "()I"),
                    LocalTee(3),
                    LocalGet(1),
                    call!(EVENT_IMPL, "getLength", "()I"),
                    I32Add,
                    LocalSet(4),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(3),
                    LocalGet(4),
                    I32GeU,
                    BrIf(1),
                ]);
                field(
                    class,
                    slot(l, class, m, BASE_DOC, "units", "[C")?,
                    0,
                    &mut c,
                );
                c.extend([
                    cast(chars),
                    LocalGet(3),
                    ArrayGetU(chars),
                    I32Const(255),
                    I32GtU,
                    If(EMPTY),
                    LocalGet(0),
                    literal(l, "multiByte"),
                    I32Const(1),
                    Call(l.call(
                        class,
                        &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                        false,
                    )?),
                    call!(
                        BASE_DOC,
                        "putProperty",
                        "(Ljava/lang/Object;Ljava/lang/Object;)V"
                    ),
                    Br(2),
                    End,
                    LocalGet(3),
                    I32Const(1),
                    I32Add,
                    LocalSet(3),
                    Br(0),
                    End,
                    End,
                ]);
            }
        }
        _ => bail!("unsupported document update {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

fn bool_value<R: Read + Seek>(l: &mut Linker<R>, class: u32) -> Result<Op> {
    Ok(Call(l.call(
        class,
        &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
        false,
    )?))
}
const GET_PROP: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT_PROP: &str = "(Ljava/lang/Object;Ljava/lang/Object;)V";
pub(super) fn initialize<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<Op>,
) -> Result<()> {
    c.extend([
        LocalGet(0),
        literal(l, "i18n"),
        I32Const(0),
        bool_value(l, class)?,
        Call(
            l.virtual_call(class, &method(BASE_DOC, "putProperty", PUT_PROP), false)?
                .0,
        ),
    ]);
    Ok(())
}
fn direction_key<R: Read + Seek>(l: &mut Linker<R>, c: &mut Vec<Op>) {
    let attr = Builtin::Text(crate::wasm::bytecode::text::Class::TextAttribute);
    let ty = l.classes.load_builtin(attr);
    c.extend([
        Call(l.initialize(ty)),
        GlobalGet(l.object_constant(attr, "RUN_DIRECTION").index),
    ]);
}
pub(super) fn property_update<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<Op>,
) -> Result<()> {
    c.push(LocalGet(1));
    direction_key(l, c);
    c.extend([
        RefEq,
        If(EMPTY),
        LocalGet(0),
        literal(l, "i18n"),
        Call(
            l.virtual_call(class, &method(BASE_DOC, "getProperty", GET_PROP), false)?
                .0,
        ),
        I32Const(1),
        bool_value(l, class)?,
        RefEq,
        If(EMPTY),
        LocalGet(0),
        Call(
            l.virtual_call(class, &method(BASE_DOC, "refreshBidi", "()V"), false)?
                .0,
        ),
        End,
        End,
    ]);
    Ok(())
}
pub(super) fn layout<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    tmp: u32,
    c: &mut Vec<Op>,
) -> Result<()> {
    let get = l
        .virtual_call(class, &method(BASE_DOC, "getProperty", GET_PROP), false)?
        .0;
    let boolean = bool_value(l, class)?;
    c.extend([
        LocalGet(0),
        literal(l, "i18n"),
        Call(get),
        I32Const(0),
        boolean.clone(),
        RefEq,
        If(EMPTY),
        LocalGet(0),
    ]);
    direction_key(l, c);
    c.extend([
        Call(get),
        I32Const(1),
        boolean.clone(),
        RefEq,
        If(BlockType::Result(ValType::I32)),
        I32Const(1),
        Else,
        LocalGet(tmp),
        LocalGet(1),
        LocalGet(1),
        LocalGet(tmp + 1),
        I32Add,
        Call(l.call(
            class,
            &method("java/awt/Font", "textRequiresLayout", "([CII)Z"),
            false,
        )?),
        End,
        If(EMPTY),
        LocalGet(0),
        literal(l, "i18n"),
        I32Const(1),
        boolean,
        Call(
            l.virtual_call(class, &method(BASE_DOC, "putProperty", PUT_PROP), false)?
                .0,
        ),
        End,
        End,
    ]);
    Ok(())
}
