//! ElementIterator gives the same depth-first order as HTMLDocument's
//! subtree search, without relying on the guest stack for deep documents.
use super::*;
use unjw_swing::api::{
    attributes::{ATTR, BOOL, GET, NAMES},
    element_cursor::ITER,
    html::{ATTRIBUTE, ATTRIBUTE_TYPE, TAG},
    html_kit::DOC,
    html_lookup::BY_ID,
    text::{ELEMENT, GET_ROOT},
};
const E: BlockType = BlockType::Empty;
const ENUM: &str = "java/util/Enumeration";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    nonnull(0, l, &mut c);
    macro_rules! call {
        ($t:expr,$key:expr,$d:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($t, $key, $d),
                    matches!($t, ELEMENT | ATTR | ENUM),
                )?
                .0,
            )
        };
    }
    // Locals 1..3 hold the subtree, attribute key and comparison value for
    // both overloads. Check isDefined first to exclude inherited values.
    macro_rules! test {
        ($attrs:expr) => {
            c.extend([
                LocalGet($attrs),
                LocalGet(2),
                call!(ATTR, "isDefined", BOOL),
                If(E),
                LocalGet(3),
                LocalGet($attrs),
                LocalGet(2),
                call!(ATTR, "getAttribute", GET),
                call!("java/lang/Object", "equals", BOOL),
                If(E),
                LocalGet(5),
                Return,
                End,
                End,
            ])
        };
    }
    let by_id = m.descriptor == BY_ID;
    if by_id {
        let keys = l.classes.load(ATTRIBUTE)?;
        let id = l
            .field(
                class,
                m,
                &FieldRef {
                    class: ATTRIBUTE.into(),
                    name: "ID".into(),
                    descriptor: ATTRIBUTE_TYPE.into(),
                },
                true,
                false,
            )?
            .index;
        c.extend([
            LocalGet(1),
            RefIsNull,
            If(E),
            RefNull(NULL_REF),
            Return,
            End,
            LocalGet(1),
            LocalSet(3),
            LocalGet(0),
            call!(DOC, "getDefaultRootElement", GET_ROOT),
            LocalSet(1),
            Call(l.initialize(keys)),
            GlobalGet(id),
            LocalSet(2),
        ]);
    }
    let it = l.allocate(class, ITER)?;
    let init = l
        .construct(
            class,
            &method(ITER, "<init>", "(Ljavax/swing/text/Element;)V"),
            it,
            it,
        )?
        .context("element iterator constructor")?;
    c.extend([
        l.new_object(it),
        LocalTee(4),
        LocalGet(1),
        Call(init),
        Block(E),
        Loop(E),
        LocalGet(4),
        call!(ITER, "next", GET_ROOT),
        LocalTee(5),
        RefIsNull,
        BrIf(1),
        LocalGet(5),
        call!(
            ELEMENT,
            "getAttributes",
            "()Ljavax/swing/text/AttributeSet;"
        ),
        LocalTee(6),
        RefIsNull,
        BrIf(0),
    ]);
    test!(6);
    // Inline tags such as anchors keep attributes in a nested set under
    // the tag key. Only leaves use this representation.
    c.extend([
        LocalGet(5),
        call!(ELEMENT, "isLeaf", "()Z"),
        I32Eqz,
        BrIf(0),
        LocalGet(6),
        call!(ATTR, "getAttributeNames", NAMES),
        LocalTee(7),
        RefIsNull,
        BrIf(0),
        Block(E),
        Loop(E),
        LocalGet(7),
        call!(ENUM, "hasMoreElements", "()Z"),
        I32Eqz,
        BrIf(1),
        LocalGet(7),
        call!(ENUM, "nextElement", "()Ljava/lang/Object;"),
        LocalTee(8),
    ]);
    let tag = l.classes.load(TAG)?;
    l.type_test(tag, &mut c);
    c.extend([
        I32Eqz,
        BrIf(0),
        LocalGet(6),
        LocalGet(8),
        call!(ATTR, "getAttribute", GET),
        LocalTee(9),
    ]);
    let attr = l.classes.load(ATTR)?;
    l.type_test(attr, &mut c);
    c.extend([I32Eqz, BrIf(0)]);
    test!(9);
    c.extend([Br(0), End, End, Br(0), End, End, RefNull(NULL_REF), End]);
    Ok(Body::new(vec![PAYLOAD; if by_id { 8 } else { 6 }], c))
}
