//! Layout order is computed at the first distinct pair of siblings.
//! A container precedes its descendants and component z-order breaks ties.
use super::*;
const LIST: &str = "java/util/ArrayList";
pub(super) fn bind<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let k = m.name.as_str();
    let mut locals = vec![];
    macro_rules! call {
        ($o:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($o, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($k:expr) => {
            field(
                class,
                read_slot(l, class, m, COMPARATOR, $k, "Z")?,
                0,
                &mut c,
            )
        };
    }
    if k != "compare" {
        for (key, method_name) in [
            ("horizontal", "isHorizontal"),
            ("leftToRight", "isLeftToRight"),
        ] {
            c.extend([LocalGet(0), cast(class)]);
            if k == "<init>" {
                c.push(I32Const(1));
            } else {
                c.extend([LocalGet(1), call!(ORIENTATION, method_name, "()Z")]);
            }
            c.push(store(class, slot(l, class, m, COMPARATOR, key, "Z")?));
        }
    } else {
        locals.extend([PAYLOAD, PAYLOAD, I, I, I, I, I, I, I]);
        c.extend([
            LocalGet(1),
            LocalGet(2),
            RefEq,
            If(E),
            I32Const(0),
            Return,
            End,
            LocalGet(1),
            call!(COMP, "getParent", PARENT),
            LocalGet(2),
            call!(COMP, "getParent", PARENT),
            RefEq,
            I32Eqz,
            If(E),
        ]);
        let list = l.allocate(class, LIST)?;
        let window = l.classes.load("java/awt/Window")?;
        for i in 1..=2 {
            c.extend([
                l.new_object(list),
                LocalTee(i + 2),
                constructor(l, class, LIST, "()V", true)?,
                Block(E),
                Loop(E),
                LocalGet(i),
                RefIsNull,
                If(E),
            ]);
            c.extend(exceptions::throw_new(
                l.exception(Builtin::ClassCastException),
            ));
            c.extend([
                End,
                LocalGet(i + 2),
                LocalGet(i),
                call!(LIST, "add", "(Ljava/lang/Object;)Z"),
                Drop,
                LocalGet(i + 4),
                I32Const(1),
                I32Add,
                LocalSet(i + 4),
                LocalGet(i),
                RefTestNonNull(HeapType::Concrete(window)),
                BrIf(1),
                LocalGet(i),
                call!(COMP, "getParent", PARENT),
                LocalSet(i),
                Br(0),
                End,
                End,
            ]);
        }
        c.push(Loop(E));
        for i in 1..=2 {
            c.extend([
                LocalGet(i + 4),
                I32Eqz,
                If(E),
                I32Const(if i == 1 { -1 } else { 1 }),
                Return,
                End,
                LocalGet(i + 2),
                LocalGet(i + 4),
                I32Const(1),
                I32Sub,
                LocalTee(i + 4),
                call!(LIST, "get", "(I)Ljava/lang/Object;"),
                LocalSet(i),
            ]);
        }
        c.extend([LocalGet(1), LocalGet(2), RefEq, BrIf(0), End, End]);
        for i in 1..=2 {
            c.extend([
                LocalGet(i),
                call!(COMP, "getX", "()I"),
                LocalSet(i + 6),
                LocalGet(i),
                call!(COMP, "getY", "()I"),
                LocalSet(i + 8),
                LocalGet(i),
                call!(COMP, "getParent", PARENT),
                LocalGet(i),
                call!(CONT, "getComponentZOrder", "(Ljava/awt/Component;)I"),
            ]);
        }
        c.extend([I32Sub, LocalSet(11)]);
        get!("horizontal");
        c.push(If(E));
        for (across, within) in [(9, 7), (7, 9)] {
            if across == 7 {
                c.push(Else);
            }
            c.extend([
                LocalGet(across),
                LocalGet(across + 1),
                I32Sub,
                Call(l.call(class, &method("java/lang/Math", "abs", "(I)I"), false)?),
                I32Const(10),
                I32LtS,
                If(E),
            ]);
            for v in [within, across] {
                if v == across {
                    c.push(Else);
                }
                c.extend([
                    LocalGet(v),
                    LocalGet(v + 1),
                    I32Eq,
                    If(E),
                    LocalGet(11),
                    Return,
                    End,
                    I32Const(-1),
                    I32Const(1),
                    LocalGet(v),
                    LocalGet(v + 1),
                    I32LtS,
                ]);
                if v == 7 {
                    get!("leftToRight");
                    c.push(I32Eq);
                }
                c.extend([Select, Return]);
            }
            c.push(End);
        }
        c.extend([End, Unreachable]);
    }
    c.push(End);
    Ok(Body::new(locals, c))
}
