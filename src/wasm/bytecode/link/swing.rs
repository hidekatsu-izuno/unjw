//! Bind the primitive Rust range API to Java object fields. References and
//! virtual calls (including subclass overrides) must stay in the guest heap.
use super::super::documents::{cast, field, nonnull, throw};
use super::*;
use W::*;
const EVENT: &str = "javax/swing/event/ChangeEvent";
const LISTENER: &str = "javax/swing/event/ChangeListener";
const NODE: &str = "javax/swing/UnjwListener";

fn method(class: &str, name: &str, descriptor: &str) -> MethodRef {
    MethodRef {
        class: class.into(),
        name: name.into(),
        descriptor: descriptor.into(),
    }
}
fn store(class: u32, index: u32) -> W<'static> {
    StructSet {
        struct_type_index: class,
        field_index: index,
    }
}
fn slot<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    owner: &str,
    key: &str,
    ty: &str,
) -> Result<u32> {
    Ok(l.field(
        class,
        m,
        &FieldRef {
            class: owner.into(),
            name: key.into(),
            descriptor: ty.into(),
        },
        false,
        true,
    )?
    .index)
}
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut code = vec![];
    nonnull(0, l, &mut code);
    if m.class == EVENT {
        let parent = l.classes.load("java/util/EventObject")?;
        let target = method("java/util/EventObject", "<init>", "(Ljava/lang/Object;)V");
        let init = l
            .construct(class, &target, parent, class)?
            .context("EventObject constructor")?;
        code.extend([LocalGet(0), LocalGet(1), Call(init), End]);
        return Ok(Body::new([], code));
    }
    let key = m.name.as_str();
    if matches!(
        key,
        "addChangeListener" | "removeChangeListener" | "fireStateChanged"
    ) {
        return listeners(l, class, m, code);
    }
    let mut fields = [0; 5];
    for (i, name) in ["value", "extent", "min", "max", "isAdjusting"]
        .iter()
        .enumerate()
    {
        fields[i] = slot(l, class, m, &m.class, name, if i == 4 { "Z" } else { "I" })?;
    }
    let properties = ["Value", "Extent", "Minimum", "Maximum", "ValueIsAdjusting"];
    if let Some(get) = key.strip_prefix("get") {
        let i = properties
            .iter()
            .position(|&s| s == get)
            .context("range getter")?;
        field(class, fields[i], 0, &mut code);
        code.push(End);
        return Ok(Body::new([], code));
    }
    let (op, args) = match key {
        "<init>" => (0, if m.descriptor == "()V" { 0 } else { 4 }),
        "setRangeProperties" => (6, 5),
        _ => (
            1 + properties
                .iter()
                .position(|&s| Some(s) == key.strip_prefix("set"))
                .context("range setter")? as i32,
            1,
        ),
    };
    code.push(I32Const(op));
    for i in fields {
        field(class, i, 0, &mut code);
    }
    for i in 1..=5 {
        code.push(if i <= args {
            LocalGet(i)
        } else if args == 0 && i == 4 {
            I32Const(100)
        } else {
            I32Const(0)
        });
    }
    code.push(Call(l.import(Import::SwingRange)));
    let base = args + 1;
    let status = base + 5;
    for i in (base..=status).rev() {
        code.push(LocalSet(i));
    }
    if op == 0 {
        code.extend([LocalGet(status), If(BlockType::Empty)]);
        throw(Builtin::IllegalArgumentException, l, &mut code);
        code.push(End);
    }
    for (i, index) in fields.into_iter().enumerate() {
        code.extend([
            LocalGet(0),
            cast(class),
            LocalGet(base + i as u32),
            store(class, index),
        ]);
    }
    if op != 0 {
        let fire = l
            .virtual_call(class, &method(&m.class, "fireStateChanged", "()V"), false)?
            .0;
        code.extend([
            LocalGet(status),
            If(BlockType::Empty),
            LocalGet(0),
            Call(fire),
            End,
        ]);
    }
    code.push(End);
    Ok(Body::new([ValType::I32; 6], code))
}

fn listeners<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    m: &MethodRef,
    mut c: Vec<W<'static>>,
) -> Result<Body> {
    let head = slot(l, class, m, &m.class, "listeners", "Ljava/lang/Object;")?;
    let node = l.allocate(class, NODE)?;
    let listener = slot(l, class, m, NODE, "listener", "Ljava/lang/Object;")?;
    let next = slot(l, class, m, NODE, "next", "Ljava/lang/Object;")?;
    match m.name.as_str() {
        "addChangeListener" => {
            c.extend([
                LocalGet(1),
                RefIsNull,
                If(BlockType::Empty),
                Return,
                End,
                l.new_object(node),
                LocalSet(2),
                LocalGet(2),
                cast(node),
                LocalGet(1),
                store(node, listener),
                LocalGet(2),
                cast(node),
            ]);
            field(class, head, 0, &mut c);
            c.extend([
                store(node, next),
                LocalGet(0),
                cast(class),
                LocalGet(2),
                store(class, head),
                End,
            ]);
            Ok(Body::new([PAYLOAD], c))
        }
        "removeChangeListener" => {
            field(class, head, 0, &mut c);
            c.extend([
                LocalSet(2),
                Block(BlockType::Empty),
                Loop(BlockType::Empty),
                LocalGet(2),
                RefIsNull,
                BrIf(1),
            ]);
            field(node, listener, 2, &mut c);
            c.extend([
                LocalGet(1),
                RefEq,
                If(BlockType::Empty),
                LocalGet(3),
                RefIsNull,
                If(BlockType::Empty),
                LocalGet(0),
                cast(class),
            ]);
            field(node, next, 2, &mut c);
            c.extend([store(class, head), Else, LocalGet(3), cast(node)]);
            field(node, next, 2, &mut c);
            c.extend([
                store(node, next),
                End,
                Return,
                End,
                LocalGet(2),
                LocalSet(3),
            ]);
            field(node, next, 2, &mut c);
            c.extend([LocalSet(2), Br(0), End, End, End]);
            Ok(Body::new([PAYLOAD; 2], c))
        }
        _ => {
            let event = l.allocate(class, EVENT)?;
            let ctor = method(EVENT, "<init>", "(Ljava/lang/Object;)V");
            let init = l
                .construct(class, &ctor, event, event)?
                .context("ChangeEvent constructor")?;
            let notify = l
                .virtual_call(
                    class,
                    &method(
                        LISTENER,
                        "stateChanged",
                        "(Ljavax/swing/event/ChangeEvent;)V",
                    ),
                    true,
                )?
                .0;
            field(class, head, 0, &mut c);
            c.extend([
                LocalTee(1),
                RefIsNull,
                If(BlockType::Empty),
                Return,
                End,
                l.new_object(event),
                LocalTee(2),
                LocalGet(0),
                Call(init),
                Loop(BlockType::Empty),
            ]);
            field(node, listener, 1, &mut c);
            c.extend([LocalGet(2), Call(notify)]);
            field(node, next, 1, &mut c);
            c.extend([LocalTee(1), RefIsNull, I32Eqz, BrIf(0), End, End]);
            Ok(Body::new([PAYLOAD; 2], c))
        }
    }
}
