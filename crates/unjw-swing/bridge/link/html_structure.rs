//! Guest HTML elements retain tag identities and mutable attribute objects.
//! The Rust structure builder computes parent links, ranges and child counts.
use super::*;
use unjw_swing::api::{
    attributes::{ADD, ALL, ATTR, GET, SET, SIMPLE, STYLE, VALUE},
    html::{self, TAG, TAG_TYPE},
    html_kit::{DOC, READER},
    html_structure::*,
    text::{
        ABSTRACT_ELEMENT, BASE_DOC, BRANCH, CREATE_POS, ELEMENT, ELEMENT_ARRAY, GET_LINE, LEAF, OBJ,
    },
};
const E: BlockType = BlockType::Empty;
const LIST_IMPL: &str = "java/util/ArrayList";
const INTEGER: &str = "java/lang/Integer";
const TOSTR: &str = "()Ljava/lang/String;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let n = m.class.as_str();
    let k = m.name.as_str();
    if matches!(n, BLOCK | RUN) && matches!(k, "getElement" | "getElementCount" | "getElementIndex")
    {
        return super::styled::bind(l, class, m);
    }
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, n, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put{($k:expr,$d:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,n,$k,$d)?)])}}
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $k, $d), matches!($t, ELEMENT | ATTR))?
                .0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! lit {
        ($v:expr) => {
            Call(l.string_literal(&$v.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! key {
        ($t:expr,$k:expr,$d:expr) => {{
            let ty = l.classes.load($t)?;
            let idx = l
                .field(
                    class,
                    m,
                    &FieldRef {
                        class: $t.into(),
                        name: $k.into(),
                        descriptor: $d.into(),
                    },
                    true,
                    false,
                )?
                .index;
            c.extend([Call(l.initialize(ty)), GlobalGet(idx)]);
        }};
    }
    macro_rules! attrs {
        ($temp:expr) => {{
            let a = l.allocate(class, SIMPLE)?;
            let ctor = l
                .construct(class, &method(SIMPLE, "<init>", "()V"), a, a)?
                .context("HTML attributes")?;
            c.extend([l.new_object(a), LocalTee($temp), Call(ctor)]);
        }};
    }
    match (n, k) {
        (ABSTRACT_ELEMENT, "<init>") => {
            put!("document", OBJ, LocalGet(1));
            put!("parent", OBJ, LocalGet(2));
            put!("attributes", SET, LocalGet(3));
        }
        (BRANCH | LEAF | BLOCK | RUN, "<init>") => {
            let base = match n {
                BLOCK => BRANCH,
                RUN => LEAF,
                _ => ABSTRACT_ELEMENT,
            };
            let ty = l.classes.load(base)?;
            let ctor = l
                .construct(
                    class,
                    &method(
                        base,
                        "<init>",
                        if n == RUN { INIT_LEAF } else { INIT_BRANCH },
                    ),
                    ty,
                    class,
                )?
                .context("element superclass")?;
            c.extend([LocalGet(0), LocalGet(1), LocalGet(2), LocalGet(3)]);
            if n == RUN {
                c.extend([LocalGet(4), LocalGet(5)]);
            }
            c.push(Call(ctor));
            if n == LEAF {
                for (key, i) in [("start", 4), ("end", 5)] {
                    put!(
                        key,
                        OBJ,
                        LocalGet(1),
                        LocalGet(i),
                        call!(BASE_DOC, "createPosition", CREATE_POS)
                    );
                }
            } else if n == BRANCH {
                for (key, sig) in [("bounds", "[I"), ("children", "[Ljava/lang/Object;")] {
                    let arr = l.classes.load(sig)?;
                    put!(key, sig, I32Const(0), l.new_array(arr));
                }
            } else {
                put!("localAttributes", SET, LocalGet(3));
                if n == BLOCK {
                    let a = l.classes.load(ELEMENT_ARRAY)?;
                    put!("elements", ELEMENT_ARRAY, I32Const(0), l.new_array(a));
                }
            }
        }
        (BLOCK, "getStartOffset" | "getEndOffset") => {
            // The leaves own Position objects. Their offsets follow edits.
            c.extend([
                LocalGet(0),
                call!(BLOCK, "getElementCount", "()I"),
                I32Eqz,
                If(E),
            ]);
            get!(if k == "getStartOffset" { "from" } else { "to" }, "I");
            c.extend([Return, End, LocalGet(0)]);
            if k == "getStartOffset" {
                c.push(I32Const(0));
            } else {
                c.extend([
                    LocalGet(0),
                    call!(BLOCK, "getElementCount", "()I"),
                    I32Const(1),
                    I32Sub,
                ]);
            }
            c.extend([
                call!(BLOCK, "getElement", GET_LINE),
                call!(ELEMENT, k, "()I"),
            ]);
        }
        (BLOCK | RUN, "getResolveParent") => c.push(RefNull(NULL_REF)),
        (BLOCK | RUN, "getName") => {
            locals.push(PAYLOAD);
            c.push(LocalGet(0));
            key!(STYLE, "NameAttribute", VALUE);
            c.extend([
                call!(ATTR, "getAttribute", GET),
                LocalTee(1),
                RefIsNull,
                If(BlockType::Result(PAYLOAD)),
                lit!((if n == RUN { "content" } else { "paragraph" })),
                Else,
                LocalGet(1),
                call!("java/lang/Object", "toString", TOSTR),
                End,
            ]);
        }
        (READER, "record") => {
            for i in 1..=4 {
                get!("records", RECORDS);
                c.push(LocalGet(i));
                if i == 1 || i == 4 {
                    c.push(Call(l.call(
                        class,
                        &method(INTEGER, "valueOf", "(I)Ljava/lang/Integer;"),
                        false,
                    )?));
                }
                c.extend([call!(LIST_IMPL, "add", "(Ljava/lang/Object;)Z"), Drop]);
            }
        }
        (DOC, "tagAt") => {
            for (i, name) in html::keys(true).enumerate() {
                c.extend([LocalGet(1), I32Const(i as i32), I32Eq, If(E)]);
                key!(TAG, name, TAG_TYPE);
                c.extend([Return, End]);
            }
            c.push(RefNull(NULL_REF));
        }
        (DOC, "buildTree") => {
            put!("sourceRecords", RECORDS, LocalGet(1));
            c.extend([
                LocalGet(0),
                cast(class),
                LocalGet(0),
                LocalGet(1),
                LocalGet(1),
                RefIsNull,
                If(BlockType::Result(ValType::I32)),
                I32Const(0),
                Else,
                LocalGet(1),
                call!(LIST_IMPL, "size", "()I"),
                End,
                LocalGet(0),
                call!(BASE_DOC, "getLength", "()I"),
                RefFunc(vf!(LIST_IMPL, "get", "(I)Ljava/lang/Object;")),
                RefFunc(vf!(INTEGER, "intValue", "()I")),
                RefFunc(vf!(TAG, "toString", TOSTR)),
                RefFunc(vf!("java/lang/String", "toCharArray", "()[C")),
                RefFunc(vf!(DOC, "createHtmlElement", CREATE)),
                RefFunc(vf!(DOC, "applyInline", INLINE)),
                Call(l.import(Import::SwingHtmlTree)),
                store(
                    class,
                    slot(
                        l,
                        class,
                        m,
                        DOC,
                        "htmlRoot",
                        unjw_swing::api::element_cursor::NODE,
                    )?,
                ),
            ]);
        }
        (DOC, "createHtmlElement") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            attrs!(9);
            c.extend([
                LocalGet(2),
                RefIsNull,
                I32Eqz,
                If(E),
                LocalGet(9),
                LocalGet(2),
                call!(SIMPLE, "addAttributes", ALL),
                LocalGet(9),
                lit!("_implied_"),
                call!(SIMPLE, "removeAttribute", "(Ljava/lang/Object;)V"),
                End,
                LocalGet(9),
            ]);
            key!(STYLE, "NameAttribute", VALUE);
            c.extend([
                LocalGet(0),
                LocalGet(3),
                call!(DOC, "tagAt", TAG_AT),
                call!(SIMPLE, "addAttribute", ADD),
                LocalGet(8),
                I32Const(2),
                I32Eq,
                If(E),
                LocalGet(9),
            ]);
            key!(html::ATTRIBUTE, "ENDTAG", html::ATTRIBUTE_TYPE);
            c.extend([
                lit!("true"),
                call!(SIMPLE, "addAttribute", ADD),
                End,
                LocalGet(8),
                I32Const(1),
                I32Eq,
                If(E),
                LocalGet(9),
                lit!("CR"),
                I32Const(1),
                Call(l.call(
                    class,
                    &method("java/lang/Boolean", "valueOf", "(Z)Ljava/lang/Boolean;"),
                    false,
                )?),
                call!(SIMPLE, "addAttribute", ADD),
                End,
            ]);
            use unjw_swing::api::css;
            get!("sourceRecords", RECORDS);
            let p = html::keys(true)
                .position(|name| name == "P")
                .context("paragraph tag")?;
            c.extend([
                RefIsNull,
                LocalGet(3),
                I32Const(p as i32),
                I32Eq,
                I32And,
                If(E),
                LocalGet(9),
            ]);
            key!(css::KEY, "MARGIN_TOP", css::KEY_TYPE);
            c.extend([lit!("0"), call!(SIMPLE, "addAttribute", ADD), End]);
            let array = l.classes.load(ELEMENT_ARRAY)?;
            let block = l.allocate(class, BLOCK)?;
            c.extend([LocalGet(7), If(E)]);
            for name in [BLOCK, RUN] {
                let id = l.allocate(class, name)?;
                let ctor = l
                    .construct(
                        class,
                        &method(
                            name,
                            "<init>",
                            if name == RUN { INIT_RUN } else { INIT_BLOCK },
                        ),
                        id,
                        id,
                    )?
                    .context("HTML element")?;
                c.extend([
                    l.new_object(id),
                    LocalTee(10),
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(9),
                ]);
                if name == RUN {
                    c.extend([LocalGet(4), LocalGet(5)]);
                }
                c.push(Call(ctor));
                if name == BLOCK {
                    for (key, arg) in [("from", 4), ("to", 5)] {
                        c.extend([
                            LocalGet(10),
                            cast(id),
                            LocalGet(arg),
                            store(id, slot(l, class, m, name, key, "I")?),
                        ]);
                    }
                    c.extend([
                        LocalGet(10),
                        cast(id),
                        LocalGet(7),
                        l.new_array(array),
                        store(id, slot(l, class, m, name, "elements", ELEMENT_ARRAY)?),
                        Else,
                    ]);
                }
            }
            c.extend([End, LocalGet(1), RefIsNull, I32Eqz, If(E)]);
            field(
                block,
                read_slot(l, class, m, BLOCK, "elements", ELEMENT_ARRAY)?,
                1,
                &mut c,
            );
            c.extend([
                cast(array),
                LocalGet(6),
                LocalGet(10),
                ArraySet(array),
                End,
                LocalGet(10),
            ]);
        }
        (DOC, "applyInline") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            let ty = l.classes.load(RUN)?;
            c.extend([LocalGet(3), RefIsNull, If(E)]);
            attrs!(3);
            c.push(End);
            field(
                ty,
                read_slot(l, class, m, RUN, "localAttributes", SET)?,
                1,
                &mut c,
            );
            c.extend([
                LocalTee(4),
                LocalGet(0),
                LocalGet(2),
                call!(DOC, "tagAt", TAG_AT),
                LocalTee(5),
                LocalGet(3),
                call!(SIMPLE, "addAttribute", ADD),
            ]);
            super::css::inline::apply(l, class, m, &mut c, 4, 5)?;
        }
        (DOC, "getDefaultRootElement") => get!("htmlRoot", unjw_swing::api::element_cursor::NODE),
        (DOC, "getCharacterElement" | "getParagraphElement") => {
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("htmlRoot", unjw_swing::api::element_cursor::NODE);
            c.extend([
                LocalSet(2),
                Block(E),
                Loop(E),
                LocalGet(2),
                call!(ELEMENT, "isLeaf", "()Z"),
                BrIf(1),
                LocalGet(2),
                LocalTee(3),
                LocalGet(2),
                LocalGet(1),
                call!(ELEMENT, "getElementIndex", "(I)I"),
                call!(ELEMENT, "getElement", GET_LINE),
                LocalSet(2),
                Br(0),
                End,
                End,
                LocalGet(if k == "getCharacterElement" { 2 } else { 3 }),
            ]);
        }
        _ => bail!("unknown HTML element operation {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
