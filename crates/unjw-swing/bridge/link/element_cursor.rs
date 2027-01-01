use super::*;
use unjw_swing::{
    api::{
        element_cursor::{ARRAY, ITER, NODE},
        text::{DOC, ELEMENT, GET_LINE, GET_ROOT},
    },
    text::element_cursor::Step,
};
const E: BlockType = BlockType::Empty;
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut c = vec![];
    let mut locals = vec![];
    nonnull(0, l, &mut c);
    macro_rules! get {
        ($key:expr,$ty:expr) => {
            field(class, read_slot(l, class, m, ITER, $key, $ty)?, 0, &mut c)
        };
    }
    macro_rules! put{($key:expr,$ty:expr,$($v:expr),+)=>{c.extend([LocalGet(0),cast(class),$($v,)+store(class,slot(l,class,m,ITER,$key,$ty)?)])}}
    macro_rules! vf {
        ($k:expr,$d:expr) => {
            RefFunc(l.virtual_call(class, &method(ELEMENT, $k, $d), true)?.0)
        };
    }
    let array = l.classes.load(ARRAY)?;
    let ints = l.classes.load("[I")?;
    match m.name.as_str() {
        "<init>" => {
            if m.descriptor.contains("Document") {
                put!(
                    "root",
                    NODE,
                    LocalGet(1),
                    Call(
                        l.virtual_call(
                            class,
                            &method(DOC, "getDefaultRootElement", GET_ROOT),
                            true
                        )?
                        .0
                    )
                );
            } else {
                put!("root", NODE, LocalGet(1));
            }
            put!("nodes", ARRAY, I32Const(0), l.new_array(array));
            put!("indices", "[I", I32Const(0), l.new_array(ints));
        }
        "depth" => {
            get!("indices", "[I");
            c.extend([cast(ints), ArrayLen]);
        }
        "clone" => c.extend([LocalGet(0), Call(l.object_clone())]),
        k => {
            let op = match k {
                "first" => Step::First,
                "current" => Step::Current,
                "next" => Step::Next,
                "previous" => Step::Previous,
                _ => bail!("unknown element iterator method {k}"),
            };
            locals.extend([PAYLOAD, PAYLOAD]);
            get!("root", NODE);
            c.extend([RefIsNull, If(E), RefNull(NULL_REF), Return, End]);
            if matches!(op, Step::Current | Step::Next) {
                get!("started", "Z");
                c.extend([
                    If(BlockType::Result(ValType::I32)),
                    I32Const(op as i32),
                    Else,
                    I32Const(Step::First as i32),
                    End,
                ]);
            } else {
                c.push(I32Const(op as i32));
            }
            get!("root", NODE);
            get!("nodes", ARRAY);
            c.push(cast(array));
            get!("indices", "[I");
            c.extend([
                cast(ints),
                vf!("getElementCount", "()I"),
                vf!("getElement", GET_LINE),
                vf!("isLeaf", "()Z"),
                Call(l.import(Import::SwingElementTraverse)),
                LocalSet(2),
                LocalSet(1),
            ]);
            if op != Step::Previous {
                put!("started", "Z", I32Const(1));
            }
            put!("nodes", ARRAY, LocalGet(1));
            put!("indices", "[I", LocalGet(2));
        }
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
