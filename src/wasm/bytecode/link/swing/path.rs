//! Tree paths retain parent identity. Build long paths iteratively so neither
//! the host stack nor the guest stack grows with the depth of a tree.
use super::*;
use crate::java::classfile::swing::path::*;
const EMPTY: BlockType = BlockType::Empty;
type Op = W<'static>;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let key = m.name.as_str();
    let next = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let mut locals = vec![];
    let objects = l.classes.load("[Ljava/lang/Object;")?;
    let refs = l.classes.reference_array().context("tree path array")?;
    macro_rules! invoke {
        ($owner:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $desc), false)?
                    .0,
            )
        };
    }
    macro_rules! reject {
        () => {{
            c.push(If(EMPTY));
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.push(End);
        }};
    }
    if m.class == TREE_EVENT {
        let path = slot(l, class, m, TREE_EVENT, "path", PATH_TYPE)?;
        let indices = slot(l, class, m, TREE_EVENT, "childIndices", "[I")?;
        let children = slot(l, class, m, TREE_EVENT, "children", "[Ljava/lang/Object;")?;
        let ints = l.classes.load("[I")?;
        match key {
            "<init>" => {
                let event = l.classes.load("java/util/EventObject")?;
                let init = l
                    .construct(
                        class,
                        &method("java/util/EventObject", "<init>", "(Ljava/lang/Object;)V"),
                        event,
                        class,
                    )?
                    .context("event source")?;
                c.extend([LocalGet(0), LocalGet(1), Call(init)]);
                if m.descriptor.starts_with("(Ljava/lang/Object;[") {
                    let id = l.allocate(class, PATH)?;
                    let ctor = l
                        .construct(
                            class,
                            &method(PATH, "<init>", "([Ljava/lang/Object;)V"),
                            id,
                            id,
                        )?
                        .context("tree path")?;
                    locals.push(PAYLOAD);
                    c.extend([
                        LocalGet(2),
                        RefIsNull,
                        I32Eqz,
                        If(EMPTY),
                        l.new_object(id),
                        LocalTee(next),
                        LocalGet(2),
                        Call(ctor),
                        LocalGet(0),
                        cast(class),
                        LocalGet(next),
                        store(class, path),
                        End,
                    ]);
                } else {
                    c.extend([LocalGet(0), cast(class), LocalGet(2), store(class, path)]);
                }
                if next == 5 {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(3),
                        store(class, indices),
                        LocalGet(0),
                        cast(class),
                        LocalGet(4),
                        store(class, children),
                    ]);
                } else {
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        I32Const(0),
                        l.new_array(ints),
                        store(class, indices),
                    ]);
                }
            }
            "getTreePath" => field(class, path, 0, &mut c),
            "getPath" => {
                locals.push(PAYLOAD);
                field(class, path, 0, &mut c);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(1),
                    invoke!(PATH, "getPath", "()[Ljava/lang/Object;"),
                ]);
            }
            _ => {
                let (idx, src, dst) = if key == "getChildren" {
                    (children, refs, objects)
                } else {
                    (indices, ints, ints)
                };
                locals.extend([PAYLOAD, PAYLOAD, ValType::I32]);
                field(class, idx, 0, &mut c);
                c.extend([
                    LocalTee(1),
                    RefIsNull,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                    LocalGet(1),
                    cast(src),
                    ArrayLen,
                    LocalTee(3),
                    l.new_array(dst),
                    LocalTee(2),
                    cast(dst),
                    I32Const(0),
                    LocalGet(1),
                    cast(src),
                    I32Const(0),
                    LocalGet(3),
                    W::ArrayCopy {
                        array_type_index_dst: dst,
                        array_type_index_src: src,
                    },
                    LocalGet(2),
                ]);
            }
        }
    } else {
        let parent = slot(l, class, m, PATH, "parentPath", PATH_TYPE)?;
        let last = slot(l, class, m, PATH, "lastPathComponent", "Ljava/lang/Object;")?;
        match key {
            "<init>" if m.descriptor.starts_with("([") => {
                l.allocate(class, PATH)?;
                locals.extend([ValType::I32, PAYLOAD, PAYLOAD]);
                c.extend([LocalGet(1), RefIsNull]);
                reject!();
                if next == 3 {
                    c.push(LocalGet(2));
                } else {
                    c.extend([LocalGet(1), cast(refs), ArrayLen]);
                }
                c.extend([
                    LocalTee(next),
                    I32Const(0),
                    I32LeS,
                    LocalGet(next),
                    LocalGet(1),
                    cast(refs),
                    ArrayLen,
                    I32GtU,
                    I32Or,
                ]);
                reject!();
                c.extend([
                    LocalGet(0),
                    LocalSet(next + 1),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(1),
                    cast(refs),
                    LocalGet(next),
                    I32Const(1),
                    I32Sub,
                    LocalTee(next),
                    ArrayGet(refs),
                    LocalTee(next + 2),
                    RefIsNull,
                ]);
                reject!();
                c.extend([
                    LocalGet(next + 1),
                    cast(class),
                    LocalGet(next + 2),
                    store(class, last),
                    LocalGet(next),
                    I32Eqz,
                    BrIf(1),
                    LocalGet(next + 1),
                    cast(class),
                    l.new_object(class),
                    LocalTee(next + 1),
                    store(class, parent),
                    Br(0),
                    End,
                    End,
                ]);
            }
            "<init>" => {
                if next > 1 {
                    c.extend([LocalGet(next - 1), RefIsNull]);
                    reject!();
                    c.extend([
                        LocalGet(0),
                        cast(class),
                        LocalGet(next - 1),
                        store(class, last),
                    ]);
                    if next == 3 {
                        c.extend([LocalGet(0), cast(class), LocalGet(1), store(class, parent)]);
                    }
                }
            }
            "getParentPath" => field(class, parent, 0, &mut c),
            "getLastPathComponent" => field(class, last, 0, &mut c),
            "getPathCount" => {
                locals.push(ValType::I32);
                c.extend([Loop(EMPTY), LocalGet(1), I32Const(1), I32Add, LocalSet(1)]);
                field(class, parent, 0, &mut c);
                c.extend([LocalTee(0), RefIsNull, I32Eqz, BrIf(0), End, LocalGet(1)]);
            }
            "getPath" | "getPathComponent" => {
                locals.extend([ValType::I32, PAYLOAD]);
                c.extend([
                    LocalGet(0),
                    invoke!(PATH, "getPathCount", "()I"),
                    LocalSet(next),
                ]);
                if key == "getPath" {
                    c.extend([
                        LocalGet(next),
                        l.new_array(objects),
                        LocalSet(next + 1),
                        Loop(EMPTY),
                        LocalGet(next + 1),
                        cast(objects),
                        LocalGet(next),
                        I32Const(1),
                        I32Sub,
                        LocalTee(next),
                    ]);
                    field(class, last, 0, &mut c);
                    c.push(ArraySet(objects));
                    field(class, parent, 0, &mut c);
                    c.extend([
                        LocalTee(0),
                        RefIsNull,
                        I32Eqz,
                        BrIf(0),
                        End,
                        LocalGet(next + 1),
                    ]);
                } else {
                    c.extend([LocalGet(1), LocalGet(next), I32GeU]);
                    reject!();
                    c.extend([
                        Block(EMPTY),
                        Loop(EMPTY),
                        LocalGet(next),
                        I32Const(1),
                        I32Sub,
                        LocalTee(next),
                        LocalGet(1),
                        I32Eq,
                        BrIf(1),
                    ]);
                    field(class, parent, 0, &mut c);
                    c.extend([LocalSet(0), Br(0), End, End]);
                    field(class, last, 0, &mut c);
                }
            }
            "hashCode" => {
                field(class, last, 0, &mut c);
                c.push(invoke!("java/lang/Object", "hashCode", "()I"));
            }
            "pathByAddingChild" => {
                nonnull(1, l, &mut c);
                l.allocate(class, PATH)?;
                locals.push(PAYLOAD);
                c.extend([
                    l.new_object(class),
                    LocalTee(2),
                    cast(class),
                    LocalGet(0),
                    store(class, parent),
                    LocalGet(2),
                    cast(class),
                    LocalGet(1),
                    store(class, last),
                    LocalGet(2),
                ]);
            }
            "equals" | "isDescendant" => {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    RefEq,
                    If(EMPTY),
                    I32Const(1),
                    Return,
                    End,
                    LocalGet(1),
                    RefTestNonNull(HeapType::Concrete(class)),
                    I32Eqz,
                    If(EMPTY),
                    I32Const(0),
                    Return,
                    End,
                ]);
                if key == "isDescendant" {
                    locals.push(ValType::I32);
                    let count = invoke!(PATH, "getPathCount", "()I");
                    c.extend([
                        LocalGet(1),
                        count.clone(),
                        LocalGet(0),
                        count,
                        I32Sub,
                        LocalTee(2),
                        I32Const(0),
                        I32LtS,
                        If(EMPTY),
                        I32Const(0),
                        Return,
                        End,
                        Block(EMPTY),
                        Loop(EMPTY),
                        LocalGet(2),
                        I32Eqz,
                        BrIf(1),
                    ]);
                    field(class, parent, 1, &mut c);
                    c.extend([
                        LocalSet(1),
                        LocalGet(2),
                        I32Const(1),
                        I32Sub,
                        LocalSet(2),
                        Br(0),
                        End,
                        End,
                        LocalGet(0),
                        LocalGet(1),
                        invoke!(PATH, "equals", "(Ljava/lang/Object;)Z"),
                    ]);
                } else {
                    c.extend([
                        Loop(EMPTY),
                        LocalGet(1),
                        RefIsNull,
                        If(EMPTY),
                        I32Const(0),
                        Return,
                        End,
                    ]);
                    field(class, last, 0, &mut c);
                    field(class, last, 1, &mut c);
                    c.extend([
                        invoke!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                        I32Eqz,
                        If(EMPTY),
                        I32Const(0),
                        Return,
                        End,
                    ]);
                    field(class, parent, 1, &mut c);
                    c.push(LocalSet(1));
                    field(class, parent, 0, &mut c);
                    c.extend([
                        LocalTee(0),
                        RefIsNull,
                        I32Eqz,
                        BrIf(0),
                        End,
                        LocalGet(1),
                        RefIsNull,
                    ]);
                }
            }
            "toString" => {
                c.extend([
                    LocalGet(0),
                    invoke!(PATH, "getPath", "()[Ljava/lang/Object;"),
                    Call(l.call(
                        class,
                        &method(
                            "java/util/Arrays",
                            "toString",
                            "([Ljava/lang/Object;)Ljava/lang/String;",
                        ),
                        false,
                    )?),
                ]);
            }
            _ => bail!("unknown tree path method"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
