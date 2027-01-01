//! Guest storage for AbstractDocument.Content. Rust moves the UTF-16 gap.
//! Maintain the guest array identity for Segment and application subclasses.
use super::*;
pub(super) mod document;
use unjw_swing::api::text::content::{
    ALTER, ARRAY, CAPTURE, CONTENT_TYPE, FLAT, FLAT_INSERT, FLAT_MARK, FLAT_REMOVE, GAP,
    GAP_INSERT, GAP_MARK, GAP_REMOVE, INIT, INSERT, LIST, REMOVE, RESTORE, RESTORE_GAP, SAVED,
    STRING_TYPE, VECTOR,
};
use unjw_swing::text::content::guest;
const I: ValType = ValType::I32;
const VEC: &str = "java/util/Vector";
const WEAK: &str = "java/lang/ref/WeakReference";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<Op>,
) -> Result<Body> {
    let name = m.class.as_str();
    let key = m.name.as_str();
    let gap = matches!(name, GAP | GAP_MARK | GAP_INSERT | GAP_REMOVE);
    let base = if gap { GAP } else { FLAT };
    let mut locals = vec![];
    let n = l.signature(&m.descriptor)?.params.len() as u32 + 1;
    let arr = l.classes.load(ARRAY)?;
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! stat {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.call(class, &method($t, $k, $d), false)?)
        };
    }
    macro_rules! get {
        ($k:expr,$d:expr) => {
            field(class, read_slot(l, class, m, name, $k, $d)?, 0, &mut c)
        };
    }
    macro_rules! put {
        ($k:expr,$d:expr,$v:expr) => {
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, name, $k, $d)?),
            ])
        };
    }
    macro_rules! ctor {
        ($t:expr,$d:expr,$tmp:expr) => {{
            let id = l.allocate(class, $t)?;
            let init = l
                .construct(class, &method($t, "<init>", $d), id, id)?
                .context("content dependency")?;
            c.extend([l.new_object(id), LocalTee($tmp)]);
            Call(init)
        }};
    }
    macro_rules! change {
        () => {
            Call(
                l.special_call(class, &method(name, "change", ALTER), false)?
                    .0,
            )
        };
    }
    macro_rules! copy {
        ($src:expr,$from:expr,$dst:expr,$to:expr,$len:expr) => {
            c.extend([
                LocalGet($dst),
                cast(arr),
                $to,
                LocalGet($src),
                cast(arr),
                $from,
                $len,
                W::ArrayCopy {
                    array_type_index_dst: arr,
                    array_type_index_src: arr,
                },
            ])
        };
    }
    // Keep only weak references to live positions. An edit snapshot can
    // retain a strong reference until its offsets have been restored.
    macro_rules! scan_marks {
        ($pos:expr,$body:block)=>{{
            let node=l.allocate(class,SAVED)?;
            let next=slot(l,class,m,SAVED,"next",OBJ)?;
            let weak=slot(l,class,m,SAVED,"position",OBJ)?;
            let current=n+locals.len() as u32;
            let previous=current+1;
            locals.extend([PAYLOAD,PAYLOAD]);
            get!("marks",OBJ);
            c.extend([LocalSet(current),Block(EMPTY),Loop(EMPTY),LocalGet(current),RefIsNull,BrIf(1)]);
            field(node,weak,current,&mut c);
            c.extend([call!(WEAK,"get","()Ljava/lang/Object;"),LocalTee($pos),RefIsNull,If(EMPTY),
                LocalGet(previous),RefIsNull,If(EMPTY),LocalGet(0),cast(class)]);
            field(node,next,current,&mut c);
            c.extend([store(class,slot(l,class,m,name,"marks",OBJ)?),Else,LocalGet(previous),cast(node)]);
            field(node,next,current,&mut c);
            c.extend([store(node,next),End,Else]);
            $body
            c.extend([LocalGet(current),LocalSet(previous),End]);
            field(node,next,current,&mut c);
            c.extend([LocalSet(current),Br(0),End,End]);
        }};
    }
    match (name, key) {
        (VECTOR, "<init>") => {}
        (GAP_MARK | FLAT_MARK, "getOffset" | "toString") => {
            get!("offset", "I");
            if gap {
                c.extend([I32Const(0), stat!("java/lang/Math", "max", "(II)I")]);
            }
            if key == "toString" {
                c.push(stat!(
                    "java/lang/Integer",
                    "toString",
                    "(I)Ljava/lang/String;"
                ));
            }
        }
        (GAP_INSERT | GAP_REMOVE | FLAT_INSERT | FLAT_REMOVE, "<init>") => {
            let id = l.classes.load(BASE_EDIT)?;
            let init = l
                .construct(class, &method(BASE_EDIT, "<init>", "()V"), id, class)?
                .context("content edit")?;
            c.extend([LocalGet(0), Call(init)]);
            put!("content", CONTENT_TYPE, LocalGet(1));
            put!("offset", "I", LocalGet(2));
            put!("text", STRING_TYPE, LocalGet(3));
            put!("positions", LIST, LocalGet(4));
        }
        (GAP_INSERT | GAP_REMOVE | FLAT_INSERT | FLAT_REMOVE, "undo" | "redo") => {
            locals.extend([PAYLOAD, I, I, PAYLOAD]);
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(BASE_EDIT, key, "()V"), false)?
                        .0,
                ),
            ]);
            get!("content", CONTENT_TYPE);
            c.push(LocalSet(1));
            get!("offset", "I");
            c.push(LocalSet(2));
            get!("text", STRING_TYPE);
            c.extend([call!(STRING, "length", "()I"), LocalSet(3)]);
            if matches!(name, GAP_INSERT | FLAT_INSERT) == (key == "redo") {
                c.extend([LocalGet(1), LocalGet(2)]);
                get!("text", STRING_TYPE);
                c.extend([call!(base, "insertString", INSERT), Drop, LocalGet(1)]);
                get!("positions", LIST);
                if gap {
                    c.extend([LocalGet(2), LocalGet(3)]);
                }
                c.push(call!(
                    base,
                    "updateUndoPositions",
                    if gap { RESTORE_GAP } else { RESTORE }
                ));
                put!("positions", LIST, RefNull(NULL_REF));
            } else {
                c.extend([
                    LocalGet(1),
                    RefNull(NULL_REF),
                    LocalGet(2),
                    LocalGet(3),
                    call!(base, "getPositionsInRange", CAPTURE),
                    LocalSet(4),
                ]);
                put!("positions", LIST, LocalGet(4));
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    call!(base, "getString", READ),
                    LocalSet(4),
                ]);
                put!("text", STRING_TYPE, LocalGet(4));
                c.extend([
                    LocalGet(1),
                    LocalGet(2),
                    LocalGet(3),
                    call!(base, "remove", REMOVE),
                    Drop,
                ]);
            }
        }
        (_, "<init>") => {
            locals.extend([I, PAYLOAD]);
            let min = if gap { 2 } else { 1 };
            if n == 1 {
                c.push(I32Const(10));
            } else {
                c.extend([
                    LocalGet(1),
                    I32Const(min),
                    I32LtS,
                    If(BlockType::Result(I)),
                    I32Const(min),
                    Else,
                    LocalGet(1),
                    End,
                ]);
            }
            c.push(LocalSet(n));
            if gap {
                c.extend([
                    LocalGet(0),
                    LocalGet(n),
                    call!(GAP, "allocateArray", "(I)Ljava/lang/Object;"),
                ]);
            } else {
                c.extend([LocalGet(n), l.new_array(arr)]);
            }
            c.extend([
                LocalTee(n + 1),
                cast(arr),
                I32Const(0),
                I32Const(10),
                ArraySet(arr),
            ]);
            put!("data", ARRAY, LocalGet(n + 1));
            put!("start", "I", I32Const(1));
            put!("end", "I", LocalGet(n));
        }
        (_, "length") => {
            get!("start", "I");
            if gap {
                get!("data", ARRAY);
                c.extend([cast(arr), ArrayLen, I32Add]);
                get!("end", "I");
                c.push(I32Sub);
            }
        }
        (_, "allocateArray") => c.extend([LocalGet(1), l.new_array(arr)]),
        (_, "getArray") => get!("data", ARRAY),
        (_, "getArrayLength") => {
            get!("data", ARRAY);
            c.extend([cast(arr), ArrayLen]);
        }
        (_, "getGapStart") => get!("start", "I"),
        (_, "getGapEnd") => get!("end", "I"),
        (_, "resetMarksAtZero") => {} // Logical offsets already keep zero fixed.
        (_, "shiftGap" | "shiftEnd" | "shiftGapStartDown" | "shiftGapEndUp") => {
            c.push(LocalGet(0));
            match key {
                "shiftGap" | "shiftEnd" => c.extend([LocalGet(1), I32Const(0)]),
                "shiftGapStartDown" => {
                    c.push(LocalGet(1));
                    get!("start", "I");
                    c.extend([LocalGet(1), I32Sub]);
                }
                _ => {
                    get!("start", "I");
                    c.push(LocalGet(1));
                    get!("end", "I");
                    c.push(I32Sub);
                }
            }
            c.extend([
                I32Const(0),
                l.new_array(arr),
                I32Const(match key {
                    "shiftGap" => guest::MOVE,
                    "shiftEnd" => guest::GROW,
                    _ => guest::GAP,
                }),
                change!(),
            ]);
        }
        (_, "replace") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(4),
                l.new_array(arr),
                LocalSet(5),
                LocalGet(4),
                If(EMPTY),
            ]);
            copy!(3, I32Const(0), 5, I32Const(0), LocalGet(4));
            c.extend([
                End,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(5),
                I32Const(guest::GAP),
                change!(),
            ]);
        }
        (_, "change") => {
            locals.extend([PAYLOAD, I, I, PAYLOAD, I, I]);
            get!("data", ARRAY);
            c.push(cast(arr));
            get!("start", "I");
            get!("end", "I");
            c.extend([
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                cast(arr),
                LocalGet(4),
                Call(l.import(Import::SwingContentChange)),
                LocalSet(7),
                LocalSet(6),
                LocalSet(5),
                LocalGet(6),
                I32Const(0),
                I32LtS,
                If(EMPTY),
            ]);
            throw(Builtin::ArrayIndexOutOfBoundsException, l, &mut c);
            c.push(End);
            put!("data", ARRAY, LocalGet(5));
            put!("start", "I", LocalGet(6));
            put!("end", "I", LocalGet(7));
            let mark = if gap { GAP_MARK } else { FLAT_MARK };
            let id = l.classes.load(mark)?;
            let at = slot(l, class, m, mark, "offset", "I")?;
            c.extend([LocalGet(3), cast(arr), ArrayLen, LocalSet(9)]);
            scan_marks!(8, {
                field(id, at, 8, &mut c);
                c.extend([
                    LocalTee(10),
                    LocalGet(1),
                    I32GeS,
                    LocalGet(10),
                    I32Const(0),
                    I32GtS,
                    I32And,
                    If(EMPTY),
                    LocalGet(8),
                    cast(id),
                    LocalGet(10),
                    LocalGet(1),
                    LocalGet(2),
                    I32Add,
                    I32LtS,
                    If(BlockType::Result(I)),
                    LocalGet(1),
                    Else,
                    LocalGet(10),
                    LocalGet(2),
                    I32Sub,
                    LocalGet(9),
                    I32Add,
                    End,
                    store(id, at),
                    End,
                ]);
            });
        }
        (GAP, "getString") => {
            locals.push(PAYLOAD);
            let segment = l.allocate(class, SEGMENT)?;
            let init = ctor!(SEGMENT, "()V", 3);
            c.extend([
                init,
                LocalGet(0),
                LocalGet(1),
                LocalGet(2),
                LocalGet(3),
                call!(GAP, "getChars", unjw_swing::api::text::content::READ_CHARS),
            ]);
            for (key, ty) in [("array", ARRAY), ("offset", "I"), ("count", "I")] {
                field(
                    segment,
                    read_slot(l, class, m, SEGMENT, key, ty)?,
                    3,
                    &mut c,
                );
            }
            c.push(stat!(STRING, "valueOf", "([CII)Ljava/lang/String;"));
        }
        (_, "getString" | "getChars") => {
            locals.extend([PAYLOAD, I, I, I, PAYLOAD, I, I]);
            let start = n + 1;
            let end = n + 2;
            let stop = n + 3;
            let data = n + 4;
            let offset = n + 5;
            let error = n + 6;
            c.extend([LocalGet(1), LocalGet(2), I32Add, LocalSet(stop)]);
            if gap {
                c.extend([
                    LocalGet(1),
                    I32Const(0),
                    I32LtS,
                    LocalGet(stop),
                    I32Const(0),
                    I32LtS,
                    I32Or,
                    If(EMPTY),
                    I32Const(-1),
                    LocalSet(error),
                ]);
                bad_location(l, class, n, "Invalid location", error, &mut c)?;
                c.push(End);
            }
            c.extend([
                LocalGet(stop),
                LocalGet(0),
                call!(name, "length", "()I"),
                LocalTee(error),
                I32GtS,
            ]);
            if gap {
                c.extend([
                    LocalGet(1),
                    LocalGet(error),
                    I32GtS,
                    I32Or,
                    LocalGet(error),
                    I32Const(1),
                    I32Add,
                    LocalSet(error),
                ]);
            }
            c.push(If(EMPTY));
            bad_location(
                l,
                class,
                n,
                if !gap && key == "getString" {
                    "Invalid range"
                } else {
                    "Invalid location"
                },
                error,
                &mut c,
            )?;
            c.push(End);
            get!("data", ARRAY);
            c.extend([LocalSet(data), LocalGet(1), LocalSet(offset)]);
            if gap {
                get!("start", "I");
                c.push(LocalSet(start));
                get!("end", "I");
                c.push(LocalSet(end));
                c.extend([
                    LocalGet(stop),
                    LocalGet(start),
                    I32GtS,
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(start),
                    I32GeS,
                    If(EMPTY),
                    LocalGet(1),
                    LocalGet(end),
                    I32Add,
                    LocalGet(start),
                    I32Sub,
                    LocalSet(offset),
                    Else,
                    LocalGet(start),
                    LocalGet(1),
                    I32Sub,
                    LocalSet(start),
                ]);
                if key == "getChars" {
                    c.extend([
                        LocalGet(3),
                        call!(SEGMENT, "isPartialReturn", "()Z"),
                        If(EMPTY),
                        LocalGet(start),
                        LocalSet(2),
                        Else,
                    ]);
                }
                c.extend([LocalGet(2), l.new_array(arr), LocalSet(n)]);
                copy!(data, LocalGet(1), n, I32Const(0), LocalGet(start));
                c.extend([LocalGet(2), LocalGet(start), I32Sub, LocalSet(stop)]);
                copy!(data, LocalGet(end), n, LocalGet(start), LocalGet(stop));
                c.extend([LocalGet(n), LocalSet(data), I32Const(0), LocalSet(offset)]);
                if key == "getChars" {
                    c.push(End);
                }
                c.extend([End, End]);
            }
            if key == "getString" {
                c.extend([
                    LocalGet(data),
                    LocalGet(offset),
                    LocalGet(2),
                    stat!(STRING, "valueOf", "([CII)Ljava/lang/String;"),
                ]);
            } else {
                let id = l.classes.load(SEGMENT)?;
                nonnull(3, l, &mut c);
                for (k, ty, value) in [
                    ("array", ARRAY, data),
                    ("offset", "I", offset),
                    ("count", "I", 2),
                ] {
                    c.extend([
                        LocalGet(3),
                        cast(id),
                        LocalGet(value),
                        store(id, slot(l, class, m, SEGMENT, k, ty)?),
                    ]);
                }
            }
        }
        (_, "insertString" | "remove") => {
            locals.extend([I, PAYLOAD, PAYLOAD, PAYLOAD, PAYLOAD]);
            let insert = key == "insertString";
            c.extend([
                LocalGet(0),
                call!(name, "length", "()I"),
                LocalSet(3),
                LocalGet(1),
            ]);
            if !insert {
                c.extend([LocalGet(2), I32Add]);
            }
            c.extend([LocalGet(3), I32GeS]);
            if insert {
                c.extend([LocalGet(1), I32Const(0), I32LtS, I32Or]);
            }
            c.push(If(EMPTY));
            if !insert && gap {
                c.extend([LocalGet(3), I32Const(1), I32Add, LocalSet(3)]);
            }
            bad_location(
                l,
                class,
                4,
                match (gap, insert) {
                    (true, true) => "Invalid insert",
                    (true, false) => "Invalid remove",
                    (false, true) => "Invalid location",
                    _ => "Invalid range",
                },
                3,
                &mut c,
            )?;
            c.push(End);
            if insert {
                c.extend([
                    LocalGet(2),
                    LocalTee(5),
                    call!(STRING, "toCharArray", "()[C"),
                    LocalSet(4),
                ]);
            } else {
                c.extend([
                    LocalGet(0),
                    LocalGet(1),
                    LocalGet(2),
                    call!(name, "getString", READ),
                    LocalSet(5),
                    LocalGet(0),
                    RefNull(NULL_REF),
                    LocalGet(1),
                    LocalGet(2),
                    call!(name, "getPositionsInRange", CAPTURE),
                    LocalSet(6),
                    I32Const(0),
                    l.new_array(arr),
                    LocalSet(4),
                ]);
            }
            c.extend([
                LocalGet(0),
                LocalGet(1),
                if insert { I32Const(0) } else { LocalGet(2) },
                LocalGet(4),
                I32Const(if gap { guest::GAP } else { guest::FLAT }),
                change!(),
            ]);
            let edit = match (gap, insert) {
                (true, true) => GAP_INSERT,
                (true, false) => GAP_REMOVE,
                (false, true) => FLAT_INSERT,
                _ => FLAT_REMOVE,
            };
            let init = ctor!(edit, INIT, 7);
            c.extend([
                LocalGet(0),
                LocalGet(1),
                LocalGet(5),
                LocalGet(6),
                init,
                LocalGet(7),
            ]);
        }
        (_, "createPosition" | "getPositionsInRange" | "updateUndoPositions") => {
            let mark = if gap { GAP_MARK } else { FLAT_MARK };
            let id = l.allocate(class, mark)?;
            let at = slot(l, class, m, mark, "offset", "I")?;
            let saved = l.allocate(class, SAVED)?;
            let saved_at = slot(l, class, m, SAVED, "offset", "I")?;
            let saved_pos = slot(l, class, m, SAVED, "position", OBJ)?;
            locals.extend([PAYLOAD, PAYLOAD, I]);
            if key == "updateUndoPositions" {
                c.extend([
                    LocalGet(1),
                    RefIsNull,
                    If(EMPTY),
                    Return,
                    End,
                    Block(EMPTY),
                    Loop(EMPTY),
                    LocalGet(n + 2),
                    LocalGet(1),
                    call!(VEC, "size", "()I"),
                    I32GeU,
                    BrIf(1),
                    LocalGet(1),
                    LocalGet(n + 2),
                    call!(VEC, "elementAt", "(I)Ljava/lang/Object;"),
                    LocalSet(n),
                ]);
                field(saved, saved_pos, n, &mut c);
                c.push(cast(id));
                field(saved, saved_at, n, &mut c);
                c.extend([
                    store(id, at),
                    LocalGet(n + 2),
                    I32Const(1),
                    I32Add,
                    LocalSet(n + 2),
                    Br(0),
                    End,
                    End,
                ]);
            } else {
                if key == "getPositionsInRange" {
                    c.extend([LocalGet(1), RefIsNull, If(EMPTY)]);
                    let init = ctor!(VEC, "()V", 1);
                    c.extend([init, End]);
                }
                if gap || key == "getPositionsInRange" {
                    scan_marks!(n, {
                        field(id, at, n, &mut c);
                        if key == "createPosition" {
                            c.extend([LocalGet(1), I32Eq, If(EMPTY), LocalGet(n), Return, End]);
                        } else {
                            c.extend([
                                LocalTee(n + 2),
                                LocalGet(2),
                                I32GeS,
                                LocalGet(n + 2),
                                LocalGet(2),
                                LocalGet(3),
                                I32Add,
                                I32LeS,
                                I32And,
                                If(EMPTY),
                                l.new_object(saved),
                                LocalTee(n + 1),
                                cast(saved),
                                LocalGet(n + 2),
                                store(saved, saved_at),
                                LocalGet(n + 1),
                                cast(saved),
                                LocalGet(n),
                                store(saved, saved_pos),
                                LocalGet(1),
                                LocalGet(n + 1),
                                call!(VEC, "addElement", "(Ljava/lang/Object;)V"),
                                End,
                            ]);
                        }
                    });
                }
                if key == "createPosition" {
                    c.extend([
                        l.new_object(id),
                        LocalTee(n),
                        cast(id),
                        LocalGet(1),
                        store(id, at),
                    ]);
                    let tmp = n + locals.len() as u32;
                    locals.push(PAYLOAD);
                    let init = ctor!(WEAK, "(Ljava/lang/Object;)V", tmp);
                    c.extend([
                        LocalGet(n),
                        init,
                        l.new_object(saved),
                        LocalTee(n + 1),
                        cast(saved),
                        LocalGet(tmp),
                        store(saved, saved_pos),
                        LocalGet(n + 1),
                        cast(saved),
                    ]);
                    get!("marks", OBJ);
                    c.push(store(saved, slot(l, class, m, SAVED, "next", OBJ)?));
                    put!("marks", OBJ, LocalGet(n + 1));
                    c.push(LocalGet(n));
                } else {
                    c.push(LocalGet(1));
                }
            }
        }
        _ => bail!("unsupported content method {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
