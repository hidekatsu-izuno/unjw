//! BranchElement replacement and reversible DocumentEvent element changes.
use super::*;
use unjw_swing::api::{
    element_edit::{EDIT, FIELDS},
    styled::CHANGED,
    text::{BRANCH, ELEMENT, ELEMENT_ARRAY, GET_LINE, LEAF},
    undo::BASE_EDIT,
};
const E: BlockType = BlockType::Empty;
const OBJECTS: &str = "[Ljava/lang/Object;";
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut locals = vec![];
    let mut c = vec![];
    nonnull(0, l, &mut c);
    let n = m.class.as_str();
    let k = m.name.as_str();
    macro_rules! call {
        ($owner:expr,$key:expr,$sig:expr) => {
            Call(
                l.virtual_call(class, &method($owner, $key, $sig), $owner == ELEMENT)?
                    .0,
            )
        };
    }
    macro_rules! lit {
        ($s:expr) => {
            Call(l.string_literal(&$s.encode_utf16().collect::<Vec<_>>()).1)
        };
    }
    macro_rules! get {
        ($i:expr) => {{
            let (key, sig, _) = FIELDS[$i];
            field(class, read_slot(l, class, m, EDIT, key, sig)?, 0, &mut c);
        }};
    }
    macro_rules! put {
        ($i:expr,$v:expr) => {{
            let (key, sig, _) = FIELDS[$i];
            c.extend([
                LocalGet(0),
                cast(class),
                $v,
                store(class, slot(l, class, m, EDIT, key, sig)?),
            ]);
        }};
    }
    match (n, k) {
        (EDIT, "<init>") => {
            let base = l.classes.load(BASE_EDIT)?;
            let init = l
                .construct(class, &method(BASE_EDIT, "<init>", "()V"), base, class)?
                .context("element edit superclass")?;
            c.extend([LocalGet(0), Call(init)]);
            for i in 0..4 {
                put!(i, LocalGet(i as u32 + 1));
            }
        }
        (EDIT, "undo" | "redo") => {
            let arr = l.classes.load(ELEMENT_ARRAY)?;
            locals.extend([PAYLOAD, PAYLOAD]);
            c.extend([
                LocalGet(0),
                Call(
                    l.special_call(class, &method(BASE_EDIT, k, "()V"), false)?
                        .0,
                ),
            ]);
            get!(2);
            c.push(LocalSet(1));
            get!(3);
            c.push(LocalSet(2));
            if k == "redo" {
                put!(2, LocalGet(2));
                put!(3, LocalGet(1));
            }
            get!(0);
            get!(1);
            c.extend([
                LocalGet(2),
                cast(arr),
                ArrayLen,
                LocalGet(1),
                call!(BRANCH, "replace", CHANGED),
            ]);
            if k == "undo" {
                put!(2, LocalGet(2));
                put!(3, LocalGet(1));
            }
        }
        (EDIT, _) => {
            let i = FIELDS
                .iter()
                .position(|v| v.2 == k)
                .context("element change getter")?;
            get!(i);
        }
        (BRANCH, "positionToElement") => {
            locals.push(PAYLOAD);
            c.extend([
                LocalGet(0),
                LocalGet(0),
                LocalGet(1),
                call!(BRANCH, "getElementIndex", "(I)I"),
                call!(BRANCH, "getElement", GET_LINE),
                LocalSet(2),
                LocalGet(1),
                LocalGet(2),
                call!(ELEMENT, "getStartOffset", "()I"),
                I32GeS,
                LocalGet(1),
                LocalGet(2),
                call!(ELEMENT, "getEndOffset", "()I"),
                I32LtS,
                I32And,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(2),
                Else,
                RefNull(NULL_REF),
                End,
            ]);
        }
        (BRANCH | LEAF, "toString") => {
            let sb = "java/lang/StringBuilder";
            let text = "(Ljava/lang/String;)Ljava/lang/StringBuilder;";
            let num = "(I)Ljava/lang/StringBuilder;";
            let ty = l.allocate(class, sb)?;
            let init = l
                .construct(class, &method(sb, "<init>", "()V"), ty, ty)?
                .context("element description")?;
            locals.push(PAYLOAD);
            let label = if n == BRANCH {
                "BranchElement("
            } else {
                "LeafElement("
            };
            c.extend([
                l.new_object(ty),
                LocalTee(1),
                Call(init),
                LocalGet(1),
                lit!(label),
                call!(sb, "append", text),
                LocalGet(0),
                call!(n, "getName", "()Ljava/lang/String;"),
                call!(sb, "append", text),
                lit!(") "),
                call!(sb, "append", text),
                LocalGet(0),
                call!(n, "getStartOffset", "()I"),
                call!(sb, "append", num),
                lit!(","),
                call!(sb, "append", text),
                LocalGet(0),
                call!(n, "getEndOffset", "()I"),
                call!(sb, "append", num),
                lit!("\n"),
                call!(sb, "append", text),
                call!(sb, "toString", "()Ljava/lang/String;"),
            ]);
        }
        (BRANCH, "replace") => {
            let children = slot(l, class, m, BRANCH, "children", OBJECTS)?;
            let bounds = slot(l, class, m, BRANCH, "bounds", "[I")?;
            let objects = l.classes.load(OBJECTS)?;
            let ints = l.classes.load("[I")?;
            let arr = l.classes.load(ELEMENT_ARRAY)?;
            // Materialize retained leaves before replacing the old line map.
            locals.extend([
                PAYLOAD,
                PAYLOAD,
                ValType::I32,
                ValType::I32,
                ValType::I32,
                PAYLOAD,
            ]);
            nonnull(3, l, &mut c);
            c.extend([
                LocalGet(3),
                cast(arr),
                ArrayLen,
                LocalSet(6),
                LocalGet(0),
                call!(BRANCH, "getElementCount", "()I"),
                LocalSet(7),
                LocalGet(1),
                LocalGet(7),
                I32GtU,
                LocalGet(2),
                LocalGet(7),
                LocalGet(1),
                I32Sub,
                I32GtU,
                I32Or,
                If(E),
            ]);
            exceptions::throw_new_with_message(
                l.exception(Builtin::ArrayIndexOutOfBoundsException),
                lit!("Invalid branch replacement"),
                &mut c,
            );
            c.extend([
                End,
                LocalGet(7),
                LocalGet(2),
                I32Sub,
                LocalGet(6),
                I32Add,
                LocalTee(7),
                l.new_array(objects),
                LocalSet(4),
                LocalGet(7),
                I32Const(1),
                I32Add,
                l.new_array(ints),
                LocalSet(5),
                Block(E),
                Loop(E),
                LocalGet(8),
                LocalGet(7),
                I32GeU,
                BrIf(1),
                LocalGet(8),
                LocalGet(1),
                I32Sub,
                LocalGet(6),
                I32LtU,
                If(BlockType::Result(PAYLOAD)),
                LocalGet(3),
                cast(arr),
                LocalGet(8),
                LocalGet(1),
                I32Sub,
                ArrayGet(arr),
                Else,
                LocalGet(0),
                LocalGet(8),
                LocalGet(8),
                LocalGet(1),
                I32GeU,
                If(BlockType::Result(ValType::I32)),
                LocalGet(2),
                LocalGet(6),
                I32Sub,
                Else,
                I32Const(0),
                End,
                I32Add,
                call!(BRANCH, "getElement", GET_LINE),
                End,
                LocalSet(9),
                LocalGet(4),
                cast(objects),
                LocalGet(8),
                LocalGet(9),
                ArraySet(objects),
                LocalGet(5),
                cast(ints),
                LocalGet(8),
                LocalGet(9),
                call!(ELEMENT, "getStartOffset", "()I"),
                ArraySet(ints),
                LocalGet(8),
                I32Const(1),
                I32Add,
                LocalSet(8),
                Br(0),
                End,
                End,
                LocalGet(7),
                If(E),
                LocalGet(5),
                cast(ints),
                LocalGet(7),
                LocalGet(9),
                call!(ELEMENT, "getEndOffset", "()I"),
                ArraySet(ints),
                End,
                LocalGet(0),
                cast(class),
                LocalGet(4),
                store(class, children),
                LocalGet(0),
                cast(class),
                LocalGet(5),
                store(class, bounds),
            ]);
        }
        _ => bail!("unknown structural edit {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
