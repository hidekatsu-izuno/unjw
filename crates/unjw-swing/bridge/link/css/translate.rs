//! Preserve CSS values supplied by the caller. Read HTML hints on block
//! elements and on nested tag attributes within a text run.
use super::*;
use unjw_swing::api::{html, text::ELEMENT};
const ENUM: &str = "java/util/Enumeration";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    nonnull(1, l, &mut c);
    macro_rules! call {
        ($t:expr,$key:expr,$sig:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $key, $sig),
                    matches!($t, attr::ATTR | attr::MUT | ENUM | ELEMENT),
                )?
                .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! concat {
        () => {
            call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;")
        };
    }
    macro_rules! string {
        () => {
            call!(OBJ, "toString", spec::GET_TEXT)
        };
    }
    macro_rules! chars {
        () => {
            c.extend([
                call!(STR, "toCharArray", "()[C"),
                cast(l.classes.load("[C")?),
            ])
        };
    }
    let element = l.classes.load(ELEMENT)?;
    let css = l.classes.load(spec::KEY)?;
    let key = l.classes.load(html::ATTRIBUTE)?;
    let tag = l.classes.load(html::TAG)?;
    let attr = l.classes.load(attr::ATTR)?;
    c.push(LocalGet(1));
    l.type_test(element, &mut c);
    c.extend([I32Eqz, If(E)]);
    throw(Builtin::ClassCastException, l, &mut c);
    c.extend([
        End,
        LocalGet(0),
        RefNull(NULL_REF),
        RefNull(NULL_REF),
        call!(ctx::CONTEXT, "addStyle", ctx::ADD_STYLE),
        LocalSet(2),
        LocalGet(1),
        call!(ELEMENT, "getName", spec::GET_TEXT),
        LocalSet(3),
    ]);
    // Each active enumeration has its own key, source and cursor. Top-level
    // CSS entries are copied last so that inline values override legacy hints.
    macro_rules! begin {
        ($source:expr,$iter:expr,$name:expr,$value:expr) => {
            c.extend([
                LocalGet($source),
                call!(attr::ATTR, "getAttributeNames", attr::NAMES),
                LocalSet($iter),
                Block(E),
                Loop(E),
                LocalGet($iter),
                call!(ENUM, "hasMoreElements", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet($iter),
                call!(ENUM, "nextElement", "()Ljava/lang/Object;"),
                LocalSet($name),
                LocalGet($source),
                LocalGet($name),
                call!(attr::ATTR, "getAttribute", attr::GET),
                LocalTee($value),
                RefIsNull,
                BrIf(0),
            ])
        };
    }
    macro_rules! end {
        () => {
            c.extend([Br(0), End, End])
        };
    }
    macro_rules! copy_css {
        ($name:expr,$value:expr) => {
            c.extend([
                LocalGet($name),
                RefTestNonNull(HeapType::Concrete(css)),
                If(E),
                LocalGet(2),
                LocalGet($name),
                LocalGet($value),
                call!(attr::MUT, "addAttribute", attr::ADD),
                End,
            ])
        };
    }
    macro_rules! translate {
        ($tag:expr,$name:expr,$value:expr) => {{
            c.extend([
                LocalGet($name),
                RefTestNonNull(HeapType::Concrete(key)),
                If(E),
                LocalGet($tag),
                lit!("."),
                concat!(),
                LocalGet($name),
                string!(),
                concat!(),
            ]);
            chars!();
            c.extend([LocalGet($value), string!()]);
            chars!();
            c.extend([
                I32Const(guest::PRESENTATION),
                LocalGet(2),
                RefFunc(l.call(
                    class,
                    &method(STR, "valueOf", "([C)Ljava/lang/String;"),
                    false,
                )?),
                RefFunc(l.call(
                    class,
                    &method(spec::CSS, "getAttribute", spec::GET_KEY),
                    false,
                )?),
                RefFunc(
                    l.virtual_call(class, &method(attr::MUT, "addAttribute", attr::ADD), true)?
                        .0,
                ),
                Call(l.import(Import::SwingCssParse)),
                Drop,
                End,
            ]);
        }};
    }
    c.extend([LocalGet(1), call!(ELEMENT, "isLeaf", "()Z"), If(E)]);
    begin!(1, 4, 5, 6);
    c.extend([
        LocalGet(5),
        RefTestNonNull(HeapType::Concrete(tag)),
        If(E),
        LocalGet(6),
    ]);
    l.type_test(attr, &mut c);
    c.extend([If(E), LocalGet(5), string!(), LocalSet(7)]);
    begin!(6, 8, 9, 10);
    translate!(7, 9, 10);
    copy_css!(9, 10);
    end!();
    c.extend([
        End,
        Else,
        lit!("hr"),
        LocalGet(3),
        call!(STR, "equals", attr::BOOL),
        If(E),
    ]);
    translate!(3, 5, 6);
    c.extend([End, End]);
    end!();
    c.push(Else);
    // Table border hints become one-pixel cell borders. A cell's own CSS
    // can still override any of the four inferred padding or width values.
    let parent = call!(ELEMENT, "getParentElement", unjw_swing::api::text::GET_ROOT);
    c.extend([
        Block(E),
        lit!("td"),
        LocalGet(3),
        call!(STR, "equals", attr::BOOL),
        lit!("th"),
        LocalGet(3),
        call!(STR, "equals", attr::BOOL),
        I32Or,
        I32Eqz,
        BrIf(0),
        LocalGet(1),
        parent.clone(),
        LocalTee(7),
        RefIsNull,
        BrIf(0),
        LocalGet(7),
        parent,
        LocalTee(7),
        RefIsNull,
        BrIf(0),
        LocalGet(7),
        call!(ELEMENT, "getAttributes", attr::PARENT),
        LocalSet(7),
    ]);
    begin!(7, 4, 5, 6);
    c.extend([
        lit!("border"),
        LocalGet(5),
        string!(),
        call!(STR, "equals", attr::BOOL),
        lit!("cellpadding"),
        LocalGet(5),
        string!(),
        call!(STR, "equals", attr::BOOL),
        I32Or,
        If(E),
    ]);
    translate!(3, 5, 6);
    c.push(End);
    end!();
    c.push(End);
    begin!(1, 4, 5, 6);
    translate!(3, 5, 6);
    end!();
    c.push(End);
    begin!(1, 4, 5, 6);
    copy_css!(5, 6);
    end!();
    c.extend([LocalGet(2), End]);
    Ok(Body::new(vec![PAYLOAD; 9], c))
}
