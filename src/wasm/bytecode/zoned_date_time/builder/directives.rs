use super::*;
use W::{Call, I32Const as Int, LocalGet as Get};

pub(super) fn emit<R: Read + Seek>(
    class: u32,
    op: i32,
    extra: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    let chars = l.classes.load("[C")?;
    let string = l.runtime_string();
    let null = W::RefNull(ARRAY_HEAP);
    let error = match op {
        0 | 7 | 8 | 14 => 1,
        1 => {
            if extra {
                3
            } else {
                2
            }
        }
        2 => {
            require_nonnull(1, "field", l, c);
            3
        }
        3 => {
            require_nonnull(1, "field", l, c);
            if extra {
                require_nonnull(4, "baseDate", l, c)
            }
            5
        }
        4 if !extra => 1,
        5 => {
            require_nonnull(1, "pattern", l, c);
            require_nonnull(2, "noOffsetText", l, c);
            3
        }
        12 => 3,
        13 => {
            require_nonnull(1, "requestedTemplate", l, c);
            2
        }
        _ => {
            require_nonnull(1, "textStyle", l, c);
            if extra && op != 4 {
                require_nonnull(2, "preferredZones", l, c);
                3
            } else {
                2
            }
        }
    };
    let preferred = extra && matches!(op, 9 | 10);
    if preferred {
        use crate::wasm::bytecode::collections::Class as Coll;
        let set = Builtin::Collections(Coll::Set);
        let iter = Builtin::Collections(Coll::Iterator);
        // Zone IDs never contain a newline. Capture a snapshot before borrowing
        // builder state because Set iteration can call application code.
        c.extend([
            Get(2),
            Call(virtual_call(set, "iterator", "()Ljava/util/Iterator;", l)?),
            W::LocalSet(2),
            Call(concat::word("", l)),
            W::LocalSet(3),
            W::Block(BlockType::Empty),
            W::Loop(BlockType::Empty),
            Get(2),
            Call(virtual_call(iter, "hasNext", "()Z", l)?),
            W::I32Eqz,
            W::BrIf(1),
            Get(3),
            Get(2),
            Call(virtual_call(iter, "next", "()Ljava/lang/Object;", l)?),
            Call(virtual_call(ZoneId.builtin(), "getId", GET_ID, l)?),
            Call(concat::word("\n", l)),
            Call(l.concatenate_strings(3)),
            W::LocalSet(3),
            W::Br(0),
            W::End,
            W::End,
        ]);
    }
    state(class, c);
    let date_base = op == 3 && extra;
    if date_base {
        let date = l
            .classes
            .load_builtin(crate::wasm::bytecode::local_date::Class::Date.builtin());
        c.extend([
            Get(4),
            W::RefTestNonNull(HeapType::Concrete(date)),
            W::LocalTee(error + 1),
            W::If(BlockType::Result(ValType::I32)),
            Int(15),
            W::Else,
            Int(16),
            W::End,
        ]);
    } else {
        c.push(Int(op));
    }
    if matches!(op, 2 | 3) {
        fields::selector(l.classes.load_builtin(Builtin::ChronoField), c)
    } else {
        c.push(Int(-1))
    }
    match op {
        4 if extra => {
            field(l.classes.load_builtin(TextStyle.builtin()), 1, 1, c);
            c.push(Int(0))
        }
        4 => c.extend([Int(-1), Int(0)]),
        0 => c.extend([Int(i32::from(extra)), Int(0)]),
        1 => c.extend([Get(1), if extra { Get(2) } else { Int(32) }]),
        3 => c.extend([Get(2), Get(3)]),
        6 | 9 | 10 | 11 => {
            field(l.classes.load_builtin(TextStyle.builtin()), 1, 1, c);
            c.push(Int(0))
        }
        12 => {
            for slot in [1, 2] {
                c.extend([
                    Get(slot),
                    W::RefIsNull,
                    W::If(BlockType::Result(ValType::I32)),
                    Int(-1),
                    W::Else,
                    Get(slot),
                    Call(virtual_call(Builtin::Enum, "ordinal", "()I", l)?),
                    W::End,
                ]);
            }
        }
        _ => c.extend([Int(0), Int(0)]),
    }
    match op {
        2 => c.push(Get(2)),
        3 if extra => c.extend([
            Get(error + 1),
            W::If(BlockType::Result(ValType::I64)),
            Get(4),
            Call(virtual_call(
                crate::wasm::bytecode::local_date::Class::Chrono.builtin(),
                "toEpochDay",
                "()J",
                l,
            )?),
            W::Else,
            W::I64Const(0),
            W::End,
        ]),
        3 => c.extend([Get(4), W::I64ExtendI32S]),
        _ => c.push(W::I64Const(0)),
    }
    for slot in [1, 2] {
        if preferred && slot == 1 {
            c.extend(crate::wasm::bytecode::standard::text(3, string, chars));
        } else if op == 5 || op == 13 && slot == 1 {
            c.extend(crate::wasm::bytecode::standard::text(slot, string, chars))
        } else {
            c.push(null.clone())
        }
    }
    empty_chars(l, c)?;
    c.push(Call(l.import(Import::ZonedBuilderDirective)));
    if op == 3 && !extra {
        c.push(W::If(BlockType::Empty));
        throw_message(
            Builtin::DateTimeException,
            concat::word("Unable to add printer-parser as the range exceeds the capacity of an int", l),
            l,
            c,
        );
        c.push(W::End);
    } else {
        c.push(W::Drop);
    }
    append_result(error, chars, l, c);
    if date_base {
        c.extend([Get(error + 1), W::I32Eqz, W::If(BlockType::Empty)]);
        fields::record_object(class, error, false, 4, l, c)?;
        c.push(W::End);
        return Ok(vec![PAYLOAD, ValType::I32]);
    }
    Ok(vec![PAYLOAD])
}

