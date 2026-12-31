//! The flat array alternates type tokens and listener references. Publishing
//! a new array on each change lets a dispatch retain its original snapshot.
use super::*;
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let key = m.name.as_str();
    let list = slot(l, class, m, REGISTRY, "listenerList", OBJECTS)?;
    let arr = l.classes.load(OBJECTS)?;
    let first = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let old = first;
    let length = first + 1;
    let index = first + 2;
    let dst = first + 3;
    let count = first + 4;
    let locals = [PAYLOAD, ValType::I32, ValType::I32, PAYLOAD, ValType::I32];
    macro_rules! call {
        ($owner:expr,$name:expr,$desc:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $name, $desc), false)?
                    .0,
            )
        };
    }
    macro_rules! entry {
        ($extra:expr) => {
            c.extend([
                LocalGet(old),
                cast(arr),
                LocalGet(index),
                I32Const($extra),
                I32Add,
                ArrayGet(arr),
            ])
        };
    }
    let copy = || W::ArrayCopy {
        array_type_index_dst: arr,
        array_type_index_src: arr,
    };
    if key == "<init>" {
        c.extend([
            LocalGet(0),
            cast(class),
            I32Const(0),
            l.new_array(arr),
            store(class, list),
        ]);
    } else {
        field(class, list, 0, &mut c);
        c.extend([LocalTee(old), cast(arr), ArrayLen, LocalSet(length)]);
        match key {
            "getListenerList" => c.push(LocalGet(old)),
            "getListenerCount" if first == 1 => c.extend([LocalGet(length), I32Const(1), I32ShrU]),
            "getListenerCount" | "getListeners" | "add" | "remove" => {
                let add = key == "add";
                let remove = key == "remove";
                let typed = key == "getListeners";
                if add || remove {
                    c.extend([
                        LocalGet(2),
                        RefIsNull,
                        If(EMPTY),
                        Return,
                        End,
                        LocalGet(1),
                        LocalGet(2),
                        call!("java/lang/Class", "isInstance", "(Ljava/lang/Object;)Z"),
                        I32Eqz,
                        If(EMPTY),
                    ]);
                    throw(Builtin::IllegalArgumentException, l, &mut c);
                    c.push(End);
                }
                if add {
                    c.extend([
                        LocalGet(length),
                        I32Const(2),
                        I32Add,
                        l.new_array(arr),
                        LocalTee(dst),
                        cast(arr),
                        I32Const(0),
                        LocalGet(old),
                        cast(arr),
                        I32Const(0),
                        LocalGet(length),
                        copy(),
                    ]);
                    for arg in [1, 2] {
                        c.extend([
                            LocalGet(dst),
                            cast(arr),
                            LocalGet(length),
                            I32Const(arg - 1),
                            I32Add,
                            LocalGet(arg as u32),
                            ArraySet(arr),
                        ]);
                    }
                } else {
                    for fill in [false, true] {
                        if fill && !typed {
                            break;
                        }
                        if fill {
                            c.extend([
                                LocalGet(1),
                                LocalGet(count),
                                Call(l.call(
                                    class,
                                    &method(
                                        "java/lang/reflect/Array",
                                        "newInstance",
                                        "(Ljava/lang/Class;I)Ljava/lang/Object;",
                                    ),
                                    false,
                                )?),
                                LocalSet(dst),
                                I32Const(0),
                                LocalSet(count),
                            ]);
                        }
                        c.extend([
                            LocalGet(length),
                            LocalSet(index),
                            Block(EMPTY),
                            Loop(EMPTY),
                            LocalGet(index),
                            I32Eqz,
                            BrIf(1),
                            LocalGet(index),
                            I32Const(2),
                            I32Sub,
                            LocalSet(index),
                        ]);
                        entry!(0);
                        c.extend([LocalGet(1), RefEq, If(EMPTY)]);
                        if remove {
                            entry!(1);
                            c.extend([
                                LocalGet(2),
                                call!("java/lang/Object", "equals", "(Ljava/lang/Object;)Z"),
                                If(EMPTY),
                                LocalGet(length),
                                I32Const(2),
                                I32Sub,
                                l.new_array(arr),
                                LocalTee(dst),
                                cast(arr),
                                I32Const(0),
                                LocalGet(old),
                                cast(arr),
                                I32Const(0),
                                LocalGet(index),
                                copy(),
                                LocalGet(dst),
                                cast(arr),
                                LocalGet(index),
                                LocalGet(old),
                                cast(arr),
                                LocalGet(index),
                                I32Const(2),
                                I32Add,
                                LocalGet(length),
                                LocalGet(index),
                                I32Sub,
                                I32Const(2),
                                I32Sub,
                                copy(),
                                LocalGet(0),
                                cast(class),
                                LocalGet(dst),
                                store(class, list),
                                Return,
                                End,
                            ]);
                        } else {
                            if fill {
                                c.extend([LocalGet(dst), LocalGet(count)]);
                                entry!(1);
                                c.push(Call(l.call(
                                    class,
                                    &method(
                                        "java/lang/reflect/Array",
                                        "set",
                                        "(Ljava/lang/Object;ILjava/lang/Object;)V",
                                    ),
                                    false,
                                )?));
                            }
                            c.extend([LocalGet(count), I32Const(1), I32Add, LocalSet(count)]);
                        }
                        c.extend([End, Br(0), End, End]);
                    }
                }
                if add {
                    c.extend([LocalGet(0), cast(class), LocalGet(dst), store(class, list)]);
                } else if typed {
                    c.push(LocalGet(dst));
                } else if !remove {
                    c.push(LocalGet(count));
                }
            }
            "toString" => {
                const STR: &str = "java/lang/String";
                let cat = call!(STR, "concat", "(Ljava/lang/String;)Ljava/lang/String;");
                c.extend([
                    literal(l, "EventListenerList: "),
                    LocalGet(length),
                    I32Const(1),
                    I32ShrU,
                    Call(l.call(
                        class,
                        &method(STR, "valueOf", "(I)Ljava/lang/String;"),
                        false,
                    )?),
                    cat.clone(),
                    literal(l, " listeners: "),
                    cat.clone(),
                    LocalSet(dst),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(index),
                    LocalGet(length),
                    I32GeU,
                    BrIf(1),
                    LocalGet(dst),
                    literal(l, " type "),
                    cat.clone(),
                ]);
                entry!(0);
                c.extend([
                    call!("java/lang/Class", "getName", "()Ljava/lang/String;"),
                    cat.clone(),
                    literal(l, " listener "),
                    cat.clone(),
                ]);
                entry!(1);
                c.extend([
                    call!("java/lang/Object", "toString", "()Ljava/lang/String;"),
                    cat,
                    LocalSet(dst),
                    LocalGet(index),
                    I32Const(2),
                    I32Add,
                    LocalSet(index),
                    Br(0),
                    End,
                    End,
                    LocalGet(dst),
                ]);
            }
            _ => bail!("unknown listener operation {key}"),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
