//! A document holds only the latest revision. Older revisions point forward,
//! so the guest GC can reclaim them when no outstanding Position needs them.
use super::*;
const CHILDREN: &str = "[Ljava/lang/Object;";

/// Capture replaced leaves before advancing revision-dependent positions.
/// Publish the new text and line map together before invoking any listeners.
pub(super) fn edited<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    tmp: u32,
    insert: bool,
    locals: &mut Vec<ValType>,
    c: &mut Vec<Op>,
) -> Result<u32> {
    let root = tmp + 5;
    let new_bounds = root + 1;
    let new_children = root + 2;
    let index = root + 3;
    let removed = root + 4;
    let added = root + 5;
    let change = root + 6;
    let cursor = root + 7;
    let snapshot = root + 8;
    let old_revision = root + 9;
    locals.extend([
        PAYLOAD,
        PAYLOAD,
        PAYLOAD,
        ValType::I32,
        ValType::I32,
        ValType::I32,
        PAYLOAD,
        ValType::I32,
        PAYLOAD,
        PAYLOAD,
    ]);
    let branch = l.classes.load(BRANCH)?;
    let bounds = slot(l, class, m, BRANCH, "bounds", "[I")?;
    let children = slot(l, class, m, BRANCH, "children", CHILDREN)?;
    let units = slot(l, class, m, BASE_DOC, "units", "[C")?;
    let ints = l.classes.load("[I")?;
    let chars = l.classes.load("[C")?;
    let objects = l.classes.load(CHILDREN)?;
    let array = l.classes.load(ELEMENT_ARRAY)?;
    let change_ty = l.allocate(class, LINE_CHANGE)?;
    let get = l
        .virtual_call(class, &method(BRANCH, "getElement", GET_LINE), false)?
        .0;
    let element = slot(
        l,
        class,
        m,
        LINE_CHANGE,
        "element",
        "Ljavax/swing/text/Element;",
    )?;
    let at = slot(l, class, m, LINE_CHANGE, "index", "I")?;
    let collect = |c: &mut Vec<Op>, count, prop, new_array: Op| {
        c.extend([
            LocalGet(count),
            new_array,
            LocalSet(snapshot),
            I32Const(0),
            LocalSet(cursor),
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(cursor),
            LocalGet(count),
            I32GeU,
            BrIf(1),
            LocalGet(snapshot),
            cast(array),
            LocalGet(cursor),
            LocalGet(root),
            LocalGet(index),
            LocalGet(cursor),
            I32Add,
            Call(get),
            ArraySet(array),
            LocalGet(cursor),
            I32Const(1),
            I32Add,
            LocalSet(cursor),
            Br(0),
            End,
            End,
            LocalGet(change),
            cast(change_ty),
            LocalGet(snapshot),
            store(change_ty, prop),
        ]);
    };
    // Initialize the old line map on the first observed edit, even when the
    // listener did not query the document before registering.
    field(class, slot(l, class, m, BASE_DOC, "listeners", OBJ)?, 0, c);
    field(
        class,
        slot(l, class, m, BASE_DOC, "undoListeners", OBJ)?,
        0,
        c,
    );
    c.extend([
        RefIsNull,
        LocalSet(cursor),
        RefIsNull,
        LocalGet(cursor),
        I32And,
        I32Eqz,
        If(EMPTY),
        LocalGet(0),
        Call(
            l.virtual_call(
                class,
                &method(BASE_DOC, "getDefaultRootElement", GET_ROOT),
                false,
            )?
            .0,
        ),
        Drop,
        End,
    ]);
    field(class, slot(l, class, m, BASE_DOC, "root", OBJ)?, 0, c);
    c.extend([
        LocalTee(root),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(tmp),
        cast(chars),
        I32Const(0),
        l.new_array(ints),
    ]);
    field(branch, children, root, c);
    c.extend([
        cast(objects),
        LocalGet(1),
        if insert {
            LocalGet(tmp + 1)
        } else {
            I32Const(0)
        },
        Call(l.import(Import::SwingLines)),
        LocalSet(added),
        LocalSet(removed),
        LocalSet(index),
        LocalSet(new_children),
        LocalSet(new_bounds),
        LocalGet(added),
        If(EMPTY),
        l.new_object(change_ty),
        LocalTee(change),
        cast(change_ty),
        LocalGet(root),
        store(change_ty, element),
        LocalGet(change),
        cast(change_ty),
        LocalGet(index),
        store(change_ty, at),
    ]);
    collect(
        c,
        removed,
        slot(l, class, m, LINE_CHANGE, "removed", ELEMENT_ARRAY)?,
        l.new_array(array),
    );
    c.extend([
        End,
        End,
        LocalGet(0),
        cast(class),
        LocalGet(tmp),
        store(class, units),
    ]);
    let rev = l.allocate(class, REV)?;
    let current = slot(l, class, m, BASE_DOC, "revision", OBJ)?;
    let offset = slot(l, class, m, REV, "offset", "I")?;
    let delta = slot(l, class, m, REV, "delta", "I")?;
    let next = slot(l, class, m, REV, "next", OBJ)?;
    field(class, current, 0, c);
    c.extend([
        LocalTee(old_revision),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(old_revision),
        cast(rev),
        LocalGet(1),
        store(rev, offset),
        LocalGet(old_revision),
        cast(rev),
    ]);
    if insert {
        c.push(LocalGet(tmp + 1));
    } else {
        c.extend([I32Const(0), LocalGet(tmp + 1), I32Sub]);
    }
    c.extend([
        store(rev, delta),
        LocalGet(old_revision),
        cast(rev),
        l.new_object(rev),
        LocalTee(tmp + 2),
        store(rev, next),
        LocalGet(0),
        cast(class),
        LocalGet(tmp + 2),
        store(class, current),
        End,
    ]);

    c.extend([
        LocalGet(root),
        RefIsNull,
        I32Eqz,
        If(EMPTY),
        LocalGet(root),
        cast(branch),
        LocalGet(new_bounds),
        store(branch, bounds),
        LocalGet(root),
        cast(branch),
        LocalGet(new_children),
        store(branch, children),
        LocalGet(added),
        If(EMPTY),
    ]);
    collect(
        c,
        added,
        slot(l, class, m, LINE_CHANGE, "added", ELEMENT_ARRAY)?,
        l.new_array(array),
    );
    c.extend([End, End]);
    Ok(change)
}

pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let key = m.name.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($owner:expr,$name:expr,$desc:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($owner, $name, $desc),
                    matches!($owner, DOC | ELEMENT | POSITION),
                )?
                .0,
            )
        };
    }
    match (m.class.as_str(), key) {
        (BASE_DOC, "getStartPosition" | "getEndPosition") => {
            c.push(LocalGet(0));
            if key == "getStartPosition" {
                c.push(I32Const(0));
            } else {
                c.extend([
                    LocalGet(0),
                    call!(BASE_DOC, "getLength", "()I"),
                    I32Const(1),
                    I32Add,
                ]);
            }
            c.push(call!(BASE_DOC, "createPosition", CREATE_POS));
        }
        (BASE_DOC, "createPosition") => {
            let current = slot(l, class, m, BASE_DOC, "revision", OBJ)?;
            let rev = l.allocate(class, REV)?;
            let mark = l.allocate(class, MARK)?;
            let at = slot(l, class, m, MARK, "revision", OBJ)?;
            let offset = slot(l, class, m, MARK, "offset", "I")?;
            locals.push(PAYLOAD);
            field(class, current, 0, &mut c);
            c.extend([
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                cast(class),
                l.new_object(rev),
                store(class, current),
                End,
                l.new_object(mark),
                LocalTee(2),
                cast(mark),
            ]);
            field(class, current, 0, &mut c);
            c.extend([
                store(mark, at),
                LocalGet(2),
                cast(mark),
                LocalGet(1),
                I32Const(0),
                I32LtS,
                If(BlockType::Result(ValType::I32)),
                I32Const(0),
                Else,
                LocalGet(1),
                End,
                store(mark, offset),
                LocalGet(2),
            ]);
        }
        (MARK, "getOffset") => {
            let rev = l.classes.load(REV)?;
            let at = slot(l, class, m, MARK, "revision", OBJ)?;
            let offset = slot(l, class, m, MARK, "offset", "I")?;
            let next = slot(l, class, m, REV, "next", OBJ)?;
            locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
            field(class, offset, 0, &mut c);
            c.push(LocalSet(3));
            field(class, at, 0, &mut c);
            c.extend([LocalSet(1), Block(EMPTY), Loop(EMPTY)]);
            field(rev, next, 1, &mut c);
            c.extend([LocalTee(2), RefIsNull, BrIf(1), LocalGet(3)]);
            for prop in ["offset", "delta"] {
                field(rev, slot(l, class, m, REV, prop, "I")?, 1, &mut c);
            }
            c.extend([
                Call(l.import(Import::SwingPosition)),
                LocalSet(3),
                LocalGet(2),
                LocalSet(1),
                Br(0),
                End,
                End,
                LocalGet(0),
                cast(class),
                LocalGet(1),
                store(class, at),
                LocalGet(0),
                cast(class),
                LocalGet(3),
                store(class, offset),
                LocalGet(3),
            ]);
        }
        (BASE_DOC, "getParagraphElement") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                call!(BASE_DOC, "getDefaultRootElement", GET_ROOT),
                LocalTee(2),
                LocalGet(2),
                LocalGet(1),
                call!(ELEMENT, "getElementIndex", "(I)I"),
                call!(ELEMENT, "getElement", GET_LINE),
            ]);
        }
        (BASE_DOC, "getDefaultRootElement") => {
            let branch = l.allocate(class, BRANCH)?;
            let root = slot(l, class, m, BASE_DOC, "root", OBJ)?;
            let owner = slot(l, class, m, ABSTRACT_ELEMENT, "document", OBJ)?;
            let bounds = slot(l, class, m, BRANCH, "bounds", "[I")?;
            let children = slot(l, class, m, BRANCH, "children", CHILDREN)?;
            let ints = l.classes.load("[I")?;
            let chars = l.classes.load("[C")?;
            let objects = l.classes.load(CHILDREN)?;
            locals.extend([PAYLOAD, PAYLOAD]);
            field(class, root, 0, &mut c);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(EMPTY),
                LocalGet(0),
                cast(class),
                l.new_object(branch),
                LocalTee(1),
                store(class, root),
                LocalGet(1),
                cast(branch),
                LocalGet(0),
                store(branch, owner),
                LocalGet(1),
                cast(branch),
            ]);
            field(
                class,
                slot(l, class, m, BASE_DOC, "units", "[C")?,
                0,
                &mut c,
            );
            c.extend([
                cast(chars),
                I32Const(0),
                l.new_array(ints),
                I32Const(0),
                l.new_array(objects),
                I32Const(0),
                I32Const(0),
                Call(l.import(Import::SwingLines)),
                Drop,
                Drop,
                Drop,
                LocalSet(2),
                store(branch, bounds),
                LocalGet(1),
                cast(branch),
                LocalGet(2),
                store(branch, children),
                End,
                LocalGet(1),
            ]);
        }
        (ABSTRACT_ELEMENT, _) => {
            let prop = if key == "getDocument" {
                "document"
            } else {
                "parent"
            };
            field(
                class,
                slot(l, class, m, ABSTRACT_ELEMENT, prop, OBJ)?,
                0,
                &mut c,
            );
        }
        (name, "isLeaf") => c.push(I32Const(i32::from(name == LEAF))),
        (name, "getName") => c.push(literal(
            l,
            if name == LEAF { "content" } else { "paragraph" },
        )),
        (LEAF, "getElement") => c.push(RefNull(NULL_REF)),
        (LEAF, "getElementCount") | (BRANCH, "getStartOffset") => c.push(I32Const(0)),
        (LEAF, "getElementIndex") => c.push(I32Const(-1)),
        (LEAF, "getStartOffset" | "getEndOffset") => {
            let prop = if key == "getStartOffset" {
                "start"
            } else {
                "end"
            };
            field(class, slot(l, class, m, LEAF, prop, OBJ)?, 0, &mut c);
            c.push(call!(POSITION, "getOffset", "()I"));
        }
        (BRANCH, _) => {
            let owner = slot(l, class, m, ABSTRACT_ELEMENT, "document", OBJ)?;
            let bounds = slot(l, class, m, BRANCH, "bounds", "[I")?;
            let children = slot(l, class, m, BRANCH, "children", CHILDREN)?;
            let ints = l.classes.load("[I")?;
            let objects = l.classes.load(CHILDREN)?;
            match key {
                "getEndOffset" => {
                    field(class, owner, 0, &mut c);
                    c.extend([call!(DOC, "getLength", "()I"), I32Const(1), I32Add]);
                }
                "getElementCount" => {
                    field(class, children, 0, &mut c);
                    c.extend([cast(objects), ArrayLen]);
                }
                "getElementIndex" => {
                    field(class, bounds, 0, &mut c);
                    c.extend([
                        cast(ints),
                        LocalGet(1),
                        Call(l.import(Import::SwingParagraph)),
                    ]);
                }
                "getElement" => {
                    let leaf = l.allocate(class, LEAF)?;
                    let parent = slot(l, class, m, ABSTRACT_ELEMENT, "parent", OBJ)?;
                    locals.extend([PAYLOAD, PAYLOAD]);
                    c.extend([LocalGet(1), I32Const(0), I32LtS, If(EMPTY)]);
                    throw(Builtin::ArrayIndexOutOfBoundsException, l, &mut c);
                    c.extend([End, LocalGet(1)]);
                    field(class, children, 0, &mut c);
                    c.extend([
                        LocalTee(2),
                        cast(objects),
                        ArrayLen,
                        I32GeU,
                        If(EMPTY),
                        RefNull(NULL_REF),
                        Return,
                        End,
                        LocalGet(2),
                        cast(objects),
                        LocalGet(1),
                        ArrayGet(objects),
                        LocalTee(3),
                        RefIsNull,
                        If(EMPTY),
                        l.new_object(leaf),
                        LocalTee(3),
                        cast(leaf),
                        LocalGet(0),
                        store(leaf, parent),
                        LocalGet(3),
                        cast(leaf),
                    ]);
                    field(class, owner, 0, &mut c);
                    c.push(store(leaf, owner));
                    for (prop, delta) in [("start", 0), ("end", 1)] {
                        let idx = slot(l, class, m, LEAF, prop, OBJ)?;
                        c.extend([LocalGet(3), cast(leaf)]);
                        field(class, owner, 0, &mut c);
                        field(class, bounds, 0, &mut c);
                        c.extend([
                            cast(ints),
                            LocalGet(1),
                            I32Const(delta),
                            I32Add,
                            ArrayGet(ints),
                            call!(DOC, "createPosition", CREATE_POS),
                            store(leaf, idx),
                        ]);
                    }
                    c.extend([
                        LocalGet(2),
                        cast(objects),
                        LocalGet(1),
                        LocalGet(3),
                        ArraySet(objects),
                        End,
                        LocalGet(3),
                    ]);
                }
                _ => bail!("unknown paragraph operation {key}"),
            }
        }
        _ => bail!("unknown position operation {key}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
