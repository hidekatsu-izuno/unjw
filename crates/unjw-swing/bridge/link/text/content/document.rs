//! Bind a document to its Content. The UTF-16 snapshot is retained for line
//! mapping and events; reads, positions and undo go to the storage provider.
use super::*;
use unjw_swing::api::text::content::{
    CONTENT, READ_CHARS,
    document::{CONTEXT_TYPE, INIT_CONTEXT, INIT_DOC},
};

fn data<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<Op>,
) -> Result<()> {
    field(
        class,
        read_slot(l, class, m, BASE_DOC, "data", CONTENT_TYPE)?,
        0,
        c,
    );
    Ok(())
}
fn invoke<R: Read + Seek>(l: &mut Linker<R>, class: u32, key: &str, desc: &str) -> Result<Op> {
    Ok(Call(
        l.virtual_call(class, &method(CONTENT, key, desc), true)?.0,
    ))
}
pub(in super::super) fn refresh<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    c: &mut Vec<Op>,
) -> Result<()> {
    field(
        class,
        read_slot(l, class, m, BASE_DOC, "dataExposed", "Z")?,
        0,
        c,
    );
    c.extend([If(EMPTY), LocalGet(0), cast(class)]);
    data(l, class, m, c)?;
    c.push(I32Const(0));
    data(l, class, m, c)?;
    c.extend([
        invoke(l, class, "length", "()I")?,
        I32Const(1),
        I32Sub,
        invoke(l, class, "getString", READ)?,
        Call(
            l.virtual_call(class, &method(STRING, "toCharArray", "()[C"), false)?
                .0,
        ),
        store(class, slot(l, class, m, BASE_DOC, "units", "[C")?),
        End,
    ]);
    Ok(())
}
pub(in super::super) fn edit<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    insert: bool,
    local: u32,
    c: &mut Vec<Op>,
) -> Result<()> {
    data(l, class, m, c)?;
    c.extend([
        LocalGet(1),
        LocalGet(2),
        if insert {
            invoke(l, class, "insertString", INSERT)?
        } else {
            invoke(l, class, "remove", REMOVE)?
        },
        LocalSet(local),
    ]);
    Ok(())
}
pub(in super::super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let mut locals = vec![];
    let supplied = matches!(m.descriptor.as_str(), INIT_DOC | INIT_CONTEXT);
    match m.name.as_str() {
        "<init>" => {
            let tmp = 1 + l.signature(&m.descriptor)?.params.len() as u32;
            if m.descriptor == INIT_CONTEXT {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    LocalGet(2),
                    store(
                        class,
                        slot(l, class, m, BASE_DOC, "attributeContext", CONTEXT_TYPE)?,
                    ),
                ]);
            }
            locals.push(PAYLOAD);
            super::super::listeners::initialize(l, class, m, tmp, &mut c)?;
            let map = l.allocate(class, "java/util/Hashtable")?;
            let init = l
                .construct(
                    class,
                    &method("java/util/Hashtable", "<init>", "()V"),
                    map,
                    map,
                )?
                .context("document properties")?;
            c.extend([
                l.new_object(map),
                LocalTee(tmp),
                Call(init),
                LocalGet(0),
                cast(class),
                LocalGet(tmp),
                store(
                    class,
                    slot(
                        l,
                        class,
                        m,
                        BASE_DOC,
                        "properties",
                        "Ljava/util/Dictionary;",
                    )?,
                ),
            ]);
            if !supplied {
                let gap = l.allocate(class, GAP)?;
                let ctor = l
                    .construct(class, &method(GAP, "<init>", "()V"), gap, gap)?
                    .context("document gap content")?;
                c.extend([l.new_object(gap), LocalTee(1), Call(ctor)]);
            }
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, slot(l, class, m, BASE_DOC, "data", CONTENT_TYPE)?),
            ]);
            if supplied {
                c.extend([
                    LocalGet(0),
                    cast(class),
                    I32Const(1),
                    store(class, slot(l, class, m, BASE_DOC, "dataExposed", "Z")?),
                ]);
                refresh(l, class, m, &mut c)?;
            } else {
                let chars = l.classes.load("[C")?;
                c.extend([
                    LocalGet(0),
                    cast(class),
                    I32Const(0),
                    l.new_array(chars),
                    store(class, slot(l, class, m, BASE_DOC, "units", "[C")?),
                ]);
            }
            super::super::plain::initialize(l, class, &mut c)?;
        }
        "getContent" => {
            c.extend([
                LocalGet(0),
                cast(class),
                I32Const(1),
                store(class, slot(l, class, m, BASE_DOC, "dataExposed", "Z")?),
            ]);
            data(l, class, m, &mut c)?;
        }
        "getLength" => {
            data(l, class, m, &mut c)?;
            c.extend([invoke(l, class, "length", "()I")?, I32Const(1), I32Sub]);
        }
        "createPosition" => {
            data(l, class, m, &mut c)?;
            c.extend([LocalGet(1), invoke(l, class, "createPosition", CREATE_POS)?]);
        }
        "getText" => {
            let segment = m.descriptor == READ_CHARS;
            locals.push(PAYLOAD);
            c.extend([LocalGet(2), I32Const(0), I32LtS, If(EMPTY)]);
            bad_location(
                l,
                class,
                if segment { 4 } else { 3 },
                "Length must be positive",
                2,
                &mut c,
            )?;
            c.push(End);
            data(l, class, m, &mut c)?;
            c.extend([LocalGet(1), LocalGet(2)]);
            if segment {
                c.extend([LocalGet(3), invoke(l, class, "getChars", READ_CHARS)?]);
            } else {
                c.push(invoke(l, class, "getString", READ)?);
            }
        }
        _ => bail!("unknown content-backed document operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
