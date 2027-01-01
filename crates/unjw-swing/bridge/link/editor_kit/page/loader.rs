//! Background retrieval with document installation and completion on the EDT.
use super::*;
use unjw_swing::api::{
    editor_kit::page::{FIELDS, INSTALL, LOADER, TASK},
    worker::{CHANGE, WORKER},
};
pub(super) fn bind<R: Read + Seek>(l: &mut Linker<R>, class: u32, m: &MethodRef) -> Result<Body> {
    let mut locals = vec![];
    let mut c = vec![];
    let n = m.class.as_str();
    nonnull(0, l, &mut c);
    let worker = l.classes.load(LOADER)?;
    let owner = if n == INSTALL { 1 } else { 0 };
    macro_rules! call {
        ($t:expr,$k:expr,$d:expr) => {
            Call(l.virtual_call(class, &method($t, $k, $d), false)?.0)
        };
    }
    macro_rules! get {
        ($i:expr) => {
            field(
                worker,
                read_slot(l, class, m, LOADER, FIELDS[$i].0, FIELDS[$i].1)?,
                owner,
                &mut c,
            )
        };
    }
    macro_rules! put {
        ($i:expr) => {
            store(
                worker,
                slot(l, class, m, LOADER, FIELDS[$i].0, FIELDS[$i].1)?,
            )
        };
    }
    macro_rules! cancelled {
        () => {
            c.extend([LocalGet(owner), call!(WORKER, "isCancelled", "()Z"), If(E)])
        };
    }
    match m.name.as_str() {
        "<init>" => {
            if n == LOADER {
                let parent = l.classes.load(WORKER)?;
                let ctor = l
                    .construct(class, &method(WORKER, "<init>", "()V"), parent, class)?
                    .context("worker constructor")?;
                c.extend([LocalGet(0), Call(ctor)]);
            }
        }
        "run" => {
            locals.extend([PAYLOAD, PAYLOAD]);
            field(
                class,
                read_slot(l, class, m, INSTALL, "task", TASK)?,
                0,
                &mut c,
            );
            c.push(LocalSet(1));
            cancelled!();
            c.extend([Return, End]);
            field(
                worker,
                read_slot(l, class, m, LOADER, "loaded", "Z")?,
                owner,
                &mut c,
            );
            c.extend([
                If(E),
                LocalGet(1),
                call!(LOADER, "done", "()V"),
                Return,
                End,
            ]);
            c.extend([LocalGet(1), cast(worker)]);
            get!(0);
            get!(2);
            c.extend([
                call!(PANE, "initializeModel", pg::MODEL),
                LocalTee(2),
                put!(3),
            ]);
            get!(0);
            c.extend([LocalGet(2), call!(TEXT_COMPONENT, "setDocument", SET_DOC)]);
        }
        "doInBackground" => {
            locals.extend([PAYLOAD, PAYLOAD, PAYLOAD, ValType::I32]);
            let headless = if l.browser.is_none() {
                Some(crate::wasm::bytecode::desktop::widgets::HeadlessEvents::get(l)?)
            } else {
                None
            };
            get!(4);
            c.extend([RefIsNull, If(E), LocalGet(0), cast(worker)]);
            get!(0);
            get!(2);
            c.extend([call!(PANE, "getStream", pg::STREAM), put!(4), End]);
            get!(3);
            c.extend([RefIsNull, If(E)]);
            let id = l.allocate(class, INSTALL)?;
            let init = l
                .construct(class, &method(INSTALL, "<init>", "()V"), id, id)?
                .context("install page")?;
            // Queue a FutureTask to install the new model on the EDT before parsing.
            let future = "java/util/concurrent/FutureTask";
            let f = l.allocate(class, future)?;
            let ctor = l
                .construct(
                    class,
                    &method(
                        future,
                        "<init>",
                        "(Ljava/lang/Runnable;Ljava/lang/Object;)V",
                    ),
                    f,
                    f,
                )?
                .context("page handoff")?;
            c.extend([
                l.new_object(id),
                LocalTee(1),
                Call(init),
                LocalGet(1),
                cast(id),
                LocalGet(0),
                store(id, slot(l, class, m, INSTALL, "task", TASK)?),
                l.new_object(f),
                LocalTee(2),
                LocalGet(1),
                RefNull(NULL_REF),
                Call(ctor),
                LocalGet(2),
                Call(l.call(
                    class,
                    &method(
                        "java/awt/EventQueue",
                        "invokeLater",
                        "(Ljava/lang/Runnable;)V",
                    ),
                    false,
                )?),
            ]);
            // Headless runs have no continuous event loop. Pump the queued
            // document installation before waiting for its FutureTask.
            if let Some(events) = headless {
                pump(events, &mut c);
            }
            c.extend([
                LocalGet(2),
                call!(future, "get", "()Ljava/lang/Object;"),
                Drop,
                End,
            ]);
            cancelled!();
            get!(4);
            c.push(call!("java/io/InputStream", "close", "()V"));
            get!(1);
            c.extend([Return, End]);
            get!(0);
            get!(4);
            get!(3);
            c.extend([
                call!(PANE, "read", pg::LOAD),
                LocalGet(0),
                cast(worker),
                I32Const(1),
                store(worker, slot(l, class, m, LOADER, "loaded", "Z")?),
            ]);
            if let Some(events) = headless {
                c.extend([
                    l.new_object(id),
                    LocalTee(1),
                    Call(init),
                    LocalGet(1),
                    cast(id),
                    LocalGet(0),
                    store(id, slot(l, class, m, INSTALL, "task", TASK)?),
                    LocalGet(1),
                    Call(l.call(
                        class,
                        &method(
                            "java/awt/EventQueue",
                            "invokeLater",
                            "(Ljava/lang/Runnable;)V",
                        ),
                        false,
                    )?),
                ]);
                pump(events, &mut c);
            }
            get!(2);
        }
        "done" => {
            locals.push(PAYLOAD);
            cancelled!();
            c.extend([Return, End]);
            field(
                worker,
                read_slot(l, class, m, LOADER, "loaded", "Z")?,
                owner,
                &mut c,
            );
            c.extend([
                I32Eqz,
                If(E),
                Return,
                End,
                LocalGet(0),
                cast(worker),
                I32Const(0),
                store(worker, slot(l, class, m, LOADER, "loaded", "Z")?),
            ]);
            get!(0);
            c.push(call!(TEXT_COMPONENT, "getDocument", GET_DOC));
            get!(3);
            c.extend([RefEq, If(E)]);
            get!(0);
            c.extend([
                call!(PANE, "getPage", pg::GET_PAGE),
                call!(URL, "getRef", MIME),
                LocalTee(1),
                RefIsNull,
                I32Eqz,
                If(E),
            ]);
            get!(0);
            c.extend([LocalGet(1), call!(PANE, "scrollToReference", SINGLE), End]);
            get!(0);
            c.push(Call(
                l.string_literal(&"page".encode_utf16().collect::<Vec<_>>())
                    .1,
            ));
            get!(1);
            get!(2);
            c.extend([call!(PANE, "firePageChange", CHANGE), End]);
        }
        _ => bail!("unknown page task {m:?}"),
    }
    c.push(End);
    Ok(Body::new(locals, c))
}

// A nested dispatch must restore its caller's EDT marker on both normal
// return and a listener exception. Local 3 is the event scratch register.
fn pump(events: crate::wasm::bytecode::desktop::widgets::HeadlessEvents, c: &mut Vec<W<'static>>) {
    c.extend([GlobalGet(events.dispatching), LocalSet(4), Block(E)]);
    exceptions::open_catch(c);
    events.finish(3, c);
    c.extend([LocalGet(4), GlobalSet(events.dispatching), Br(2)]);
    exceptions::close_catch(c);
    c.extend([
        LocalGet(4),
        GlobalSet(events.dispatching),
        Throw(exceptions::TAG),
        End,
    ]);
}
