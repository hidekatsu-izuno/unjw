//! Maintain the second root independently from the plain or styled tree.
//! Direction overrides can come from paragraph attributes or the document.
use super::*;
use unjw_swing::api::{
    attributes as a, document_roots as roots,
    html_structure::{INIT_BRANCH, INIT_LEAF},
    styled::CHANGED,
    text::{BASE_DOC, BRANCH, ELEMENT, ELEMENT_ARRAY, GET_LINE, GET_ROOT, LEAF},
};
const E: BlockType = BlockType::Empty;
const DIRECTION: &str = "java/awt/font/TextAttribute";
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
    macro_rules! vf {
        ($owner:expr,$key:expr,$sig:expr) => {
            l.virtual_call(
                class,
                &method($owner, $key, $sig),
                matches!($owner, ELEMENT | a::ATTR),
            )?
            .0
        };
    }
    macro_rules! call {
        ($owner:expr,$key:expr,$sig:expr) => {
            Call(vf!($owner, $key, $sig))
        };
    }
    macro_rules! new {($ty:expr,$sig:expr,$id:expr $(,$v:expr)*)=>{{
let ty=l.allocate(class,$ty)?;
let init=l.construct(class,&method($ty,"<init>",$sig),ty,ty)?.context("document root")?;
c.extend([Call(l.initialize(ty)),l.new_object(ty),LocalTee($id),$($v,)*Call(init)]);
}}}
    match (n, k) {
        (roots::ROOT | roots::RUN, "getName") => {
            let value = if n == roots::RUN {
                "bidi level"
            } else {
                "bidi root"
            };
            c.push(Call(
                l.string_literal(&value.encode_utf16().collect::<Vec<_>>())
                    .1,
            ));
        }
        (roots::ROOT | roots::RUN, "<init>") => {
            let leaf = n == roots::RUN;
            let base = if leaf { LEAF } else { BRANCH };
            let ty = l.classes.load(base)?;
            let init = l
                .construct(
                    class,
                    &method(base, "<init>", if leaf { INIT_LEAF } else { INIT_BRANCH }),
                    ty,
                    class,
                )?
                .context("bidi element")?;
            if leaf {
                locals.push(PAYLOAD);
                new!(a::SIMPLE, "()V", 6);
                c.extend([
                    LocalGet(6),
                    LocalGet(5),
                    Call(l.call(
                        class,
                        &method(
                            a::STYLE,
                            "setBidiLevel",
                            "(Ljavax/swing/text/MutableAttributeSet;I)V",
                        ),
                        false,
                    )?),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(6),
                    LocalGet(3),
                    LocalGet(4),
                    Call(init),
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    RefNull(NULL_REF),
                    RefNull(NULL_REF),
                    Call(init),
                ]);
            }
        }
        (BASE_DOC, "getDocumentProperties") => {
            locals.push(PAYLOAD);
            get!("properties", roots::DICT);
            c.extend([LocalTee(1), RefIsNull, If(E)]);
            new!("java/util/Hashtable", "()V", 1);
            put!("properties", roots::DICT, LocalGet(1));
            c.extend([End, LocalGet(1)]);
        }
        (BASE_DOC, "setDocumentProperties") => put!("properties", roots::DICT, LocalGet(1)),
        (BASE_DOC, "getRootElements") => {
            let arr = l.classes.load(ELEMENT_ARRAY)?;
            c.extend([
                LocalGet(0),
                call!(BASE_DOC, "getDefaultRootElement", GET_ROOT),
                LocalGet(0),
                call!(BASE_DOC, "getBidiRootElement", GET_ROOT),
                ArrayNewFixed {
                    array_type_index: arr,
                    array_size: 2,
                },
            ]);
        }
        (BASE_DOC, "getBidiRootElement") => {
            locals.push(PAYLOAD);
            get!("bidiRoot", roots::ROOT_REF);
            c.extend([RefIsNull, If(E)]);
            new!(roots::ROOT, roots::ROOT_INIT, 1, LocalGet(0));
            put!("bidiRoot", roots::ROOT_REF, LocalGet(1));
            c.extend([LocalGet(0), call!(BASE_DOC, "refreshBidi", "()V"), End]);
            get!("bidiRoot", roots::ROOT_REF);
        }
        (BASE_DOC, "bidiDirection") => {
            let dir = l.classes.load(DIRECTION)?;
            let key = l
                .object_constant(
                    Builtin::Text(crate::wasm::bytecode::text::Class::TextAttribute),
                    "RUN_DIRECTION",
                )
                .index;
            let boolean = l.classes.load("java/lang/Boolean")?;
            locals.push(PAYLOAD);
            c.push(Call(l.initialize(dir)));
            for paragraph in [true, false] {
                c.push(LocalGet(0));
                if paragraph {
                    c.extend([
                        LocalGet(1),
                        call!(BASE_DOC, "getParagraphElement", GET_LINE),
                        call!(ELEMENT, "getAttributes", a::PARENT),
                        GlobalGet(key),
                        call!(a::ATTR, "getAttribute", a::GET),
                    ]);
                } else {
                    c.extend([GlobalGet(key), call!(BASE_DOC, "getProperty", a::GET)]);
                }
                c.extend([
                    LocalTee(2),
                    RefTestNonNull(HeapType::Concrete(boolean)),
                    If(E),
                    LocalGet(2),
                    call!("java/lang/Boolean", "booleanValue", "()Z"),
                    Return,
                    End,
                ]);
            }
            c.push(I32Const(-2));
        }
        (BASE_DOC, "makeBidiRun") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("bidiRoot", roots::ROOT_REF);
            c.push(LocalSet(4));
            new!(
                roots::RUN,
                roots::RUN_INIT,
                5,
                LocalGet(0),
                LocalGet(4),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3)
            );
            c.push(LocalGet(5));
        }
        (BASE_DOC, "makeBidiArray") => {
            let arr = l.classes.load(ELEMENT_ARRAY)?;
            c.extend([LocalGet(1), l.new_array(arr)]);
        }
        (BASE_DOC, "refreshBidi") => {
            locals.push(PAYLOAD);
            get!("bidiRoot", roots::ROOT_REF);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(E),
                Return,
                End,
                LocalGet(1),
                I32Const(0),
                LocalGet(1),
                call!(BRANCH, "getElementCount", "()I"),
                LocalGet(0),
            ]);
            get!("units", "[C");
            c.extend([
                cast(l.classes.load("[C")?),
                RefFunc(vf!(BASE_DOC, "bidiDirection", "(I)I")),
                RefFunc(vf!(BASE_DOC, "makeBidiArray", roots::NEW_ARRAY)),
                RefFunc(vf!(BASE_DOC, "makeBidiRun", roots::NEW_RUN)),
                Call(l.import(Import::SwingBidiElements)),
                call!(BRANCH, "replace", CHANGED),
            ]);
        }
        _ => bail!("unknown document property or bidi method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
