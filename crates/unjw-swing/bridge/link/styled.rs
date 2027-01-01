//! Guest element objects and virtual callbacks for the Rust run editor.
use super::*;
use unjw_swing::api::{
    attributes::{ALL, ATTR, HAS, PARENT, SET, SIMPLE},
    element_cursor::NODE,
    style_context::{CONTEXT, CT, GET_STYLE, STYLE_API},
    styled::{CREATE, DELEGATE, DOC, INSERT, MERGE, PARA, RUN, SECTION},
    text::{
        ABSTRACT_ELEMENT, BASE_DOC, CALLBACK, ELEMENT, ELEMENT_ARRAY, EVENT_IMPL, EVENT_INIT,
        EVENT_KIND, GET_LINE, GET_ROOT, OBJ,
    },
};
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    let k = m.name.as_str();
    let d = m.descriptor.as_str();
    let owner = m.class.as_str();
    let next = 1 + l.signature(d)?.params.len() as u32;
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, owner, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put{($key:expr,$ty:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,owner,$key,$ty)?)])}}
    macro_rules! vf {
        ($t:expr,$name:expr,$sig:expr) => {
            l.virtual_call(
                class,
                &method($t, $name, $sig),
                matches!($t, ATTR | ELEMENT),
            )?
            .0
        };
    }
    macro_rules! call {
        ($t:expr,$name:expr,$sig:expr) => {
            Call(vf!($t, $name, $sig))
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! empty_chars {
        () => {{
            let chars = l.classes.load("[C")?;
            c.extend([I32Const(0), l.new_array(chars)]);
        }};
    }
    if owner != DOC {
        let array = l.classes.load(ELEMENT_ARRAY)?;
        match k {
            "getName" => c.push(lit!("section")),
            "getStartOffset" => get!("from", "I"),
            "getEndOffset" => get!("to", "I"),
            "getElementCount" => {
                get!("elements", ELEMENT_ARRAY);
                c.extend([cast(array), ArrayLen]);
            }
            "getElement" => {
                c.extend([LocalGet(1), I32Const(0), I32LtS, If(E)]);
                throw(Builtin::ArrayIndexOutOfBoundsException, l, &mut c);
                c.push(End);
                c.push(LocalGet(1));
                get!("elements", ELEMENT_ARRAY);
                c.extend([
                    cast(array),
                    ArrayLen,
                    I32GeU,
                    If(E),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
                get!("elements", ELEMENT_ARRAY);
                c.extend([cast(array), LocalGet(1), ArrayGet(array)]);
            }
            "getElementIndex" => {
                locals.extend([ValType::I32, ValType::I32]);
                c.extend([
                    LocalGet(0),
                    call!(owner, "getElementCount", "()I"),
                    I32Const(1),
                    I32Sub,
                    LocalSet(3),
                    Block(E),
                    Loop(E),
                    LocalGet(2),
                    LocalGet(3),
                    I32GeS,
                    BrIf(1),
                    LocalGet(0),
                    LocalGet(2),
                    call!(owner, "getElement", GET_LINE),
                    call!(ELEMENT, "getEndOffset", "()I"),
                    LocalGet(1),
                    I32GtS,
                    BrIf(1),
                    LocalGet(2),
                    I32Const(1),
                    I32Add,
                    LocalSet(2),
                    Br(0),
                    End,
                    End,
                    LocalGet(2),
                ]);
            }
            _ => bail!("unknown styled element {m:?}"),
        }
    } else {
        match k {
            "<init>" => {
                let base = l.classes.load(BASE_DOC)?;
                let supplied = next == 3;
                use unjw_swing::api::text::content::{GAP, document::INIT_CONTEXT};
                let ctor = l
                    .construct(
                        class,
                        &method(BASE_DOC, "<init>", INIT_CONTEXT),
                        base,
                        class,
                    )?
                    .context("styled document context")?;
                locals.extend([PAYLOAD, PAYLOAD]);
                if d == "()V" {
                    let ctx = l.allocate(class, CONTEXT)?;
                    let init = l
                        .construct(class, &method(CONTEXT, "<init>", "()V"), ctx, ctx)?
                        .context("style context")?;
                    c.extend([l.new_object(ctx), LocalTee(1), Call(init)]);
                }
                let gap_local = next + 1;
                if !supplied {
                    let gap = l.allocate(class, GAP)?;
                    let init = l
                        .construct(class, &method(GAP, "<init>", "(I)V"), gap, gap)?
                        .context("styled gap content")?;
                    c.extend([
                        l.new_object(gap),
                        LocalTee(gap_local),
                        I32Const(4096),
                        Call(init),
                    ]);
                }
                c.extend([
                    LocalGet(0),
                    LocalGet(if supplied { 1 } else { gap_local }),
                    LocalGet(if supplied { 2 } else { 1 }),
                    Call(ctor),
                ]);
                put!("styles", CT, LocalGet(if supplied { 2 } else { 1 }));
                use unjw_swing::api::element_buffer as buffer;
                put!(
                    "section",
                    NODE,
                    LocalGet(0),
                    call!(DOC, "createRunRoot", buffer::ROOT)
                );
                let ty = l.allocate(class, buffer::BUFFER)?;
                let init = l
                    .construct(
                        class,
                        &method(buffer::BUFFER, "<init>", buffer::CTOR),
                        ty,
                        ty,
                    )?
                    .context("document element buffer")?;
                c.extend([l.new_object(ty), LocalTee(next), LocalGet(0)]);
                get!("section", NODE);
                c.push(Call(init));
                put!("buffer", buffer::BUFFER_REF, LocalGet(next));
                let ty = l.allocate(class, SIMPLE)?;
                let init = l
                    .construct(class, &method(SIMPLE, "<init>", "()V"), ty, ty)?
                    .context("logical style")?;
                c.extend([
                    l.new_object(ty),
                    LocalTee(next),
                    Call(init),
                    LocalGet(next),
                    LocalGet(0),
                    lit!("default"),
                    call!(DOC, "getStyle", GET_STYLE),
                    call!(SIMPLE, "setResolveParent", ALL),
                    LocalGet(0),
                    I32Const(0),
                    I32Const(0),
                    I32Const(0),
                    LocalGet(next),
                    I32Const(0),
                ]);
                empty_chars!();
                c.push(call!(DOC, "updateRuns", INSERT));
            }
            _ if DELEGATE.contains(&(k, d)) => {
                get!("styles", CT);
                c.extend((1..next).map(LocalGet));
                c.push(call!(CONTEXT, k, d));
            }
            "removeElement" => {
                use unjw_swing::api::text::{GET_DOC, READ};
                locals.extend([ValType::I32, ValType::I32, ValType::I32]);
                macro_rules! reject {
                    ($msg:expr) => {{
                        c.push(If(E));
                        exceptions::throw_new_with_message(
                            l.exception(Builtin::IllegalArgumentException),
                            lit!($msg),
                            &mut c,
                        );
                        c.push(End);
                    }};
                }
                c.extend([
                    LocalGet(1),
                    call!(ELEMENT, "getDocument", GET_DOC),
                    LocalGet(0),
                    RefEq,
                    I32Eqz,
                ]);
                reject!("element doesn't belong to document");
                c.extend([
                    LocalGet(1),
                    call!(ELEMENT, "getParentElement", GET_ROOT),
                    RefIsNull,
                ]);
                reject!("can't remove the root element");
                c.extend([
                    LocalGet(1),
                    call!(ELEMENT, "getStartOffset", "()I"),
                    LocalSet(2),
                    LocalGet(1),
                    call!(ELEMENT, "getEndOffset", "()I"),
                    LocalTee(3),
                    LocalGet(0),
                    call!(BASE_DOC, "getLength", "()I"),
                    LocalTee(4),
                    I32GtS,
                    If(E),
                    LocalGet(2),
                    I32Const(0),
                    I32LeS,
                ]);
                reject!("can't remove the whole content");
                // Keep the implicit final newline. If the last paragraph goes
                // away, the separator before it goes away with it.
                c.extend([
                    LocalGet(4),
                    LocalSet(3),
                    LocalGet(0),
                    LocalGet(2),
                    I32Const(1),
                    I32Sub,
                    I32Const(1),
                    call!(BASE_DOC, "getText", READ),
                    I32Const(0),
                    call!("java/lang/String", "charAt", "(I)C"),
                    I32Const(10),
                    I32Eq,
                    If(E),
                    LocalGet(2),
                    I32Const(1),
                    I32Sub,
                    LocalSet(2),
                    End,
                    End,
                    LocalGet(0),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(2),
                    I32Sub,
                    call!(BASE_DOC, "remove", "(II)V"),
                ]);
            }
            "getDefaultRootElement" => get!("section", NODE),
            "getParagraphElement" | "getCharacterElement" => {
                locals.push(PAYLOAD);
                get!("section", NODE);
                for _ in 0..if k == "getParagraphElement" { 1 } else { 2 } {
                    c.extend([
                        LocalTee(2),
                        LocalGet(2),
                        LocalGet(1),
                        call!(ELEMENT, "getElementIndex", "(I)I"),
                        call!(ELEMENT, "getElement", GET_LINE),
                    ]);
                }
            }
            "getLogicalStyle" => {
                locals.push(PAYLOAD);
                let style = l.classes.load(STYLE_API)?;
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(DOC, "getParagraphElement", GET_LINE),
                    call!(ATTR, "getResolveParent", PARENT),
                    LocalTee(2),
                ]);
                l.type_test(style, &mut c);
                c.extend([
                    If(BlockType::Result(PAYLOAD)),
                    LocalGet(2),
                    Else,
                    RefNull(NULL_REF),
                    End,
                ]);
            }
            "mergeStyles" => {
                locals.push(PAYLOAD);
                let ty = l.allocate(class, SIMPLE)?;
                let init = l
                    .construct(class, &method(SIMPLE, "<init>", "()V"), ty, ty)?
                    .context("attribute set")?;
                c.extend([
                    l.new_object(ty),
                    LocalTee(4),
                    Call(init),
                    LocalGet(3),
                    I32Eqz,
                    If(E),
                    LocalGet(4),
                    LocalGet(1),
                    call!(SIMPLE, "addAttributes", ALL),
                    End,
                    LocalGet(2),
                    RefIsNull,
                    I32Eqz,
                    If(E),
                    LocalGet(4),
                    LocalGet(2),
                    call!(SIMPLE, "addAttributes", ALL),
                    End,
                    LocalGet(4),
                ]);
            }
            "createNode" => {
                locals.push(PAYLOAD);
                let array = l.classes.load(ELEMENT_ARRAY)?;
                for (n, name) in [SECTION, PARA, RUN].into_iter().enumerate() {
                    let id = l.allocate(class, name)?;
                    if n == 0 {
                        c.extend([
                            LocalGet(6),
                            I32Const(0),
                            I32LtS,
                            If(E),
                            LocalGet(1),
                            LocalSet(7),
                        ]);
                    } else {
                        if n == 1 {
                            c.extend([LocalGet(5), I32Const(0), I32GeS, If(E)]);
                        }
                        let parent = if n == 1 { SECTION } else { PARA };
                        let p = l.classes.load(parent)?;
                        field(
                            p,
                            read_slot(l, class, m, parent, "elements", ELEMENT_ARRAY)?,
                            1,
                            &mut c,
                        );
                        c.extend([
                            cast(array),
                            LocalGet(6),
                            l.new_object(id),
                            LocalTee(7),
                            ArraySet(array),
                        ]);
                    }
                    for (key, ty, arg) in [
                        ("document", OBJ, 0),
                        ("parent", OBJ, 1),
                        ("attributes", SET, 2),
                    ] {
                        if n == 0 && key != "document" {
                            continue;
                        }
                        c.extend([
                            LocalGet(7),
                            cast(id),
                            LocalGet(arg),
                            store(id, slot(l, class, m, ABSTRACT_ELEMENT, key, ty)?),
                        ]);
                    }
                    for (key, arg) in [("from", 3), ("to", 4)] {
                        c.extend([
                            LocalGet(7),
                            cast(id),
                            LocalGet(arg),
                            store(id, slot(l, class, m, name, key, "I")?),
                        ]);
                    }
                    if n < 2 {
                        c.extend([
                            LocalGet(7),
                            cast(id),
                            LocalGet(5),
                            l.new_array(array),
                            store(id, slot(l, class, m, name, "elements", ELEMENT_ARRAY)?),
                            LocalGet(7),
                            Return,
                            End,
                        ]);
                    }
                }
                c.push(LocalGet(7));
            }
            "insertUpdate" | "removeUpdate" => {
                // Insertions receive the updated UTF-16 snapshot on their
                // event. Removal is delegated to the overridable element buffer.
                let parent = Call(l.special_call(class, &method(BASE_DOC, k, d), false)?.0);
                if k == "insertUpdate" {
                    let event = l.classes.load(EVENT_IMPL)?;
                    locals.push(PAYLOAD);
                    field(
                        event,
                        read_slot(l, class, m, EVENT_IMPL, "pendingUnits", "[C")?,
                        1,
                        &mut c,
                    );
                    c.extend([
                        LocalTee(3),
                        RefIsNull,
                        I32Eqz,
                        If(E),
                        LocalGet(0),
                        I32Const(1),
                        LocalGet(1),
                        call!(EVENT_IMPL, "getOffset", "()I"),
                        LocalGet(1),
                        call!(EVENT_IMPL, "getLength", "()I"),
                        LocalGet(2),
                        I32Const(0),
                        LocalGet(3),
                        call!(DOC, "updateRuns", INSERT),
                        End,
                        LocalGet(0),
                        LocalGet(1),
                        LocalGet(2),
                        parent,
                    ]);
                } else {
                    use unjw_swing::api::element_buffer as b;
                    c.extend([LocalGet(0), LocalGet(1), parent]);
                    get!("buffer", b::BUFFER_REF);
                    c.extend([
                        LocalGet(1),
                        call!(EVENT_IMPL, "getOffset", "()I"),
                        LocalGet(1),
                        call!(EVENT_IMPL, "getLength", "()I"),
                        LocalGet(1),
                        call!(b::BUFFER, "remove", b::CHANGE),
                    ]);
                }
            }
            "updateRuns" => {
                let chars = l.classes.load("[C")?;
                c.push(LocalGet(0));
                get!("section", NODE);
                c.extend([
                    LocalGet(4),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    LocalGet(5),
                    LocalGet(6),
                    cast(chars),
                    RefFunc(vf!(ELEMENT, "getElementCount", "()I")),
                    RefFunc(vf!(ELEMENT, "getElement", GET_LINE)),
                    RefFunc(vf!(ELEMENT, "getEndOffset", "()I")),
                    RefFunc(vf!(ATTR, "copyAttributes", PARENT)),
                    RefFunc(vf!(ATTR, "isEqual", HAS)),
                    RefFunc(vf!(DOC, "mergeStyles", MERGE)),
                    RefFunc(vf!(DOC, "createNode", CREATE)),
                    Call(l.import(Import::SwingStyledRuns)),
                ]);
            }
            "setLogicalStyle" | "setCharacterAttributes" | "setParagraphAttributes" => {
                let logical = k == "setLogicalStyle";
                if k == "setCharacterAttributes" {
                    c.extend([LocalGet(2), I32Eqz, If(E), Return, End]);
                }
                let unlock = call!(BASE_DOC, "writeUnlock", "()V");
                c.extend([
                    LocalGet(0),
                    call!(BASE_DOC, "writeLock", "()V"),
                    Block(E),
                    Block(BlockType::Result(PAYLOAD)),
                    TryTable(
                        E,
                        std::borrow::Cow::Borrowed(&[wasm_encoder::Catch::One {
                            tag: exceptions::TAG,
                            label: 0,
                        }]),
                    ),
                ]);
                let saved = next;
                locals.push(PAYLOAD);
                c.extend([
                    LocalGet(0),
                    call!(DOC, "snapshot", unjw_swing::api::styled::SNAPSHOT),
                    LocalSet(saved),
                ]);
                if logical {
                    locals.push(PAYLOAD);
                    c.extend([
                        LocalGet(0),
                        I32Const(5),
                        LocalGet(1),
                        I32Const(0),
                        RefNull(NULL_REF),
                        I32Const(0),
                    ]);
                    empty_chars!();
                    c.push(call!(DOC, "updateRuns", INSERT));
                    c.extend([
                        LocalGet(0),
                        LocalGet(1),
                        call!(DOC, "getParagraphElement", GET_LINE),
                        LocalTee(4),
                        LocalGet(2),
                        call!(ABSTRACT_ELEMENT, "setResolveParent", ALL),
                        LocalGet(0),
                        LocalGet(4),
                        call!(ELEMENT, "getStartOffset", "()I"),
                        LocalGet(4),
                        call!(ELEMENT, "getEndOffset", "()I"),
                        LocalGet(4),
                        call!(ELEMENT, "getStartOffset", "()I"),
                        I32Sub,
                    ]);
                } else {
                    c.extend([
                        LocalGet(0),
                        I32Const(if k == "setCharacterAttributes" { 3 } else { 4 }),
                        LocalGet(1),
                        LocalGet(2),
                        LocalGet(3),
                        LocalGet(4),
                    ]);
                    empty_chars!();
                    c.extend([
                        call!(DOC, "updateRuns", INSERT),
                        LocalGet(0),
                        LocalGet(1),
                        LocalGet(2),
                    ]);
                }
                c.extend([
                    LocalGet(saved),
                    call!(DOC, "changed", unjw_swing::api::styled::CHANGED),
                    Br(2),
                    End,
                    Unreachable,
                    End,
                    LocalGet(0),
                    unlock.clone(),
                    Throw(exceptions::TAG),
                    End,
                    LocalGet(0),
                    unlock,
                ]);
            }
            "snapshot" => {
                let section = l.classes.load(SECTION)?;
                get!("section", NODE);
                c.extend([
                    cast(section),
                    W::StructGet {
                        struct_type_index: section,
                        field_index: read_slot(l, class, m, SECTION, "elements", ELEMENT_ARRAY)?,
                    },
                ]);
            }
            "swapRuns" => {
                locals.extend([PAYLOAD, PAYLOAD]);
                let section = l.classes.load(SECTION)?;
                let event = l.classes.load(EVENT_IMPL)?;
                let saved = slot(l, class, m, EVENT_IMPL, "savedRuns", ELEMENT_ARRAY)?;
                let elements = slot(l, class, m, SECTION, "elements", ELEMENT_ARRAY)?;
                get!("section", NODE);
                c.push(LocalSet(2));
                field(section, elements, 2, &mut c);
                c.push(LocalSet(3));
                c.extend([LocalGet(2), cast(section)]);
                field(event, saved, 1, &mut c);
                c.extend([
                    store(section, elements),
                    LocalGet(1),
                    cast(event),
                    LocalGet(3),
                    store(event, saved),
                    LocalGet(2),
                    cast(section),
                    LocalGet(0),
                    call!(BASE_DOC, "getLength", "()I"),
                    I32Const(1),
                    I32Add,
                    store(section, slot(l, class, m, SECTION, "to", "I")?),
                ]);
            }
            "changed" => {
                use unjw_swing::api::undo::{UNDO_CALLBACK, UNDO_EVENT, UNDO_INIT};
                locals.extend([PAYLOAD, PAYLOAD]);
                let ue = l.allocate(class, UNDO_EVENT)?;
                let undo = l
                    .construct(class, &method(UNDO_EVENT, "<init>", UNDO_INIT), ue, ue)?
                    .context("style history")?;
                let kind = l.classes.load(EVENT_KIND)?;
                let idx = super::text::event_type(l, class, m, "CHANGE")?;
                let event = l.allocate(class, EVENT_IMPL)?;
                let init = l
                    .construct(
                        class,
                        &method(EVENT_IMPL, "<init>", EVENT_INIT),
                        event,
                        event,
                    )?
                    .context("changed event")?;
                c.extend([
                    Call(l.initialize(kind)),
                    l.new_object(event),
                    LocalTee(4),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    GlobalGet(idx),
                    Call(init),
                    LocalGet(4),
                    call!(unjw_swing::api::undo::COMPOUND, "end", "()V"),
                    LocalGet(0),
                    LocalGet(4),
                    call!(BASE_DOC, "fireChangedUpdate", CALLBACK),
                    LocalGet(4),
                    cast(event),
                    LocalGet(3),
                    store(
                        event,
                        slot(l, class, m, EVENT_IMPL, "savedRuns", ELEMENT_ARRAY)?,
                    ),
                    l.new_object(ue),
                    LocalTee(5),
                    LocalGet(0),
                    LocalGet(4),
                    Call(undo),
                    LocalGet(0),
                    LocalGet(5),
                    call!(BASE_DOC, "fireUndoableEditUpdate", UNDO_CALLBACK),
                ]);
            }
            _ => bail!("unknown styled document method {m:?}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
