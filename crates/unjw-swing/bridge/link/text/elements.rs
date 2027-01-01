//! Maintain line and paragraph structure while the document's Content
//! implementation tracks the positions of individual leaves.
use super::*;
const CHILDREN: &str = "[Ljava/lang/Object;";

/// Capture the leaves replaced by this edit.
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
    let hook = m.name == "updatePlainLines";
    let root = tmp + locals.len() as u32;
    let new_bounds = root + 1;
    let new_children = root + 2;
    let index = root + 3;
    let removed = root + 4;
    let added = root + 5;
    let change = root + 6;
    let cursor = root + 7;
    let snapshot = root + 8;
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
    listeners::count(l, class, m, false, c)?;
    c.extend([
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
        LocalGet(if hook { 5 } else { 1 }),
        if hook {
            LocalGet(2)
        } else if insert {
            LocalGet(tmp + 1)
        } else {
            I32Const(0)
        },
    ]);
    if hook {
        c.extend([LocalGet(4), I32Mul]);
    }
    c.extend([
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
    c.extend([End, End]);
    if !hook {
        c.extend([LocalGet(0), cast(class), LocalGet(tmp), store(class, units)]);
    }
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
    if hook {
        // Removal happens before the content positions have moved. Use the
        // original end offset for the merged leaf and let Content adjust it.
        let factory = l
            .virtual_call(
                class,
                &method(
                    BASE_DOC,
                    "createLeafElement",
                    unjw_swing::api::element_buffer::MAKE_LEAF,
                ),
                false,
            )?
            .0;
        c.extend([
            I32Const(0),
            LocalSet(cursor),
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(cursor),
            LocalGet(added),
            I32GeU,
            BrIf(1),
            LocalGet(new_children),
            cast(objects),
            LocalGet(index),
            LocalGet(cursor),
            I32Add,
            LocalGet(0),
            LocalGet(root),
            RefNull(NULL_REF),
        ]);
        for delta in [0, 1] {
            c.extend([
                LocalGet(new_bounds),
                cast(ints),
                LocalGet(index),
                LocalGet(cursor),
                I32Add,
                I32Const(delta),
                I32Add,
                ArrayGet(ints),
            ]);
        }
        c.extend([
            LocalGet(2),
            I32Eqz,
            LocalGet(4),
            I32Mul,
            I32Add,
            Call(factory),
            ArraySet(objects),
            LocalGet(cursor),
            I32Const(1),
            I32Add,
            LocalSet(cursor),
            Br(0),
            End,
            End,
        ]);
    }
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
        (LEAF, "getElementCount") => c.push(I32Const(0)),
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
                "getStartOffset" | "getEndOffset" => {
                    field(class, bounds, 0, &mut c);
                    c.push(cast(ints));
                    if key == "getEndOffset" {
                        field(class, children, 0, &mut c);
                        c.extend([cast(objects), ArrayLen]);
                    } else {
                        c.push(I32Const(0));
                    }
                    c.push(ArrayGet(ints));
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
