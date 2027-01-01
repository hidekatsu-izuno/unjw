//! Structural editing uses the document's content and undo event. Element
//! factories and the three buffer update hooks remain virtual.
use super::*;
use unjw_swing::api::{
    attributes::PARENT,
    element_buffer as b,
    element_cursor::NODE,
    element_spec::SPEC,
    html_structure::{INIT_BRANCH, INIT_LEAF},
    styled::{self, DOC, SECTION},
    text::{BASE_DOC, BRANCH, ELEMENT, ELEMENT_ARRAY, GET_LINE, LEAF},
};
const E: BlockType = BlockType::Empty;
const I: ValType = ValType::I32;
const SB: &str = "java/lang/StringBuilder";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($key:expr,$sig:expr) => {
            field(class, read_slot(l, class, m, n, $key, $sig)?, 0, &mut c)
        };
    }
    macro_rules! put {($key:expr,$sig:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,n,$key,$sig)?)])}}
    macro_rules! call {
        ($owner:expr,$key:expr,$sig:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $sig), $owner == ELEMENT)?
                    .0,
            )
        };
    }
    macro_rules! new {($ty:expr,$sig:expr,$id:expr $(,$v:expr)*)=>{{
let ty=l.allocate(class,$ty)?;
let init=l.construct(class,&method($ty,"<init>",$sig),ty,ty)?.context("styled element")?;
c.extend([Call(l.initialize(ty)),l.new_object(ty),LocalTee($id),$($v,)*Call(init)]);
}}}
    macro_rules! chars {
        () => {{
            let array = l.classes.load("[C")?;
            c.extend([I32Const(0), l.new_array(array)]);
        }};
    }
    match (n, k) {
        (BASE_DOC, "createBranchElement") => {
            locals.push(PAYLOAD);
            new!(
                BRANCH,
                INIT_BRANCH,
                3,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2)
            );
            c.push(LocalGet(3));
        }
        (BASE_DOC, "createLeafElement") => {
            locals.push(PAYLOAD);
            new!(
                LEAF,
                INIT_LEAF,
                5,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4)
            );
            c.push(LocalGet(5));
        }
        (b::BUFFER, "<init>") => {
            put!("document", b::OWNER, LocalGet(1));
            put!("root", NODE, LocalGet(2));
        }
        (b::BUFFER, "getRootElement") => get!("root", NODE),
        (b::BUFFER, "clone") => {
            locals.extend([PAYLOAD, PAYLOAD, I, I]);
            let arr = l.classes.load(ELEMENT_ARRAY)?;
            c.extend([LocalGet(2), call!(ELEMENT, "isLeaf", "()Z"), If(E)]);
            get!("document", b::OWNER);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(ELEMENT, "getAttributes", PARENT),
                LocalGet(2),
                call!(ELEMENT, "getStartOffset", "()I"),
                LocalGet(2),
                call!(ELEMENT, "getEndOffset", "()I"),
                call!(BASE_DOC, "createLeafElement", b::MAKE_LEAF),
                Return,
                End,
            ]);
            get!("document", b::OWNER);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                call!(ELEMENT, "getAttributes", PARENT),
                call!(BASE_DOC, "createBranchElement", b::MAKE_BRANCH),
                LocalSet(3),
                LocalGet(2),
                call!(ELEMENT, "getElementCount", "()I"),
                LocalTee(5),
                l.new_array(arr),
                LocalSet(4),
                Block(E),
                Loop(E),
                LocalGet(6),
                LocalGet(5),
                I32GeU,
                BrIf(1),
                LocalGet(4),
                cast(arr),
                LocalGet(6),
                LocalGet(0),
                LocalGet(3),
                LocalGet(2),
                LocalGet(6),
                call!(ELEMENT, "getElement", GET_LINE),
                call!(b::BUFFER, "clone", b::CLONE),
                ArraySet(arr),
                LocalGet(6),
                I32Const(1),
                I32Add,
                LocalSet(6),
                Br(0),
                End,
                End,
                LocalGet(3),
                I32Const(0),
                I32Const(0),
                LocalGet(4),
                call!(BRANCH, "replace", styled::CHANGED),
                LocalGet(3),
            ]);
        }
        (SECTION, "<init>") => {
            let base = l.classes.load(BRANCH)?;
            let init = l
                .construct(class, &method(BRANCH, "<init>", INIT_BRANCH), base, class)?
                .context("section branch")?;
            let arr = l.classes.load(ELEMENT_ARRAY)?;
            c.extend([
                LocalGet(0),
                LocalGet(1),
                RefNull(NULL_REF),
                RefNull(NULL_REF),
                Call(init),
            ]);
            put!("elements", ELEMENT_ARRAY, I32Const(0), l.new_array(arr));
        }
        (DOC, "createRunRoot") => c.extend([LocalGet(0), call!(DOC, "createDefaultRoot", b::ROOT)]),
        (DOC, "createDefaultRoot") => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD]);
            let arr = l.classes.load(ELEMENT_ARRAY)?;
            new!(SECTION, b::SECTION_CTOR, 1, LocalGet(0));
            c.extend([
                LocalGet(0),
                LocalGet(1),
                RefNull(NULL_REF),
                call!(BASE_DOC, "createBranchElement", b::MAKE_BRANCH),
                LocalSet(2),
                LocalGet(0),
                LocalGet(2),
                RefNull(NULL_REF),
                I32Const(0),
                LocalGet(0),
                call!(BASE_DOC, "getLength", "()I"),
                I32Const(1),
                I32Add,
                call!(BASE_DOC, "createLeafElement", b::MAKE_LEAF),
                LocalSet(3),
                LocalGet(2),
                I32Const(0),
                I32Const(0),
                LocalGet(3),
                ArrayNewFixed {
                    array_type_index: arr,
                    array_size: 1,
                },
                call!(BRANCH, "replace", styled::CHANGED),
            ]);
            let section = l.classes.load(SECTION)?;
            c.extend([
                LocalGet(1),
                cast(section),
                LocalGet(2),
                ArrayNewFixed {
                    array_type_index: arr,
                    array_size: 1,
                },
                store(
                    section,
                    slot(l, class, m, SECTION, "elements", ELEMENT_ARRAY)?,
                ),
                LocalGet(1),
                cast(section),
                LocalGet(3),
                call!(ELEMENT, "getEndOffset", "()I"),
                store(section, slot(l, class, m, SECTION, "to", "I")?),
                LocalGet(1),
            ]);
        }
        (DOC, "create" | "insert") => {
            let create = k == "create";
            let specs = if create { 1 } else { 2 };
            if !create {
                c.extend([LocalGet(specs), RefIsNull, If(E), Return, End]);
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
            if create {
                c.extend([
                    LocalGet(0),
                    I32Const(0),
                    LocalGet(0),
                    call!(BASE_DOC, "getLength", "()I"),
                    call!(BASE_DOC, "remove", "(II)V"),
                ]);
            }
            c.extend([
                LocalGet(0),
                if create { I32Const(0) } else { LocalGet(1) },
                LocalGet(specs),
                call!(DOC, "insertSpecs", b::INSERT_SPECS),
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
        (DOC, "insertSpecs") => {
            let arr = l.classes.load(b::SPECS)?;
            locals.extend([PAYLOAD, I, PAYLOAD]);
            new!(SB, "()V", 3);
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(4),
                LocalGet(2),
                cast(arr),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(2),
                cast(arr),
                LocalGet(4),
                ArrayGet(arr),
                LocalTee(5),
                call!(SPEC, "getLength", "()I"),
                I32Const(0),
                I32GtS,
                If(E),
                LocalGet(3),
                LocalGet(5),
                call!(SPEC, "getArray", "()[C"),
                LocalGet(5),
                call!(SPEC, "getOffset", "()I"),
                LocalGet(5),
                call!(SPEC, "getLength", "()I"),
                call!(SB, "append", "([CII)Ljava/lang/StringBuilder;"),
                Drop,
                End,
                LocalGet(4),
                I32Const(1),
                I32Add,
                LocalSet(4),
                Br(0),
                End,
                End,
                LocalGet(3),
                call!(SB, "length", "()I"),
                If(E),
                LocalGet(0),
                LocalGet(1),
                LocalGet(3),
                call!(SB, "toString", "()Ljava/lang/String;"),
                RefNull(NULL_REF),
                LocalGet(2),
                call!(BASE_DOC, "handleElementSpecs", b::WITH_TEXT),
                End,
            ]);
        }
        (DOC, "applyElementSpecs") => {
            get!("buffer", b::BUFFER_REF);
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                LocalGet(4),
                call!(b::BUFFER, "insert", b::INSERT),
            ]);
        }
        (b::BUFFER, "insert" | "remove" | "change") => {
            if k == "insert" {
                c.extend([LocalGet(2), I32Eqz, If(E), Return, End]);
            }
            put!("offset", "I", LocalGet(1));
            put!("length", "I", LocalGet(2));
            put!(
                "event",
                styled::EVENT,
                LocalGet(if k == "insert" { 4 } else { 3 })
            );
            c.push(LocalGet(0));
            if k == "insert" {
                c.push(LocalGet(3));
            }
            c.push(call!(
                b::BUFFER,
                &format!("{k}Update"),
                if k == "insert" { b::FROM_SPECS } else { "()V" }
            ));
            put!("event", styled::EVENT, RefNull(NULL_REF));
        }
        (b::BUFFER, "insertUpdate") => {
            // The content has already been inserted as one edit. Apply character and
            // paragraph styles before firing the original document event.
            let arr = l.classes.load(b::SPECS)?;
            locals.extend([I, I, PAYLOAD, I, PAYLOAD, I]);
            get!("offset", "I");
            c.push(LocalSet(2));
            c.extend([
                Block(E),
                Loop(E),
                LocalGet(3),
                LocalGet(1),
                cast(arr),
                ArrayLen,
                I32GeU,
                BrIf(1),
                LocalGet(1),
                cast(arr),
                LocalGet(3),
                ArrayGet(arr),
                LocalTee(4),
                call!(SPEC, "getLength", "()I"),
                LocalSet(5),
                LocalGet(4),
                call!(SPEC, "getAttributes", PARENT),
                LocalSet(6),
                LocalGet(4),
                call!(SPEC, "getType", "()S"),
                LocalSet(7),
                LocalGet(6),
                RefIsNull,
                I32Eqz,
                LocalGet(7),
                I32Const(2),
                I32Ne,
                I32And,
                If(E),
            ]);
            get!("document", b::OWNER);
            c.extend([
                LocalGet(7),
                I32Const(1),
                I32Eq,
                If(BlockType::Result(I)),
                I32Const(4),
                Else,
                I32Const(3),
                End,
                LocalGet(2),
                LocalGet(5),
                LocalGet(6),
                I32Const(1),
            ]);
            chars!();
            c.extend([
                call!(DOC, "updateRuns", styled::INSERT),
                End,
                LocalGet(2),
                LocalGet(5),
                I32Add,
                LocalSet(2),
                LocalGet(3),
                I32Const(1),
                I32Add,
                LocalSet(3),
                Br(0),
                End,
                End,
            ]);
        }
        (b::BUFFER, "removeUpdate" | "changeUpdate") => {
            get!("document", b::OWNER);
            c.push(I32Const(if k == "removeUpdate" { 2 } else { 6 }));
            get!("offset", "I");
            get!("length", "I");
            c.extend([RefNull(NULL_REF), I32Const(0)]);
            chars!();
            c.push(call!(DOC, "updateRuns", styled::INSERT));
        }
        _ => bail!("unknown styled buffer operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
