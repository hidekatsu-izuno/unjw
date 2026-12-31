//! Guest identities and callbacks for immutable tab sets.
use super::*;
use unjw_swing::text::style::TabStop;
const READ: &str = "()Ljava/lang/String;";
const EQUALS: &str = "(Ljava/lang/Object;)Z";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let owner = m.class.as_str();
    let key = m.name.as_str();
    let mut locals = vec![];
    macro_rules! get {
        ($n:expr,$k:expr,$ty:expr) => {
            field(class, slot(l, class, m, owner, $k, $ty)?, $n, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$ty:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, owner, $k, $ty)?),
            ])
        };
    }
    macro_rules! vf {
        ($t:expr,$k:expr,$d:expr) => {
            l.virtual_call(class, &method($t, $k, $d), false)?.0
        };
    }
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(vf!($t, $k, $d))
        };
    }
    macro_rules! concat {
        () => {
            call!(STRING, "concat", "(Ljava/lang/String;)Ljava/lang/String;")
        };
    }
    if key == "equals" {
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
    }
    if owner == TAB_STOP {
        match key {
            "<init>" => {
                put!("position", "F", LocalGet(1));
                for (index, name) in [(2, "alignment"), (3, "leader")] {
                    put!(
                        name,
                        "I",
                        if m.descriptor == "(F)V" {
                            I32Const(0)
                        } else {
                            LocalGet(index)
                        }
                    );
                }
            }
            "getPosition" => get!(0, "position", "F"),
            "getAlignment" => get!(0, "alignment", "I"),
            "getLeader" => get!(0, "leader", "I"),
            "equals" => {
                get!(0, "position", "F");
                get!(1, "position", "F");
                c.push(F32Eq);
                for k in ["alignment", "leader"] {
                    get!(0, k, "I");
                    get!(1, k, "I");
                    c.extend([I32Eq, I32And]);
                }
            }
            "hashCode" => {
                get!(0, "position", "F");
                get!(0, "alignment", "I");
                get!(0, "leader", "I");
                c.push(Call(l.import(Import::SwingTabHash)));
            }
            "toString" => {
                locals.push(PAYLOAD);
                c.extend([literal(l, "tab @"), LocalSet(1)]);
                for (_, id, name) in TabStop::ALIGNMENTS.into_iter().skip(1) {
                    get!(0, "alignment", "I");
                    c.extend([
                        I32Const(id),
                        I32Eq,
                        If(EMPTY),
                        literal(l, &format!("{name}tab @")),
                        LocalSet(1),
                        End,
                    ]);
                }
                c.push(LocalGet(1));
                get!(0, "position", "F");
                c.extend([
                    Call(l.call(
                        class,
                        &method(STRING, "valueOf", "(F)Ljava/lang/String;"),
                        false,
                    )?),
                    concat!(),
                    LocalSet(1),
                ]);
                get!(0, "leader", "I");
                c.extend([
                    If(EMPTY),
                    LocalGet(1),
                    literal(l, " (w/leaders)"),
                    concat!(),
                    LocalSet(1),
                    End,
                    LocalGet(1),
                ]);
            }
            _ => unreachable!(),
        }
    } else {
        let array = l.classes.load(TAB_ARRAY)?;
        match key {
            "<init>" => {
                put!("hashCode", "I", I32Const(i32::MAX));
                let src = l.classes.reference_array().context("tab array")?;
                locals.extend([PAYLOAD, ValType::I32]);
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(BlockType::Result(ValType::I32)),
                    I32Const(0),
                    Else,
                    LocalGet(1),
                    cast(src),
                    ArrayLen,
                    End,
                    LocalTee(3),
                    l.new_array(array),
                    LocalSet(2),
                    LocalGet(3),
                    If(EMPTY),
                    LocalGet(2),
                    cast(array),
                    I32Const(0),
                    LocalGet(1),
                    cast(src),
                    I32Const(0),
                    LocalGet(3),
                    W::ArrayCopy {
                        array_type_index_dst: array,
                        array_type_index_src: src,
                    },
                    End,
                ]);
                put!("tabs", TAB_ARRAY, LocalGet(2));
            }
            "getTabCount" => {
                get!(0, "tabs", TAB_ARRAY);
                c.extend([cast(array), ArrayLen]);
            }
            "getTab" => {
                c.extend([
                    LocalGet(1),
                    LocalGet(0),
                    call!(TAB_SET, "getTabCount", "()I"),
                    I32GeU,
                    If(EMPTY),
                    LocalGet(1),
                    Call(l.call(
                        class,
                        &method(STRING, "valueOf", "(I)Ljava/lang/String;"),
                        false,
                    )?),
                    literal(l, " is outside the range of tabs"),
                    concat!(),
                    LocalSet(2),
                ]);
                locals.push(PAYLOAD);
                exceptions::throw_new_with_message(
                    l.exception(Builtin::IllegalArgumentException),
                    LocalGet(2),
                    &mut c,
                );
                c.push(End);
                get!(0, "tabs", TAB_ARRAY);
                c.extend([cast(array), LocalGet(1), ArrayGet(array)]);
            }
            "getTabAfter" => {
                locals.push(ValType::I32);
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    call!(TAB_SET, "getTabIndexAfter", "(F)I"),
                    LocalTee(2),
                    I32Const(-1),
                    I32Eq,
                    If(EMPTY),
                    RefNull(NULL_REF),
                    Return,
                    End,
                ]);
                get!(0, "tabs", TAB_ARRAY);
                c.extend([cast(array), LocalGet(2), ArrayGet(array)]);
            }
            "getTabIndex" | "getTabIndexAfter" | "equals" | "hashCode" => {
                let op = match key {
                    "getTabIndex" => 0,
                    "getTabIndexAfter" => 1,
                    "equals" => 2,
                    _ => 3,
                };
                if op == 3 {
                    locals.push(ValType::I32);
                    get!(0, "hashCode", "I");
                    c.extend([
                        LocalTee(1),
                        I32Const(i32::MAX),
                        I32Ne,
                        If(EMPTY),
                        LocalGet(1),
                        Return,
                        End,
                    ]);
                }
                if op == 2 {
                    c.extend([
                        LocalGet(0),
                        call!(TAB_SET, "getTabCount", "()I"),
                        LocalGet(1),
                        call!(TAB_SET, "getTabCount", "()I"),
                        I32Ne,
                        If(EMPTY),
                        I32Const(0),
                        Return,
                        End,
                    ]);
                }
                c.extend([
                    I32Const(op),
                    LocalGet(0),
                    if op == 0 || op == 2 {
                        LocalGet(1)
                    } else {
                        RefNull(NULL_REF)
                    },
                    LocalGet(0),
                    call!(TAB_SET, "getTabCount", "()I"),
                    if op == 1 {
                        LocalGet(1)
                    } else {
                        F32Const(0.0.into())
                    },
                    RefFunc(vf!(TAB_SET, "getTab", GET_TAB)),
                    RefFunc(vf!(TAB_STOP, "getPosition", "()F")),
                    RefFunc(vf!(TAB_STOP, "equals", EQUALS)),
                    RefFunc(vf!(TAB_STOP, "hashCode", "()I")),
                    Call(l.import(Import::SwingTabQuery)),
                ]);
                if op == 3 {
                    c.push(LocalTee(1));
                    put!("hashCode", "I", LocalGet(1));
                }
            }
            "toString" => {
                locals.extend([PAYLOAD, ValType::I32, ValType::I32]);
                c.extend([
                    literal(l, "[ "),
                    LocalSet(1),
                    LocalGet(0),
                    call!(TAB_SET, "getTabCount", "()I"),
                    LocalSet(3),
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(2),
                    LocalGet(3),
                    I32GeS,
                    BrIf(1),
                    LocalGet(2),
                    If(EMPTY),
                    LocalGet(1),
                    literal(l, " - "),
                    concat!(),
                    LocalSet(1),
                    End,
                    LocalGet(1),
                    LocalGet(0),
                    LocalGet(2),
                    call!(TAB_SET, "getTab", GET_TAB),
                    call!(TAB_STOP, "toString", READ),
                    concat!(),
                    LocalSet(1),
                    LocalGet(2),
                    I32Const(1),
                    I32Add,
                    LocalSet(2),
                    Br(0),
                    End,
                    End,
                    LocalGet(1),
                    literal(l, " ]"),
                    concat!(),
                ]);
            }
            _ => unreachable!(),
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