pub(super) fn skeleton<R: Read + Seek>(
    class: u32,
    pattern: bool,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<Vec<ValType>> {
    require_nonnull(0, "requestedTemplate", l, c);
    if !pattern {
        // Keep the template until a locale is selected, including withLocale copies.
        let (builder, init) = crate::wasm::bytecode::collections::constructor(
            class,
            FormatterBuilder.builtin(),
            "()V",
            l,
        )?;
        c.extend([
            W::StructNewDefault(builder),
            W::LocalTee(1),
            Call(init),
            Get(1),
            Get(0),
            Call(virtual_call(
                FormatterBuilder.builtin(),
                "appendLocalized",
                PATTERN,
                l,
            )?),
            Call(virtual_call(
                FormatterBuilder.builtin(),
                "toFormatter",
                FORMATTED,
                l,
            )?),
        ]);
        iso(l, c);
        c.push(Call(virtual_call(
            Formatter.builtin(),
            "withChronology",
            "(Ljava/time/chrono/Chronology;)Ljava/time/format/DateTimeFormatter;",
            l,
        )?));
        return Ok(vec![PAYLOAD]);
    }
    require_nonnull(1, "chrono", l, c);
    require_nonnull(2, "locale", l, c);
    let chars = l.classes.load("[C")?;
    let string = l.runtime_string();
    c.extend(crate::wasm::bytecode::standard::text(0, string, chars));
    c.extend([
        Get(2),
        W::RefCastNonNull(HeapType::Abstract {
            shared: false,
            ty: AbstractHeapType::Struct,
        }),
        Int(l.classes.target_release().into()),
        Call(l.import(Import::ZonedSkeleton)),
        W::LocalSet(3),
        W::StructNew(string),
        W::LocalSet(0),
    ]);
    for (status, exception) in [
        (1, Builtin::IllegalArgumentException),
        (2, Builtin::DateTimeException),
    ] {
        c.extend([Get(3), Int(status), W::I32Eq, W::If(BlockType::Empty)]);
        c.extend(exceptions::new_throwable(
            l.exception(exception),
            W::RefNull(NULL_REF),
            Get(0),
            false,
        ));
        c.extend([W::Throw(TAG), W::End]);
    }
    c.push(Get(0));
    Ok(vec![ValType::I32])
}
