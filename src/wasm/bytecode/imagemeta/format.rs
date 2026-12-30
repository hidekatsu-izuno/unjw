//! Schema entries retain insertion order, including subclass additions.
use super::*;
mod standard;
const MAP: Builtin = Builtin::Collections(Coll::LinkedHashMap);
const FIND: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
const PUT: &str = "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;";
fn args(desc: &str) -> u32 {
    let mut s = desc[1..].split(')').next().unwrap();
    let mut n = 0;
    while !s.is_empty() {
        n += 1;
        s = if s.starts_with('L') {
            s.split_once(';').unwrap().1
        } else {
            &s[1..]
        }
    }
    n
}
fn element<T: Read + Seek>(
    class: u32,
    slot: u32,
    local: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<()> {
    c.extend([W::LocalGet(slot), W::RefIsNull]);
    check("element name is null!", l, c);
    get(class, 2, c);
    c.extend([
        W::LocalGet(slot),
        call(MAP, "get", FIND, l)?,
        W::LocalTee(local),
        W::RefIsNull,
    ]);
    missing("No such element: ", slot, "", l, c);
    Ok(())
}

fn missing<T: Read + Seek>(prefix: &str, arg: u32, suffix: &str, l: &mut Linker<T>, c: &mut Code) {
    c.extend([
        W::If(E),
        lit(prefix, l),
        W::LocalGet(arg),
        W::RefIsNull,
        W::If(BR),
        lit("null", l),
        W::Else,
        W::LocalGet(arg),
        W::End,
        lit(suffix, l),
        W::Call(l.concatenate_strings(3)),
        W::LocalSet(arg),
    ]);
    exceptions::throw_new_with_message(l.exception(BAD), W::LocalGet(arg), c);
    c.push(W::End)
}
fn range<T: Read + Seek>(start: u32, repeat: bool, l: &mut Linker<T>, c: &mut Code) {
    if repeat {
        c.extend([W::LocalGet(start), W::I32Const(0), W::I32LtS]);
        check("minChildren < 0!", l, c);
        c.extend([W::LocalGet(start), W::LocalGet(start + 1), W::I32GtS]);
        check("minChildren > maxChildren!", l, c)
    } else {
        c.extend([W::LocalGet(start), W::I32Const(5), W::I32GeU]);
        check("Invalid value for childPolicy!", l, c)
    }
}
pub(super) fn emit<T: Read + Seek>(
    m: Method,
    class: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let Method(_, name, d, _) = m;
    let n = args(d);
    let tmp = n + 1;
    let el = l.builtin_instance(B(ElementSpec));
    let val = l.builtin_instance(B(ValueSpec));
    match name {
        "getStandardFormatInstance" => return standard::emit(Standard, class, el, val, l, c),
        "getInstance" => return standard::emit(WbmpFormat, class, el, val, l, c),
        "canNodeAppear" => c.push(W::I32Const(1)),
        "getRootName" => get(class, 0, c),
        "getResourceBaseName" => get(class, 1, c),
        "setResourceBaseName" => {
            c.extend([W::LocalGet(1), W::RefIsNull]);
            check("resourceBaseName == null!", l, c);
            set(class, 1, W::LocalGet(1), c)
        }
        "<init>" | "addElement" | "addChildElement" => {
            let root = name == "<init>";
            let p = if root { 2 } else { 3 };
            if root {
                c.extend([W::LocalGet(1), W::RefIsNull]);
                check("rootName == null!", l, c);
                set(class, 0, W::LocalGet(1), c);
                c.extend([
                    W::LocalGet(0),
                    cast(class),
                    W::LocalGet(0),
                    call(Builtin::Object, "getClass", "()Ljava/lang/Class;", l)?,
                    call(Builtin::Class, "getName", TEXT, l)?,
                    lit("Resources", l),
                    W::Call(l.concatenate_strings(2)),
                    write(class, 1),
                ]);
                create(class, MAP, tmp, l, c)?;
                set(class, 2, W::LocalGet(tmp), c)
            } else {
                element(class, 2, tmp, l, c)?;
            }
            if name == "addChildElement" {
                element(class, 1, tmp + 1, l, c)?
            } else {
                let repeat = n > p;
                range(p, repeat, l, c);
                create(class, LIST, tmp + 1, l, c)?;
                create(class, MAP, tmp + 2, l, c)?;
                get(class, 2, c);
                c.push(W::LocalGet(1));
                if repeat {
                    c.extend([W::I32Const(5), W::LocalGet(p), W::LocalGet(p + 1)])
                } else {
                    c.extend([W::LocalGet(p), W::I32Const(0), W::I32Const(0)])
                }
                c.extend([
                    W::LocalGet(tmp + 1),
                    W::LocalGet(tmp + 2),
                    NIL,
                    NIL,
                    W::StructNew(el),
                    call(MAP, "put", PUT, l)?,
                    W::Drop,
                ])
            }
            if !root {
                field(el, 3, tmp, c);
                c.extend([W::LocalGet(1), call(LIST, "add", ADD, l)?, W::Drop])
            }
        }
        "removeElement" => {
            get(class, 2, c);
            c.extend([
                call(MAP, "values", "()Ljava/util/Collection;", l)?,
                call(COLLECTION, "iterator", "()Ljava/util/Iterator;", l)?,
                W::LocalSet(tmp),
                W::Block(E),
                W::Loop(E),
                W::LocalGet(tmp),
                call(Builtin::Collections(Coll::Iterator), "hasNext", "()Z", l)?,
                W::I32Eqz,
                W::BrIf(1),
                W::LocalGet(tmp),
                call(
                    Builtin::Collections(Coll::Iterator),
                    "next",
                    "()Ljava/lang/Object;",
                    l,
                )?,
                cast(el),
                W::StructGet {
                    struct_type_index: el,
                    field_index: 3,
                },
                W::LocalGet(1),
                call(LIST, "remove", ADD, l)?,
                W::Drop,
                W::Br(0),
                W::End,
                W::End,
            ]);
            get(class, 2, c);
            c.extend([W::LocalGet(1), call(MAP, "remove", FIND, l)?, W::Drop])
        }
        _ => {
            element(class, 1, tmp, l, c)?;
            match name {
                "getElementMinChildren" | "getElementMaxChildren" => {
                    field(el, 0, tmp, c);
                    c.extend([W::I32Const(5), W::I32Ne]);
                    check("Child policy not CHILD_POLICY_REPEAT!", l, c);
                    field(el, if name.contains("Min") { 1 } else { 2 }, tmp, c)
                }
                "getChildPolicy" => field(el, 0, tmp, c),
                "getElementDescription" => field(el, 6, tmp, c),
                "getChildNames" => {
                    field(el, 0, tmp, c);
                    c.push(W::If(BR));
                    field(el, 3, tmp, c);
                    to_strings(l, c)?;
                    c.extend([W::Else, NIL, W::End])
                }
                "getAttributeNames" => {
                    field(el, 4, tmp, c);
                    c.push(call(MAP, "keySet", "()Ljava/util/Set;", l)?);
                    to_strings(l, c)?
                }
                "removeAttribute" => {
                    field(el, 4, tmp, c);
                    c.extend([W::LocalGet(2), call(MAP, "remove", FIND, l)?, W::Drop])
                }
                "removeObjectValue" => c.extend([W::LocalGet(tmp), cast(el), NIL, write(el, 5)]),
                "addAttribute" | "addObjectValue" | "addBooleanAttribute" => {
                    add(name, n, d.ends_with("II)V"), [el, val], class, l, c)?
                }
                _ => read(name, tmp, el, val, l, c)?,
            }
        }
    }
    Ok(vec![R, R, R])
}
fn add<T: Read + Seek>(
    name: &str,
    n: u32,
    list: bool,
    [el, val]: [u32; 2],
    class: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<()> {
    let object = name == "addObjectValue";
    let boolean = name == "addBooleanAttribute";
    let tmp = n + 1;
    if list {
        c.extend([
            W::LocalGet(n - 1),
            W::I32Const(0),
            W::I32LtS,
            W::LocalGet(n - 1),
            W::LocalGet(n),
            W::I32GtS,
            W::I32Or,
        ]);
        check("Invalid list bounds!", l, c)
    }
    let enumeration = !list && if object { n == 5 } else { n == 6 };
    let range = if object { n == 7 } else { n == 9 };
    if !object {
        c.extend([W::LocalGet(2), W::RefIsNull]);
        check("attrName == null!", l, c);
        if !boolean {
            c.extend([W::LocalGet(3), W::I32Const(4), W::I32GtU]);
            check("Invalid value for dataType!", l, c)
        }
    }
    if boolean {
        create(class, LIST, tmp + 1, l, c)?;
        for text in ["TRUE", "FALSE"] {
            c.extend([
                W::LocalGet(tmp + 1),
                lit(text, l),
                call(LIST, "add", ADD, l)?,
                W::Drop,
            ])
        }
    }
    if enumeration {
        c.extend([W::LocalGet(n), W::RefIsNull]);
        check("enumeratedValues == null!", l, c);
        c.extend([
            W::LocalGet(n),
            call(COLLECTION, "size", SIZE, l)?,
            W::I32Eqz,
        ]);
        check("enumeratedValues is empty!", l, c);
        let iter = Builtin::Collections(Coll::Iterator);
        c.extend([
            W::LocalGet(n),
            call(COLLECTION, "iterator", "()Ljava/util/Iterator;", l)?,
            W::LocalSet(tmp + 1),
            W::Block(E),
            W::Loop(E),
            W::LocalGet(tmp + 1),
            call(iter, "hasNext", "()Z", l)?,
            W::I32Eqz,
            W::BrIf(1),
            W::LocalGet(tmp + 1),
            call(iter, "next", "()Ljava/lang/Object;", l)?,
            W::LocalTee(tmp + 2),
            W::RefIsNull,
        ]);
        check("enumeratedValues contains a null!", l, c);
        if object {
            c.extend([
                W::LocalGet(2),
                W::LocalGet(tmp + 2),
                call(Builtin::Class, "isInstance", "(Ljava/lang/Object;)Z", l)?,
                W::I32Eqz,
            ]);
            check(
                "enumeratedValues contains a value not of class classType!",
                l,
                c,
            )
        } else {
            c.push(W::LocalGet(tmp + 2));
            let string = l.runtime_string();
            l.type_test(string, c);
            c.push(W::I32Eqz);
            check("enumeratedValues contains a non-String value!", l, c)
        }
        c.extend([W::Br(0), W::End, W::End])
    }
    if object {
        c.extend([W::LocalGet(tmp), cast(el)])
    } else {
        field(el, 4, tmp, c);
        c.push(W::LocalGet(2))
    }
    if range {
        c.extend([
            W::I32Const(2),
            W::LocalGet(n - 1),
            W::I32Const(2),
            W::I32Shl,
            W::I32Or,
            W::LocalGet(n),
            W::I32Const(3),
            W::I32Shl,
            W::I32Or,
        ])
    } else {
        c.push(W::I32Const(if list {
            32
        } else if enumeration || boolean {
            16
        } else {
            1
        }))
    }
    c.push(if object {
        W::I32Const(0)
    } else if boolean {
        W::I32Const(1)
    } else {
        W::LocalGet(3)
    });
    c.push(if object || boolean {
        W::I32Const(1)
    } else {
        W::LocalGet(4)
    });
    if list {
        c.push(NIL)
    } else if boolean {
        c.extend([
            W::LocalGet(3),
            W::If(BR),
            W::LocalGet(4),
            W::If(BR),
            lit("TRUE", l),
            W::Else,
            lit("FALSE", l),
            W::End,
            W::Else,
            NIL,
            W::End,
        ])
    } else {
        c.push(W::LocalGet(if object {
            if range { 3 } else { 4 }
        } else {
            5
        }))
    }
    if range {
        c.extend([W::LocalGet(n - 3), W::LocalGet(n - 2)])
    } else {
        c.extend([NIL, NIL])
    }
    c.push(if enumeration {
        W::LocalGet(n)
    } else if boolean {
        W::LocalGet(tmp + 1)
    } else {
        NIL
    });
    if list {
        c.extend([W::LocalGet(n - 1), W::LocalGet(n)])
    } else {
        c.extend([W::I32Const(0), W::I32Const(0)])
    }
    c.extend([
        if object { W::LocalGet(2) } else { NIL },
        NIL,
        W::StructNew(val),
    ]);
    if object {
        c.push(write(el, 5))
    } else {
        c.extend([call(MAP, "put", PUT, l)?, W::Drop])
    }
    Ok(())
}
fn read<T: Read + Seek>(
    name: &str,
    tmp: u32,
    el: u32,
    val: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<()> {
    let object = name.contains("Object");
    if object {
        field(el, 5, tmp, c)
    } else {
        field(el, 4, tmp, c);
        c.extend([W::LocalGet(2), call(MAP, "get", FIND, l)?])
    }
    c.extend([W::LocalTee(tmp + 1), W::RefIsNull]);
    if name == "getObjectValueType" {
        c.extend([W::If(E), W::I32Const(0), W::Return, W::End])
    } else if object {
        missing("No object within element ", 1, "!", l, c)
    } else if name == "getAttributeDescription" {
        check("No such attribute!", l, c)
    } else {
        missing("No such attribute \"", 2, "\"!", l, c)
    }
    let slot = match name {
        "getAttributeValueType" | "getObjectValueType" => 0,
        "getAttributeDataType" => 1,
        "isAttributeRequired" => 2,
        "getAttributeDefaultValue" | "getObjectDefaultValue" => 3,
        "getAttributeMinValue" | "getObjectMinValue" => 4,
        "getAttributeMaxValue" | "getObjectMaxValue" => 5,
        "getAttributeEnumerations" | "getObjectEnumerations" => 6,
        "getAttributeListMinLength" | "getObjectArrayMinLength" => 7,
        "getAttributeListMaxLength" | "getObjectArrayMaxLength" => 8,
        "getObjectClass" => 9,
        "getAttributeDescription" => 10,
        _ => unreachable!("metadata query {name}"),
    };
    if matches!(slot, 4..=8) {
        field(val, 0, tmp + 1, c);
        let message = match slot {
            4 | 5 => {
                c.extend([W::I32Const(2), W::I32And, W::I32Eqz]);
                if object {
                    "Not a range!"
                } else {
                    "Attribute not a range!"
                }
            }
            6 => {
                c.extend([W::I32Const(16), W::I32Ne]);
                if object {
                    "Not an enumeration!"
                } else {
                    "Attribute not an enumeration!"
                }
            }
            _ => {
                c.extend([W::I32Const(32), W::I32Ne]);
                if object {
                    "Not a list!"
                } else {
                    "Attribute not a list!"
                }
            }
        };
        check(message, l, c)
    }
    field(val, slot, tmp + 1, c);
    if slot == 6 {
        if object {
            c.push(call(COLLECTION, "toArray", "()[Ljava/lang/Object;", l)?)
        } else {
            to_strings(l, c)?
        }
    }
    Ok(())
}
