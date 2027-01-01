//! Input metadata associated with the active AWT dispatch loop.
use super::*;
use W::*;

#[derive(Clone, Copy)]
pub(super) struct Context {
    current: u32,
    recent: u32,
}

impl Context {
    pub(super) fn new<R: Read + Seek>(l: &mut Linker<R>) -> Self {
        Self {
            current: l.global(Value::Ref(crate::wasm::bytecode::classes::OBJECT)),
            recent: l.global(Value::Long),
        }
    }

    pub(super) fn clear(self, c: &mut Vec<W<'static>>) {
        c.extend([NIL, GlobalSet(self.current)]);
    }
}

fn queue<R: Read + Seek>(l: &mut Linker<R>) -> Result<Option<(Context, u32)>> {
    if let Some(d) = l.browser {
        return Ok(Some((d.events, d.dispatching)));
    }
    #[cfg(feature = "swing")]
    {
        let d = HeadlessEvents::get(l)?;
        Ok(Some((d.events, d.dispatching)))
    }
    #[cfg(not(feature = "swing"))]
    Ok(None)
}

pub(super) fn record<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
) -> Result<()> {
    let Some((events, active)) = queue(l)? else {
        return Ok(());
    };
    c.extend([
        GlobalGet(active),
        If(BlockType::Empty),
        LocalGet(1),
        GlobalSet(events.current),
    ]);
    let maximum = l.call(
        class,
        &crate::java::classfile::MethodRef {
            class: "java/lang/Math".into(),
            name: "max".into(),
            descriptor: "(JJ)J".into(),
        },
        false,
    )?;
    for ty in [InputEvent, ActionEvent, InputMethodEvent] {
        let builtin = Builtin::Desktop(ty);
        let id = l.classes.load_builtin(builtin);
        c.extend([
            LocalGet(1),
            RefTestNonNull(HeapType::Concrete(id)),
            If(BlockType::Empty),
            GlobalGet(events.recent),
            LocalGet(1),
            Call(virtual_call(builtin, "getWhen", "()J", l)?),
            Call(maximum),
            GlobalSet(events.recent),
            End,
        ]);
    }
    c.push(End);
    Ok(())
}

pub(super) fn read<R: Read + Seek>(
    class: u32,
    l: &mut Linker<R>,
    c: &mut Vec<W<'static>>,
    time: bool,
) -> Result<()> {
    if let Some((events, active)) = queue(l)? {
        c.push(GlobalGet(active));
        if time {
            c.extend([GlobalGet(events.recent), I64Eqz, I32Eqz, I32And]);
        }
        c.extend([
            If(BlockType::Empty),
            GlobalGet(if time { events.recent } else { events.current }),
            Return,
            End,
        ]);
    }
    c.push(if time {
        Call(static_call(
            class,
            Builtin::System,
            "currentTimeMillis",
            "()J",
            l,
        )?)
    } else {
        NIL
    });
    Ok(())
}
