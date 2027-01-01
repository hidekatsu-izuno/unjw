use super::*;
use crate::wasm::bytecode::arrays::Helper as ArrayHelper;
pub(super) fn emit<T: Read + Seek>(
    k: Class,
    n: &str,
    d: &str,
    class: u32,
    l: &mut Linker<T>,
    c: &mut Code,
) -> Result<Vec<ValType>> {
    let mut locals = vec![];
    match (k, n) {
        (DataLineInfo, "<init>") => {
            let a = l.classes.load("[Ljavax/sound/sampled/AudioFormat;")?;
            put(class, 0, W::LocalGet(1), c);
            c.extend([
                W::LocalGet(0),
                cast(class),
                W::LocalGet(2),
                W::RefIsNull,
                W::If(BlockType::Result(R)),
                W::I32Const(0),
                W::ArrayNewDefault(a),
                W::Else,
                W::LocalGet(2),
            ]);
            if d.contains(";[") {
                c.push(W::Call(l.array_helper(ArrayHelper::Clone)));
            } else {
                c.push(W::ArrayNewFixed {
                    array_type_index: a,
                    array_size: 1,
                });
            }
            c.extend([W::End, store(class, 1)]);
            put(
                class,
                2,
                if d.ends_with("I)V") {
                    W::LocalGet(3)
                } else {
                    W::I32Const(-1)
                },
                c,
            );
            put(
                class,
                3,
                if d.ends_with("II)V") {
                    W::LocalGet(4)
                } else if d.ends_with("I)V") {
                    W::LocalGet(3)
                } else {
                    W::I32Const(-1)
                },
                c,
            );
        }
        (DataLineInfo, "getFormats")
        | (CompoundControl, "getMemberControls")
        | (EnumControl, "getValues") => {
            // A caller can supply a subtype array. Keep its component type
            // in the defensive copy, just as Java array.clone() does.
            field(class, if k == EnumControl { 2 } else { 1 }, 0, c);
            c.push(W::Call(l.array_helper(ArrayHelper::Clone)));
        }
        (DataLineInfo, "isFormatSupported") => {
            l.classes.load("[Ljavax/sound/sampled/AudioFormat;")?;
            let a = l.classes.reference_array().unwrap();
            locals.push(I);
            c.extend([W::Block(E), W::Loop(E), W::LocalGet(2)]);
            field(class, 1, 0, c);
            c.extend([cast(a), W::ArrayLen, W::I32GeU, W::BrIf(1), W::LocalGet(1)]);
            field(class, 1, 0, c);
            c.extend([
                cast(a),
                W::LocalGet(2),
                W::ArrayGet(a),
                call(B(AudioFormat), "matches", MATCH, l)?,
                W::If(E),
                W::I32Const(1),
                W::Return,
                W::End,
                W::LocalGet(2),
                W::I32Const(1),
                W::I32Add,
                W::LocalSet(2),
                W::Br(0),
                W::End,
                W::End,
                W::I32Const(0),
            ]);
        }
        (DataLineInfo, "getMinBufferSize") => field(class, 2, 0, c),
        (DataLineInfo, "getMaxBufferSize") => field(class, 3, 0, c),
        (_, "matches") => {
            c.push(W::LocalGet(1));
            l.type_test(class, c);
            c.extend([W::I32Eqz, W::If(E), W::I32Const(0), W::Return, W::End]);
            field(class, 0, 0, c);
            field(class, 0, 1, c);
            c.push(call(
                Builtin::Class,
                "isAssignableFrom",
                "(Ljava/lang/Class;)Z",
                l,
            )?);
            if k == DataLineInfo {
                // The requested buffer range must fit inside the offered one.
                // A negative bound on either side leaves that end unrestricted.
                c.extend([W::I32Eqz, W::If(E), W::I32Const(0), W::Return, W::End]);
                for (slot, outside) in [(2, W::I32LtS), (3, W::I32GtS)] {
                    for receiver in [0, 1] {
                        field(class, slot, receiver, c);
                        c.extend([W::I32Const(0), W::I32GeS]);
                    }
                    c.push(W::I32And);
                    field(class, slot, 0, c);
                    field(class, slot, 1, c);
                    c.extend([outside, W::I32And, W::If(E), W::I32Const(0), W::Return, W::End]);
                }
                l.classes.load("[Ljavax/sound/sampled/AudioFormat;")?;
                let array = l.classes.reference_array().unwrap();
                locals.push(I);
                c.extend([W::Block(E), W::Loop(E), W::LocalGet(2)]);
                field(class, 1, 0, c);
                c.extend([cast(array), W::ArrayLen, W::I32GeU, W::BrIf(1), W::LocalGet(1)]);
                field(class, 1, 0, c);
                c.extend([
                    cast(array), W::LocalGet(2), W::ArrayGet(array),
                    call(B(DataLineInfo), "isFormatSupported", MATCH, l)?,
                    W::I32Eqz, W::If(E), W::I32Const(0), W::Return, W::End,
                    W::LocalGet(2), W::I32Const(1), W::I32Add, W::LocalSet(2),
                    W::Br(0), W::End, W::End, W::I32Const(1),
                ]);
            }
            if k == PortInfo {
                field(class, 1, 0, c);
                field(class, 1, 1, c);
                c.extend([call(Builtin::String, "equals", EQ, l)?, W::I32And]);
                field(class, 2, 0, c);
                field(class, 2, 1, c);
                c.extend([W::I32Eq, W::I32And]);
            }
        }
        (MixerInfo, "<init>") => put_args(class, &[1, 2, 3, 4], c),
        (EnumControl, "<init>") => put_args(class, &[1, 3, 2], c),
        (EnumControl, "setValue") => {
            l.classes.load("[Ljava/lang/Object;")?;
            let array = l.classes.reference_array().unwrap();
            locals.push(I);
            c.extend([W::Block(E), W::Loop(E), W::LocalGet(2)]);
            field(class, 2, 0, c);
            c.extend([cast(array), W::ArrayLen, W::I32GeU, W::If(E)]);
            throw(Builtin::IllegalArgumentException, l, c);
            c.push(W::End);
            field(class, 2, 0, c);
            c.extend([
                cast(array),
                W::LocalGet(2),
                W::ArrayGet(array),
                W::LocalGet(1),
                call(Builtin::Object, "equals", EQ, l)?,
                W::BrIf(1),
                W::LocalGet(2),
                W::I32Const(1),
                W::I32Add,
                W::LocalSet(2),
                W::Br(0),
                W::End,
                W::End,
            ]);
            put(class, 1, W::LocalGet(1), c);
        }
        (PortInfo | LineEvent, "<init>") => put_args(class, &[1, 2, 3], c),
        (CompoundControl, "<init>") => put_args(class, &[1, 2], c),
        (ReverbType, "<init>") => put_args(class, &[1, 2, 3, 4, 5, 6], c),
        (BooleanControl, "<init>") => {
            put_args(class, &[1, 2], c);
            if d.ends_with("Z)V") {
                put(class, 2, lit("true", l), c);
                put(class, 3, lit("false", l), c);
            } else {
                put(class, 2, W::LocalGet(3), c);
                put(class, 3, W::LocalGet(4), c);
            }
        }
        (FloatControl, "<init>") => {
            c.extend([
                W::LocalGet(2),
                W::LocalGet(3),
                W::F32Gt,
                W::LocalGet(6),
                W::LocalGet(2),
                W::F32Lt,
                W::I32Or,
                W::LocalGet(6),
                W::LocalGet(3),
                W::F32Gt,
                W::I32Or,
                W::If(E),
            ]);
            throw(Builtin::IllegalArgumentException, l, c);
            c.push(W::End);
            put_args(class, &[1, 2, 3, 4, 5, 6, 7], c);
            for i in 7..=9 {
                if d.matches("String;").count() > 1 {
                    c.extend([
                        W::LocalGet(i + 1),
                        W::RefIsNull,
                        W::If(E),
                        lit("", l),
                        W::LocalSet(i + 1),
                        W::End,
                    ]);
                    put(class, i, W::LocalGet(i + 1), c);
                } else {
                    put(class, i, lit("", l), c);
                }
            }
        }
        (_, "<init>") => put(class, 0, W::LocalGet(1), c),
        (_, "equals") => c.extend([W::LocalGet(0), W::LocalGet(1), W::RefEq]),
        (_, "hashCode") => c.extend([
            W::LocalGet(0),
            W::Call(static_call(
                class,
                Builtin::System,
                "identityHashCode",
                "(Ljava/lang/Object;)I",
                l,
            )?),
        ]),
        (PortInfo, "getName") => field(class, 1, 0, c),
        (PortInfo, "isSource") => field(class, 2, 0, c),
        (PortInfo, "toString") => {
            field(class, 1, 0, c);
            field(class, 2, 0, c);
            c.extend([
                W::If(BlockType::Result(R)),
                lit(" source port", l),
                W::Else,
                lit(" target port", l),
                W::End,
                W::Call(l.concatenate_strings(2)),
            ]);
        }
        (MixerInfo, "toString") => {
            field(class, 0, 0, c);
            c.push(lit(", version ", l));
            field(class, 3, 0, c);
            c.push(W::Call(l.concatenate_strings(3)));
        }
        (LineInfo | DataLineInfo, "toString") => {
            field(class, 0, 0, c);
            c.extend([
                call(Builtin::Class, "isInterface", "()Z", l)?,
                W::If(BlockType::Result(R)),
                lit("interface ", l),
                W::Else,
                lit("class ", l),
                W::End,
            ]);
            field(class, 0, 0, c);
            c.extend([
                call(Builtin::Class, "getSimpleName", TEXT, l)?,
                W::Call(l.concatenate_strings(2)),
            ]);
            if k == DataLineInfo {
                locals.push(R);
                l.classes.load("[Ljavax/sound/sampled/AudioFormat;")?;
                let a = l.classes.reference_array().unwrap();
                c.push(W::LocalSet(1));
                field(class, 1, 0, c);
                c.extend([
                    cast(a),
                    W::ArrayLen,
                    W::I32Const(1),
                    W::I32Eq,
                    W::If(E),
                    W::LocalGet(1),
                    lit(" supporting format ", l),
                ]);
                field(class, 1, 0, c);
                c.extend([
                    cast(a),
                    W::I32Const(0),
                    W::ArrayGet(a),
                    call(B(AudioFormat), "toString", TEXT, l)?,
                    W::Call(l.concatenate_strings(3)),
                    W::LocalSet(1),
                    W::End,
                ]);
                let number = static_call(class, Builtin::String, "valueOf", "(I)Ljava/lang/String;", l)?;
                for (min, max, prefix) in [
                    (true, true, ", and buffers of "),
                    (true, false, ", and buffers of at least "),
                    (false, true, ", and buffers of up to "),
                ] {
                    field(class, 2, 0, c);
                    if min && !max {
                        c.extend([W::I32Const(0), W::I32GtS]);
                    } else {
                        c.extend([W::I32Const(-1), if min { W::I32Ne } else { W::I32Eq }]);
                    }
                    field(class, 3, 0, c);
                    c.extend([
                        W::I32Const(-1), if max { W::I32Ne } else { W::I32Eq },
                        W::I32And, W::If(E), W::LocalGet(1), lit(prefix, l),
                    ]);
                    if min {
                        field(class, 2, 0, c);
                        c.push(W::Call(number));
                    }
                    if min && max {
                        c.push(lit(" to ", l));
                    }
                    if max {
                        field(class, 3, 0, c);
                        c.push(W::Call(number));
                    }
                    c.extend([
                        lit(" bytes", l),
                        W::Call(l.concatenate_strings(if min && max { 6 } else { 4 })),
                        W::Return, W::End,
                    ]);
                }
                c.push(W::LocalGet(1));
            }
        }
        (LineEvent, "getType") => field(class, 1, 0, c),
        (LineEvent, "toString") => {
            field(class, 1, 0, c);
            c.extend([
                call(Builtin::Object, "toString", TEXT, l)?,
                lit(" event from line ", l),
            ]);
            field(class, 0, 0, c);
            c.extend([
                call(Builtin::Object, "toString", TEXT, l)?,
                W::Call(l.concatenate_strings(3)),
            ]);
        }
        (BooleanControl, "getStateLabel") => {
            c.extend([W::LocalGet(1), W::If(BlockType::Result(R))]);
            field(class, 2, 0, c);
            c.push(W::Else);
            field(class, 3, 0, c);
            c.push(W::End);
        }
        (FloatControl, "setValue" | "shift") => {
            let arg = 1;
            c.push(W::LocalGet(arg));
            field(class, 1, 0, c);
            c.extend([W::F32Lt, W::LocalGet(arg)]);
            field(class, 2, 0, c);
            c.extend([W::F32Gt, W::I32Or, W::If(E)]);
            throw(Builtin::IllegalArgumentException, l, c);
            c.push(W::End);
            if n == "shift" {
                c.extend([
                    W::LocalGet(0),
                    W::LocalGet(2),
                    call(B(FloatControl), "setValue", "(F)V", l)?,
                ]);
            } else {
                put(class, 5, W::LocalGet(arg), c);
            }
        }
        (FloatControl, "getValue") => field(class, 5, 0, c),
        (_, "setValue") => put(class, 1, W::LocalGet(1), c),
        (Control | BooleanControl | FloatControl | EnumControl | CompoundControl, "toString") => {
            field(class, 0, 0, c);
            c.extend([
                call(Builtin::Object, "toString", TEXT, l)?,
                lit(" control", l),
                W::Call(l.concatenate_strings(2)),
            ]);
            if matches!(k, BooleanControl | FloatControl | EnumControl) {
                c.push(lit(" with current value: ", l));
                if k == FloatControl {
                    let number = static_call(
                        class,
                        Builtin::String,
                        "valueOf",
                        "(F)Ljava/lang/String;",
                        l,
                    )?;
                    field(class, 5, 0, c);
                    c.extend([W::Call(number), lit(" ", l)]);
                    field(class, 6, 0, c);
                    c.push(lit(" (range: ", l));
                    field(class, 1, 0, c);
                    c.extend([W::Call(number), lit(" - ", l)]);
                    field(class, 2, 0, c);
                    c.extend([
                        W::Call(number),
                        lit(")", l),
                        W::Call(l.concatenate_strings(10)),
                    ]);
                } else {
                    if k == BooleanControl {
                        c.push(W::LocalGet(0));
                        field(class, 1, 0, c);
                        c.push(call(
                            B(BooleanControl),
                            "getStateLabel",
                            "(Z)Ljava/lang/String;",
                            l,
                        )?);
                    } else {
                        field(class, 1, 0, c);
                        c.push(W::Call(static_call(
                            class,
                            Builtin::String,
                            "valueOf",
                            "(Ljava/lang/Object;)Ljava/lang/String;",
                            l,
                        )?));
                    }
                    c.push(W::Call(l.concatenate_strings(3)));
                }
            }
        }
        _ => field(
            class,
            match n {
                "getVendor"
                | "getValue"
                | "getMemberControls"
                | "getMinimum"
                | "getEarlyReflectionDelay" => 1,
                "getFramePosition"
                | "getDescription"
                | "getValues"
                | "getMaximum"
                | "getEarlyReflectionIntensity" => 2,
                "getVersion" | "getPrecision" | "getLateReflectionDelay" => 3,
                "getUpdatePeriod" | "getLateReflectionIntensity" => 4,
                "getDecayTime" => 5,
                "getUnits" => 6,
                "getMinLabel" => 7,
                "getMidLabel" => 8,
                "getMaxLabel" => 9,
                _ => 0,
            },
            0,
            c,
        ),
    }
    Ok(locals)
}
