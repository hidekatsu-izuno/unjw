//! Event sources and payloads retain the original guest objects.
use super::*;
use crate::java::classfile::swing::events::*;
mod registry;
const EMPTY: BlockType = BlockType::Empty;
type Op = W<'static>;
fn literal<R: Read + Seek>(l: &mut Linker<R>, s: &str) -> Op {
    Call(l.string_literal(&s.encode_utf16().collect::<Vec<_>>()).1)
}

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let name = m.class.as_str();
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    if key != "<clinit>" {
        nonnull(0, l, &mut c);
    }
    if name == REGISTRY {
        return registry::bind(l, class, m, c);
    }
    if name == HYPER_KIND {
        let prop = slot(l, class, m, name, "typeString", "Ljava/lang/String;")?;
        if key == "<clinit>" {
            l.allocate(class, name)?;
            locals.push(PAYLOAD);
            for kind in ["ENTERED", "EXITED", "ACTIVATED"] {
                let index = l
                    .field(
                        class,
                        m,
                        &FieldRef {
                            class: name.into(),
                            name: kind.into(),
                            descriptor: HYPER_DESC.into(),
                        },
                        true,
                        true,
                    )?
                    .index;
                c.extend([
                    l.new_object(class),
                    LocalTee(0),
                    cast(class),
                    literal(l, kind),
                    store(class, prop),
                    LocalGet(0),
                    GlobalSet(index),
                ]);
            }
        } else {
            field(class, prop, 0, &mut c);
        }
    } else if key == "<init>" {
        let awt = name == ANCESTOR;
        let (base, desc) = if awt {
            ("java/awt/AWTEvent", "(Ljava/lang/Object;I)V")
        } else {
            ("java/util/EventObject", "(Ljava/lang/Object;)V")
        };
        let id = l.classes.load(base)?;
        let init = l
            .construct(class, &method(base, key, desc), id, class)?
            .context("event source")?;
        c.extend([LocalGet(0), LocalGet(1)]);
        if awt {
            c.push(LocalGet(2));
        }
        c.push(Call(init));
        let n = l.signature(&m.descriptor)?.params.len() as u32;
        for (i, &(prop, ty, _)) in fields(name).iter().enumerate() {
            let arg = i as u32 + 2 + u32::from(awt);
            if arg > n {
                break;
            }
            let idx = slot(l, class, m, name, prop, ty)?;
            c.extend([LocalGet(0), cast(class)]);
            if name == TREE_CHOICE && m.descriptor != CHOICE_INIT && i < 2 {
                let id = l.classes.load(ty)?;
                if locals.is_empty() {
                    locals.push(PAYLOAD);
                }
                c.extend([
                    I32Const(1),
                    l.new_array(id),
                    LocalTee(n + 1),
                    cast(id),
                    I32Const(0),
                    LocalGet(arg),
                    ArraySet(id),
                    LocalGet(n + 1),
                ]);
            } else {
                c.push(LocalGet(arg));
            }
            c.push(store(class, idx));
        }
    } else if key == "getComponent" {
        c.extend([
            LocalGet(0),
            Call(
                l.virtual_call(
                    class,
                    &method("java/util/EventObject", "getSource", "()Ljava/lang/Object;"),
                    false,
                )?
                .0,
            ),
        ]);
    } else if key == "cloneWithSource" {
        let id = l.allocate(class, name)?;
        let init = l
            .construct(class, &method(name, "<init>", CHOICE_INIT), id, id)?
            .context("selection event")?;
        locals.push(PAYLOAD);
        c.extend([l.new_object(id), LocalTee(2), LocalGet(1)]);
        for &(prop, ty, _) in fields(name) {
            field(class, slot(l, class, m, name, prop, ty)?, 0, &mut c);
        }
        c.extend([Call(init), LocalGet(2)]);
    } else if name == TREE_CHOICE && matches!(key, "getPath" | "getPaths" | "isAddedPath") {
        let paths = slot(l, class, m, name, "paths", PATHS_TYPE)?;
        let added = slot(l, class, m, name, "areNew", "[Z")?;
        let arr = l.classes.load(PATHS_TYPE)?;
        let flags = l.classes.load("[Z")?;
        let path_lookup = m.descriptor.starts_with("(L");
        let indexed = m.descriptor == "(I)Z";
        let tmp = if path_lookup || indexed { 2 } else { 1 };
        locals.extend([PAYLOAD, ValType::I32, PAYLOAD]);
        field(class, paths, 0, &mut c);
        c.push(LocalSet(tmp));
        if indexed {
            c.extend([LocalGet(tmp), RefIsNull, If(EMPTY)]);
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.push(End);
        }
        nonnull(tmp, l, &mut c);
        c.extend([LocalGet(tmp), cast(arr), ArrayLen, LocalSet(tmp + 1)]);
        if key == "getPaths" {
            c.extend([
                LocalGet(tmp + 1),
                l.new_array(arr),
                LocalTee(tmp + 2),
                cast(arr),
                I32Const(0),
                LocalGet(tmp),
                cast(arr),
                I32Const(0),
                LocalGet(tmp + 1),
                W::ArrayCopy {
                    array_type_index_dst: arr,
                    array_type_index_src: arr,
                },
                LocalGet(tmp + 2),
            ]);
        } else {
            if path_lookup {
                c.extend([
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(tmp + 1),
                    I32Eqz,
                    If(EMPTY),
                ]);
                throw(Builtin::IllegalArgumentException, l, &mut c);
                c.extend([
                    End,
                    LocalGet(tmp),
                    cast(arr),
                    LocalGet(tmp + 1),
                    I32Const(1),
                    I32Sub,
                    LocalTee(tmp + 1),
                    ArrayGet(arr),
                    LocalGet(1),
                    Call(
                        l.virtual_call(
                            class,
                            &method(PATH, "equals", "(Ljava/lang/Object;)Z"),
                            false,
                        )?
                        .0,
                    ),
                    BrIf(1),
                    Br(0),
                    End,
                    End,
                ]);
            } else if indexed {
                c.extend([LocalGet(1), LocalGet(tmp + 1), I32GeU, If(EMPTY)]);
                throw(Builtin::IllegalArgumentException, l, &mut c);
                c.extend([End, LocalGet(1), LocalSet(tmp + 1)]);
            } else {
                c.extend([I32Const(0), LocalSet(tmp + 1)]);
            }
            if key == "isAddedPath" {
                field(class, added, 0, &mut c);
                c.push(LocalSet(tmp));
                nonnull(tmp, l, &mut c);
            }
            let ty = if key == "getPath" { arr } else { flags };
            c.extend([
                LocalGet(tmp + 1),
                LocalGet(tmp),
                cast(ty),
                ArrayLen,
                I32GeU,
                If(EMPTY),
            ]);
            throw(Builtin::ArrayIndexOutOfBoundsException, l, &mut c);
            c.extend([
                End,
                LocalGet(tmp),
                cast(ty),
                LocalGet(tmp + 1),
                if ty == arr {
                    ArrayGet(ty)
                } else {
                    ArrayGetU(ty)
                },
            ]);
        }
    } else {
        let &(prop, ty, _) = fields(name)
            .iter()
            .find(|x| x.2 == key)
            .context("event property")?;
        field(class, slot(l, class, m, name, prop, ty)?, 0, &mut c);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
