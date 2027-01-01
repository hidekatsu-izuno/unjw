//! Preserve the dispatch timestamp and legacy keyboard/mouse modifiers for
//! action listeners.
use super::*;

pub(super) fn create<R: Read + Seek>(
    l: &mut Linker<R>,
    class: u32,
    c: &mut Vec<W<'static>>,
    source: u32,
    event: u32,
    scratch: u32,
    command: impl IntoIterator<Item = W<'static>>,
) -> Result<()> {
    const ACTION: &str = "java/awt/event/ActionEvent";
    const INPUT: &str = "java/awt/event/InputEvent";
    const QUEUE: &str = "java/awt/EventQueue";
    let id = l.allocate(class, ACTION)?;
    let init = l
        .construct(
            class,
            &method(
                ACTION,
                "<init>",
                "(Ljava/lang/Object;ILjava/lang/String;JI)V",
            ),
            id,
            id,
        )?
        .context("action event")?;
    c.extend([
        l.new_object(id),
        LocalTee(event),
        LocalGet(source),
        I32Const(1001),
    ]);
    c.extend(command);
    c.extend([
        Call(l.call(
            class,
            &method(QUEUE, "getMostRecentEventTime", "()J"),
            false,
        )?),
        Call(l.call(
            class,
            &method(QUEUE, "getCurrentEvent", "()Ljava/awt/AWTEvent;"),
            false,
        )?),
        LocalSet(scratch),
    ]);
    for owner in [INPUT, ACTION] {
        c.extend([
            LocalGet(scratch),
            RefTestNonNull(HeapType::Concrete(l.classes.load(owner)?)),
            If(BlockType::Result(ValType::I32)),
            LocalGet(scratch),
            Call(
                l.virtual_call(class, &method(owner, "getModifiers", "()I"), false)?
                    .0,
            ),
            Else,
        ]);
    }
    c.extend([I32Const(0), End, End, Call(init)]);
    Ok(())
}
