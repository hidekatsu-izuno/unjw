//! Guest callbacks keep Java's regex engine, Comparable implementations and
//! application-defined entry accessors. Rust compares mixed numeric types.
use super::*;
use crate::java::classfile::swing::filter::*;
const EMPTY: BlockType = BlockType::Empty;
const OBJ_TY: &str = "Ljava/lang/Object;";
const ARR_LIST: &str = "java/util/ArrayList";
const ITER: &str = "java/util/Iterator";
const ITERABLE: &str = "java/lang/Iterable";
const STR: &str = "java/lang/String";
const NUMBER: &str = "java/lang/Number";
const DATE: &str = "java/util/Date";
const PATTERN: &str = "java/util/regex/Pattern";
const COMPARABLE: &str = "java/lang/Comparable";
const REGEX: i32 = 0;
const NUMERIC: i32 = 1;
const TEMPORAL: i32 = 2;
const ANY: i32 = 3;
const ALL: i32 = 4;
const NEGATE: i32 = 5;

pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let name = m.class.as_str();
    let key = m.name.as_str();
    let mut c = vec![];
    let mut locals = vec![];
    let map = if name == FILTER && key != "<init>" {
        l.allocate(class, PREDICATE)?
    } else {
        class
    };
    macro_rules! call {
        ($ty:expr,$key:expr,$desc:expr) => {
            Call(
                l.virtual_call(
                    class,
                    &method($ty, $key, $desc),
                    matches!($ty, ITER | ITERABLE | COMPARABLE),
                )?
                .0,
            )
        };
    }
    macro_rules! stat {
        ($ty:expr,$key:expr,$desc:expr) => {
            Call(l.call(class, &method($ty, $key, $desc), false)?)
        };
    }
    macro_rules! prop {
        ($key:expr,$ty:expr) => {
            slot(l, class, m, PREDICATE, $key, $ty)?
        };
    }
    macro_rules! read {
        ($key:expr,$ty:expr) => {
            field(class, prop!($key, $ty), 0, &mut c)
        };
    }
    macro_rules! reject {
        () => {{
            c.push(If(EMPTY));
            throw(Builtin::IllegalArgumentException, l, &mut c);
            c.push(End);
        }};
    }
    if key == "<init>" {
        nonnull(0, l, &mut c);
    } else if name == ENTRY {
        locals.push(PAYLOAD);
        c.extend([
            LocalGet(0),
            LocalGet(1),
            call!(ENTRY, "getValue", "(I)Ljava/lang/Object;"),
            LocalTee(2),
            RefIsNull,
            If(EMPTY),
            Call(l.string_literal(&[]).1),
            Return,
            End,
            LocalGet(2),
            call!("java/lang/Object", "toString", "()Ljava/lang/String;"),
        ]);
    } else if name == FILTER {
        let kind = match key {
            "regexFilter" => REGEX,
            "dateFilter" => TEMPORAL,
            "numberFilter" => NUMERIC,
            "orFilter" => ANY,
            "andFilter" => ALL,
            "notFilter" => NEGATE,
            _ => bail!("unknown filter {key}"),
        };
        let n = l.signature(&m.descriptor)?.params.len() as u32;
        locals.extend([PAYLOAD, PAYLOAD, ValType::I32, PAYLOAD]);
        c.extend([
            l.new_object(map),
            LocalTee(n),
            cast(map),
            I32Const(kind),
            store(map, prop!("kind", "I")),
        ]);
        macro_rules! assign {($key:expr,$ty:expr,$($v:expr),+)=>{c.extend([LocalGet(n),cast(map),$($v),+,store(map,prop!($key,$ty))])}}
        if kind <= TEMPORAL {
            let indices = n - 1;
            let ints = l.classes.load("[I")?;
            if kind == REGEX {
                assign!(
                    "value",
                    OBJ_TY,
                    LocalGet(0),
                    stat!(
                        PATTERN,
                        "compile",
                        "(Ljava/lang/String;)Ljava/util/regex/Pattern;"
                    )
                );
            } else if kind == TEMPORAL {
                nonnull(1, l, &mut c);
                assign!("date", "J", LocalGet(1), call!(DATE, "getTime", "()J"));
            }
            nonnull(indices, l, &mut c);
            c.extend([
                LocalGet(indices),
                cast(ints),
                ArrayLen,
                LocalSet(n + 2),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(n + 2),
                I32Eqz,
                BrIf(1),
                LocalGet(indices),
                cast(ints),
                LocalGet(n + 2),
                I32Const(1),
                I32Sub,
                LocalTee(n + 2),
                ArrayGet(ints),
                I32Const(0),
                I32LtS,
            ]);
            reject!();
            c.extend([Br(0), End, End]);
            assign!("columns", "[I", LocalGet(indices));
            if kind != REGEX {
                c.extend([LocalGet(0), RefIsNull]);
                reject!();
                assign!(
                    "test",
                    "I",
                    LocalGet(0),
                    call!(COMPARISON, "ordinal", "()I")
                );
                if kind == NUMERIC {
                    c.extend([LocalGet(1), RefIsNull]);
                    reject!();
                    assign!("value", OBJ_TY, LocalGet(1));
                }
            }
        } else if kind == NEGATE {
            c.extend([LocalGet(0), RefIsNull]);
            reject!();
            assign!("value", OBJ_TY, LocalGet(0));
        } else {
            let list = l.allocate(class, ARR_LIST)?;
            let init = l
                .construct(class, &method(ARR_LIST, "<init>", "()V"), list, list)?
                .context("filter list")?;
            c.extend([l.new_object(list), LocalTee(n + 1), Call(init)]);
            assign!("value", OBJ_TY, LocalGet(n + 1));
            c.extend([
                LocalGet(0),
                call!(ITERABLE, "iterator", "()Ljava/util/Iterator;"),
                LocalSet(0),
                Block(EMPTY),
                Loop(EMPTY),
                LocalGet(0),
                call!(ITER, "hasNext", "()Z"),
                I32Eqz,
                BrIf(1),
                LocalGet(0),
                call!(ITER, "next", "()Ljava/lang/Object;"),
                LocalTee(n + 3),
                RefIsNull,
            ]);
            reject!();
            c.extend([
                LocalGet(n + 1),
                LocalGet(n + 3),
                call!(ARR_LIST, "add", "(Ljava/lang/Object;)Z"),
                Drop,
                Br(0),
                End,
                End,
            ]);
        }
        c.push(LocalGet(n));
    } else if key == "include" {
        let ints = l.classes.load("[I")?;
        locals.extend([
            ValType::I32,
            PAYLOAD,
            ValType::I32,
            ValType::I32,
            ValType::I32,
        ]);
        read!("kind", "I");
        c.push(LocalSet(2));
        read!("value", OBJ_TY);
        c.push(LocalSet(3));
        c.extend([
            LocalGet(2),
            I32Const(NEGATE),
            I32Eq,
            If(EMPTY),
            LocalGet(3),
            LocalGet(1),
            call!(FILTER, "include", INCLUDE),
            I32Eqz,
            Return,
            End,
            LocalGet(2),
            I32Const(ANY),
            I32GeS,
            If(EMPTY),
            LocalGet(2),
            I32Const(ALL),
            I32Eq,
            LocalSet(5),
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(4),
            LocalGet(3),
            call!(ARR_LIST, "size", "()I"),
            I32GeU,
            BrIf(1),
            LocalGet(3),
            LocalGet(4),
            call!(ARR_LIST, "get", "(I)Ljava/lang/Object;"),
            LocalGet(1),
            call!(FILTER, "include", INCLUDE),
            LocalGet(5),
            I32Ne,
            If(EMPTY),
            LocalGet(5),
            I32Eqz,
            Return,
            End,
            LocalGet(4),
            I32Const(1),
            I32Add,
            LocalSet(4),
            Br(0),
            End,
            End,
            LocalGet(5),
            Return,
            End,
        ]);
        read!("columns", "[I");
        c.extend([
            LocalTee(3),
            cast(ints),
            ArrayLen,
            LocalSet(4),
            LocalGet(1),
            call!(ENTRY, "getValueCount", "()I"),
            LocalSet(5),
            LocalGet(4),
            I32Eqz,
            If(EMPTY),
            LocalGet(5),
            LocalSet(4),
            End,
            Block(EMPTY),
            Loop(EMPTY),
            LocalGet(4),
            I32Const(0),
            I32LeS,
            BrIf(1),
            LocalGet(4),
            I32Const(1),
            I32Sub,
            LocalSet(4),
            LocalGet(3),
            cast(ints),
            ArrayLen,
            If(BlockType::Result(ValType::I32)),
            LocalGet(3),
            cast(ints),
            LocalGet(4),
            ArrayGet(ints),
            Else,
            LocalGet(4),
            End,
            LocalTee(6),
            LocalGet(5),
            I32LtS,
            If(EMPTY),
            LocalGet(0),
            LocalGet(1),
            LocalGet(6),
            call!(PREDICATE, "matchesColumn", APPLY),
            If(EMPTY),
            I32Const(1),
            Return,
            End,
            End,
            Br(0),
            End,
            End,
            I32Const(0),
        ]);
    } else if key == "matchesColumn" {
        let number = l.classes.load(NUMBER)?;
        let date = l.classes.load(DATE)?;
        locals.extend([PAYLOAD, ValType::I32]);
        read!("kind", "I");
        c.extend([I32Eqz, If(EMPTY)]);
        read!("value", OBJ_TY);
        c.extend([
            LocalGet(1),
            LocalGet(2),
            call!(ENTRY, "getStringValue", "(I)Ljava/lang/String;"),
            call!(
                PATTERN,
                "matcher",
                "(Ljava/lang/CharSequence;)Ljava/util/regex/Matcher;"
            ),
            call!("java/util/regex/Matcher", "find", "()Z"),
            Return,
            End,
            LocalGet(1),
            LocalGet(2),
            call!(ENTRY, "getValue", "(I)Ljava/lang/Object;"),
            LocalSet(3),
        ]);
        read!("kind", "I");
        c.extend([
            I32Const(TEMPORAL),
            I32Eq,
            If(EMPTY),
            LocalGet(3),
            RefTestNonNull(HeapType::Concrete(date)),
            I32Eqz,
            If(EMPTY),
            I32Const(0),
            Return,
            End,
        ]);
        read!("date", "J");
        c.extend([
            LocalGet(3),
            call!(DATE, "getTime", "()J"),
            stat!("java/lang/Long", "compare", "(JJ)I"),
            LocalSet(4),
            Else,
            LocalGet(3),
            RefTestNonNull(HeapType::Concrete(number)),
            I32Eqz,
            If(EMPTY),
            I32Const(0),
            Return,
            End,
        ]);
        read!("value", OBJ_TY);
        c.extend([
            LocalGet(3),
            stat!(PREDICATE, "compareNumbers", NUMBER_COMPARE),
            LocalSet(4),
            End,
        ]);
        for (i, op) in [I32GtS, I32LtS, I32Eq, I32Ne].into_iter().enumerate() {
            read!("test", "I");
            c.extend([
                I32Const(i as i32),
                I32Eq,
                If(EMPTY),
                LocalGet(4),
                I32Const(0),
                op,
                Return,
                End,
            ]);
        }
        c.push(I32Const(0));
    } else if key == "compareNumbers" {
        let comparable = l.classes.load(COMPARABLE)?;
        let chars = l.classes.load("[C")?;
        let get = call!("java/lang/Object", "getClass", "()Ljava/lang/Class;");
        c.extend([
            LocalGet(0),
            get.clone(),
            LocalGet(1),
            get,
            RefEq,
            LocalGet(0),
        ]);
        l.type_test(comparable, &mut c);
        c.extend([
            I32And,
            If(EMPTY),
            LocalGet(0),
            LocalGet(1),
            call!(COMPARABLE, "compareTo", "(Ljava/lang/Object;)I"),
            Return,
            End,
        ]);
        let big_int = l.classes.load("java/math/BigInteger")?;
        let big_decimal = l.classes.load("java/math/BigDecimal")?;
        let float = l.classes.load("java/lang/Float")?;
        let double = l.classes.load("java/lang/Double")?;
        for i in [0, 1] {
            c.extend([
                LocalGet(i),
                RefTestNonNull(HeapType::Concrete(big_int)),
                LocalGet(i),
                RefTestNonNull(HeapType::Concrete(big_decimal)),
                I32Or,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(i),
                call!("java/lang/Object", "toString", "()Ljava/lang/String;"),
                Else,
                LocalGet(i),
                RefTestNonNull(HeapType::Concrete(float)),
                LocalGet(i),
                RefTestNonNull(HeapType::Concrete(double)),
                I32Or,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(i),
                call!(NUMBER, "doubleValue", "()D"),
                stat!(STR, "valueOf", "(D)Ljava/lang/String;"),
                Else,
                LocalGet(i),
                call!(NUMBER, "longValue", "()J"),
                stat!(STR, "valueOf", "(J)Ljava/lang/String;"),
                End,
                End,
                call!(STR, "toCharArray", "()[C"),
                cast(chars),
            ]);
        }
        c.push(Call(l.import(Import::SwingNumericFilter)));
    } else {
        bail!("unknown row filter {key}")
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
